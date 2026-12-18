use std::process::Command;

fn cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_wintidy"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn help_and_version_do_not_need_a_scan() {
    let help = cli(&["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("read-only"));
    let version = cli(&["--version"]);
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).starts_with("WinTidy "));
}

#[test]
fn unknown_commands_fail_without_inventory() {
    let unknown = cli(&["uninstall"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
}
