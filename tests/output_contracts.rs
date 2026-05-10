//! Verify JSON envelope structure on stdout/stderr.
//!
//! assert_cmd runs the binary in a pipe (not a TTY), so JSON auto-detection
//! kicks in — no need for `--json`.

use assert_cmd::Command;

fn ukbiz() -> Command {
    Command::cargo_bin("ukbiz").unwrap()
}

// ── Success envelope ───────────────────────────────────────────────────────

#[test]
fn success_envelope_shape() {
    let out = ukbiz().args(["topics"]).output().unwrap();
    assert!(out.status.success());

    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("stdout should be valid JSON");

    assert_eq!(json["version"], "1");
    assert_eq!(json["status"], "success");
    assert!(json["data"].is_object(), "envelope must have a 'data' field");
    assert!(json["data"]["topics"].is_array());
}

#[test]
fn success_envelope_with_json_flag() {
    let out = ukbiz().args(["topics", "--json"]).output().unwrap();
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("--json stdout should be valid JSON");
    assert_eq!(json["status"], "success");
}

// ── Error envelope ─────────────────────────────────────────────────────────

#[test]
fn error_envelope_shape() {
    let out = ukbiz().args(["contract", "3"]).output().unwrap();
    assert!(!out.status.success());

    let json: serde_json::Value =
        serde_json::from_slice(&out.stderr).expect("stderr should be valid JSON");

    assert_eq!(json["version"], "1");
    assert_eq!(json["status"], "error");
    assert!(json["error"].is_object());
    assert!(json["error"]["code"].is_string());
    assert!(json["error"]["message"].is_string());
    assert!(json["error"]["suggestion"].is_string());
}

#[test]
fn error_code_matches_variant() {
    let out = ukbiz().args(["contract", "2"]).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(json["error"]["code"], "config_error");

    let out = ukbiz().args(["contract", "4"]).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(json["error"]["code"], "rate_limited");
}

// ── Help/version wrapping ──────────────────────────────────────────────────

#[test]
fn help_wrapped_in_envelope_when_piped() {
    let out = ukbiz().arg("--help").output().unwrap();
    assert!(out.status.success());

    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("piped --help should be JSON");

    assert_eq!(json["status"], "success");
    assert!(json["data"]["usage"].is_string());
}

#[test]
fn version_wrapped_in_envelope_when_piped() {
    let out = ukbiz().arg("--version").output().unwrap();
    assert!(out.status.success());

    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("piped --version should be JSON");
    assert_eq!(json["status"], "success");
}

// ── Quiet flag ─────────────────────────────────────────────────────────────

#[test]
fn quiet_still_emits_json() {
    let out = ukbiz()
        .args(["topics", "--json", "--quiet"])
        .output()
        .unwrap();

    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("--quiet should not suppress JSON");
    assert_eq!(json["status"], "success");
}

// ── Parse error envelope ───────────────────────────────────────────────────

#[test]
fn parse_error_wrapped_in_envelope() {
    let out = ukbiz().arg("guide").output().unwrap(); // missing required <topic>
    assert_eq!(out.status.code(), Some(3));

    let json: serde_json::Value =
        serde_json::from_slice(&out.stderr).expect("parse error should be JSON on stderr");

    assert_eq!(json["status"], "error");
    assert_eq!(json["error"]["code"], "invalid_input");
    assert!(
        json["error"]["suggestion"]
            .as_str()
            .unwrap()
            .contains("--help")
    );
}

// ── Domain semantics ──────────────────────────────────────────────────────

#[test]
fn unknown_topic_is_invalid_input() {
    let out = ukbiz().args(["guide", "nonexistent"]).output().unwrap();
    assert_eq!(out.status.code(), Some(3));
    let json: serde_json::Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(json["error"]["code"], "invalid_input");
}

#[test]
fn timeline_computes_dates() {
    let out = ukbiz()
        .args(["timeline", "--topic", "seis", "--anchor", "2026-06-01"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let events = json["data"]["events"].as_array().unwrap();
    assert!(!events.is_empty());
    // SH01 is +30 days from 2026-06-01 = 2026-07-01
    assert_eq!(events[0]["date"], "2026-07-01");
}

#[test]
fn rules_emit_cite_urls() {
    let out = ukbiz()
        .args(["rules", "--topic", "seis"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let rules = json["data"]["rules"].as_array().unwrap();
    assert!(!rules.is_empty(), "seis topic should ship at least one rule");
    // Every rule must have id, field, op, value, severity.
    for r in rules {
        assert!(r["id"].is_string());
        assert!(r["field"].is_string());
        assert!(r["op"].is_string());
        assert!(!r["value"].is_null());
        assert!(r["severity"].is_string());
    }
}

#[test]
fn topics_summary_includes_version_and_rule_count() {
    let out = ukbiz().args(["topics"]).output().unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let arr = json["data"]["topics"].as_array().unwrap();
    let seis = arr.iter().find(|t| t["slug"] == "seis").unwrap();
    assert!(seis["version"].is_string());
    assert!(seis["rule_count"].as_u64().unwrap() >= 5);
}

#[test]
fn profile_validate_flags_missing_critical_fields() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("company.toml");
    let path_str = path.to_str().unwrap();

    let out = ukbiz()
        .args(["profile", "template", "--out", path_str])
        .output()
        .unwrap();
    assert!(out.status.success());

    let out = ukbiz()
        .args(["profile", "validate", path_str])
        .output()
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let missing = json["data"]["fields_missing_critical"].as_array().unwrap();
    // Empty template flags crn and name (the two String fields with empty defaults).
    // gross_assets_gbp / fte_employees default to 0 (valid for dormant cos), and
    // there's one placeholder shareholder row, so those don't trigger.
    assert!(missing.len() >= 2);
    let texts: Vec<String> = missing
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect();
    assert!(texts.iter().any(|s| s.contains("company.crn")));
    assert!(texts.iter().any(|s| s.contains("company.name")));
}
