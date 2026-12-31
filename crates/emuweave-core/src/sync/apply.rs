//! The SQLite intent is durable before the first replacement. Recovery restages
//! from its verified bytes, so it does not rely on temporary files surviving.
use std::{fs, io::Write, path::Path};

use super::{
    Blocked, Result,
    inventory::{Files, MEMBERS, ensure_dir, scan},
};
use tempfile::NamedTempFile;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Boundary {
    #[cfg(test)]
    ExitDuringInstall,
    Stage,
    Journal,
    Installed(usize),
    Verified,
    Published,
}

pub(super) fn stable(root: &Path, dir: &Path) -> Result<Files> {
    ensure_dir(root, dir)?;
    if root.join("playing").try_exists()? {
        return Err(Blocked("emulator active"));
    }
    scan(dir)
}

pub(super) fn replace(
    root: &Path,
    dir: &Path,
    before: &Files,
    after: &Files,
    checkpoint: impl Fn(Boundary) -> Result<()>,
) -> Result<()> {
    let mut expected = stable(root, dir)?;
    // A crash can leave a mixture of the two known versions. Never overwrite a third.
    for name in MEMBERS {
        if expected[name] != before[name] && expected[name] != after[name] {
            return Err(Blocked("unexpected live bytes during recovery"));
        }
    }

    let mut staged = Vec::new();
    for name in MEMBERS {
        if expected[name] == after[name] {
            continue;
        }
        if fs::symlink_metadata(dir.join(name))?
            .permissions()
            .readonly()
        {
            return Err(Blocked("read-only target"));
        }
        let mut file = NamedTempFile::new_in(root)?;
        checkpoint(Boundary::Stage)?;
        file.write_all(&after[name])?;
        file.as_file().sync_all()?;
        if fs::read(file.path())? != after[name] {
            return Err(Blocked("staging verification failed"));
        }
        staged.push((name, file));
    }

    for (index, (name, file)) in staged.into_iter().enumerate() {
        if stable(root, dir)? != expected || fs::read(file.path())? != after[name] {
            return Err(Blocked("stale replacement inputs"));
        }
        file.persist(dir.join(name)).map_err(|e| e.error)?;
        #[cfg(unix)]
        fs::File::open(dir)?.sync_all()?;
        expected.insert(name.into(), after[name].clone());
        checkpoint(Boundary::Installed(index + 1))?;
    }
    if stable(root, dir)? != *after {
        return Err(Blocked("installed verification failed"));
    }
    checkpoint(Boundary::Verified)
}
