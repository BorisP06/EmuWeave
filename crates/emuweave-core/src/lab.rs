//! Disposable synthetic roots for the demo and tests. Never accept caller-provided paths.
use std::{fs, io, path::PathBuf};

use tempfile::TempDir;

pub const SEED: &[u8] = b"synthetic progress: checkpoint 1\n";

pub struct Lab {
    pub root: TempDir,
    pub device_a: PathBuf,
    pub device_b: PathBuf,
    pub device_c: PathBuf,
    pub remote: PathBuf,
}

impl Lab {
    pub fn new() -> io::Result<Self> {
        let lab = Self::layout(tempfile::tempdir()?);
        fs::create_dir(&lab.remote)?;
        for dir in [&lab.device_a, &lab.device_b, &lab.device_c] {
            fs::create_dir_all(dir)?;
            fs::write(dir.join("slot.txt"), SEED)?;
            fs::write(dir.join("index.txt"), SEED)?;
        }
        Ok(lab)
    }

    pub(crate) fn layout(root: TempDir) -> Self {
        let device_a = root.path().join("Device A").join("deck").join("saves");
        let device_b = root.path().join("Device B").join("Windows").join("Saves");
        let remote = root.path().join("remote");
        let device_c = root.path().join("Device C").join("saves");
        Self {
            root,
            device_a,
            device_b,
            device_c,
            remote,
        }
    }
}
