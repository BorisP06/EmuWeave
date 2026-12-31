use std::{env::consts, fs, process::Command};

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_emuweave"))
}

fn successful_output(command: &mut Command) -> String {
    let output = command.output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn help_advertises_doctor() {
    let help = successful_output(cli().arg("--help"));
    assert!(help.contains("Usage: emuweave"));
    assert!(help.contains("doctor"));
}

#[test]
fn version_matches_the_package() {
    let version = successful_output(cli().arg("--version"));
    assert_eq!(
        version.trim(),
        concat!("emuweave ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn doctor_reports_target_without_exposing_paths_or_creating_directories() {
    let home = tempfile::tempdir().unwrap();
    let private = home.path().join("private-marker");
    let report = successful_output(
        cli()
            .current_dir(home.path())
            .env("HOME", &private)
            .env("XDG_CONFIG_HOME", &private)
            .env("XDG_DATA_HOME", &private)
            .arg("doctor"),
    );
    assert!(report.contains(env!("CARGO_PKG_VERSION")));
    assert!(report.contains(consts::OS));
    assert!(report.contains(consts::ARCH));
    assert!(report.contains("Configuration directory:"));
    assert!(report.contains("Local data directory:"));
    assert!(report.contains("optional future integrations"));
    assert!(!report.contains("private-marker"));
    assert!(fs::read_dir(home.path()).unwrap().next().is_none());
}

#[test]
fn unsupported_sync_is_rejected() {
    let output = cli().arg("sync").output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr).unwrap().contains("sync"));
}

#[test]
fn demo_is_disposable_and_does_not_accept_paths() {
    let root = tempfile::tempdir().unwrap();
    let report = successful_output(cli().current_dir(root.path()).arg("demo"));
    assert!(report.contains("6 revisions, 2 conflict heads"));
    assert!(report.contains("Device A | unchanged"));
    let rejected = cli().arg("demo").arg(root.path()).output().unwrap();
    assert!(!rejected.status.success());
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
}

#[test]
fn dry_run_shows_the_first_group_only() {
    let report = successful_output(cli().args(["demo", "--dry-run"]));
    assert!(report.contains("would upload index.txt, slot.txt"));
    assert!(report.contains("No plan executed"));
    assert!(!report.contains("published"));
}

#[test]
fn transport_fails_safely_without_installation_or_confirmation() {
    let home = tempfile::tempdir().unwrap();
    let private = home.path().join("private-marker");
    fs::write(&private, "synthetic").unwrap();
    for args in [
        vec!["transport", "local"],
        vec![
            "transport",
            "drive",
            "--config",
            private.to_str().unwrap(),
            "--remote",
            "lab",
        ],
    ] {
        let output = cli().env("PATH", home.path()).args(args).output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let message = String::from_utf8(output.stderr).unwrap();
        assert!(message.contains("install rclone") || message.contains("upload confirmation"));
        assert!(!message.contains("private-marker"));
    }
}

#[test]
#[ignore = "requires an installed rclone binary, uses only a local synthetic remote"]
fn rclone_local_round_trip_ignores_inherited_remote_overrides() {
    let output = successful_output(
        cli()
            .env("RCLONE_CONFIG_LAB_TYPE", "invalid-fixture")
            .env("RCLONE_CONFIG", "private-marker")
            .args(["transport", "local"]),
    );
    assert!(output.contains("one rclone local remote"));
    assert!(output.contains("6 revisions, 2 conflict heads"));
    assert!(!output.contains("private-marker"));
}
