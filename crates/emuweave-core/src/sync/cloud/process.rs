//! The only rclone process boundary. Never propagate provider output as an error.
use std::{
    env,
    ffi::OsStr,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum Failure {
    #[error("install rclone on a trusted absolute PATH")]
    Unavailable,
    #[error("use a stable rclone 1.x release at least 1.76.1")]
    Version,
    #[error("check the dedicated config, remote and upload confirmation")]
    Configuration,
    #[error("renew the test account authorization through rclone")]
    Authentication,
    #[error("insufficient remote storage or quota")]
    Quota,
    #[error("provider rate limit reached")]
    Throttled,
    #[error("provider offline")]
    Offline,
    #[error("temporary provider failure")]
    Temporary,
    #[error("provider timed out")]
    Timeout,
    #[error("remote data missing")]
    Missing,
    #[error("remote data malformed or corrupted")]
    Integrity,
    #[error("ambiguous or stale namespace, recheck before continuing")]
    Ambiguous,
    #[error("transfer cancelled")]
    Cancelled,
    #[error("provider command failed, check installation and permissions")]
    Other,
}

pub(super) type Outcome<T> = Result<T, Failure>;
use Failure::*;

fn classify(code: Option<i32>, stderr: &[u8]) -> Failure {
    let message = String::from_utf8_lossy(stderr).to_ascii_lowercase();
    let has = |patterns: &[&str]| patterns.iter().any(|p| message.contains(p));
    if has(&[
        "invalid_grant",
        "token expired",
        "401 unauthorized",
        "invalid credentials",
        "access_denied",
        "insufficientpermissions",
    ]) {
        Authentication
    } else if has(&[
        "ratelimitexceeded",
        "too many requests",
        "error 429",
        "rate limit exceeded",
    ]) {
        Throttled
    } else if has(&[
        "storagequotaexceeded",
        "quota exceeded",
        "insufficient storage",
        "disk full",
    ]) {
        Quota
    } else if has(&[
        "network is unreachable",
        "no such host",
        "network is down",
        "connection refused",
        "temporary failure in name resolution",
    ]) {
        Offline
    } else if has(&["timeout", "timed out", "deadline exceeded"]) {
        Timeout
    } else if has(&[
        "didn't find section",
        "failed to load config",
        "config file not found",
    ]) {
        Configuration
    } else {
        match code {
            Some(3 | 4) => Missing,
            Some(5) => Temporary,
            Some(10) => Timeout,
            _ => Other,
        }
    }
}

pub(super) fn discover(paths: &OsStr) -> Outcome<PathBuf> {
    env::split_paths(paths)
        .filter(|p| p.is_absolute())
        .map(|p| {
            p.join(if cfg!(windows) {
                "rclone.exe"
            } else {
                "rclone"
            })
        })
        .find(|p| p.is_file())
        .ok_or(Unavailable)
}

pub(super) fn version(bytes: &[u8]) -> Outcome<()> {
    let line = std::str::from_utf8(bytes)
        .ok()
        .and_then(|s| s.lines().next())
        .and_then(|s| s.strip_prefix("rclone v"))
        .ok_or(Version)?;
    let mut numbers = line.split('.').map(|s| s.parse::<u32>().ok());
    match (
        numbers.next(),
        numbers.next(),
        numbers.next(),
        numbers.next(),
    ) {
        (Some(Some(1)), Some(Some(minor)), Some(Some(patch)), None)
            if (minor, patch) >= (76, 1) =>
        {
            Ok(())
        }
        _ => Err(Version),
    }
}

pub(super) struct Process<'a> {
    pub binary: PathBuf,
    pub scratch: &'a Path,
    pub config: &'a Path,
    pub cancel: &'a AtomicBool,
}
impl Process<'_> {
    pub fn run(&self, args: &[&str], limit: usize) -> Outcome<Vec<u8>> {
        let mut cmd = Command::new(&self.binary);
        cmd.current_dir(self.scratch)
            .env_clear()
            .env("HOME", self.scratch)
            .env("TMPDIR", self.scratch)
            .env("TEMP", self.scratch)
            .env("TMP", self.scratch)
            .arg("--config")
            .arg(self.config)
            .args([
                "--ask-password=false",
                "--retries=1",
                "--low-level-retries=1",
                "--contimeout=8s",
                "--timeout=20s",
                "--drive-skip-shortcuts",
                "--drive-skip-gdocs",
            ])
            .args(args);
        #[cfg(windows)]
        cmd.env("SystemRoot", env::var_os("SystemRoot").ok_or(Unavailable)?)
            .env("USERPROFILE", self.scratch);
        capture(cmd, self.cancel, Duration::from_secs(45), limit)
    }
}

// Read concurrently so a full stderr pipe cannot block the child. Drop excess output.
fn drain(mut reader: impl Read, limit: usize) -> Outcome<Vec<u8>> {
    let mut bytes = Vec::new();
    (&mut reader)
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Other)?;
    std::io::copy(&mut reader, &mut std::io::sink()).map_err(|_| Other)?;
    Ok(bytes)
}

fn capture(
    mut cmd: Command,
    cancel: &AtomicBool,
    timeout: Duration,
    limit: usize,
) -> Outcome<Vec<u8>> {
    if cancel.load(Ordering::Relaxed) {
        return Err(Cancelled);
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| Unavailable)?;
    let start = Instant::now();
    let stdout = child.stdout.take().expect("piped output");
    let stderr = child.stderr.take().expect("piped errors");
    thread::scope(|scope| {
        let out = scope.spawn(move || drain(stdout, limit));
        let err = scope.spawn(move || drain(stderr, 16384));
        let status = loop {
            let failure = if cancel.load(Ordering::Relaxed) {
                Cancelled
            } else if start.elapsed() >= timeout {
                Timeout
            } else {
                match child.try_wait() {
                    Ok(Some(status)) => break status,
                    Ok(None) => {
                        thread::sleep(Duration::from_millis(10));
                        continue;
                    }
                    Err(_) => Other,
                }
            };
            let _ = child.kill();
            let _ = child.wait();
            return Err(failure);
        };
        let bytes = out.join().map_err(|_| Other)??;
        let errors = err.join().map_err(|_| Other)??;
        if !status.success() {
            return Err(classify(status.code(), &errors));
        }
        if bytes.len() > limit {
            return Err(Integrity);
        }
        Ok(bytes)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_diagnostics_are_typed_and_redacted() {
        for (code, msg, expected) in [
            (1, "didn't find section", Configuration),
            (1, "invalid_grant", Authentication),
            (5, "storageQuotaExceeded", Quota),
            (5, "network is unreachable", Offline),
            (1, "userRateLimitExceeded", Throttled),
            (5, "Error 429 Quota exceeded", Throttled),
            (5, "Error 429", Throttled),
            (5, "", Temporary),
            (10, "", Timeout),
            (3, "", Missing),
            (4, "", Missing),
            (1, "", Other),
        ] {
            let marker = "sensitive-fixture";
            let failure = classify(Some(code), format!("{marker} {msg}").as_bytes());
            assert_eq!(failure, expected);
            assert!(!format!("{failure:?} {failure}").contains(marker));
        }
    }
    #[test]
    fn missing_binary_and_incompatible_release_fail_closed() {
        assert_eq!(discover(OsStr::new(".")), Err(Unavailable));
        for v in ["1.76.0", "1.77.1-beta", "2.0.0", "1.77", "x"] {
            assert_eq!(version(format!("rclone v{v}").as_bytes()), Err(Version));
        }
        assert!(version(b"rclone v1.76.1\n- platform").is_ok());
    }
    #[test]
    fn cancellation_reaps_a_running_child() {
        let marker = "EMUWEAVE_SYNTHETIC_SLEEPER";
        if env::var_os(marker).is_some() {
            std::fs::File::create_new("started").unwrap();
            thread::sleep(Duration::from_secs(15));
            return;
        }
        let scratch = tempfile::tempdir().unwrap();
        let mut child = Command::new(env::current_exe().unwrap());
        child.current_dir(scratch.path()).env(marker, "1").args([
            "--exact",
            "sync::cloud::process::tests::cancellation_reaps_a_running_child",
        ]);
        let stop = AtomicBool::new(false);
        thread::scope(|scope| {
            let task = scope.spawn(|| capture(child, &stop, Duration::from_secs(10), 4096));
            let start = Instant::now();
            while !scratch.path().join("started").exists()
                && start.elapsed() < Duration::from_secs(8)
            {
                thread::sleep(Duration::from_millis(10));
            }
            stop.store(true, Ordering::Relaxed);
            assert_eq!(task.join().unwrap(), Err(Cancelled));
            assert!(scratch.path().join("started").exists());
        });
    }

    #[test]
    fn child_deadline_cancellation_and_output_limits() {
        let child = || {
            let mut cmd = Command::new(env::current_exe().unwrap());
            cmd.arg("--list");
            cmd
        };
        let stop = AtomicBool::new(false);
        assert_eq!(capture(child(), &stop, Duration::ZERO, 100), Err(Timeout));
        assert_eq!(
            capture(child(), &stop, Duration::from_secs(10), 4),
            Err(Integrity)
        );
        stop.store(true, Ordering::Relaxed);
        assert_eq!(
            capture(child(), &stop, Duration::from_secs(10), 100),
            Err(Cancelled)
        );
    }
}
