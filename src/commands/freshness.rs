//! Freshness — what to verify against current sources.
//!
//! The CLI ships embedded knowledge with a `last_reviewed` date. Rules and
//! thresholds in UK tax/law shift with budgets and Finance Acts. This
//! command emits the queries an agent should run to verify nothing has
//! changed. With `--run-search`, it shells out to the `search` CLI if
//! present and includes the first results inline.

use serde::Serialize;
use std::process::Command;
use std::time::Duration;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct FreshnessRow {
    topic: String,
    last_reviewed: String,
    query: String,
    verify: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    search_result: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    search_error: Option<String>,
}

#[derive(Serialize)]
struct FreshnessOutput {
    advisory: &'static str,
    search_cli_available: bool,
    today: String,
    count: usize,
    queries: Vec<FreshnessRow>,
}

fn search_cli_path() -> Option<std::path::PathBuf> {
    which::which("search").ok()
}

fn run_search_query(query: &str) -> Result<String, String> {
    let out = Command::new("search")
        .args(["web", query, "--json", "--num", "3"])
        .output()
        .map_err(|e| format!("failed to invoke search CLI: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        return Err(format!("search exited with status {}: {stderr}", out.status));
    }
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    Ok(stdout)
}

#[allow(dead_code)]
fn online_quick_check() -> bool {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(2))
        .timeout(Duration::from_secs(2))
        .build();
    agent
        .get("https://www.gov.uk")
        .call()
        .map(|r| r.status() == 200)
        .unwrap_or(false)
}

pub fn run(ctx: Ctx, topic_filter: Option<&str>, run_search: bool) -> Result<(), AppError> {
    let topics_to_use = match topic_filter {
        Some(s) => vec![topics::load_topic(s)?],
        None => topics::load_all_topics()?,
    };

    let search_available = search_cli_path().is_some();

    let mut rows: Vec<FreshnessRow> = Vec::new();
    for topic in &topics_to_use {
        for fq in &topic.freshness_queries {
            let mut row = FreshnessRow {
                topic: topic.slug.clone(),
                last_reviewed: topic.last_reviewed.clone(),
                query: fq.query.clone(),
                verify: fq.verify.clone(),
                search_result: None,
                search_error: None,
            };
            if run_search && search_available {
                match run_search_query(&fq.query) {
                    Ok(s) => row.search_result = Some(s),
                    Err(e) => row.search_error = Some(e),
                }
            }
            rows.push(row);
        }
    }

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let advisory = if run_search && !search_available {
        "search CLI not on PATH — install it (199-biotechnologies/tap/search-cli) or run these queries manually."
    } else if run_search && search_available {
        "Searches executed against the `search` CLI. Read snippets and confirm thresholds against linked GOV.UK pages."
    } else {
        "Run with --run-search to invoke the `search` CLI on each query, or run them manually in a browser."
    };

    let out = FreshnessOutput {
        advisory,
        search_cli_available: search_available,
        today,
        count: rows.len(),
        queries: rows,
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        println!(
            "{} — today: {} | search CLI: {}",
            "Freshness queries".bold(),
            o.today,
            if o.search_cli_available {
                "available".green().to_string()
            } else {
                "not on PATH".red().to_string()
            }
        );
        for q in &o.queries {
            println!("\n  {} ({}, last reviewed {})", "?".yellow().bold(), q.topic, q.last_reviewed);
            println!("    query:  {}", q.query);
            if !q.verify.is_empty() {
                println!("    verify: {}", q.verify.dimmed());
            }
            if let Some(err) = &q.search_error {
                println!("    {}: {err}", "search error".red());
            } else if q.search_result.is_some() {
                println!("    {}: see JSON output for snippets", "search result".dimmed());
            }
        }
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
