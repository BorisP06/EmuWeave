//! Controlled rclone transport for the fixed synthetic scenario.
mod process;
mod retry;
mod store;
use super::{Result, demo, engine::Engine, inventory::ensure_entry};
use crate::lab::Lab;
use Failure::{Ambiguous, Configuration, Integrity};
pub use process::Failure;
use process::{Process, discover, version};
use retry::Schedule;
use serde::Deserialize;
use std::{env, fs, io::Write, path::Path, sync::atomic::AtomicBool};
use store::{Bucket, Item, MAX_LIST, Store};

#[derive(Deserialize)]
struct Remote {
    name: String,
    #[serde(rename = "type")]
    backend: String,
    source: String,
}

fn check_remote(bytes: &[u8], name: &str, backend: &str) -> Result<()> {
    let remotes: Vec<Remote> = serde_json::from_slice(bytes).map_err(|_| Configuration)?;
    match remotes.as_slice() {
        [r] if r.name == name && r.backend == backend && r.source == "file" => Ok(()),
        _ => Err(Configuration.into()),
    }
}

struct Rclone<'a> {
    process: Process<'a>,
    prefix: String,
    retries: Schedule,
}
impl Rclone<'_> {
    fn run(&self, args: &[&str], limit: usize) -> Result<Vec<u8>> {
        self.retries
            .run(self.process.cancel, || self.process.run(args, limit))
    }
}

impl Bucket for Rclone<'_> {
    fn list(&self) -> Result<Vec<Item>> {
        let output = self.run(
            &["lsjson", "--no-mimetype", "--no-modtime", &self.prefix],
            MAX_LIST,
        )?;
        Ok(serde_json::from_slice(&output).map_err(|_| Integrity)?)
    }
    fn read(&self, key: &str, limit: usize) -> Result<Vec<u8>> {
        self.run(
            &[
                "cat",
                "--count",
                &(limit + 1).to_string(),
                &format!("{}/{key}", self.prefix),
            ],
            limit,
        )
    }
    fn put_if_absent(&self, key: &str, data: &[u8]) -> Result<()> {
        let mut file = tempfile::NamedTempFile::new_in(self.process.scratch)?;
        file.write_all(data)?;
        file.as_file().sync_all()?;
        let source = file.path().to_str().ok_or(Configuration)?;
        self.run(
            &[
                "copyto",
                "--immutable",
                "--ignore-existing",
                source,
                &format!("{}/{key}", self.prefix),
            ],
            0,
        )?;
        Ok(())
    }
}

/// Run the same two-device scenario through a fresh local rclone remote.
pub fn transport_local(cancel: &AtomicBool) -> Result<Vec<String>> {
    let scratch = tempfile::tempdir()?;
    let config = scratch.path().join("lab.conf");
    fs::write(&config, "[lab]\ntype = local\n")?;
    run(scratch.path(), &config, "lab", "local", cancel)
}

/// Only for an explicitly approved, isolated test account. Leaves synthetic history in Drive.
pub fn transport_drive(
    config: &Path,
    remote: &str,
    confirm_synthetic_upload: bool,
    cancel: &AtomicBool,
) -> Result<Vec<String>> {
    if !confirm_synthetic_upload
        || !config.is_absolute()
        || !(2..=48).contains(&remote.len())
        || !remote.starts_with(|c: char| c.is_ascii_alphabetic())
        || !remote
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
    {
        return Err(Configuration.into());
    }
    ensure_entry(config, false).map_err(|_| Configuration)?;
    let scratch = tempfile::tempdir()?;
    run(scratch.path(), config, remote, "drive", cancel)
}

fn run(
    scratch: &Path,
    config: &Path,
    name: &str,
    backend: &str,
    cancel: &AtomicBool,
) -> Result<Vec<String>> {
    let process = Process {
        binary: discover(&env::var_os("PATH").unwrap_or_default())?,
        scratch,
        config,
        cancel,
    };
    version(&process.run(&["version"], 4096)?)?;
    check_remote(
        &process.run(&["listremotes", "--json"], 16384)?,
        name,
        backend,
    )?;
    let lab = Lab::new()?;
    let prefix = if backend == "local" {
        format!("lab:{}", lab.remote.to_str().ok_or(Configuration)?)
    } else {
        let nonce = tempfile::Builder::new()
            .rand_bytes(24)
            .tempdir_in(scratch)?;
        let id = blake3::hash(
            nonce
                .path()
                .file_name()
                .ok_or(Configuration)?
                .as_encoded_bytes(),
        );
        format!("{name}:EmuWeave-M02-v1-{id}")
    };
    let retries = if backend == "local" {
        Schedule::open(lab.root.path())?
    } else {
        // Persist only a provider cooldown across explicitly authorized invocations.
        let dirs = directories::ProjectDirs::from("", "", "EmuWeave").ok_or(Configuration)?;
        let root = dirs.data_local_dir().join("synthetic-drive-v1");
        fs::create_dir_all(&root)?;
        Schedule::open(&root)?
    };
    let bucket = Rclone {
        process,
        prefix,
        retries,
    };
    if backend == "drive" {
        bucket.run(&["mkdir", &bucket.prefix], 0)?;
    }
    if !bucket.list()?.is_empty() {
        return Err(Ambiguous.into());
    }
    demo::run(
        Engine::with_provider(lab, Store::new(bucket))?,
        &format!("rclone {backend}"),
    )
}

#[cfg(test)]
mod tests;
