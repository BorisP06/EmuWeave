# EmuWeave

*Your progress, woven together.*

A native save made on Steam Deck should be there when you next launch the same game on Windows. Emulator installations can use different directories, file formats and shared memory cards. EmuWeave aims to match compatible progress, preserve conflicts and make recovery routine.

**Milestone 2 is awaiting Google Drive verification.** The CLI demonstrates two-way synchronization, verified backups, restore and conflict preservation using a SQLite mock or a local rclone backend. No emulator discovery or general-purpose sync command. Keep personal saves out of this workspace.

## Run from source

Install [Rust stable via rustup](https://rust-lang.org/tools/install/) and a native C build toolchain. From this directory run

```sh
cargo build --locked --workspace
cargo run -p emuweave-cli -- --help
cargo run -p emuweave-cli -- --version
cargo run -p emuweave-cli -- doctor
cargo run -p emuweave-cli -- demo --dry-run
cargo run -p emuweave-cli -- demo
cargo test --locked --workspace
```

The executable is `target/debug/emuweave` (`.exe` on Windows). Doctor reports the compiled OS and CPU target and checks EmuWeave configuration and local data directory entries. A missing directory is expected on a new system. Paths are hidden. It creates nothing, lists no emulator files and runs no provider tools.

With a trusted rclone installation, run `cargo run -p emuweave-cli -- transport local` for a synthetic round trip without an account. See [transport setup and limits](docs/TRANSPORT.md).

## What to look for

The dry run initializes a disposable fixture and previews the first upload without executing it. The full demo moves two files together from A to B and back, checks an unchanged run, restores checkpoint 1 as a new revision, then deliberately edits both copies independently. **Six revisions and two conflict heads** means both branches survived. Each invocation starts fresh. There is no path argument or persistent user store.

The [recovery tests](crates/emuweave-core/src/sync/tests.rs) interrupt a child process after installing one file and recover the group from a verified backup and journal.

## Where this is going

1. Keep the synthetic suite as a regression check while expanding support.
2. Verify the rclone adapter with an authorized test Drive. Later add validated emulator profiles, starting with DuckStation and PCSX2.
3. Support normal Steam launches through an independent Rust backend shared by CLI, desktop and an optional Decky Gaming Mode client.
4. Validate on real hardware before personal use. Later, plan selective transfers of user-supplied games and compatible dependencies.

Windows 11, SteamOS on Steam Deck and desktop Linux are primary targets. The synthetic engine passed [Windows and Ubuntu CI](https://github.com/BorisP06/EmuWeave/actions/runs/52902296515) and local tests on Apple Silicon macOS. No supported emulator or production platform yet. Other handhelds and macOS are potential future product targets.

## Feedback

[Report a bug](https://github.com/BorisP06/EmuWeave/issues/new?template=bug.yml) · [Request a feature](https://github.com/BorisP06/EmuWeave/issues/new?template=feature.yml) · [Browse existing issues](https://github.com/BorisP06/EmuWeave/issues)

Public feedback is welcome. Search existing issues first and add context to an existing discussion when possible. Only invited collaborators can submit pull requests to this repository. To report a security or privacy vulnerability, follow the [private reporting instructions](SECURITY.md).

## Use and forks

You may use EmuWeave for personal projects, fork this repository on GitHub and modify your fork to make your own version. This permission does not include selling EmuWeave or modified versions. Broader licensing terms remain undecided. Third-party dependencies retain their own licenses.

## Privacy

Doctor, demo and local transport work offline. The separate Drive test command requires a dedicated test config and explicit upload confirmation. It leaves synthetic files in the test account. The demo accepts no save paths and needs no credentials. Doctor omits personal directory paths. Please use synthetic data in bug reports and remove private paths, account details and tokens from screenshots or logs. Never attach real saves, emulator configuration, ROMs, firmware or keys.

## Find your way

- [Development and troubleshooting](docs/DEVELOPMENT.md) · [Test evidence](docs/TEST_MATRIX.md)
- [Product plan](PROJECT_PLAN.md) · [Architecture](docs/ARCHITECTURE.md) · [Emulator matrix](docs/EMULATOR_SUPPORT.md)
- [Roadmap](docs/ROADMAP.md) · [Current handoff](docs/STATUS.md) · [Session instructions](AGENTS.md)

Independent project. No official affiliation with Valve, Steam, EmuDeck, Decky Loader, RetroArch or emulator developers. Naming clearance, domains and package availability remain unresolved. No binaries or game assets are bundled.
