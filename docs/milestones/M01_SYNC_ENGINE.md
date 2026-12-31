# M01 — Local synchronization engine

## Status

Complete

## Objective

Exchange synthetic progress safely.

## Product requirements

[Product plan](../../PROJECT_PLAN.md) — Use content evidence, revision ancestry and verified recovery to preserve progress on two simulated devices.

## Dependencies

M00.

## Scope

Local fixtures only. Start with pure identity and planning, then add persistence, a mock provider and a recoverable executor.

## Out of scope

Real saves, real clouds, platform discovery, background work and graphical interfaces.

## Proposed implementation

Model immutable revisions with a parent graph. Compare verified inventories and ancestry in a pure planner. Revalidate under a lock before any write. Prototype SQLite transactions alongside a durable operation journal. Keep backup storage independent of remote and live roots.

## Engineering tasks

- [x] M01.01 Define logical save identifiers independent of device paths and model shared card identity.
- [x] M01.02 Generate stable relative file inventories within authorized synthetic roots.
- [x] M01.03 Stream BLAKE3 content hashes and detect files changed during scanning.
- [x] M01.04 Group files and cards into indivisible compatible save units.
- [x] M01.05 Define device IDs, immutable revision manifests and compatibility fields.
- [x] M01.06 Traverse parent revisions and determine ancestry, missing history and common bases.
- [x] M01.07 Create deterministic inspectable dry-run plans with reasons and preconditions.
- [x] M01.08 Preserve divergent, unrelated and concurrently published histories for review.
- [x] M01.09 Introduce SQLite persistence, migrations and tested transaction boundaries.
- [x] M01.10 Implement a mock remote with controllable failures and isolated object storage.
- [x] M01.11 Create immutable snapshots and verify inventories and referenced objects.
- [x] M01.12 Create, verify and restore independent backups as new revisions.
- [x] M01.13 Implement locking, safe staging, revalidation and verified replacement behind test boundaries.
- [x] M01.14 Journal multi-file operations and recover crashes before enabling end-to-end application.
- [x] M01.15 Demonstrate two-device exchange in both directions and repeated no-op runs.
- [x] M01.16 Inject failures and preserve regression tests for conflicts and recovery.
- [x] M01.17 Review architecture, record decisions and update evidence and handoff.

## Relevant files and components

[Identity](../../crates/emuweave-core/src/identity.rs), [Lab](../../crates/emuweave-core/src/lab.rs), [planner](../../crates/emuweave-core/src/sync/planner.rs), [engine](../../crates/emuweave-core/src/sync/engine.rs), [failure tests](../../crates/emuweave-core/src/sync/tests.rs) and [architecture](../ARCHITECTURE.md#implemented-in-m01).

## Data model

LogicalSaveId distinguishes slots and shared cards. Device and Id identify authors and revisions. Revision stores parents, format and a sorted two-file inventory. Plan binds expected evidence and action. Local State stores the cursor and optional Intent. Snapshots bind bytes to manifests.

## Safety considerations

Treat missing or unstable data as a reason to defer. No deletion propagation or timestamp winner. Preserve the whole shared card. A failed backup, wrong target, active writer or unavailable storage blocks replacement.

## Testing requirements

- [x] M01.T01 Map equivalent saves across both roots and separate unrelated slots and shared cards.
- [x] M01.T02 Test first sync, equal bytes, each direction, clock skew, lagging nodes, offline forks and three peers.
- [x] M01.T03 Reject traversal, links, case collisions, missing mounts, truncated groups and concurrent edits.
- [x] M01.T04 Inject interrupted I/O, bad objects, low space, DB failure and crashes at journal transitions.
- [x] M01.T05 Verify both branches survive conflicts and restores preserve newer history.
- [x] M01.T06 Repeat successful plans and concurrent attempts without duplicate revisions or unsafe writes.

## Acceptance criteria

Preserve conflicts, make retries idempotent and demonstrate recovery and restore. Exchange synthetic files in both directions through a fake provider. Verify installed and restored bytes and explain every deferred decision.

## Decisions made

[ADR-001](../decisions/ADR-001.md) covers the workspace, [ADR-002](../decisions/ADR-002.md) the revision graph and [ADR-003](../decisions/ADR-003.md) SQLite and recovery.

## Known issues

Single synthetic fixed-width profile. No hardware, power-loss or network evidence. Recovery assumes trusted temporary roots and cooperating writers. Multi-head conflicts remain preserved for review. No automatic resolution.

## Deferred work

M02 adds provider semantics. M03 maps actual installations. M04 coordinates lifecycle locks.

## Verification evidence

macOS 27.3 arm64, Rust 1.101.0. All 37 workspace tests passed. The [first hosted run](https://github.com/BorisP06/EmuWeave/actions/runs/52902296515) passed 37 tests on Ubuntu and 35 on Windows. The CLI demo produced six verified revisions and two conflict heads. A real child process exited between renames in a disposable fixture. Recovery and idempotent retry passed. See [test evidence](../TEST_MATRIX.md) and [reproduction commands](../DEVELOPMENT.md#verify).

## Implementation progress

All 17 engineering tasks and six validation groups verified within the synthetic boundary. The CLI offers demo and demo --dry-run without user paths. No real provider work started.

## Next action

Stop for review. When requested, begin [M02.01](M02_CLOUD_TRANSPORT.md) with official rclone and Drive contract research. No account access without authorization.
