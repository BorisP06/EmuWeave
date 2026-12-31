# Development

## Set up

Install Git, [rustup](https://rust-lang.org/tools/install/) and native build tools. The [toolchain file](../rust-toolchain.toml) selects stable with rustfmt and Clippy. Run from the repository root. No editor, GitHub login, cloud account, emulator, rclone, Node, Decky or database setup required.

- macOS development host used Apple Command Line Tools. With a user install that left shell startup files alone, run `. "$HOME/.cargo/env"` once per new shell if Cargo is absent.
- Windows 11 target uses rustup with MSVC and the Visual Studio C++ build tools and Windows SDK. Use PowerShell for Cargo commands. On transfer, resolve Desktop with `[Environment]::GetFolderPath('DesktopDirectory')` to respect redirection. Verify the destination is unused.
- Desktop Linux needs a C compiler, linker and platform development headers. Resolve Desktop through XDG. On SteamOS prefer an existing compatible user environment or build elsewhere. Keep the read-only system intact.

To transfer local history privately when needed, create `git bundle create EmuWeave.bundle main` in a clean checkout. Transfer the bundle through a trusted channel only with permission. From an unused parent destination run `git clone -b main <path-to-bundle> EmuWeave`. Check `git status`, compare `git rev-parse HEAD` with the source and rerun checks. Bundles include committed history and author metadata. Never share them publicly by default.

## Verify

```sh
rustup show active-toolchain
rustc --version
cargo --version
cargo fetch --locked
cargo fmt --all
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
cargo run -p emuweave-cli -- --help
cargo run -p emuweave-cli -- --version
cargo run -p emuweave-cli -- doctor
cargo run -p emuweave-cli -- demo --dry-run
cargo run -p emuweave-cli -- demo
```

The first dependency fetch needs registry access. Use `--locked` in automation to reject drift and `--offline` after caching dependencies if needed. Review changes to Cargo.lock with the manifest. [CI](../.github/workflows/ci.yml) runs on Windows and Ubuntu after an authorized push or collaborator pull request. Hosted results are tracked separately from local checks.

## Exercise the synthetic engine

Cargo builds the bundled SQLite source with the native compiler. No system SQLite service is needed. The lab creates independent device databases and a mock database. Run `demo --dry-run` to inspect the initial decision or `demo` for a fresh six-revision walkthrough. The demo rejects user paths. A terminated demo can leave disposable files. A new invocation starts fresh. Recovery is exercised by the test harness.

```sh
cargo test -p emuweave-core --test identity
cargo test -p emuweave-core --lib sync::planner
cargo test -p emuweave-core --lib sync::tests::recover_after_child_process_exits_during_install
cargo test -p emuweave-core --lib -- --test-threads=20
```

The crash test launches a child process in isolated temporary storage, exits after one rename, then reopens the surviving fixture in the parent. Run the test normally without setting its private child marker. For an unexpected failure inspect [engine preconditions](../crates/emuweave-core/src/sync/engine.rs) and [recovery](decisions/ADR-003.md) before changing checks.

## Exercise rclone without an account

Use a trusted rclone 1.x executable at least 1.76.1 on PATH and the [transport guide](TRANSPORT.md). These two opt-in tests use only isolated local remotes. Standard CI skips them.

```sh
cargo run -p emuweave-cli -- transport local
cargo test --locked --workspace -- --ignored
cargo test --locked -p emuweave-core --lib sync::cloud
```

The CLI scenario creates a single temporary rclone config. The concurrency test creates two clients and reads both children back. No command above reads default rclone settings. Never point tests at an existing Drive. Live provider evidence requires the [separate authorization procedure](TRANSPORT.md#dedicated-drive-test-only).

## Work on one task

Follow [session instructions](../AGENTS.md). Read the active checklist. Write a regression or example against synthetic data, implement the smallest useful change and rerun the workspace checks. Inspect `git diff`, `git status`, `git diff --cached` and `git diff --cached --check` before a focused commit. Never stage personal settings or secrets. Record failures, pending tests and the next action in [STATUS](STATUS.md).

## Debug locally

- Missing Cargo or linker errors — verify PATH, `rustup show`, installed components and platform tools before changing the project. Registry errors are separate from compiler errors.
- Run `cargo test -p emuweave-core --test fixtures` to check disposable roots, `cargo test -p emuweave-core --lib` for directory handling, or `cargo test -p emuweave-cli --test cli` for subprocess behavior. Use `-- --nocapture` locally when useful. Redact paths from logs.
- Doctor reports missing when an entry is absent. Unavailable can mean unresolved locations, inaccessible metadata or a link. A non-directory blocks the expected path. Do not delete anything to make diagnostics green.
- Each test creating a Lab must retain its owner while using its paths. Core integration tests can call `emuweave_core::lab::Lab::new()?` inside an `io::Result<()>` test. TempDir attempts cleanup on drop. A killed process can leave disposable data. Never point the helper at a real directory.
