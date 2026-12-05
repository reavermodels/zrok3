//! Smoke tests running the zrok3 binary.

use std::process::Command;

/// Returns the zrok3 binary provided by cargo for integration tests.
fn zrok3() -> Command {
    Command::new(env!("CARGO_BIN_EXE_zrok3"))
}

#[test]
fn version_reports_the_binary_and_package_version() {
    let output = zrok3().arg("--version").output().expect("--version runs");
    assert!(output.status.success());
    let version = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        version.trim(),
        format!("zrok3 {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_lists_the_command_groups() {
    let output = zrok3().arg("--help").output().expect("--help runs");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage: zrok3"), "usage line: {stdout}");
    for group in [
        "configuration",
        "overview",
        "env",
        "share",
        "access",
        "agent",
        "metrics",
    ] {
        assert!(stdout.contains(group), "missing '{group}' in --help");
    }
}

#[test]
fn unknown_commands_fail() {
    let output = zrok3()
        .arg("definitely-not-a-command")
        .output()
        .expect("unknown command runs");
    assert!(!output.status.success());
}
