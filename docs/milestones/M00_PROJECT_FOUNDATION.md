# M00 — Project foundation

## Status

Complete

## Objective

Build a read-only CLI and reproducible test workspace.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Establish development on the resolved Desktop. Provide reusable diagnostics, isolated test data, local Git and a durable handoff covering every milestone.

## Dependencies

Local development tools.

## Scope

Inspect the host, configure stable Rust, create core and CLI, exercise synthetic files and prepare Windows/Ubuntu CI.

## Out of scope

Save discovery, provider probes, personal data, persistent services and UI work.

## Proposed implementation

Use a virtual Cargo workspace with shared metadata. Return a typed report to clap's command handler. Keep temporary roots in integration test code.

## Engineering tasks

- [x] M00.01 Resolve the Desktop, inspect the empty workspace and verify user-level build tools.
- [x] M00.02 Initialize local main and ignore private data and build outputs.
- [x] M00.03 Configure Rust 2024, stable components, workspace lints and locked dependencies.
- [x] M00.04 Expose read-only directory and target diagnostics in core.
- [x] M00.05 Build emuweave help, version and doctor with clap.
- [x] M00.06 Create two synthetic device trees and an empty fake remote per test.
- [x] M00.07 Exercise unit, subprocess, cleanup and isolation behavior.
- [x] M00.08 Prepare read-only GitHub Actions checks for Windows and Ubuntu.
- [x] M00.09 Document product scope, architecture, developer workflow, emulator and test evidence.
- [x] M00.10 Create ten milestone checklists and verify session recovery and repository contents.

## Relevant files and components

[Workspace](../../Cargo.toml), [core](../../crates/emuweave-core/src/doctor.rs), [CLI](../../crates/emuweave-cli/src/main.rs), [Lab](../../crates/emuweave-core/src/lab.rs), [CI](../../.github/workflows/ci.yml), [handoff](../STATUS.md).

## Data model

Report holds OS, architecture and two DirectoryState values. Lab owns a TempDir and three paths. Synthetic progress is plain text.

## Safety considerations

Report no personal paths. Inspect metadata only. Never create app directories or accept user paths for fixture cleanup.

## Testing requirements

- [x] M00.T01 Run format, all-target check, Clippy with warnings denied and workspace build.
- [x] M00.T02 Run unit and integration tests for doctor, CLI and isolated devices.
- [x] M00.T03 Execute help, version and doctor manually.
- [x] M00.T04 Review Markdown links, stable IDs and Git inventory.

## Acceptance criteria

Local checks pass, isolated fixtures and handoff verified. All three CLI entry points work and the next task is identifiable from the repository alone. Hosted CI execution is separate from configuration.

## Decisions made

[ADR-001](../decisions/ADR-001.md) accepts Rust and the two-member workspace.

## Known issues

Native Windows, Linux and Steam Deck behavior is unverified. Directory presence cannot establish write access.

## Deferred work

M01 owns synchronization. M02 owns cloud access. M06 owns personal reliability verification.

## Verification evidence

macOS 27.3 arm64, Rust 1.101.0. All [local verification commands](../DEVELOPMENT.md#verify) passed after fetching dependencies. Nine tests passed. Help, version and doctor ran. Checked internal links, checklist structure, staged file inventory and Git whitespace. See [test results](../TEST_MATRIX.md). Hosted execution pending.

## Implementation progress

Two crates, CLI diagnostics, temporary test lab, CI configuration and repository handoff are in place. No sync engine started.

## Next action

Stop for foundation review. When asked to proceed, open [M01](M01_SYNC_ENGINE.md) and begin M01.01 with synthetic identity examples.
