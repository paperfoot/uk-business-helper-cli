//! Verify agent-info manifest matches reality.
//!
//! Every command listed in agent-info must be routable, and the schema
//! must contain the required fields for agent bootstrapping.

use assert_cmd::Command;

fn ukbiz() -> Command {
    Command::cargo_bin("ukbiz").unwrap()
}

fn agent_info() -> serde_json::Value {
    let out = ukbiz().arg("agent-info").output().unwrap();
    assert!(out.status.success());
    serde_json::from_slice(&out.stdout).expect("agent-info must be valid JSON")
}

// ── Required top-level fields ──────────────────────────────────────────────

#[test]
fn has_required_fields() {
    let info = agent_info();
    assert!(info["name"].is_string());
    assert!(info["version"].is_string());
    assert!(info["description"].is_string());
    assert!(info["commands"].is_object());
    assert!(info["exit_codes"].is_object());
    assert!(info["envelope"].is_object());
    assert!(info["auto_json_when_piped"].is_boolean());
    assert!(info["topics"].is_object());
    assert!(info["topics"]["available"].is_array());
    assert!(info["data_freshness"].is_object());
}

#[test]
fn name_matches_binary() {
    let info = agent_info();
    assert_eq!(info["name"], "ukbiz");
}

// ── Exit codes ─────────────────────────────────────────────────────────────

#[test]
fn exit_codes_cover_full_contract() {
    let info = agent_info();
    let codes = &info["exit_codes"];
    for code in ["0", "1", "2", "3", "4"] {
        assert!(
            codes[code].is_string(),
            "exit_codes must document code {code}"
        );
    }
}

// ── Commands: every listed command is routable ─────────────────────────────

#[test]
fn topics_is_routable() {
    ukbiz().arg("topics").assert().code(0);
}

#[test]
fn guide_is_routable() {
    ukbiz().args(["guide", "seis"]).assert().code(0);
}

#[test]
fn checklist_is_routable() {
    ukbiz().args(["checklist", "seis"]).assert().code(0);
}

#[test]
fn timeline_is_routable() {
    ukbiz()
        .args(["timeline", "--topic", "seis", "--anchor", "2026-06-01"])
        .assert()
        .code(0);
}

#[test]
fn thresholds_is_routable() {
    ukbiz().args(["thresholds"]).assert().code(0);
}

#[test]
fn citations_is_routable() {
    ukbiz().args(["citations"]).assert().code(0);
}

#[test]
fn traps_is_routable() {
    ukbiz().args(["traps", "seis"]).assert().code(0);
}

#[test]
fn questions_is_routable() {
    ukbiz().args(["questions", "seis"]).assert().code(0);
}

#[test]
fn freshness_is_routable() {
    ukbiz().args(["freshness", "seis"]).assert().code(0);
}

#[test]
fn rules_is_routable() {
    ukbiz().args(["rules"]).assert().code(0);
}

#[test]
fn rules_topic_filter_is_routable() {
    ukbiz().args(["rules", "--topic", "seis"]).assert().code(0);
}

#[test]
fn profile_template_to_stdout_is_routable() {
    ukbiz().args(["profile", "template"]).assert().code(0);
}

#[test]
fn profile_template_and_validate_round_trip() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("company.toml");
    let path_str = path.to_str().unwrap();

    ukbiz()
        .args(["profile", "template", "--out", path_str])
        .assert()
        .code(0);
    ukbiz()
        .args(["profile", "validate", path_str])
        .assert()
        .code(0);
}

#[test]
fn agent_info_is_routable() {
    ukbiz().arg("agent-info").assert().code(0);
}

#[test]
fn agent_info_alias_is_routable() {
    ukbiz().arg("info").assert().code(0);
}

#[test]
fn skill_install_is_routable() {
    let tmp = tempfile::tempdir().unwrap();
    ukbiz()
        .env("HOME", tmp.path())
        .args(["skill", "install"])
        .assert()
        .code(0);
}

#[test]
fn skill_status_is_routable() {
    ukbiz().args(["skill", "status"]).assert().code(0);
}

#[test]
fn config_show_is_routable() {
    ukbiz().args(["config", "show"]).assert().code(0);
}

#[test]
fn config_path_is_routable() {
    ukbiz().args(["config", "path"]).assert().code(0);
}

// ── Topic data integrity ───────────────────────────────────────────────────

#[test]
fn all_advertised_topics_load() {
    let info = agent_info();
    let slugs = info["topics"]["available"].as_array().unwrap();
    assert!(slugs.len() >= 8, "expect at least 8 topics shipped");
    for s in slugs {
        let slug = s.as_str().unwrap();
        ukbiz().args(["guide", slug]).assert().code(0);
    }
}

// ── Schema sanity ──────────────────────────────────────────────────────────

#[test]
fn timeline_has_required_options() {
    let info = agent_info();
    let opts = &info["commands"]["timeline"]["options"];
    let opts = opts.as_array().unwrap();
    let names: Vec<&str> = opts
        .iter()
        .filter_map(|o| o["name"].as_str())
        .collect();
    assert!(names.contains(&"--topic"));
    assert!(names.contains(&"--anchor"));
}

#[test]
fn global_flags_documented() {
    let info = agent_info();
    let flags = &info["global_flags"];
    assert!(flags["--json"].is_object());
    assert!(flags["--quiet"].is_object());
}

#[test]
fn config_metadata_present() {
    let info = agent_info();
    let config = &info["config"];
    assert!(config["path"].is_string());
    assert!(config["env_prefix"].is_string());
    assert!(config["env_prefix"].as_str().unwrap().ends_with('_'));
}
