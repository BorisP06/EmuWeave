use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

use super::{Blocked, Result};
use crate::lab::SEED;
use serde::{Deserialize, Serialize};

// The fixture profile is a flat, fixed-width group. Reject unexpected names before joining paths.
pub(super) const MEMBERS: [&str; 2] = ["index.txt", "slot.txt"];
pub(super) type Files = BTreeMap<String, Vec<u8>>;
pub(super) type Inventory = BTreeMap<String, Entry>;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Entry {
    pub size: u64,
    pub hash: String,
}

pub(super) fn ensure_entry(path: &Path, directory: bool) -> Result<()> {
    let meta = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Err(Blocked("reparse point"));
        }
    }
    if meta.is_symlink() || (directory && !meta.is_dir()) || (!directory && !meta.is_file()) {
        return Err(Blocked("unsafe entry type"));
    }
    Ok(())
}

pub(super) fn ensure_dir(root: &Path, path: &Path) -> Result<()> {
    ensure_entry(root, true)?;
    let mut current = root.to_path_buf();
    for part in path
        .strip_prefix(root)
        .map_err(|_| Blocked("outside lab"))?
        .components()
    {
        let std::path::Component::Normal(name) = part else {
            return Err(Blocked("unsafe component"));
        };
        current.push(name);
        ensure_entry(&current, true)?;
    }
    Ok(())
}

fn validate_names<'a>(names: impl Iterator<Item = &'a str>) -> Result<()> {
    if names.eq(MEMBERS) {
        Ok(())
    } else {
        Err(Blocked("incomplete or unexpected save group"))
    }
}

pub(super) fn inventory(files: &Files) -> Result<Inventory> {
    validate_names(files.keys().map(String::as_str))?;
    files
        .iter()
        .map(|(name, bytes)| {
            if bytes.len() != SEED.len() {
                return Err(Blocked("invalid synthetic record length"));
            }
            Ok((
                name.clone(),
                Entry {
                    size: bytes.len() as u64,
                    hash: blake3::hash(bytes).to_string(),
                },
            ))
        })
        .collect()
}

fn read_group(dir: &Path) -> Result<(Inventory, Files)> {
    ensure_entry(dir, true)?;
    let mut names = fs::read_dir(dir)?
        .map(|item| {
            item?
                .file_name()
                .into_string()
                .map_err(|_| Blocked("invalid file name"))
        })
        .collect::<Result<Vec<_>>>()?;
    names.sort();
    validate_names(names.iter().map(String::as_str))?;

    let mut files = Files::new();
    let mut entries = Inventory::new();
    for name in names {
        let path = dir.join(&name);
        ensure_entry(&path, false)?;
        let file = File::open(path)?;
        let before = file.metadata()?;
        if before.len() != SEED.len() as u64 {
            return Err(Blocked("unexpected record size"));
        }
        let mut hasher = blake3::Hasher::new();
        // Bound capture even if a writer grows the file during the read.
        let mut bytes = Vec::new();
        let mut reader = (&file).take(before.len() + 1);
        let mut buf = [0; 8192];
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.write_all(&buf[..n])?;
            bytes.extend_from_slice(&buf[..n]);
        }
        if bytes.len() as u64 != before.len()
            || file.metadata()?.modified()? != before.modified()?
        {
            return Err(Blocked("file changed while reading"));
        }
        entries.insert(
            name.clone(),
            Entry {
                size: before.len(),
                hash: hasher.finalize().to_string(),
            },
        );
        files.insert(name, bytes);
    }
    Ok((entries, files))
}

pub(super) fn scan(dir: &Path) -> Result<Files> {
    scan_between(dir, || Ok(()))
}

fn scan_between(dir: &Path, between: impl FnOnce() -> Result<()>) -> Result<Files> {
    let (first, _) = read_group(dir)?;
    between()?;
    let (second, files) = read_group(dir)?;
    if first != second {
        return Err(Blocked("unstable group"));
    }
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::Lab;

    #[test]
    fn scanner_uses_relative_sorted_names_sizes_and_content() -> Result<()> {
        let lab = Lab::new()?;
        let (entries, bytes) = read_group(&lab.device_a)?;
        assert_eq!(entries, inventory(&bytes)?);
        assert_eq!(entries, read_group(&lab.device_b)?.0);
        assert!(entries.keys().map(String::as_str).eq(MEMBERS));
        assert_eq!(entries["slot.txt"].hash, blake3::hash(SEED).to_string());
        Ok(())
    }

    #[test]
    fn edits_between_reads_defer_even_at_same_length() -> Result<()> {
        let lab = Lab::new()?;
        let result = scan_between(&lab.device_a, || {
            fs::write(lab.device_a.join("slot.txt"), vec![7; SEED.len()])?;
            Ok(())
        });
        assert!(matches!(result, Err(Blocked("unstable group"))));
        Ok(())
    }

    #[test]
    fn reject_traversal_aliases_and_unexpected_names() -> Result<()> {
        let lab = Lab::new()?;
        for name in [
            "../slot.txt",
            "/slot.txt",
            "C:\\slot.txt",
            "Slot.txt",
            "slot.txt:alt",
            "",
        ] {
            let mut files = scan(&lab.device_a)?;
            files.insert(name.into(), SEED.to_vec());
            assert!(inventory(&files).is_err());
        }
        assert!(ensure_dir(lab.root.path(), &lab.device_a.join("..")).is_err());
        assert!(ensure_dir(&lab.device_a, &lab.device_b).is_err());
        Ok(())
    }
}
