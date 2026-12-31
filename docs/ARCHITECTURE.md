# Architecture

## Implemented in M00

```text
argv ──> emuweave-cli / clap ──> emuweave-core / doctor
              │                         │
              │                  ProjectDirs + std
              │                         │
stdout <── print_report <── Report (OS, arch, two states)

integration tests ──> Lab ──> temporary Device A, Device B, remote
```

The [workspace](../Cargo.toml) builds [core](../crates/emuweave-core/src/lib.rs) and a [binary](../crates/emuweave-cli/src/main.rs). CLI depends on core. Core knows nothing about terminal conventions. clap handles parse errors, version and help. Only Doctor dispatches to [Report::collect](../crates/emuweave-core/src/doctor.rs). The CLI supplies the package version and propagates stdout I/O failures.

OS and architecture come from the build target. ProjectDirs resolves EmuWeave config and local data locations without an assumed organization. DirectoryState examines metadata only. Missing, non-directory and unavailable are distinct. A final symbolic link is unavailable. Parent links may still be resolved by the OS. This is a diagnostic, never a path authorization check. Paths and underlying OS error messages stay out of the report. Missing directories are normal and do not fail the command.

[ADR-001](decisions/ADR-001.md) explains the two-crate boundary. The original test-only lab moved into core for the demo.

## Implemented in M01

```text
emuweave demo [--dry-run] → new temporary Lab
  Engine.preview → stable group + verified remote history + device cursor
                 → pure planner → Plan
  Engine.execute → exclusive lock → recompute and compare
                 ├─ upload or preserve fork → mock objects + manifests
                 ├─ adopt matching content → update cursor
                 ├─ download → backup → journal → stage → replace → verify
                 └─ unchanged or existing conflict → no mutation
  Engine.recover → inspect backup, intent and live group → finish or defer
```

- [Lab](../crates/emuweave-core/src/lab.rs) owns independent synthetic A, B and C roots. [Demo](../crates/emuweave-core/src/sync/demo.rs) uses two. Tests also exercise a lagging third peer. All state is disposable. The demo and preview accept no paths.
- [Identity](../crates/emuweave-core/src/identity.rs) separates slots and shared cards. The [inventory](../crates/emuweave-core/src/sync/inventory.rs) accepts exactly two fixed-width records for one synthetic card. It validates sorted names, checks types, streams BLAKE3 and compares two reads. Tiny payloads are retained in memory.
- [Revisions](../crates/emuweave-core/src/sync/revision.rs) form a parent graph. [Planner](../crates/emuweave-core/src/sync/planner.rs) selects by content and ancestry. Publication times never influence the result. See [ADR-002](decisions/ADR-002.md).
- [Engine](../crates/emuweave-core/src/sync/engine.rs) locks the lab and rechecks the plan. [Provider](../crates/emuweave-core/src/sync/provider.rs) implements the isolated SQLite mock. [Storage](../crates/emuweave-core/src/sync/storage.rs) holds local state and verified backup copies. [Apply](../crates/emuweave-core/src/sync/apply.rs) stages a group and checks bytes at each replacement. [ADR-003](decisions/ADR-003.md) details the durable intent and retries.
- Errors distinguish a blocked safety condition from filesystem, database and serialization failures. The sync protocol never deletes progress or merges binary files. Existing conflicts remain unresolved. The ordinary demo runs without a daemon or network provider.

The lab assumes cooperating writers, one local volume and a trusted temporary root. A marker simulates play. Double scanning and path checks cannot prevent hostile races. Temporary files must fit and flush before any rename. The group can be mixed during recovery. Keep real files out until platform-specific locking, mount identity, space checks and durability are verified.

## Implemented in M02

```text
transport local or confirmed test Drive
  → isolated rclone version and remote checks → fresh synthetic namespace
  → same Engine<P> and planner
    → Provider (history, get, publish)
      ├─ Mock → SQLite
      └─ Store → verified manifest and object protocol
                 → Bucket → retry schedule → rclone process
```

[ADR-004](decisions/ADR-004.md) records the tradeoffs. The [adapter](../crates/emuweave-core/src/sync/cloud/mod.rs) controls arguments, configuration and staging. The [store](../crates/emuweave-core/src/sync/cloud/store.rs) verifies bounded content before the engine can plan or install it. A [retry schedule](../crates/emuweave-core/src/sync/cloud/retry.rs) delays transient operations and persists only the cooldown. A restarted demo constructs fresh inputs. The [process runner](../crates/emuweave-core/src/sync/cloud/process.rs) drops raw diagnostics, caps output and kills and reaps on cancellation or timeout. See [transport limits and pending Drive validation](TRANSPORT.md).

## Proposed direction

```text
CLI             Tauri desktop          Decky + bridge
  └───────────────────┼───────────────────────┘
            validated user-local IPC
                      │
       daemon / lifecycle / queue / locks
          │                          │
profiles + discovery          sync coordinator
          │                   │              │
          └─> inventory ──> planner ──> plan executor
                           (pure)       │     │      │
                               staged I/O   SQLite   provider
                                backups     journal  mock / rclone
```

Arrows show intended request flow. Keep planner inputs independent of clients, OS paths, SQLite and provider APIs. Start in core. Extract sync, storage, profiles, providers, platform, daemon and IPC packages when interfaces justify it. Add apps only with working backend operations.

## Proposed data flow

1. Profiles map installation-specific locations to logical groups. Observe emulator activity and mounted roots. Validate a stable inventory and stream hashes.
2. Compare verified local evidence with remote manifests and recorded ancestry. For example, if A and B both descend from R and differ from each other, with neither a descendant of the other, retain both heads. A later wall clock cannot break the tie.
3. Generate an inspectable plan including reasons, expected revisions and preconditions. Close races by rechecking at execution under a lock. See [safe replacement](../PROJECT_PLAN.md#safe-replacement-and-recovery).
4. Stage and verify bytes, record durable intent before irreversible work, verify installed state, commit metadata and reconcile interrupted operations after restart. A database transaction alone cannot undo a filesystem change.
5. Publish immutable objects and manifests through one transport authority. Verify referenced content before acknowledging success. Expose sanitized progress, pending work and recoverable errors through the backend.

Lifecycle candidates include idle, scanning, checking remote, synchronizing, playing, waiting for files, offline, conflict, recovering and error. Use event hints plus rescans. Wrappers can coordinate before launch. Process observation alone cannot guarantee that ordering.

## Trust boundaries

Treat every frontend and remote manifest as untrusted. Limit IPC access to authorized local principals. Validate operations, identifiers, paths and privileges server-side. Keep credentials in provider-supported storage. The daemon owns mutations, so a disconnected client cannot release an active lock or create a second sync authority. Select protocol, persistence and provider guarantees through future ADRs and failure tests.
