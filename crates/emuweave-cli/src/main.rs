use std::io::{self, Write};

use clap::{Parser, Subcommand};
use emuweave_core::doctor::{DirectoryState, Report};
use std::{path::PathBuf, sync::atomic::AtomicBool};

#[derive(Parser)]
#[command(
    name = "emuweave",
    version,
    about = "EmuWeave — Your progress, woven together."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check the local environment without changing files or scanning emulators.
    Doctor,
    /// Exercise rclone using synthetic data only.
    Transport {
        #[command(subcommand)]
        target: Target,
    },
    /// Demonstrate local sync with disposable synthetic files only.
    Demo {
        /// Preview the first upload without executing any synchronization.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum Target {
    /// Use disposable local storage without an account.
    Local,
    /// Upload synthetic history to a dedicated test Drive. Leaves files there.
    Drive {
        /// Absolute path to an isolated single-remote rclone config.
        #[arg(long)]
        config: PathBuf,
        /// Name of the only Drive remote in the test config.
        #[arg(long)]
        remote: String,
        /// Required to allow uploads into a new synthetic namespace.
        #[arg(long)]
        confirm_synthetic_upload: bool,
    },
}

fn main() -> io::Result<()> {
    match Cli::parse().command {
        Command::Transport { target } => {
            let cancel = AtomicBool::new(false);
            let result = match target {
                Target::Local => emuweave_core::transport_local(&cancel),
                Target::Drive {
                    config,
                    remote,
                    confirm_synthetic_upload,
                } => emuweave_core::transport_drive(
                    &config,
                    &remote,
                    confirm_synthetic_upload,
                    &cancel,
                ),
            };
            let lines = result.map_err(|error| match error {
                emuweave_core::Error::Transport(failure) => io::Error::other(failure.to_string()),
                _ => io::Error::other(
                    "synthetic transport deferred, check local storage and history",
                ),
            })?;
            let mut out = io::stdout().lock();
            for line in lines {
                writeln!(out, "{line}")?;
            }
            Ok(())
        }
        Command::Demo { dry_run: true } => {
            let plan = emuweave_core::preview_demo().map_err(io::Error::other)?;
            writeln!(io::stdout().lock(), "{plan}")
        }
        Command::Demo { dry_run: false } => {
            let lines = emuweave_core::demo().map_err(io::Error::other)?;
            let mut out = io::stdout().lock();
            for line in lines {
                writeln!(out, "{line}")?;
            }
            Ok(())
        }
        Command::Doctor => print_report(&mut io::stdout().lock(), &Report::collect()),
    }
}

fn print_report(out: &mut impl Write, report: &Report) -> io::Result<()> {
    writeln!(
        out,
        "EmuWeave {} | read-only diagnostics",
        env!("CARGO_PKG_VERSION")
    )?;
    writeln!(out, "Operating system: {}", report.os)?;
    writeln!(out, "CPU architecture (build target): {}", report.arch)?;
    writeln!(out, "Configuration directory: {}", describe(report.config))?;
    writeln!(out, "Local data directory: {}", describe(report.data))?;
    writeln!(
        out,
        "Paths hidden. Missing directories are normal before setup."
    )?;
    writeln!(
        out,
        "The transport command requires rclone. Syncthing and Decky Loader are optional future integrations (not checked)."
    )?;
    writeln!(
        out,
        "Sync is limited to synthetic fixtures. No emulator discovery or live saves."
    )
}

fn describe(state: DirectoryState) -> &'static str {
    match state {
        DirectoryState::Present => "present",
        DirectoryState::Missing => "missing",
        DirectoryState::NotDirectory => "blocked by a non-directory",
        DirectoryState::Unavailable => "could not resolve or inspect",
    }
}
