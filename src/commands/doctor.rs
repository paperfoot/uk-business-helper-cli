//! Doctor — environment diagnostics.
//!
//! Checks: embedded data integrity, optional CLIs (search), Companies House
//! API key, and a quick network probe to GOV.UK.

use serde::Serialize;
use std::time::Duration;

use crate::config;
use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct Check {
    name: String,
    status: String,
    detail: String,
}

#[derive(Serialize)]
struct DoctorOutput {
    summary: String,
    pass: usize,
    warn: usize,
    fail: usize,
    checks: Vec<Check>,
}

fn check_embedded_topics() -> Check {
    match topics::load_all_topics() {
        Ok(ts) => Check {
            name: "embedded topic data".into(),
            status: "pass".into(),
            detail: format!("{} topics parse cleanly", ts.len()),
        },
        Err(e) => Check {
            name: "embedded topic data".into(),
            status: "fail".into(),
            detail: format!("topic parse error: {e}"),
        },
    }
}

fn check_search_cli() -> Check {
    match which::which("search") {
        Ok(p) => Check {
            name: "search CLI".into(),
            status: "pass".into(),
            detail: format!("found at {}", p.display()),
        },
        Err(_) => Check {
            name: "search CLI".into(),
            status: "warn".into(),
            detail: "not on PATH — `ukbiz freshness --run-search` will be unavailable. Install via 199-biotechnologies/tap/search-cli.".into(),
        },
    }
}

fn check_ch_api_key() -> Check {
    let env_key = std::env::var("UKBIZ_COMPANIES_HOUSE_API_KEY").unwrap_or_default();
    let cfg_key = config::load()
        .ok()
        .map(|c| c.companies_house.api_key)
        .unwrap_or_default();
    if !env_key.is_empty() {
        Check {
            name: "Companies House API key".into(),
            status: "pass".into(),
            detail: "set via UKBIZ_COMPANIES_HOUSE_API_KEY env var".into(),
        }
    } else if !cfg_key.is_empty() {
        Check {
            name: "Companies House API key".into(),
            status: "pass".into(),
            detail: "set via config.toml".into(),
        }
    } else {
        Check {
            name: "Companies House API key".into(),
            status: "warn".into(),
            detail: "not set — `ukbiz companies-house lookup` will fail with 401. Free key at https://developer.company-information.service.gov.uk/, then `export UKBIZ_COMPANIES_HOUSE_API_KEY=...` (other commands do not need this).".into(),
        }
    }
}

fn check_network() -> Check {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(3))
        .timeout(Duration::from_secs(5))
        .build();
    match agent.get("https://www.gov.uk").call() {
        Ok(r) if r.status() == 200 => Check {
            name: "GOV.UK reachable".into(),
            status: "pass".into(),
            detail: "https://www.gov.uk returned 200".into(),
        },
        Ok(r) => Check {
            name: "GOV.UK reachable".into(),
            status: "warn".into(),
            detail: format!("https://www.gov.uk returned {}", r.status()),
        },
        Err(e) => Check {
            name: "GOV.UK reachable".into(),
            status: "warn".into(),
            detail: format!("network probe failed: {e}"),
        },
    }
}

pub fn run(ctx: Ctx) -> Result<(), AppError> {
    let checks = vec![
        check_embedded_topics(),
        check_search_cli(),
        check_ch_api_key(),
        check_network(),
    ];

    let pass = checks.iter().filter(|c| c.status == "pass").count();
    let warn = checks.iter().filter(|c| c.status == "warn").count();
    let fail = checks.iter().filter(|c| c.status == "fail").count();

    let summary = if fail > 0 {
        format!("{fail} failed, {warn} warned, {pass} passed")
    } else if warn > 0 {
        format!("OK with warnings ({warn} warned, {pass} passed)")
    } else {
        format!("All {pass} checks passed")
    };

    let any_fail = fail > 0;

    let out = DoctorOutput {
        summary,
        pass,
        warn,
        fail,
        checks,
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        println!("{}: {}", "doctor".bold(), o.summary);
        for c in &o.checks {
            let marker = match c.status.as_str() {
                "pass" => "✓".green().to_string(),
                "warn" => "!".yellow().to_string(),
                _ => "✗".red().to_string(),
            };
            println!("  {} {} — {}", marker, c.name.bold(), c.detail);
        }
    });

    if any_fail {
        return Err(AppError::Config(
            "one or more doctor checks failed — fix and re-run".into(),
        ));
    }
    Ok(())
}
