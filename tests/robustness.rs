//! Robustness tests: verify recovery from bad state.

use assert_cmd::Command;

fn ukbiz() -> Command {
    Command::cargo_bin("ukbiz").unwrap()
}

#[test]
fn agent_info_works_with_malformed_config() {
    let tmp = tempfile::tempdir().unwrap();
    let config_dir = tmp.path().join("Library/Application Support/ukbiz");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(config_dir.join("config.toml"), "{{invalid toml").unwrap();

    ukbiz()
        .env("HOME", tmp.path())
        .arg("agent-info")
        .assert()
        .code(0);
}

#[test]
fn config_path_works_with_malformed_config() {
    let tmp = tempfile::tempdir().unwrap();
    let config_dir = tmp.path().join("Library/Application Support/ukbiz");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(config_dir.join("config.toml"), "{{invalid toml").unwrap();

    ukbiz()
        .env("HOME", tmp.path())
        .args(["config", "path"])
        .assert()
        .code(0);
}

#[test]
fn config_show_fails_with_malformed_config() {
    let tmp = tempfile::tempdir().unwrap();
    let config_dir = tmp.path().join("Library/Application Support/ukbiz");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(config_dir.join("config.toml"), "{{invalid toml").unwrap();

    ukbiz()
        .env("HOME", tmp.path())
        .args(["config", "show"])
        .assert()
        .code(2);
}

#[test]
fn topics_works_with_temp_home() {
    let tmp = tempfile::tempdir().unwrap();
    ukbiz().env("HOME", tmp.path()).arg("topics").assert().code(0);
}

#[test]
fn guide_works_for_every_advertised_topic() {
    let info_out = ukbiz().arg("agent-info").output().unwrap();
    let info: serde_json::Value = serde_json::from_slice(&info_out.stdout).unwrap();
    let slugs = info["topics"]["available"].as_array().unwrap();
    for s in slugs {
        let slug = s.as_str().unwrap();
        ukbiz().args(["guide", slug]).assert().code(0);
    }
}
