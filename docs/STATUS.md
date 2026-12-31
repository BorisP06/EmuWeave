# Engineering handoff

## Current milestone

[M01 — Local synchronization engine](milestones/M01_SYNC_ENGINE.md) · **Complete for synthetic data**. Last task M01.17, architecture and evidence review. No implementation in progress. Stop for review.

**Next on request — [M02.01](milestones/M02_CLOUD_TRANSPORT.md), Not Started.** Verify current official rclone and Google Drive documentation. Define sanitized installation, version, remote discovery and connectivity outcomes for fake process tests. Start with the [mock contract](../crates/emuweave-core/src/sync/provider.rs). No real remote access or personal configuration without explicit authorization.

## What works

- Read-only doctor, CLI help and version. [Demo](../crates/emuweave-core/src/sync/demo.rs) and dry run accept no user paths. Each creates a fresh temporary lab. No provider credentials or emulator discovery.
- [Inventory](../crates/emuweave-core/src/sync/inventory.rs), [planner](../crates/emuweave-core/src/sync/planner.rs) and [executor](../crates/emuweave-core/src/sync/engine.rs) handle one synthetic shared card, two fixed-width records, independent device state and isolated SQLite mock storage. The demo demonstrates two-way transfer, no-op, restore and two divergent branches. Tests also use a third device.
- [Local storage](../crates/emuweave-core/src/sync/storage.rs) verifies separate backups. [Replacement](../crates/emuweave-core/src/sync/apply.rs) stages and recovers journaled changes. [Fault tests](../crates/emuweave-core/src/sync/tests.rs) include an actual child process exit after one rename.
- All 37 tests passed locally on macOS 27.3 arm64. After intermittent contention, explicit unlock passed 20 repeated parallel runs of the core library suite. See [evidence](TEST_MATRIX.md). No outstanding local failures.

## Limits and open decisions

[GitHub Actions](https://github.com/BorisP06/EmuWeave/actions/runs/52902296515) passed on Windows and Ubuntu for the first public source snapshot. Windows 11 and Linux desktop workflows, Steam Deck, power loss, real providers and real saves remain unverified. Keep fixtures isolated. No hardware support claims or safe-use recommendation. Conflict resolution UI, profiles, background service and platform launch control are future work.

SQLite transactions and a single local lock cannot be assumed for remote providers. Resolve manifest versioning, bounded remote input, object verification, concurrent publication and provider retry semantics before real integration. The lab reads all history and retains tiny groups in memory. No active writer detection beyond a simulated marker. A future installation needs protected path operations and actual filesystem evidence. The [README](../README.md#use-and-forks) covers personal use and forks. No general open-source license or resale permission has been granted. Public [issues](https://github.com/BorisP06/EmuWeave/issues) accept feedback. Pull requests are restricted to collaborators. Use [private reports](../SECURITY.md) for vulnerabilities. Publishing source does not authorize future pushes or packaged releases.

## Resume checks

Follow [AGENTS](../AGENTS.md), [roadmap](ROADMAP.md), [product requirements](../PROJECT_PLAN.md#transport) and [architecture](ARCHITECTURE.md). Consult [workspace](decisions/ADR-001.md), [revision](decisions/ADR-002.md) and [recovery](decisions/ADR-003.md) decisions. Source Cargo with `. "$HOME/.cargo/env"` if needed on the development Mac.

```sh
git status --short --branch
git log -5 --oneline
cargo test --locked --workspace
cargo run -p emuweave-cli -- demo --dry-run
cargo run -p emuweave-cli -- demo
```

Use [all local checks](DEVELOPMENT.md#verify) before handoff. Update this file and the active milestone with verified progress.
