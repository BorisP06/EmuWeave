use std::{
    fs::File,
    path::{Path, PathBuf},
};

use super::{
    Blocked, Result,
    apply::{self, Boundary},
    inventory::{Files, ensure_entry, inventory},
    planner::{self, Action, Plan},
    provider::{Mock, Provider, Remote},
    revision::{Device, Id, Snapshot},
    storage::{self, Intent, Local, State},
};
use crate::lab::Lab;

pub(super) struct Engine<P = Mock> {
    pub provider: P,
    pub lab: Lab,
    #[cfg(test)]
    pub fault: Option<Boundary>,
}

impl Engine {
    pub fn new() -> Result<Self> {
        let lab = Lab::new()?;
        Remote::initialize(&lab.remote.join("objects.sqlite"))?;
        let provider = Mock::new(&lab);
        Self::with_provider(lab, provider)
    }
    #[cfg(test)]
    pub fn remote(&self) -> Result<Remote> {
        self.provider.connect()
    }
}

impl<P: Provider> Engine<P> {
    pub fn with_provider(lab: Lab, provider: P) -> Result<Self> {
        let engine = Self {
            lab,
            provider,
            #[cfg(test)]
            fault: None,
        };
        File::create_new(engine.root().join("operation.lock"))?;
        for device in [Device::A, Device::B, Device::C] {
            Local::initialize(&engine.local_path(device), device)?;
        }
        Ok(engine)
    }

    fn root(&self) -> &Path {
        self.lab.root.path()
    }

    fn live(&self, device: Device) -> &Path {
        match device {
            Device::A => &self.lab.device_a,
            Device::B => &self.lab.device_b,
            Device::C => &self.lab.device_c,
        }
    }

    fn local_path(&self, device: Device) -> PathBuf {
        self.root().join(format!("device-{device:?}.sqlite"))
    }

    pub fn local(&self, device: Device) -> Result<Local> {
        Ok(Local(storage::open(&self.local_path(device))?))
    }

    pub fn locked<T>(&self, operation: impl FnOnce() -> Result<T>) -> Result<T> {
        ensure_entry(self.root(), true)?;
        let path = self.root().join("operation.lock");
        ensure_entry(&path, false)?;
        let file = File::options().read(true).write(true).open(path)?;
        file.try_lock().map_err(|err| match err {
            std::fs::TryLockError::WouldBlock => Blocked("another operation holds the lab lock"),
            std::fs::TryLockError::Error(e) => e.into(),
        })?;
        let result = operation();
        // Closing one handle may leave an inherited descriptor holding the lock.
        file.unlock()?;
        result
    }

    fn checkpoint(&self, point: Boundary) -> Result<()> {
        #[cfg(test)]
        if self.fault == Some(point) {
            if point == Boundary::Stage {
                return Err(std::io::Error::from(std::io::ErrorKind::StorageFull).into());
            }
            return Err(Blocked("simulated interruption"));
        }
        #[cfg(test)]
        if self.fault == Some(Boundary::ExitDuringInstall) && point == Boundary::Installed(1) {
            std::process::exit(86);
        }
        let _ = point;
        Ok(())
    }

    pub fn read(&self, device: Device) -> Result<Files> {
        apply::stable(self.root(), self.live(device))
    }

    fn inspect(&self, device: Device) -> Result<Plan> {
        let state = self.local(device)?.state(device)?;
        if state.pending.is_some() {
            return Err(Blocked("recover pending replacement first"));
        }
        let live = inventory(&self.read(device)?)?;
        planner::plan(device, state.base, live, &self.provider.history()?)
    }

    pub fn preview(&self, device: Device) -> Result<Plan> {
        self.locked(|| self.inspect(device))
    }

    pub fn execute(&self, plan: &Plan) -> Result<()> {
        self.locked(|| {
            let device = plan.device;
            if self.inspect(device)? != *plan {
                return Err(Blocked("stale plan"));
            }
            let mut local = self.local(device)?;
            let mut state = local.state(device)?;
            let remote = &self.provider;
            let files = self.read(device)?;
            if inventory(&files)? != plan.live {
                return Err(Blocked("save changed after planning"));
            }
            let next = match &plan.action {
                Action::NoChange
                | Action::Conflict {
                    preserve_local: false,
                    ..
                } => return Ok(()),
                Action::Adopt(id) => id.clone(),
                Action::Upload
                | Action::Conflict {
                    preserve_local: true,
                    ..
                } => {
                    let snapshot =
                        Snapshot::new(device, state.base.iter().cloned().collect(), files)?;
                    let id = remote.publish(&snapshot)?;
                    self.checkpoint(Boundary::Published)?;
                    id
                }
                Action::BackupAndDownload(id) => {
                    return self.begin(&mut local, state, remote.get(id)?, false);
                }
            };
            state.base = Some(next);
            local.save(&state)
        })
    }

    /// A restore creates a child of the current revision. The source stays immutable.
    pub fn restore(&self, device: Device, source: &Id) -> Result<()> {
        self.locked(|| {
            let plan = self.inspect(device)?;
            if plan.action != Action::NoChange {
                return Err(Blocked("restore requires clean synchronized state"));
            }
            let mut local = self.local(device)?;
            let state = local.state(device)?;
            let old = local.load_backup(source)?;
            let target = Snapshot::new(device, state.base.iter().cloned().collect(), old.files)?;
            self.begin(&mut local, state, target, true)
        })
    }

    fn begin(
        &self,
        local: &mut Local,
        mut state: State,
        target: Snapshot,
        restore: bool,
    ) -> Result<()> {
        let base = state.base.as_ref().ok_or(Blocked("no verified baseline"))?;
        let original = self.provider.get(base)?;
        if self.read(state.device)? != original.files {
            return Err(Blocked("stale backup inputs"));
        }
        local.backup(base, &original)?;
        let id = target.revision.id()?;
        target.verify(&id)?;
        if self.read(state.device)? != original.files {
            return Err(Blocked("save changed during backup"));
        }
        state.pending = Some(Intent {
            target: id,
            snapshot: target,
            restore,
        });
        local.save(&state)?;
        self.checkpoint(Boundary::Journal)?;
        self.finish(local, state.device)
    }

    pub fn recover(&self, device: Device) -> Result<bool> {
        self.locked(|| {
            let mut local = self.local(device)?;
            if local.state(device)?.pending.is_none() {
                return Ok(false);
            }
            self.finish(&mut local, device)?;
            Ok(true)
        })
    }

    fn finish(&self, local: &mut Local, device: Device) -> Result<()> {
        let mut state = local.state(device)?;
        let intent = state.pending.take().ok_or(Blocked("missing journal"))?;
        let base = state.base.as_ref().ok_or(Blocked("missing baseline"))?;
        let backup = local.load_backup(base)?;
        intent.snapshot.verify(&intent.target)?;
        apply::replace(
            self.root(),
            self.live(device),
            &backup.files,
            &intent.snapshot.files,
            |point| self.checkpoint(point),
        )?;
        if intent.restore {
            self.provider.publish(&intent.snapshot)?;
            self.checkpoint(Boundary::Published)?;
        }
        state.base = Some(intent.target);
        // Advancing the cursor and clearing the intent are one SQLite commit.
        local.save(&state)
    }
}
