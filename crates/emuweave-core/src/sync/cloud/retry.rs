//! One persistent cooldown for the serialized test provider. Retry only the current closure.
//! Never deserialize commands or credentials from disk.
use super::{
    super::{Result, storage},
    process::{
        Failure::{self, *},
        Outcome,
    },
};
use rusqlite::{OptionalExtension, params};
use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub(super) struct Schedule {
    path: PathBuf,
    lock: File,
}

impl Drop for Schedule {
    fn drop(&mut self) {
        // A concurrently spawned child may briefly inherit the descriptor.
        let _ = self.lock.unlock();
    }
}

trait Clock {
    fn now(&self) -> i64;
    fn pause(&self);
}
struct Wall;
impl Clock for Wall {
    fn now(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64
    }
    fn pause(&self) {
        thread::sleep(Duration::from_millis(50))
    }
}

impl Schedule {
    pub fn open(root: &Path) -> Result<Self> {
        use super::super::inventory::ensure_entry;
        ensure_entry(root, true)?;
        let lock = root.join("transport.lock");
        if lock.try_exists()? {
            ensure_entry(&lock, false)?;
        }
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock)?;
        lock.try_lock()
            .map_err(|_| super::super::Blocked("transport already running"))?;
        let path = root.join("retry.sqlite");
        if path.try_exists()? {
            storage::open(&path)?;
        } else {
            storage::create(
                &path,
                "CREATE TABLE retry(
                singleton INTEGER PRIMARY KEY CHECK(singleton=1),
                attempt INTEGER NOT NULL CHECK(attempt BETWEEN 1 AND 3),
                due INTEGER NOT NULL CHECK(due>=0));",
            )?;
        }
        Ok(Self { path, lock })
    }

    pub fn run<T>(&self, cancel: &AtomicBool, op: impl FnMut() -> Outcome<T>) -> Result<T> {
        self.drive(cancel, &Wall, op)
    }

    fn drive<T>(
        &self,
        cancel: &AtomicBool,
        clock: &impl Clock,
        mut op: impl FnMut() -> Outcome<T>,
    ) -> Result<T> {
        let db = storage::open(&self.path)?;
        let mut pending = db
            .query_row(
                "SELECT attempt, due FROM retry WHERE singleton=1",
                [],
                |row| Ok((row.get::<_, u32>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()?;
        loop {
            let (attempt, due) = pending.unwrap_or_default();
            if attempt > 3 || due > clock.now().saturating_add(60_000) {
                return Err(Failure::Other.into());
            }
            let started = std::time::Instant::now();
            while clock.now() < due {
                if started.elapsed() > Duration::from_secs(61) {
                    return Err(Timeout.into());
                }
                if cancel.load(Ordering::Relaxed) {
                    return Err(Cancelled.into());
                }
                clock.pause();
            }
            if cancel.load(Ordering::Relaxed) {
                return Err(Cancelled.into());
            }
            match op() {
                Err(failure @ (Offline | Temporary | Timeout | Throttled)) if attempt < 3 => {
                    let delay = if failure == Throttled { 5_000 } else { 1_000 };
                    let deadline = clock.now().saturating_add(delay << attempt);
                    pending = Some((attempt + 1, deadline));
                    db.execute(
                        "INSERT OR REPLACE INTO retry(singleton,attempt,due) VALUES(1,?1,?2)",
                        params![attempt + 1, deadline],
                    )?;
                }
                Err(Cancelled) => return Err(Cancelled.into()),
                outcome => {
                    if pending.is_some() {
                        db.execute("DELETE FROM retry WHERE singleton=1", [])?;
                    }
                    return Ok(outcome?);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::Error;
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    struct Fake(Cell<i64>);
    impl Clock for Fake {
        fn now(&self) -> i64 {
            self.0.get()
        }
        fn pause(&self) {
            self.0.set(self.now() + 50)
        }
    }

    #[test]
    fn cancelled_backoff_survives_reopen_without_storing_arguments() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let queue = Schedule::open(dir.path())?;
        let stop = AtomicBool::new(false);
        let clock = Fake::default();
        assert!(Schedule::open(dir.path()).is_err());
        let result = queue.drive::<()>(&stop, &clock, || {
            stop.store(true, Ordering::Relaxed);
            Err(Throttled)
        });
        assert!(matches!(result, Err(Error::Transport(Cancelled))));
        drop(queue);
        let reopened = Schedule::open(dir.path())?;
        stop.store(false, Ordering::Relaxed);
        reopened.drive(&stop, &clock, || Ok(()))?;
        assert_eq!(clock.now(), 5000);
        let rows: i32 =
            storage::open(&reopened.path)?
                .query_row("SELECT count(*) FROM retry", [], |r| r.get(0))?;
        assert_eq!(rows, 0);
        Ok(())
    }

    #[test]
    fn retries_are_exponential_bounded_and_classified() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let queue = Schedule::open(dir.path())?;
        for failure in [
            Offline,
            Timeout,
            Temporary,
            Throttled,
            Quota,
            Integrity,
            Authentication,
            Configuration,
            Other,
        ] {
            let clock = Fake::default();
            let mut times = Vec::new();
            let result = queue.drive::<()>(&AtomicBool::new(false), &clock, || {
                times.push(clock.now());
                Err(failure)
            });
            assert!(matches!(result,Err(Error::Transport(f)) if f==failure));
            assert_eq!(
                times,
                match failure {
                    Throttled => vec![0, 5000, 15000, 35000],
                    Offline | Temporary | Timeout => vec![0, 1000, 3000, 7000],
                    _ => vec![0],
                }
            );
        }
        Ok(())
    }
}
