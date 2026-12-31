use super::{
    Blocked, Result,
    inventory::Inventory,
    revision::{Device, History, Id},
};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Action {
    NoChange,
    Upload,
    Adopt(Id),
    BackupAndDownload(Id),
    Conflict {
        preserve_local: bool,
        bases: BTreeSet<Id>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Plan {
    pub device: Device,
    pub base: Option<Id>,
    pub live: Inventory,
    pub heads: BTreeSet<Id>,
    pub action: Action,
}

/// Pure comparison. No clocks, storage handles or network access.
pub(super) fn plan(
    device: Device,
    base: Option<Id>,
    live: Inventory,
    history: &History,
) -> Result<Plan> {
    let heads = history.heads()?;
    let changed = match &base {
        None => true,
        Some(id) => {
            history
                .0
                .get(id)
                .ok_or(Blocked("known revision unavailable"))?
                .entries
                != live
        }
    };

    let action = if heads.is_empty() {
        Action::Upload
    } else if let Some(head) = heads.first().filter(|_| heads.len() == 1) {
        if base.as_ref() == Some(head) {
            if changed {
                Action::Upload
            } else {
                Action::NoChange
            }
        } else if history.0[head].entries == live {
            Action::Adopt(head.clone())
        } else if !changed
            && let Some(id) = &base
            && history.ancestors(head)?.contains(id)
        {
            Action::BackupAndDownload(head.clone())
        } else {
            Action::Conflict {
                preserve_local: changed,
                bases: base.iter().cloned().collect(),
            }
        }
    } else {
        let mut tips = heads.clone();
        if changed {
            tips.extend(base.clone());
        }
        let bases = if base.is_none() {
            BTreeSet::new()
        } else {
            history.common_bases(&tips)?
        };
        Action::Conflict {
            preserve_local: changed,
            bases,
        }
    };
    Ok(Plan {
        device,
        base,
        live,
        heads,
        action,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        lab::{Lab, SEED},
        sync::{
            inventory::{inventory, scan},
            revision::Snapshot,
        },
    };
    use Device::*;

    fn snapshot(device: Device, base: Option<Id>, byte: u8) -> Result<Snapshot> {
        let lab = Lab::new()?;
        let mut files = scan(&lab.device_a)?;
        files.insert("slot.txt".into(), vec![byte; SEED.len()]);
        Snapshot::new(device, base.into_iter().collect(), files)
    }

    fn append(history: &mut History, s: &Snapshot) -> Result<Id> {
        let id = s.revision.id()?;
        s.verify(&id)?;
        history.0.insert(id.clone(), s.revision.clone());
        Ok(id)
    }

    #[test]
    fn initial_upload_equal_join_and_lagging_download() -> Result<()> {
        let mut h = History::default();
        let first = snapshot(A, None, 1)?;
        let start = inventory(&first.files)?;
        assert_eq!(plan(A, None, start.clone(), &h)?.action, Action::Upload);
        let root = append(&mut h, &first)?;
        assert_eq!(
            plan(B, None, start.clone(), &h)?.action,
            Action::Adopt(root.clone())
        );
        assert_eq!(
            plan(A, Some(root.clone()), start.clone(), &h)?.action,
            Action::NoChange
        );
        let second = append(&mut h, &snapshot(B, Some(root.clone()), 2)?)?;
        let third = snapshot(C, Some(second), 3)?;
        let tip = append(&mut h, &third)?;
        let p = plan(A, Some(root.clone()), start.clone(), &h)?;
        assert_eq!(p, plan(A, Some(root.clone()), start, &h)?);
        assert_eq!(p.action, Action::BackupAndDownload(tip.clone()));
        assert_eq!(
            plan(A, Some(root), inventory(&third.files)?, &h)?.action,
            Action::Adopt(tip)
        );
        Ok(())
    }

    #[test]
    fn independent_edits_and_unrelated_roots_never_select_a_winner() -> Result<()> {
        let mut h = History::default();
        let root = append(&mut h, &snapshot(A, None, 1)?)?;
        append(&mut h, &snapshot(A, Some(root.clone()), 2)?)?;
        let local = snapshot(B, Some(root.clone()), 3)?;
        let live = inventory(&local.files)?;
        let p = plan(B, Some(root.clone()), live.clone(), &h)?;
        assert_eq!(
            p.action,
            Action::Conflict {
                preserve_local: true,
                bases: BTreeSet::from([root.clone()])
            }
        );
        let b = append(&mut h, &local)?;
        assert_eq!(h.common_bases(&h.heads()?)?, BTreeSet::from([root]));
        append(&mut h, &snapshot(C, None, 4)?)?;
        assert_eq!(
            plan(B, Some(b), live, &h)?.action,
            Action::Conflict {
                preserve_local: false,
                bases: BTreeSet::new()
            }
        );
        Ok(())
    }

    #[test]
    fn invalid_metadata_or_missing_history_defers() -> Result<()> {
        let missing = Id("absent".into());
        let mut s = snapshot(A, Some(missing.clone()), 1)?;
        let mut h = History::default();
        assert!(plan(A, Some(missing), inventory(&s.files)?, &h).is_err());
        let id = append(&mut h, &s)?;
        assert!(h.heads().is_err());
        s.revision.entries.clear();
        assert!(s.verify(&id).is_err());
        Ok(())
    }
}
