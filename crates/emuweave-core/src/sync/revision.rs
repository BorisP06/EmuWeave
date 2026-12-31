use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::{
    Blocked, Result,
    inventory::{Files, Inventory, inventory},
};
use crate::identity::LogicalSaveId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Device {
    A,
    B,
    C,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(super) struct Id(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Revision {
    save: LogicalSaveId,
    format: String,
    pub author: Device,
    pub parents: BTreeSet<Id>,
    pub entries: Inventory,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Snapshot {
    pub revision: Revision,
    pub files: Files,
}

impl Snapshot {
    pub fn new(author: Device, parents: BTreeSet<Id>, files: Files) -> Result<Self> {
        let revision = Revision {
            save: LogicalSaveId::card("fixture", "shared"),
            format: "fixed-pair-v1".into(),
            author,
            parents,
            entries: inventory(&files)?,
        };
        Ok(Self { revision, files })
    }

    pub fn verify(&self, id: &Id) -> Result<()> {
        let expected = Self::new(
            self.revision.author,
            self.revision.parents.clone(),
            self.files.clone(),
        )?;
        if self != &expected || &self.revision.id()? != id {
            return Err(Blocked("snapshot integrity or compatibility mismatch"));
        }
        Ok(())
    }
}

impl Revision {
    pub fn id(&self) -> Result<Id> {
        let bytes = serde_json::to_vec(self)?;
        Ok(Id(blake3::hash(&bytes).to_string()))
    }
}

#[derive(Default)]
pub(super) struct History(pub BTreeMap<Id, Revision>);

impl History {
    pub fn heads(&self) -> Result<BTreeSet<Id>> {
        let mut heads: BTreeSet<_> = self.0.keys().cloned().collect();
        for revision in self.0.values() {
            for parent in &revision.parents {
                if !self.0.contains_key(parent) {
                    return Err(Blocked("missing parent"));
                }
                heads.remove(parent);
            }
        }
        if !self.0.is_empty() && heads.is_empty() {
            return Err(Blocked("invalid history"));
        }
        Ok(heads)
    }

    pub fn ancestors(&self, head: &Id) -> Result<BTreeSet<Id>> {
        let mut seen = BTreeSet::new();
        let mut pending = vec![head];
        while let Some(id) = pending.pop() {
            if seen.insert(id.clone()) {
                let revision = self.0.get(id).ok_or(Blocked("incomplete history"))?;
                pending.extend(&revision.parents);
            }
        }
        Ok(seen)
    }

    pub fn common_bases(&self, heads: &BTreeSet<Id>) -> Result<BTreeSet<Id>> {
        let mut iter = heads.iter();
        let Some(first) = iter.next() else {
            return Ok(BTreeSet::new());
        };
        let mut common = self.ancestors(first)?;
        for head in iter {
            let ancestors = self.ancestors(head)?;
            common.retain(|id| ancestors.contains(id));
        }
        let mut bases = common.clone();
        for id in common {
            for parent in &self.0[&id].parents {
                bases.remove(parent);
            }
        }
        Ok(bases)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lab::Lab, sync::inventory::scan};

    #[test]
    fn self_consistent_ids_cannot_authorize_incompatible_profiles() -> Result<()> {
        let lab = Lab::new()?;
        let original = Snapshot::new(Device::A, BTreeSet::new(), scan(&lab.device_a)?)?;
        let mut foreign = original.clone();
        foreign.revision.save = LogicalSaveId::card("fixture", "different");
        assert!(foreign.verify(&foreign.revision.id()?).is_err());
        let mut incompatible = original;
        incompatible.revision.format = "future-v2".into();
        assert!(incompatible.verify(&incompatible.revision.id()?).is_err());
        Ok(())
    }
}
