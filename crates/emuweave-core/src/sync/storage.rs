//! A device owns its cursor, independent backup copies and at most one replacement intent.
use std::{fs::File, path::Path};

use super::{
    Blocked, Result,
    inventory::ensure_entry,
    revision::{Device, Id, Snapshot},
};
use rusqlite::{Connection, OpenFlags, params};
use serde::{Deserialize, Serialize};

pub(super) fn create(path: &Path, schema: &str) -> Result<Connection> {
    File::create_new(path)?;
    let mut db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    db.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL;")?;
    let tx = db.transaction()?;
    tx.execute_batch(schema)?;
    tx.pragma_update(None, "user_version", 1)?;
    tx.commit()?;
    Ok(db)
}

pub(super) fn open(path: &Path) -> Result<Connection> {
    ensure_entry(path, false)?;
    // Never create an empty replacement if storage disappeared.
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    let version: i64 = db.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version != 1 {
        return Err(Blocked("unknown storage version"));
    }
    db.pragma_update(None, "synchronous", "FULL")?;
    Ok(db)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Intent {
    pub target: Id,
    pub snapshot: Snapshot,
    pub restore: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct State {
    pub device: Device,
    pub base: Option<Id>,
    pub pending: Option<Intent>,
}

pub(super) struct Local(pub Connection);

impl Local {
    pub fn initialize(path: &Path, device: Device) -> Result<()> {
        let db = create(
            path,
            "
            CREATE TABLE state (singleton INTEGER PRIMARY KEY CHECK(singleton=1),
                payload BLOB NOT NULL, checksum TEXT NOT NULL);
            CREATE TABLE backups (id TEXT PRIMARY KEY, snapshot BLOB NOT NULL,
                created INTEGER NOT NULL DEFAULT (unixepoch()));",
        )?;
        let initial = serde_json::to_vec(&State {
            device,
            base: None,
            pending: None,
        })?;
        db.execute(
            "INSERT INTO state VALUES(1,?1,?2)",
            params![initial, blake3::hash(&initial).to_string()],
        )?;
        Ok(())
    }

    pub fn state(&self, device: Device) -> Result<State> {
        let (payload, checksum): (Vec<u8>, String) = self.0.query_row(
            "SELECT payload,checksum FROM state WHERE singleton=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        if blake3::hash(&payload).to_string() != checksum {
            return Err(Blocked("damaged device state"));
        }
        let state: State = serde_json::from_slice(&payload)?;
        if state.device != device {
            return Err(Blocked("wrong device"));
        }
        Ok(state)
    }

    pub fn save(&mut self, state: &State) -> Result<()> {
        let bytes = serde_json::to_vec(state)?;
        let tx = self.0.transaction()?;
        let count = tx.execute(
            "UPDATE state SET payload=?1,checksum=?2 WHERE singleton=1",
            params![bytes, blake3::hash(&bytes).to_string()],
        )?;
        if count != 1 {
            return Err(Blocked("lost device state"));
        }
        tx.commit()?;
        Ok(())
    }

    pub fn backup(&mut self, id: &Id, snapshot: &Snapshot) -> Result<()> {
        snapshot.verify(id)?;
        let tx = self.0.transaction()?;
        tx.execute(
            "INSERT INTO backups(id,snapshot) VALUES (?1,?2) ON CONFLICT(id) DO NOTHING",
            params![id.0, serde_json::to_vec(snapshot)?],
        )?;
        tx.commit()?;
        if self.load_backup(id)? != *snapshot {
            return Err(Blocked("backup readback failed"));
        }
        Ok(())
    }

    pub fn load_backup(&self, id: &Id) -> Result<Snapshot> {
        let bytes: Vec<u8> =
            self.0
                .query_row("SELECT snapshot FROM backups WHERE id=?1", [&id.0], |r| {
                    r.get(0)
                })?;
        let snapshot: Snapshot = serde_json::from_slice(&bytes)?;
        snapshot.verify(id)?;
        Ok(snapshot)
    }
}
