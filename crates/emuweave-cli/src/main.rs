use std::io::{self, Write};

use clap::{Parser, Subcommand};
use emuweave_core::doctor::{DirectoryState, Report};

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
    /// Demonstrate local sync with disposable synthetic files only.
    Demo {
        /// Preview the first upload without executing any synchronization.
        #[arg(long)]
        dry_run: bool,
    },
}

fn main() -> io::Result<()> {
    match Cli::parse().command {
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
        "rclone, Syncthing and Decky Loader are optional future integrations (not checked)."
    )?;
    writeln!(
        out,
        "Sync is limited to the synthetic demo. No emulator discovery or live saves."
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
