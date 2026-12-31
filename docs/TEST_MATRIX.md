# Test matrix

## M01 — synthetic engine

macOS 27.3 arm64, stable Rust 1.101.0. Local workspace suite **37 passed**, zero failed or ignored after fixes. Reproduce with the [development commands](DEVELOPMENT.md#verify).

| Area | Evidence | Result |
| --- | --- | --- |
| Identity and fixtures | [Identity](../crates/emuweave-core/tests/identity.rs) and [lab](../crates/emuweave-core/tests/fixtures.rs) cover roots, slots, shared cards, isolation and cleanup | 4 passed |
| Inventory and compatibility | [Scanner](../crates/emuweave-core/src/sync/inventory.rs) and [profile checks](../crates/emuweave-core/src/sync/revision.rs) cover hashes, aliases, traversal, mid-scan edits and foreign manifests | 4 passed |
| Pure planning | [Decision tests](../crates/emuweave-core/src/sync/planner.rs) cover missing history, common bases, deterministic decisions, lag and unrelated roots | 3 passed |
| Engine and failure injection | [System tests](../crates/emuweave-core/src/sync/tests.rs) cover stale plans, three peers, clock skew, conflict preservation, retry, restore, locks, permissions, missing storage, links, corrupted bytes and state, SQL aborts and process exit | 17 passed |
| Diagnostics and CLI | Doctor unit cases and [subprocess tests](../crates/emuweave-cli/tests/cli.rs) including dry run, demo, forbidden paths and unsupported sync | 9 passed |
| Manual CLI | Help, version, doctor, first upload preview and two-way demo | Six revisions and two preserved heads |
| Build | Format, format check, all-target check, Clippy denying warnings, workspace build | Passed |

An intermittent lock failure appeared in different tests during parallel runs. Explicit unlock on operation return fixed the observed failure. The 27 core library tests then passed 20 consecutive runs with 20 test threads. The contention test still rejects a competing operation.

A child test process exited with code 86 after one rename. The parent moved only the surviving synthetic fixture into a fresh owned root, verified the mixed state and resumed the journal. Other tests inject low space during staging, interruptions around publication and verification, and SQLite trigger failures. Missing mounts use renamed directories. Clock skew uses altered publication times. No real disk was filled, device disconnected or power cut.

## M00 — historical baseline

M00 local execution on macOS 27.3 arm64, stable Rust 1.101.0. All nine tests written for this host ran and passed. Zero failures, ignored cases or blocked local checks. [Reproduction commands](DEVELOPMENT.md#verify).

| Area | Evidence | Result |
| --- | --- | --- |
| Core unit | [doctor.rs](../crates/emuweave-core/src/doctor.rs) distinguishes unresolved, absent, present and file entries, preserves bytes, rejects final Unix symlink | 3 passed |
| CLI subprocess | [cli.rs](../crates/emuweave-cli/tests/cli.rs) checks help, package version, target fields, redaction and empty sandbox, rejects unsupported sync | 4 passed |
| Synthetic filesystem | [fixtures.rs](../crates/emuweave-core/tests/fixtures.rs) checks seeds, remote, independent writes, independent roots and cleanup | 2 passed |
| Build | fmt and check mode, workspace check with all targets, Clippy denying warnings, workspace build | Passed |
| Manual CLI | help, version 0.1.0, doctor reported macos/aarch64 and two missing directories | Passed |
| Clean build | Copied only staged files into an empty temporary directory and ran workspace tests and doctor with `--locked --offline` using cached dependencies | 9 passed again, doctor succeeded |
| Repository | Checked 117 internal links across 20 Markdown files, 19 required sections per milestone, 131 unique checklist IDs, consistent next task and no checked future work | Passed |
| CI configuration | Parsed YAML locally and checked Windows/Ubuntu matrix, read-only permissions and Cargo steps | Passed locally, hosted jobs unrun |

## Platform limits

| Environment | Status | Outstanding |
| --- | --- | --- |
| Local Mac | Foundation and synthetic engine executed | No emulator or device testing |
| Windows and Ubuntu hosted CI | [Run 52902296515](https://github.com/BorisP06/EmuWeave/actions/runs/52902296515) passed at `a1dc981` | Format, all-target checks, Clippy, tests and builds passed. Ubuntu ran 37 tests and Windows ran 35. Two Unix symlink tests are conditional |
| Windows 11 hardware | Pending | Known folders, junctions, case collisions, long paths, locks, installs |
| Desktop Linux | Pending | XDG, sandbox visibility, permissions, case and link behavior |
| Steam Deck / SteamOS | Pending | SD loss, suspend, battery, EmuDeck, Steam launch paths and Gaming Mode |
| Google Drive | Pending authorization | Synthetic provider round trip and failure handling |

Fixtures model directories on one filesystem. They cannot simulate native platform semantics, real provider consistency or power loss. Doctor subprocess tests inspect a disposable working directory and environment overrides. Native known folders may ignore HOME. No claim of a complete system write audit.

## Regression targets and future coverage

| Stage | Cases | Invariant |
| --- | --- | --- |
| M01 identity and inventory, extend for platform paths in M03 | First sync, new device, Unicode, spaces, long paths, case aliases, links, traversal, bad configuration, shared cards, active writer, empty or truncated data | Stable, complete groups within approved roots only |
| M01 planning | No change, upload, download, equal bytes, divergent offline changes, clock skew, unrelated histories, lagging devices, three or more peers and simultaneous attempts | Deterministic dry runs, no duplicate revisions, both conflict branches retained |
| M01 execution | Missing directory or SD card, read-only files, permission denial, low space, interrupted application, process death, corrupt metadata, database errors, failed restore and stale plans | Recoverable verified previous state, no inferred deletions |
| M01–02 transport | Interrupted upload/download, bad hash, missing or partial objects, concurrent publishers, auth expiry, rate limits, quota, offline retry | No false success or lost history |
| M03 profiles | Custom roots, sandbox layouts, incompatible versions, shared card conflicts, missing installation | Read-only discovery and explicit uncertainty |
| M04–05 clients | Pre-launch races, forced exits, sleep/resume, daemon restart, IPC denial, simultaneous clients, plugin disconnect, cancellation | No write during play or competing owners |
| M06 hardware | Two-way play, offline conflict, backup verification and restore, install/uninstall, performance baseline | Document reproducible device evidence and limits |
| M07–08 | Interrupted large transfers, cancellation/retry, storage loss, update rollback, packaging and upgrade | Critical save work stays safe and responsive |

Add failure injection and property tests when valuable. For each run record platform, fixture versus hardware, commands, passed, failed, blocked, skipped and pending cases. Preserve regressions with synthetic inputs only.
