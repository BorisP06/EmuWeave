//! Read-only diagnostics. Keep personal paths out of the returned report.
use std::{env::consts, fs, io, path::Path};

use directories::ProjectDirs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectoryState {
    Present,
    Missing,
    NotDirectory,
    Unavailable,
}

impl DirectoryState {
    fn inspect(path: &Path) -> Self {
        match fs::symlink_metadata(path) {
            Ok(meta) if meta.is_symlink() => Self::Unavailable,
            Ok(meta) if meta.is_dir() => Self::Present,
            Ok(_) => Self::NotDirectory,
            Err(err) if err.kind() == io::ErrorKind::NotFound => Self::Missing,
            Err(_) => Self::Unavailable,
        }
    }
}

#[derive(Debug)]
pub struct Report {
    pub os: &'static str,
    pub arch: &'static str,
    pub config: DirectoryState,
    pub data: DirectoryState,
}

impl Report {
    /// Inspect only EmuWeave's directory entries. Presence does not imply write access.
    pub fn collect() -> Self {
        let dirs = ProjectDirs::from("", "", "EmuWeave");
        Self::from_dirs(dirs.as_ref())
    }

    fn from_dirs(dirs: Option<&ProjectDirs>) -> Self {
        let (config, data) = match dirs {
            Some(dirs) => (
                DirectoryState::inspect(dirs.config_dir()),
                DirectoryState::inspect(dirs.data_local_dir()),
            ),
            None => (DirectoryState::Unavailable, DirectoryState::Unavailable),
        };
        Self {
            os: consts::OS,
            arch: consts::ARCH,
            config,
            data,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_locations_are_distinct_from_missing_directories() {
        let report = Report::from_dirs(None);
        assert_eq!(report.config, DirectoryState::Unavailable);
        assert_eq!(report.data, DirectoryState::Unavailable);
    }

    #[test]
    fn inspection_distinguishes_missing_directory_and_file_without_writing() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let path = root.path().join("EmuWeave");
        assert_eq!(DirectoryState::inspect(&path), DirectoryState::Missing);
        fs::write(&path, b"untouched")?;
        assert_eq!(DirectoryState::inspect(&path), DirectoryState::NotDirectory);
        assert_eq!(fs::read(&path)?, b"untouched");
        assert_eq!(
            DirectoryState::inspect(root.path()),
            DirectoryState::Present
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn directory_link_is_not_followed() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let link = root.path().join("link");
        std::os::unix::fs::symlink(root.path(), &link)?;
        assert_eq!(DirectoryState::inspect(&link), DirectoryState::Unavailable);
        Ok(())
    }
}
