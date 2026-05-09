//! Verify the semantic exit-code contract (0-4).
//!
//! Uses the hidden `contract` command for deterministic triggers and
//! real commands for natural exit-code coverage.

use assert_cmd::Command;

fn ukbiz() -> Command {
    Command::cargo_bin("ukbiz").unwrap()
}

#[test]
fn contract_exit_0() {
    ukbiz().args(["contract", "0"]).assert().code(0);
}

#[test]
fn contract_exit_1_transient() {
    ukbiz().args(["contract", "1"]).assert().code(1);
}

#[test]
fn contract_exit_2_config() {
    ukbiz().args(["contract", "2"]).assert().code(2);
}

#[test]
fn contract_exit_3_bad_input() {
    ukbiz().args(["contract", "3"]).assert().code(3);
}

#[test]
fn contract_exit_4_rate_limited() {
    ukbiz().args(["contract", "4"]).assert().code(4);
}

#[test]
fn topics_success_exits_0() {
    ukbiz().arg("topics").assert().code(0);
}

#[test]
fn help_exits_0() {
    ukbiz().arg("--help").assert().code(0);
}

#[test]
fn version_exits_0() {
    ukbiz().arg("--version").assert().code(0);
}

#[test]
fn agent_info_exits_0() {
    ukbiz().arg("agent-info").assert().code(0);
}

#[test]
fn config_path_exits_0() {
    ukbiz().args(["config", "path"]).assert().code(0);
}

#[test]
fn config_show_exits_0() {
    ukbiz().args(["config", "show"]).assert().code(0);
}

#[test]
fn missing_subcommand_exits_3() {
    ukbiz().assert().code(3);
}

#[test]
fn guide_missing_topic_exits_3() {
    ukbiz().arg("guide").assert().code(3);
}

#[test]
fn invalid_anchor_date_exits_3() {
    ukbiz()
        .args(["timeline", "--topic", "seis", "--anchor", "not-a-date"])
        .assert()
        .code(3);
}
