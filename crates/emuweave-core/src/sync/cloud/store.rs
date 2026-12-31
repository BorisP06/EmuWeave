//! Append-only namespace. A verified manifest is the publication boundary.
use super::{
    super::{
        Result,
        inventory::{Files, MEMBERS},
        provider::Provider,
        revision::{History, Id, Revision, Snapshot},
    },
    Failure::{Ambiguous, Integrity, Missing},
};
use crate::lab::SEED;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Mutex,
};

pub(super) const MAX_LIST: usize = 256 * 1024;
const MAX_MANIFEST: usize = 4096;
const MAX_KEYS: usize = 256;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub(super) struct Item {
    pub name: String,
    pub size: usize,
    pub is_dir: bool,
}

pub(super) trait Bucket: Sync {
    fn list(&self) -> Result<Vec<Item>>;
    fn read(&self, key: &str, limit: usize) -> Result<Vec<u8>>;
    fn put_if_absent(&self, key: &str, data: &[u8]) -> Result<()>;
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u8,
    revision: Revision,
}

fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn revision_name(id: &Id) -> Result<String> {
    if !digest(&id.0) {
        return Err(Integrity.into());
    }
    Ok(format!("revision-{}.json", id.0))
}
fn revision_id(name: &str) -> Option<Id> {
    let hash = name.strip_prefix("revision-")?.strip_suffix(".json")?;
    digest(hash).then(|| Id(hash.into()))
}
fn validate(revision: &Revision) -> Result<()> {
    if !revision.entries.keys().map(String::as_str).eq(MEMBERS)
        || revision
            .entries
            .values()
            .any(|e| !digest(&e.hash) || e.size != SEED.len() as u64)
        || revision.parents.iter().any(|id| !digest(&id.0))
    {
        return Err(Integrity.into());
    }
    Ok(())
}
type Index = BTreeMap<String, usize>;
pub(super) struct Store<B> {
    bucket: B,
    observed: Mutex<BTreeSet<String>>,
}
impl<B: Bucket> Store<B> {
    pub fn new(bucket: B) -> Self {
        Self {
            bucket,
            observed: Mutex::default(),
        }
    }
    fn index(&self) -> Result<Index> {
        let items = self.bucket.list()?;
        if items.len() > MAX_KEYS {
            return Err(Integrity.into());
        }
        let mut index = Index::new();
        for item in items {
            let valid = match item.name.strip_prefix("object-") {
                Some(hash) => digest(hash) && item.size == SEED.len(),
                None => {
                    revision_id(&item.name).is_some() && (1..=MAX_MANIFEST).contains(&item.size)
                }
            };
            if item.is_dir || !valid {
                return Err(Integrity.into());
            }
            if index.insert(item.name, item.size).is_some() {
                return Err(Ambiguous.into());
            }
        }
        let mut seen = self.observed.lock().map_err(|_| Ambiguous)?;
        if seen.iter().any(|name| !index.contains_key(name)) {
            return Err(Ambiguous.into());
        }
        seen.extend(index.keys().filter(|n| revision_id(n).is_some()).cloned());
        Ok(index)
    }

    fn read(&self, index: &Index, key: &str) -> Result<Vec<u8>> {
        let size = *index.get(key).ok_or(Missing)?;
        let bytes = self.bucket.read(key, size)?;
        if bytes.len() != size {
            return Err(Integrity.into());
        }
        Ok(bytes)
    }

    fn fetch(&self, id: &Id, index: &Index, cache: &mut Files) -> Result<Snapshot> {
        let bytes = self.read(index, &revision_name(id)?)?;
        let m: Manifest = serde_json::from_slice(&bytes).map_err(|_| Integrity)?;
        if m.version != 1 || serde_json::to_vec(&m)? != bytes || m.revision.id()? != *id {
            return Err(Integrity.into());
        }
        let revision = m.revision;
        validate(&revision)?;
        let mut files = Files::new();
        for (name, entry) in &revision.entries {
            if !cache.contains_key(&entry.hash) {
                let data = self.read(index, &format!("object-{}", entry.hash))?;
                if blake3::hash(&data).to_string() != entry.hash {
                    return Err(Integrity.into());
                }
                cache.insert(entry.hash.clone(), data);
            }
            files.insert(name.clone(), cache[&entry.hash].clone());
        }
        let snapshot = Snapshot { revision, files };
        snapshot.verify(id).map_err(|_| Integrity)?;
        Ok(snapshot)
    }

    fn verified_put(&self, key: &str, data: &[u8]) -> Result<()> {
        self.bucket.put_if_absent(key, data)?;
        if self.bucket.read(key, data.len())? != data {
            return Err(Integrity.into());
        }
        Ok(())
    }
}

impl<B: Bucket> Provider for Store<B> {
    fn get(&self, id: &Id) -> Result<Snapshot> {
        let index = self.index()?;
        let snapshot = self.fetch(id, &index, &mut Files::new())?;
        if self.index()? != index {
            return Err(Ambiguous.into());
        }
        Ok(snapshot)
    }
    fn history(&self) -> Result<History> {
        let index = self.index()?;
        let mut history = History::default();
        let mut cache = Files::new();
        for id in index.keys().filter_map(|n| revision_id(n)) {
            let snapshot = self.fetch(&id, &index, &mut cache)?;
            history.0.insert(id, snapshot.revision);
        }
        history.heads()?;
        if self.index()? != index {
            return Err(Ambiguous.into());
        }
        Ok(history)
    }
    fn publish(&self, snapshot: &Snapshot) -> Result<Id> {
        let id = snapshot.revision.id()?;
        snapshot.verify(&id)?;
        validate(&snapshot.revision)?;
        let key = revision_name(&id)?;
        let bytes = serde_json::to_vec(&Manifest {
            version: 1,
            revision: snapshot.revision.clone(),
        })?;
        if bytes.len() > MAX_MANIFEST {
            return Err(Integrity.into());
        }
        let index = self.index()?;
        let mut cache = Files::new();
        for parent in &snapshot.revision.parents {
            self.fetch(parent, &index, &mut cache)?;
        }
        let objects: BTreeMap<_, _> = snapshot
            .files
            .iter()
            .map(|(name, data)| {
                (
                    format!("object-{}", snapshot.revision.entries[name].hash),
                    data,
                )
            })
            .collect();
        let new_keys = objects
            .keys()
            .chain([&key])
            .filter(|k| !index.contains_key(*k))
            .count();
        if index.len() + new_keys > MAX_KEYS {
            return Err(Integrity.into());
        }
        for (object, data) in objects {
            self.verified_put(&object, data)?;
        }
        self.verified_put(&key, &bytes)?;
        self.observed.lock().map_err(|_| Ambiguous)?.insert(key);
        self.get(&id)?;
        Ok(id)
    }
}
