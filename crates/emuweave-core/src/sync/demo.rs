use super::{
    Blocked, Result, engine::Engine, inventory::MEMBERS, planner::Action, provider::Provider,
    revision::Device,
};
use Device::{A, B};
use std::fs;

/// Run the entire scenario inside a fresh disposable lab. Accept no paths or user content.
pub fn demo() -> Result<Vec<String>> {
    run(Engine::new()?, "mock")
}

pub(super) fn run<P: Provider>(engine: Engine<P>, backend: &str) -> Result<Vec<String>> {
    let mut report = vec![format!(
        "Synthetic lab | two devices, one {backend} remote, no personal saves"
    )];
    sync(&engine, A, &mut report)?;
    sync(&engine, B, &mut report)?;
    let original = engine
        .preview(B)?
        .base
        .ok_or(Blocked("missing starting revision"))?;
    let edit = |dir: &std::path::Path, checkpoint: u8| -> Result<()> {
        for name in MEMBERS {
            fs::write(
                dir.join(name),
                format!("synthetic progress: checkpoint {checkpoint}\n"),
            )?;
        }
        Ok(())
    };
    edit(&engine.lab.device_a, 2)?;
    sync(&engine, A, &mut report)?;
    sync(&engine, B, &mut report)?;
    if engine.read(A)? != engine.read(B)? {
        return Err(Blocked("A to B failed"));
    }
    edit(&engine.lab.device_b, 3)?;
    sync(&engine, B, &mut report)?;
    sync(&engine, A, &mut report)?;
    if engine.read(A)? != engine.read(B)? {
        return Err(Blocked("B to A failed"));
    }
    sync(&engine, A, &mut report)?;
    engine.restore(B, &original)?;
    report.push("Device B | restored checkpoint 1 as a new revision".into());
    sync(&engine, A, &mut report)?;
    if engine.read(A)? != engine.provider.get(&original)?.files {
        return Err(Blocked("restore mismatch"));
    }
    report.push("Offline edits | A and B advanced independently".into());
    edit(&engine.lab.device_a, 4)?;
    edit(&engine.lab.device_b, 5)?;
    sync(&engine, A, &mut report)?;
    sync(&engine, B, &mut report)?;
    let history = engine.provider.history()?;
    let heads = history.heads()?;
    if heads.len() != 2 || !matches!(engine.preview(A)?.action, Action::Conflict { .. }) {
        return Err(Blocked("expected two preserved branches"));
    }
    report.push(format!(
        "Verified both directions and restore | {} revisions, {} conflict heads",
        history.0.len(),
        heads.len()
    ));
    Ok(report)
}

fn sync<P: Provider>(engine: &Engine<P>, device: Device, report: &mut Vec<String>) -> Result<()> {
    if engine.recover(device)? {
        return Err(Blocked("unexpected pending operation in fresh demo"));
    }
    let plan = engine.preview(device)?;
    let summary = match &plan.action {
        Action::NoChange => "unchanged",
        Action::Adopt(_) => "matched identical progress",
        Action::Upload => "published verified snapshot",
        Action::BackupAndDownload(_) => "backed up and installed newer progress",
        Action::Conflict { .. } => "preserved divergent progress",
    };
    engine.execute(&plan)?;
    report.push(format!("Device {device:?} | {summary}"));
    Ok(())
}

/// Inspect the first decision in an empty lab without executing any plan.
pub fn preview_demo() -> Result<String> {
    let engine = Engine::new()?;
    let plan = engine.preview(A)?;
    if plan.action != Action::Upload || plan.base.is_some() || !plan.heads.is_empty() {
        return Err(Blocked("unexpected initial plan"));
    }
    let size: u64 = plan.live.values().map(|entry| entry.size).sum();
    let names = plan.live.keys().cloned().collect::<Vec<_>>().join(", ");
    Ok(format!(
        "Dry run | Device A would upload {names} ({size} bytes) as one group to the empty mock remote. No plan executed."
    ))
}
