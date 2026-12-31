use super::super::Error;
use super::*;

#[test]
fn remote_selection_rejects_wrong_backend_extra_remotes_or_environment() {
    let valid = br#"[{"name":"lab","type":"drive","source":"file"}]"#;
    assert!(check_remote(valid, "lab", "drive").is_ok());
    assert!(check_remote(valid, "lab", "local").is_err());
    assert!(check_remote(valid, "other", "drive").is_err());
    for invalid in [
        r#"[]"#,
        r#"[{"name":"lab","type":"drive","source":"environment"}]"#,
        r#"[{"name":"lab","type":"drive","source":"file"},{"name":"other","type":"drive","source":"file"}]"#,
        "private-marker",
    ] {
        assert!(matches!(
            check_remote(invalid.as_bytes(), "lab", "drive"),
            Err(Error::Transport(Configuration))
        ));
    }
}

#[test]
fn invalid_or_unconfirmed_drive_selection_stops_before_discovery() {
    let file = tempfile::NamedTempFile::new().unwrap();
    for (name, confirm) in [
        ("lab", false),
        ("lab:path", true),
        ("--flag", true),
        ("a/b", true),
        ("C", true),
    ] {
        assert!(matches!(
            transport_drive(file.path(), name, confirm, &AtomicBool::new(false)),
            Err(Error::Transport(Configuration))
        ));
    }
}
use super::super::{
    inventory::MEMBERS,
    provider::Provider,
    revision::{Device, Snapshot},
};
use crate::lab::SEED;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Barrier, Mutex},
    thread,
};

#[derive(Default)]
struct Memory {
    objects: Mutex<BTreeMap<String, Vec<u8>>>,
    partial: AtomicBool,
    duplicate: AtomicBool,
    hide_revisions: AtomicBool,
    hide_after_list: AtomicBool,
    lose_ack: AtomicBool,
    writers: Option<Barrier>,
}

use std::sync::atomic::Ordering::SeqCst;
impl Bucket for &Memory {
    fn list(&self) -> Result<Vec<Item>> {
        let hidden = self.hide_revisions.load(SeqCst);
        let mut entries: Vec<_> = self
            .objects
            .lock()
            .unwrap()
            .iter()
            .filter(|(name, _)| !hidden || !name.starts_with("revision-"))
            .map(|(key, data)| Item {
                name: key.clone(),
                size: data.len(),
                is_dir: false,
            })
            .collect();
        if self.duplicate.load(SeqCst) {
            entries.push(entries[0].clone());
        }
        if self.hide_after_list.load(SeqCst) {
            self.hide_revisions.store(true, SeqCst);
        }
        Ok(entries)
    }
    fn read(&self, key: &str, _limit: usize) -> Result<Vec<u8>> {
        Ok(self
            .objects
            .lock()
            .unwrap()
            .get(key)
            .ok_or(Failure::Missing)?
            .clone())
    }
    fn put_if_absent(&self, key: &str, data: &[u8]) -> Result<()> {
        let data = if self.partial.load(SeqCst) {
            &data[..data.len() - 1]
        } else {
            data
        };
        self.objects
            .lock()
            .unwrap()
            .entry(key.into())
            .or_insert_with(|| data.to_vec());
        if key.starts_with("revision-") {
            if let Some(barrier) = &self.writers {
                barrier.wait();
            }
            if self.lose_ack.swap(false, SeqCst) {
                return Err(Failure::Timeout.into());
            }
        }
        Ok(())
    }
}

fn snapshot(author: Device, parents: BTreeSet<super::super::revision::Id>, byte: u8) -> Snapshot {
    let files = MEMBERS
        .into_iter()
        .map(|name| (name.into(), vec![byte; SEED.len()]))
        .collect();
    Snapshot::new(author, parents, files).unwrap()
}

#[test]
fn partial_object_never_gets_a_manifest_or_overwrite() -> Result<()> {
    let bucket = Memory::default();
    bucket.partial.store(true, SeqCst);
    let store = Store::new(&bucket);
    let first = snapshot(Device::A, BTreeSet::new(), 1);
    assert!(matches!(
        store.publish(&first),
        Err(Error::Transport(Integrity))
    ));
    bucket.partial.store(false, SeqCst);
    assert!(store.publish(&first).is_err());
    let objects = bucket.objects.lock().unwrap();
    assert_eq!(objects.len(), 1);
    assert!(objects.keys().all(|key| key.starts_with("object-")));
    assert_eq!(objects.values().next().unwrap().len(), SEED.len() - 1);
    Ok(())
}

#[test]
fn lost_manifest_ack_is_idempotent() -> Result<()> {
    let bucket = Memory::default();
    let first = snapshot(Device::A, BTreeSet::new(), 1);
    bucket.lose_ack.store(true, SeqCst);
    assert!(matches!(
        Store::new(&bucket).publish(&first),
        Err(Error::Transport(Failure::Timeout))
    ));
    let reopened = Store::new(&bucket);
    let id = reopened.publish(&first)?;
    assert_eq!(reopened.get(&id)?, first);
    assert_eq!(reopened.history()?.0.len(), 1);
    assert_eq!(bucket.objects.lock().unwrap().len(), 2);
    Ok(())
}

#[test]
fn missing_or_corrupt_remote_payload_cannot_change_a_device() -> Result<()> {
    let bucket = Memory::default();
    let engine = Engine::with_provider(Lab::new()?, Store::new(&bucket))?;
    let (a, b) = (Device::A, Device::B);
    engine.execute(&engine.preview(a)?)?;
    engine.execute(&engine.preview(b)?)?;
    let before = engine.read(b)?;
    let base = engine.local(b)?.state(b)?.base;
    for name in MEMBERS {
        fs::write(engine.lab.device_a.join(name), vec![9; SEED.len()])?;
    }
    engine.execute(&engine.preview(a)?)?;
    let plan = engine.preview(b)?;
    let key = format!("object-{}", blake3::hash(&vec![9; SEED.len()]));
    bucket
        .objects
        .lock()
        .unwrap()
        .insert(key.clone(), vec![0; SEED.len()]);
    assert!(matches!(
        engine.execute(&plan),
        Err(Error::Transport(Integrity))
    ));
    bucket.objects.lock().unwrap().remove(&key);
    assert!(matches!(
        engine.execute(&plan),
        Err(Error::Transport(Failure::Missing))
    ));
    assert_eq!(engine.read(b)?, before);
    let state = engine.local(b)?.state(b)?;
    assert_eq!(state.base, base);
    assert!(state.pending.is_none());
    Ok(())
}

#[test]
fn duplicate_stale_or_changing_listings_stop_planning() -> Result<()> {
    let bucket = Memory::default();
    let store = Store::new(&bucket);
    store.publish(&snapshot(Device::A, BTreeSet::new(), 1))?;
    bucket.duplicate.store(true, SeqCst);
    assert!(matches!(store.history(), Err(Error::Transport(Ambiguous))));
    bucket.duplicate.store(false, SeqCst);
    bucket.hide_after_list.store(true, SeqCst);
    assert!(matches!(
        Store::new(&bucket).history(),
        Err(Error::Transport(Ambiguous))
    ));
    assert!(matches!(store.history(), Err(Error::Transport(Ambiguous))));
    Ok(())
}

#[test]
fn malformed_names_and_untrusted_manifests_fail_closed() -> Result<()> {
    for name in [
        "../escape",
        "object-foo",
        "revision-.json",
        "object-../path",
    ] {
        let bucket = Memory::default();
        bucket
            .objects
            .lock()
            .unwrap()
            .insert(name.into(), SEED.to_vec());
        assert!(matches!(
            Store::new(&bucket).history(),
            Err(Error::Transport(Integrity))
        ));
    }
    let bucket = Memory::default();
    let store = Store::new(&bucket);
    let first = snapshot(Device::A, BTreeSet::new(), 1);
    let id = store.publish(&first)?;
    let key = format!("revision-{}.json", id.0);
    let valid = bucket.objects.lock().unwrap()[&key].clone();
    let mut noncanonical = valid.clone();
    noncanonical.push(b' ');
    let mut foreign: serde_json::Value = serde_json::from_slice(&valid)?;
    foreign["version"] = 2.into();
    for data in [
        noncanonical,
        serde_json::to_vec(&foreign)?,
        vec![1; 4097],
        b"private-marker".to_vec(),
    ] {
        bucket.objects.lock().unwrap().insert(key.clone(), data);
        assert!(matches!(store.history(), Err(Error::Transport(Integrity))));
    }
    Ok(())
}

#[test]
fn independent_publishers_keep_both_children() -> Result<()> {
    let mut bucket = Memory::default();
    let base = Store::new(&bucket).publish(&snapshot(Device::A, BTreeSet::new(), 1))?;
    bucket.writers = Some(Barrier::new(2));
    let a = snapshot(Device::A, BTreeSet::from([base.clone()]), 2);
    let b = snapshot(Device::B, BTreeSet::from([base.clone()]), 3);
    let bucket = &bucket;
    let (left, right) = thread::scope(|scope| {
        let one = scope.spawn(|| Store::new(bucket).publish(&a));
        let two = scope.spawn(|| Store::new(bucket).publish(&b));
        (one.join().unwrap(), two.join().unwrap())
    });
    let history = Store::new(bucket).history()?;
    assert_eq!(history.0.len(), 3);
    let heads = history.heads()?;
    assert_eq!(heads, BTreeSet::from([left?, right?]));
    assert_eq!(history.common_bases(&heads)?, BTreeSet::from([base]));
    Ok(())
}

#[test]
#[ignore = "requires an installed rclone binary, uses only a local synthetic remote"]
fn concurrent_rclone_clients_can_reconcile_a_shared_local_remote() -> Result<()> {
    let lab = Lab::new()?;
    let first = tempfile::tempdir()?;
    let second = tempfile::tempdir()?;
    let config = lab.root.path().join("lab.conf");
    fs::write(&config, "[lab]\ntype = local\n")?;
    let cancel = AtomicBool::new(false);
    let client = |scratch| -> Result<_> {
        let process = Process {
            binary: discover(&env::var_os("PATH").unwrap_or_default())?,
            scratch,
            config: &config,
            cancel: &cancel,
        };
        version(&process.run(&["version"], 4096)?)?;
        Ok(Store::new(Rclone {
            process,
            prefix: format!("lab:{}", lab.remote.to_str().ok_or(Configuration)?),
            retries: Schedule::open(scratch)?,
        }))
    };
    let left = client(first.path())?;
    let right = client(second.path())?;
    let parent = left.publish(&snapshot(Device::A, BTreeSet::new(), 1))?;
    let a = snapshot(Device::A, BTreeSet::from([parent.clone()]), 2);
    let b = snapshot(Device::B, BTreeSet::from([parent]), 3);
    let (one, two) = thread::scope(|scope| {
        let one = scope.spawn(|| left.publish(&a));
        let two = scope.spawn(|| right.publish(&b));
        (one.join().unwrap(), two.join().unwrap())
    });
    // A listing can change between observations. An identical retry must be safe.
    for result in [one, two] {
        if !matches!(result, Err(Error::Transport(Ambiguous))) {
            result?;
        }
    }
    let heads = BTreeSet::from([left.publish(&a)?, right.publish(&b)?]);
    assert_eq!(left.history()?.heads()?, heads);
    assert_eq!(right.history()?.heads()?, heads);
    assert_eq!(right.get(&a.revision.id()?)?, a);
    assert_eq!(left.get(&b.revision.id()?)?, b);
    Ok(())
}
