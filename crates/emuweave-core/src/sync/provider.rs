//! A mock provider with its own database. No local cursor or backup is stored here.
use super::{
    Result,
    inventory::Files,
    revision::{History, Id, Revision, Snapshot},
    storage,
};
use rusqlite::{Connection, params};
use std::path::Path;

pub(super) struct Remote(pub Connection);

impl Remote {
    pub fn initialize(path: &Path) -> Result<()> {
        storage::create(
            path,
            "
            CREATE TABLE objects (hash TEXT PRIMARY KEY, bytes BLOB NOT NULL);
            CREATE TABLE revisions (id TEXT PRIMARY KEY, manifest BLOB NOT NULL,
                published INTEGER NOT NULL DEFAULT (unixepoch()));",
        )?;
        Ok(())
    }

    fn read(db: &Connection, id: &Id) -> Result<Snapshot> {
        let bytes: Vec<u8> = db.query_row(
            "SELECT manifest FROM revisions WHERE id=?1",
            [&id.0],
            |row| row.get(0),
        )?;
        let revision: Revision = serde_json::from_slice(&bytes)?;
        let mut files = Files::new();
        for (name, entry) in &revision.entries {
            let contents = db.query_row(
                "SELECT bytes FROM objects WHERE hash=?1",
                [&entry.hash],
                |row| row.get(0),
            )?;
            files.insert(name.clone(), contents);
        }
        let snapshot = Snapshot { revision, files };
        snapshot.verify(id)?;
        Ok(snapshot)
    }

    pub fn get(&self, id: &Id) -> Result<Snapshot> {
        Self::read(&self.0, id)
    }

    pub fn history(&self) -> Result<History> {
        let mut statement = self.0.prepare("SELECT id FROM revisions ORDER BY id")?;
        let ids = statement.query_map([], |r| r.get::<_, String>(0))?;
        let mut history = History::default();
        for row in ids {
            let id = Id(row?);
            let snapshot = self.get(&id)?;
            history.0.insert(id, snapshot.revision);
        }
        history.heads()?;
        Ok(history)
    }

    pub fn publish(&mut self, snapshot: &Snapshot) -> Result<Id> {
        let id = snapshot.revision.id()?;
        snapshot.verify(&id)?;
        let tx = self.0.transaction()?;
        for parent in &snapshot.revision.parents {
            Self::read(&tx, parent)?;
        }
        for (name, bytes) in &snapshot.files {
            let entry = &snapshot.revision.entries[name];
            tx.execute(
                "INSERT INTO objects(hash,bytes) VALUES(?1,?2) ON CONFLICT(hash) DO NOTHING",
                params![entry.hash, bytes],
            )?;
        }
        tx.execute(
            "INSERT INTO revisions(id,manifest) VALUES(?1,?2) ON CONFLICT(id) DO NOTHING",
            params![id.0, serde_json::to_vec(&snapshot.revision)?],
        )?;
        Self::read(&tx, &id)?;
        tx.commit()?;
        self.get(&id)?;
        Ok(id)
    }
}
