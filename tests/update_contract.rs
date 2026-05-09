//! Verify the distribution-aware update contract.
//!
//! Tests force managed/package-manager channels via config so they don't
//! hit the network.

use assert_cmd::Command;
use std::path::{Path, PathBuf};

fn ukbiz() -> Command {
    Command::cargo_bin("ukbiz").unwrap()
}

fn config_path_for_home(home: &Path) -> PathBuf {
    let out = ukbiz()
        .env("HOME", home)
        .args(["--json", "config", "path"])
        .output()
        .unwrap();
    assert!(out.status.success());

    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("config path should be JSON");
    PathBuf::from(json["data"]["path"].as_str().unwrap())
}

fn write_config(home: &Path, contents: &str) {
    let path = config_path_for_home(home);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

fn update_check_with_config(config: &str) -> serde_json::Value {
    let tmp = tempfile::tempdir().unwrap();
    write_config(tmp.path(), config);

    let out = ukbiz()
        .env("HOME", tmp.path())
        .args(["--json", "update", "--check"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(0));
    serde_json::from_slice(&out.stdout).expect("update --check should emit JSON")
}

#[test]
fn disabled_update_returns_disabled_status() {
    let json = update_check_with_config(
        r#"
[update]
enabled = false
install_source = "managed"
"#,
    );

    assert_eq!(json["status"], "success");
    assert_eq!(json["data"]["status"], "disabled");
    assert_eq!(json["data"]["install_source"], "managed");
    assert_eq!(json["data"]["update_mode"], "disabled");
}

#[test]
fn homebrew_update_returns_brew_upgrade_command() {
    let json = update_check_with_config(
        r#"
[update]
install_source = "homebrew"
formula = "ukbiz"
tap = "199-biotechnologies/tap"
"#,
    );

    assert_eq!(json["data"]["status"], "managed_install");
    assert_eq!(json["data"]["install_source"], "homebrew");
    assert_eq!(json["data"]["update_mode"], "package_manager");
    assert_eq!(
        json["data"]["upgrade_command"],
        "brew upgrade 199-biotechnologies/tap/ukbiz"
    );
}

#[test]
fn cargo_update_returns_cargo_install_command() {
    let json = update_check_with_config(
        r#"
[update]
install_source = "cargo"
crate_name = "ukbiz"
"#,
    );

    assert_eq!(json["data"]["status"], "managed_install");
    assert_eq!(json["data"]["install_source"], "cargo");
    assert_eq!(
        json["data"]["upgrade_command"],
        "cargo install --locked --force ukbiz"
    );
}

#[test]
fn invalid_update_source_exits_2() {
    let tmp = tempfile::tempdir().unwrap();
    write_config(
        tmp.path(),
        r#"
[update]
install_source = "spaceship"
"#,
    );

    let out = ukbiz()
        .env("HOME", tmp.path())
        .args(["--json", "update", "--check"])
        .output()
        .unwrap();

    assert_eq!(out.status.code(), Some(2));
    let json: serde_json::Value =
        serde_json::from_slice(&out.stderr).expect("config error should be JSON");
    assert_eq!(json["status"], "error");
    assert_eq!(json["error"]["code"], "config_error");
}
