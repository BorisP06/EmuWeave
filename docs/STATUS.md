# Engineering handoff

## Current milestone

[M02](milestones/M02_CLOUD_TRANSPORT.md) · Awaiting Verification. M02.01–06 and M02.T01–02 passed locally. Next M02.07 and M02.T03 require an explicitly authorized test Drive and dedicated rclone config. Neither is available. Use the [verification procedure](TRANSPORT.md#dedicated-drive-test-only) only when both are available. Stop here before M03. Synthetic fixtures only. No personal Drive access.

## What works

- Read-only doctor, CLI help and version. [Demo](../crates/emuweave-core/src/sync/demo.rs) and dry run accept no user paths. Each creates a fresh temporary lab. No provider credentials or emulator discovery.
- [Inventory](../crates/emuweave-core/src/sync/inventory.rs), [planner](../crates/emuweave-core/src/sync/planner.rs) and [executor](../crates/emuweave-core/src/sync/engine.rs) handle one synthetic shared card, two fixed-width records, independent device state and isolated SQLite mock storage. The demo demonstrates two-way transfer, no-op, restore and two divergent branches. Tests also use a third device.
- [Local storage](../crates/emuweave-core/src/sync/storage.rs) verifies separate backups. [Replacement](../crates/emuweave-core/src/sync/apply.rs) stages and recovers journaled changes. [Fault tests](../crates/emuweave-core/src/sync/tests.rs) include an actual child process exit after one rename.
- [Local rclone transport](../crates/emuweave-core/src/sync/cloud/mod.rs) runs the same scenario. Content-addressed objects and canonical manifests are read back before acknowledging publication. Bounded provider errors, persistent Drive cooldowns and independent writers are covered in the [test evidence](TEST_MATRIX.md).
- 52 standard tests and two opt-in real rclone local tests passed on macOS 27.3 arm64. No outstanding local failures. No credentials or emulator files were used.

## Limits and open decisions

[GitHub Actions](https://github.com/BorisP06/EmuWeave/actions/runs/52906166641) passed the standard M02 checks on Windows and Ubuntu at `1535e5a`. Both rclone integration tests ran separately on the Mac. Windows 11 and Linux desktop workflows, Steam Deck, power loss, real providers and real saves remain unverified. Keep fixtures isolated. No hardware support claims or safe-use recommendation. Conflict resolution UI, profiles, background service and platform launch control are future work.

Drive can return duplicate names or omit a branch consistently. The adapter rejects detected ambiguity. A fresh command starts a new lab and namespace. No background replay or automatic cleanup. The lab reads all history and retains tiny groups in memory. No active writer detection beyond a simulated marker. A future installation needs protected path operations and actual filesystem evidence. The [README](../README.md#use-and-forks) covers personal use and forks. No general open-source license or resale permission has been granted. Public [issues](https://github.com/BorisP06/EmuWeave/issues) accept feedback. Pull requests are restricted to collaborators. Use [private reports](../SECURITY.md) for vulnerabilities. Publishing source does not authorize future pushes or packaged releases.

## Resume checks

Follow [AGENTS](../AGENTS.md), [roadmap](ROADMAP.md), [product requirements](../PROJECT_PLAN.md#transport) and [architecture](ARCHITECTURE.md). Consult [workspace](decisions/ADR-001.md), [revision](decisions/ADR-002.md), [recovery](decisions/ADR-003.md) and [transport](decisions/ADR-004.md) decisions. Source Cargo with `. "$HOME/.cargo/env"` if needed on the development Mac.

```sh
git status --short --branch
git log -5 --oneline
cargo test --locked --workspace
cargo run -p emuweave-cli -- demo --dry-run
cargo run -p emuweave-cli -- demo
```

With trusted rclone installed, run the [two additional local tests](DEVELOPMENT.md#exercise-rclone-without-an-account). Use [all local checks](DEVELOPMENT.md#verify) before handoff. Update this file and the active milestone with verified progress.
