# EmuWeave product plan

*Your progress, woven together.*

This is the durable product specification. [STATUS](docs/STATUS.md) records actual behavior. M01 proves a synthetic subset. Full product behaviors below remain requirements or design candidates unless recorded in STATUS. Follow the [roadmap](docs/ROADMAP.md) one verified milestone at a time.

## Purpose and users

Solve cross-device save continuity for an individual library first. Launch from Steam on Steam Deck with EmuDeck, check for compatible progress before play, use native in-game saves, detect a stable exit, publish verified changes, then resume on Windows 11. Repeat in either direction, including long offline periods. Desktop Linux is also primary. Consider other Linux handhelds and macOS later. Multiplayer and netplay are outside the product.

Aim for Steam Cloud-like convenience while preserving normal launch habits and offering visible history, conflict handling and recovery. Success means personal trust, even with a single user. Keep the software useful on modest hardware, understandable to a small development team and substantial enough to explain professionally. No required account, proprietary server, subscription, default telemetry, marketing metrics or enterprise overhead. Existing provider quotas and costs still apply.

EmuWeave is independent. Use `emuweave` for the executable and `emuweave-*` for packages. Check license, name, trademark, domain and package availability before release. Do not imply endorsement or redistribute components without permission.

## Responsibilities and technology

EmuWeave owns discovery, path mapping, grouping, compatibility, inventories, planning, revisions, conflict handling, backup and recovery, lifecycle, provider orchestration, queues, diagnostics and interfaces. Reuse maintained tools for transport and platform integration. One Rust backend makes decisions across all clients.

M01 uses stable Rust 2024, Cargo, clap, directories, tempfile, BLAKE3, rusqlite with bundled SQLite, thiserror and serde with JSON. Consider anyhow at application boundaries, TOML for editable settings, tracing and tracing-subscriber with privacy filtering, notify for change hints, Tokio for real concurrent I/O. Add dependencies only with concrete need. Verify current upstream docs and preserve reproducibility. No custom cryptography. Avoid global mutable state, unnecessary async, speculative crates and silent failures.

## Revision and planning contract

- Distinguish logical save, emulator/format, game or shared card, device, revision and local path. One logical identity can map to different directories. Validate format, game region/revision, emulator version/core and grouping before comparing progress.
- Plan immutable snapshots and manifests with logical and device IDs, revision ID, parent IDs, sorted relative file inventory, sizes, BLAKE3 content hashes, compatibility metadata and creation time for display. Track known common ancestry. Never pick a winner by timestamp, clock order or timezone.
- Separate pure, deterministic, inspectable dry runs from execution. Model no change, upload, download, conflict, backup, defer, manual review and error. Revalidate before mutation. Retries after success must avoid duplicate revisions.
- Equal compatible bytes can converge without losing ancestry. A verified descendant may advance an unchanged ancestor. Preserve distinct offline branches, concurrent publications and unrelated histories. Show both versions and require review on ambiguity. Handle many devices and a device several revisions behind.
- Distinguish first setup from unexpected local absence. Missing files, missing SD cards, misconfigured paths, unavailable remotes, corrupt manifests and missing objects never authorize deletion. Disable automatic deletion propagation in early releases. Defer unstable, empty, truncated, actively used or incompatible groups.
- Keep state outside ordinary saves. Prefer SQLite via rusqlite with migrations, transactions and measured journal/durability settings. Record pending work durably. An upload exit code alone proves nothing about end-to-end integrity.

## Safe replacement and recovery

1. Validate authorized root, actual mounted device, relative components, links, junctions, case collisions, permissions, free space, group completeness and compatibility. Reject unsafe remote names and untrusted manifests. Lock across processes and check the emulator has stopped writing.
2. Confirm the target still matches the plan. Snapshot all affected files to independent storage outside uncontrolled sync roots and verify that backup. Preserve the current version even during restore.
3. Stage incoming files separately. Verify inventory, sizes and hashes. Recheck locks, target and storage just before applying. Prefer atomic single-file replacement on supported filesystems. Journal multi-file steps durably because a rename cannot commit a group.
4. Verify installed bytes. Commit metadata transactionally and finalize journal entries. After a crash, reconcile actual files with the journal and verified evidence before resuming, rolling back or asking for review. Never report success while inconsistent.
5. Make manual backup, export, integrity checks, browsing by device/time and restoration accessible. Restore as a new revision preserving newer history and conflict branches. No automatic pruning until explicit retention policies are validated.

## Transport

M01 starts with a fake remote. M02 targets Google Drive through a controlled rclone adapter. Discover installation and configured remotes, guide configuration through supported authentication, check connectivity and list remote history. Keep tokens and personal configs outside Git, logs, reports and clients. Invoke processes with structured arguments, timeouts, cancellation and sanitized errors. No destructive live-directory sync or delegated conflict decisions via bisync.

Consider separate devices, objects, revisions and metadata namespaces. Use immutable objects and independently discoverable manifests so concurrent uploads cannot silently replace history. Verify readback and referenced objects. Avoid assumptions about timestamps, atomic rename, exclusive creation, list consistency or transactions. Distinguish offline, auth expiry, quota, rate limiting, transient errors and damaged data. Queue safe retries with backoff.

Later evaluate OneDrive, Dropbox, S3-compatible storage, WebDAV, LAN storage, user servers and other rclone providers. Consider optional Syncthing discovery, configuration and status for isolated immutable staging or large direct transfers. Never let two engines mutate the same live tree. Direct peers can be offline while cloud objects may remain available.

## Emulator support

Target maximum practical EmuDeck coverage. Use the [research matrix](docs/EMULATOR_SUPPORT.md) and verified upstream documentation, legitimate existing installs and fixture layouts. Prefer human-readable profiles with Rust handlers for complex formats. Discover Windows, SteamOS and Linux installations including sandboxed and removable locations. Support custom roots. Never recursively sync an emulator configuration directory.

Prioritize native saves and whole virtual cards. A shared card can contain progress for unrelated games. Display its impact and never merge binaries without independently validated format-specific guarantees. Treat save states as version-sensitive and off by default. Separate saves from portable preferences, machine-specific files, software, firmware and caches.

## Launch and background operation

Support Steam ROM Manager, direct non-Steam shortcuts, ES-DE, launchers, Desktop Mode and Gaming Mode where validated. Process observation can arrive after the emulator reads a save. Offer opt-in reversible wrappers for genuine pre-launch checks, preserving argument boundaries, environment, working directory and behavior. Require approval before integration changes. Offer retry, continue offline, verified local play, conflict review or cancel. Avoid needless barriers to offline play.

An independent user-level daemon should coordinate locks, pending uploads, providers, queues, shutdown and frontend requests. Evaluate XDG and systemd user units on Linux/SteamOS and user startup on Windows. Avoid elevated services. Filesystem events trigger validation and rescans. Reconcile after missed events, forced exits, crashes, suspend and resume. Wait for stable files after exit. Queue unsafe actions until play ends.

Protect local IPC with user-scoped access and validated requests. No unnecessary listeners, shell interpolation or internet exposure. Target low idle CPU, memory, disk, network, battery and wakeup costs. Avoid repeated full scans and hashing. Cache only when correctness survives invalidation. Measure representative workloads before setting targets.

## Interfaces

### CLI

Grow from help, version and doctor into status, scan, emulators/devices/games/saves lists, sync dry runs and execution, conflicts, backups, restore, providers, transfers, daemon lifecycle, launch and config. Add structured JSON where useful. Expose working commands only.

### Desktop

Build Tauri 2 with React, TypeScript and Vite once sync works. Consider Tailwind. Use a restrained dark gaming utility with clear typography, spacing, focus, subtle color, accessible controls and responsive layouts including 1280×800. Avoid decorative dashboards. Show current and last successful sync, active game/emulator, devices, pending work, conflicts, provider health/quota and recent activity.

Support discovery, overrides, per-emulator policy, games, saves, device and cloud setup, manual sync, backups, restore, conflict review, history, diagnostics, startup, notifications, settings, library management and transfer queue as available. Keep work asynchronous from the UI and policy in Rust.

### Decky Loader

A first-class, optional Gaming Mode client launched from Quick Access. Verify current official templates and supported TypeScript/React integration. Use a minimal supported bridge (Python if justified) to the same Rust daemon. No credentials, database ownership, file mutation or duplicate sync policy. Removal, restart or incompatibility must leave automation operational.

Provide compact dark styling, D-pad, controller and touch navigation, visible focus, readable text and light notifications without routine typing. Show sync and automatic mode, last success, current/recent game, platform, emulator, associated saves/cards, backups, provider, pending work, conflicts and device availability. Separate last-known information from live connectivity.

Recognize Steam shortcuts, processes and ES-DE where reliable. For example, identify Silent Hill 3 on PCSX2, its cards and relevant remote files, or ask for selection on ambiguity. Allow sync all, current game, selected game or emulator, remote check, manual backup, browse/restore, conflict review, queue management, pause/resume, automatic mode, history and diagnostics as backend capabilities land. During play queue unsafe operations. Never block Gaming Mode on transfers.

When idle, browse by platform, emulator, game, device, installed/remote status, recency, pending work or missing files. M07 adds granular game, dependency, firmware and installation actions. Avoid fake connectivity and inactive promises.

## Expanded management and default policies

| Category | Default once supported |
| --- | --- |
| Native in-game saves, virtual cards | Automatic only after safety checks |
| Save states | Disabled until compatible and opted in |
| ROMs, ISOs, playlists and multi-disc groups | Manual selection only |
| Personal BIOS and firmware | Explicit manual selection and compatibility check |
| Updates, DLC, mods, texture packs, patches, cheats | Manual and validated per game |
| Emulator and per-game preferences, controller profiles | Selective portable settings only, bindings excluded by default |
| Artwork and metadata | Optional |
| Caches, shaders, temporary files, absolute paths, renderer, GPU and resolution choices | Exclude |
| Credentials, account secrets, device identities and protected keys | Never transfer |

Handle only compatible user-supplied content. Never bundle, distribute, source, scrape or download commercial ROMs, proprietary BIOS, firmware or encryption keys. Never automatically upload a collection. Compare selected inventories for duplicates and missing items. Track BIN/CUE relationships, M3U playlists, discs, game directories, metadata and modifications. Stream large files, support external storage and selected LAN transfers, prioritize critical save work in a separate queue.

### Installation management

Detect installed versions, ownership, missing software and compatibility. Offer trusted native installation or update with specific permission and practical rollback. Respect EmuDeck ownership. No cross-OS executable copying, silent downgrade or auto-update that risks state compatibility. For a missing PCSX2 setup, propose a supported native source, rediscover after approval, map saves, offer compatible personal BIOS, cards, selected games and portable settings, then validate.

### One-game setup

From desktop or Decky choose a remote game and destination. Resolve installation, game files, personal BIOS/firmware, native saves/cards, compatible states, updates, DLC, patches, mods, settings and artwork. Provide an editable plan with individual categories, endpoints, bytes, free space, additions, replacements, conflicts, warnings and missing prerequisites. Obtain approval. Show progress, safe cancellation, pause and retries where possible. Verify transferred files separately from installation, compatibility and actual successful launch. Allow standalone transfers.

## Quality and release

Use [test scenarios and evidence](docs/TEST_MATRIX.md). Validate backups, recovery and supported workflows on actual devices before the personal reliability release. Prepare native Windows packaging, evaluate AppImage or Flatpak, and assess Decky packaging separately. Conduct the [M06 technical review](docs/milestones/M06_PERSONAL_RELIABILITY.md) and refresh it as the product expands. Review source licensing, dependencies and redistribution rights before packaging. Public release and store submission require explicit authorization.
