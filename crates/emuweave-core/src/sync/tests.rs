use std::{fs, path::Path, process::Command};

use super::{
    Blocked, Error, Result,
    apply::Boundary,
    engine::Engine,
    inventory::MEMBERS,
    planner::Action,
    revision::{Device, Id},
};
use crate::lab::{Lab, SEED};
use Device::*;

fn edit(dir: &Path, byte: u8) -> Result<()> {
    for (i, name) in MEMBERS.iter().enumerate() {
        fs::write(dir.join(name), vec![byte + i as u8; SEED.len()])?;
    }
    Ok(())
}

fn sync(engine: &Engine, device: Device) -> Result<Action> {
    let p = engine.preview(device)?;
    engine.execute(&p)?;
    Ok(p.action)
}

fn paired() -> Result<(Engine, Id)> {
    let e = Engine::new()?;
    assert_eq!(sync(&e, A)?, Action::Upload);
    let Action::Adopt(id) = sync(&e, B)? else {
        panic!("new device should match")
    };
    Ok((e, id))
}

fn download_ready() -> Result<(Engine, Id)> {
    let (e, root) = paired()?;
    edit(&e.lab.device_a, 2)?;
    assert_eq!(sync(&e, A)?, Action::Upload);
    Ok((e, root))
}

#[test]
fn preview_does_not_publish_or_move_a_cursor_and_rejects_changed_inputs() -> Result<()> {
    let e = Engine::new()?;
    let p = e.preview(A)?;
    assert_eq!(p, e.preview(A)?);
    assert!(e.remote()?.history()?.0.is_empty());
    assert!(e.local(A)?.state(A)?.base.is_none());
    edit(&e.lab.device_a, 7)?;
    assert!(matches!(e.execute(&p), Err(Blocked("stale plan"))));
    assert!(e.remote()?.history()?.0.is_empty());
    let stale = e.preview(B)?;
    sync(&e, A)?;
    assert!(e.execute(&stale).is_err());
    assert!(matches!(
        sync(&e, B)?,
        Action::Conflict {
            preserve_local: true,
            ..
        }
    ));
    assert_eq!(e.remote()?.history()?.heads()?.len(), 2);
    Ok(())
}

#[test]
fn three_devices_converge_across_skewed_clocks_without_duplicate_revisions() -> Result<()> {
    let (e, _) = paired()?;
    sync(&e, C)?;
    edit(&e.lab.device_a, 2)?;
    edit(&e.lab.device_b, 2)?;
    sync(&e, A)?;
    assert!(matches!(sync(&e, B)?, Action::Adopt(_)));
    edit(&e.lab.device_b, 3)?;
    sync(&e, B)?;
    let plan = e.preview(C)?;
    e.remote()?
        .0
        .execute_batch("UPDATE revisions SET published = -rowid * 86400;")?;
    assert_eq!(plan, e.preview(C)?);
    assert!(matches!(plan.action, Action::BackupAndDownload(_)));
    e.execute(&plan)?;
    sync(&e, A)?;
    for d in [A, B, C] {
        assert_eq!(e.read(d)?, e.read(B)?);
        assert_eq!(sync(&e, d)?, Action::NoChange);
    }
    assert_eq!(e.remote()?.history()?.0.len(), 3);
    Ok(())
}

#[test]
fn divergent_edits_preserve_both_groups_and_repeat_as_conflict() -> Result<()> {
    let (e, base) = paired()?;
    edit(&e.lab.device_a, 2)?;
    edit(&e.lab.device_b, 3)?;
    let a = e.read(A)?;
    let b = e.read(B)?;
    sync(&e, A)?;
    assert!(matches!(
        sync(&e, B)?,
        Action::Conflict {
            preserve_local: true,
            ..
        }
    ));
    let remote = e.remote()?;
    let history = remote.history()?;
    let heads = history.heads()?;
    assert_eq!(heads.len(), 2);
    assert_eq!(history.common_bases(&heads)?, [base].into());
    for (device, original) in [(A, a), (B, b)] {
        assert!(matches!(
            sync(&e, device)?,
            Action::Conflict {
                preserve_local: false,
                ..
            }
        ));
        let id = e.preview(device)?.base.unwrap();
        assert!(heads.contains(&id));
        assert_eq!(remote.get(&id)?.files, original);
        assert_eq!(e.read(device)?, original);
    }
    assert_eq!(remote.history()?.0.len(), 3);
    Ok(())
}

#[test]
fn restore_is_a_child_and_keeps_both_backups() -> Result<()> {
    let (e, first) = download_ready()?;
    let old = e.read(B)?;
    sync(&e, B)?;
    let second = e.preview(B)?.base.unwrap();
    let current = e.read(B)?;
    e.restore(B, &first)?;
    let third = e.preview(B)?.base.unwrap();
    assert_ne!(first, third);
    assert_eq!(
        e.remote()?.get(&third)?.revision.parents,
        [second.clone()].into()
    );
    assert_eq!(e.read(B)?, old);
    assert_eq!(e.local(B)?.load_backup(&first)?.files, old);
    assert_eq!(e.local(B)?.load_backup(&second)?.files, current);
    assert_eq!(e.remote()?.history()?.0.len(), 3);
    edit(&e.lab.device_b, 8)?;
    assert!(e.restore(B, &second).is_err());
    Ok(())
}

#[test]
fn missing_or_damaged_objects_cannot_change_live_progress() -> Result<()> {
    for sql in [
        "DELETE FROM objects",
        "UPDATE objects SET bytes=x'00'",
        "UPDATE revisions SET manifest=x'00'",
        "DELETE FROM revisions",
    ] {
        let (e, _) = download_ready()?;
        let before = e.read(B)?;
        let pending = e.preview(B)?;
        e.remote()?.0.execute_batch(sql)?;
        assert!(e.execute(&pending).is_err());
        assert_eq!(e.read(B)?, before);
        assert!(e.local(B)?.state(B)?.pending.is_none());
    }
    Ok(())
}

#[test]
fn malformed_state_and_future_schema_fail_closed() -> Result<()> {
    for sql in [
        "UPDATE state SET checksum='bad'",
        "PRAGMA user_version=2",
        "DELETE FROM state",
    ] {
        let (e, _) = download_ready()?;
        let before = e.read(B)?;
        e.local(B)?.0.execute_batch(sql)?;
        assert!(e.preview(B).is_err());
        assert_eq!(e.read(B)?, before);
    }
    Ok(())
}

#[test]
fn missing_mount_active_writer_and_partial_group_are_never_deletions() -> Result<()> {
    let (e, _) = download_ready()?;
    let remote = e.lab.root.path().join("disconnected");
    fs::rename(&e.lab.remote, &remote)?;
    assert!(e.preview(B).is_err());
    assert!(!e.lab.remote.try_exists()?);
    fs::rename(remote, &e.lab.remote)?;
    let path = e.lab.device_b.join("slot.txt");
    let marker = e.lab.root.path().join("playing");
    let p = e.preview(B)?;
    fs::write(&marker, b"busy")?;
    assert!(e.execute(&p).is_err());
    fs::remove_file(marker)?;
    assert_eq!(fs::read(&path)?, SEED);
    for bytes in [b"".as_slice(), b"short"] {
        fs::write(&path, bytes)?;
        assert!(e.preview(B).is_err());
    }
    fs::remove_file(&path)?;
    assert!(e.preview(B).is_err());
    fs::rename(&e.lab.device_b, e.lab.root.path().join("unmounted"))?;
    assert!(e.preview(B).is_err());
    assert_eq!(e.remote()?.history()?.0.len(), 2);
    Ok(())
}

#[cfg(unix)]
#[test]
fn file_and_parent_symlinks_are_rejected() -> Result<()> {
    use std::os::unix::fs::symlink;
    let (e, _) = download_ready()?;
    let slot = e.lab.device_b.join("slot.txt");
    fs::remove_file(&slot)?;
    symlink(e.lab.device_a.join("slot.txt"), &slot)?;
    assert!(e.preview(B).is_err());
    let parent = e.lab.device_b.parent().unwrap();
    let original = e.lab.root.path().join("original");
    fs::rename(parent, &original)?;
    symlink(original, parent)?;
    assert!(e.preview(B).is_err());
    Ok(())
}

#[test]
fn another_operation_cannot_acquire_the_same_lab() -> Result<()> {
    let (e, _) = paired()?;
    let p = e.preview(B)?;
    e.locked(|| {
        std::thread::scope(|scope| {
            scope.spawn(|| {
                assert!(matches!(
                    e.execute(&p),
                    Err(Blocked("another operation holds the lab lock"))
                ))
            });
        });
        Ok(())
    })?;
    e.execute(&p)
}

#[test]
fn database_abort_rolls_back_objects_and_backup_failure_blocks_replacement() -> Result<()> {
    let (e, _) = paired()?;
    edit(&e.lab.device_a, 4)?;
    let remote = e.remote()?;
    remote.0.execute_batch(
        "CREATE TRIGGER fail BEFORE INSERT ON revisions BEGIN SELECT RAISE(ABORT,'fail'); END;",
    )?;
    assert!(matches!(sync(&e, A), Err(Error::Database(_))));
    let count: i64 = remote
        .0
        .query_row("SELECT COUNT(*) FROM objects", [], |r| r.get(0))?;
    assert_eq!(count, 1);
    remote.0.execute_batch("DROP TRIGGER fail;")?;
    sync(&e, A)?;
    let before = e.read(B)?;
    e.local(B)?.0.execute_batch(
        "CREATE TRIGGER fail BEFORE INSERT ON backups BEGIN SELECT RAISE(ABORT,'fail'); END;",
    )?;
    assert!(matches!(sync(&e, B), Err(Error::Database(_))));
    assert_eq!(e.read(B)?, before);
    assert!(e.local(B)?.state(B)?.pending.is_none());
    Ok(())
}

#[test]
fn corrupted_backup_blocks_restore() -> Result<()> {
    let (e, first) = download_ready()?;
    sync(&e, B)?;
    let before = e.read(B)?;
    e.local(B)?
        .0
        .execute_batch("UPDATE backups SET snapshot=x'00'")?;
    assert!(e.restore(B, &first).is_err());
    assert_eq!(e.read(B)?, before);
    Ok(())
}

#[test]
fn every_interruption_boundary_recovers_and_low_space_leaves_original_intact() -> Result<()> {
    use Boundary::*;
    for fault in [Journal, Stage, Installed(1), Installed(2), Verified] {
        let (mut e, first) = download_ready()?;
        let before = e.read(B)?;
        e.fault = Some(fault);
        let error = sync(&e, B).unwrap_err();
        if fault == Stage {
            assert!(
                matches!(error,Error::Io(ref err) if err.kind()==std::io::ErrorKind::StorageFull)
            );
        }
        if matches!(fault, Journal | Stage) {
            assert_eq!(e.read(B)?, before);
        }
        assert!(e.preview(B).is_err());
        assert_eq!(e.local(B)?.load_backup(&first)?.files, before);
        e.fault = None;
        assert!(e.recover(B)?);
        assert!(!e.recover(B)?);
        assert_eq!(e.read(B)?, e.read(A)?);
        assert_eq!(sync(&e, B)?, Action::NoChange);
    }
    Ok(())
}

#[test]
fn recovery_refuses_unknown_edits_or_corrupt_backup() -> Result<()> {
    for tamper in [true, false] {
        let (mut e, _) = download_ready()?;
        e.fault = Some(Boundary::Installed(1));
        assert!(sync(&e, B).is_err());
        e.fault = None;
        if tamper {
            fs::write(e.lab.device_b.join("slot.txt"), vec![9; SEED.len()])?;
        } else {
            e.local(B)?
                .0
                .execute_batch("UPDATE backups SET snapshot=x'00'")?;
        }
        let before = e.read(B)?;
        assert!(e.recover(B).is_err());
        assert_eq!(e.read(B)?, before);
        assert!(e.local(B)?.state(B)?.pending.is_some());
    }
    Ok(())
}

#[test]
fn publication_retry_and_restore_retry_do_not_duplicate_revisions() -> Result<()> {
    let (mut e, first) = paired()?;
    edit(&e.lab.device_a, 9)?;
    e.fault = Some(Boundary::Published);
    assert!(sync(&e, A).is_err());
    e.fault = None;
    assert!(matches!(sync(&e, A)?, Action::Adopt(_)));
    sync(&e, B)?;
    e.fault = Some(Boundary::Published);
    assert!(e.restore(B, &first).is_err());
    e.fault = None;
    assert!(e.recover(B)?);
    assert_eq!(e.remote()?.history()?.0.len(), 3);
    assert_eq!(sync(&e, B)?, Action::NoChange);
    Ok(())
}

#[test]
fn recover_after_child_process_exits_during_install() -> Result<()> {
    const CHILD: &str = "EMUWEAVE_SYNTHETIC_CRASH_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let (mut e, _) = download_ready()?;
        e.fault = Some(Boundary::ExitDuringInstall);
        sync(&e, B)?;
        panic!("child did not exit during first rename");
    }

    let scratch = tempfile::tempdir()?;
    let result = Command::new(std::env::current_exe()?)
        .args([
            "--exact",
            "sync::tests::recover_after_child_process_exits_during_install",
        ])
        .env(CHILD, "1")
        .env("TMPDIR", scratch.path())
        .env("TMP", scratch.path())
        .env("TEMP", scratch.path())
        .output()?;
    assert_eq!(result.status.code(), Some(86), "{result:?}");
    // Recover only the child fixture created in this test's owned scratch space.
    let roots = fs::read_dir(scratch.path())?.collect::<std::io::Result<Vec<_>>>()?;
    assert_eq!(roots.len(), 1);
    let root = tempfile::tempdir_in(scratch.path())?;
    for item in fs::read_dir(roots[0].path())? {
        let item = item?;
        fs::rename(item.path(), root.path().join(item.file_name()))?;
    }
    let lab = Lab::layout(root);
    let e = Engine {
        provider: super::provider::Mock::new(&lab),
        lab,
        fault: None,
    };
    let mixed = e.read(B)?;
    assert_eq!(mixed["index.txt"], e.read(A)?["index.txt"]);
    assert_eq!(mixed["slot.txt"], SEED);
    assert!(e.recover(B)?);
    assert_eq!(e.read(B)?, e.read(A)?);
    assert_eq!(sync(&e, B)?, Action::NoChange);
    Ok(())
}

#[test]
fn read_only_target_prevents_even_the_first_rename() -> Result<()> {
    let (e, _) = download_ready()?;
    let original = e.read(B)?;
    let path = e.lab.device_b.join("slot.txt");
    let permissions = fs::metadata(&path)?.permissions();
    let mut restricted = permissions.clone();
    restricted.set_readonly(true);
    fs::set_permissions(&path, restricted)?;
    let result = sync(&e, B);
    fs::set_permissions(&path, permissions)?;
    assert!(matches!(result, Err(Blocked("read-only target"))));
    assert_eq!(e.read(B)?, original);
    assert!(e.recover(B)?);
    assert_eq!(e.read(B)?, e.read(A)?);
    Ok(())
}

#[test]
fn failed_final_metadata_commit_keeps_recoverable_intent() -> Result<()> {
    let (mut e, base) = download_ready()?;
    e.fault = Some(Boundary::Journal);
    assert!(sync(&e, B).is_err());
    e.fault = None;
    let local = e.local(B)?;
    local.0.execute_batch(
        "CREATE TRIGGER fail BEFORE UPDATE ON state BEGIN SELECT RAISE(ABORT,'fail'); END;",
    )?;
    assert!(matches!(e.recover(B), Err(Error::Database(_))));
    assert_eq!(e.read(B)?, e.read(A)?);
    let state = local.state(B)?;
    assert!(state.pending.is_some());
    assert_eq!(state.base, Some(base));
    local.0.execute_batch("DROP TRIGGER fail;")?;
    assert!(e.recover(B)?);
    assert_eq!(sync(&e, B)?, Action::NoChange);
    Ok(())
}
