//! Source freshness check — fetch GOV.UK Content API metadata for each
//! citation URL and compare `public_updated_at` against the topic's
//! `last_reviewed` date. For non-GOV.UK URLs, fall back to a HEAD request
//! and the Last-Modified header.

use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use std::time::Duration;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct SourceRow {
    topic: String,
    last_reviewed: String,
    citation_index: usize,
    title: String,
    url: String,
    method: &'static str,
    public_updated_at: Option<String>,
    drifted: bool,
    days_since_review: Option<i64>,
    error: Option<String>,
}

#[derive(Serialize)]
struct SourceOutput {
    advisory: &'static str,
    today: String,
    total: usize,
    drifted: usize,
    errors: usize,
    oldest_drift_days: Option<i64>,
    sources: Vec<SourceRow>,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .user_agent(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ))
        .build()
}

fn govuk_content_api_path(url: &str) -> Option<String> {
    let url = url.trim();
    let prefixes = [
        "https://www.gov.uk/",
        "http://www.gov.uk/",
        "https://gov.uk/",
        "http://gov.uk/",
    ];
    for p in prefixes {
        if let Some(rest) = url.strip_prefix(p) {
            // Strip query / fragment.
            let path = rest.split(['?', '#']).next().unwrap_or("");
            return Some(format!("https://www.gov.uk/api/content/{path}"));
        }
    }
    None
}

fn fetch_govuk_public_updated(agent: &ureq::Agent, api_url: &str) -> Result<String, String> {
    let resp = agent
        .get(api_url)
        .call()
        .map_err(|e| format!("GET {api_url}: {e}"))?;
    let v: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("decode JSON from {api_url}: {e}"))?;
    v.get("public_updated_at")
        .and_then(|x| x.as_str())
        .map(String::from)
        .ok_or_else(|| format!("no public_updated_at field in {api_url}"))
}

fn fetch_last_modified(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    // HEAD often blocked — try GET and read the header.
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("GET {url}: {e}"))?;
    if let Some(lm) = resp.header("last-modified") {
        Ok(lm.to_string())
    } else {
        Err(format!("no Last-Modified header at {url}"))
    }
}

fn parse_iso_date_or_rfc(s: &str) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(dt) = DateTime::parse_from_rfc2822(s) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return d.and_hms_opt(0, 0, 0).map(|nd| nd.and_utc());
    }
    None
}

pub fn run(ctx: Ctx, topic_filter: Option<&str>) -> Result<(), AppError> {
    let topics_to_use = match topic_filter {
        Some(s) => vec![topics::load_topic(s)?],
        None => topics::load_all_topics()?,
    };

    let agent = agent();
    let mut rows: Vec<SourceRow> = Vec::new();

    for topic in &topics_to_use {
        let last_reviewed_dt = parse_iso_date_or_rfc(&topic.last_reviewed);
        for (i, c) in topic.citations.iter().enumerate() {
            let (method, fetched_at, error) = if let Some(api) = govuk_content_api_path(&c.url) {
                match fetch_govuk_public_updated(&agent, &api) {
                    Ok(v) => ("govuk_content_api", Some(v), None),
                    Err(e) => ("govuk_content_api", None, Some(e)),
                }
            } else {
                match fetch_last_modified(&agent, &c.url) {
                    Ok(v) => ("http_last_modified", Some(v), None),
                    Err(e) => ("http_last_modified", None, Some(e)),
                }
            };

            let (drifted, days_since_review) = match (&fetched_at, &last_reviewed_dt) {
                (Some(s), Some(lr)) => {
                    let f = parse_iso_date_or_rfc(s);
                    match f {
                        Some(f_dt) => {
                            let drift = f_dt > *lr;
                            let days = (f_dt - *lr).num_days();
                            (drift, Some(days))
                        }
                        None => (false, None),
                    }
                }
                _ => (false, None),
            };

            rows.push(SourceRow {
                topic: topic.slug.clone(),
                last_reviewed: topic.last_reviewed.clone(),
                citation_index: i,
                title: c.title.clone(),
                url: c.url.clone(),
                method,
                public_updated_at: fetched_at,
                drifted,
                days_since_review,
                error,
            });
        }
    }

    let drifted = rows.iter().filter(|r| r.drifted).count();
    let errors = rows.iter().filter(|r| r.error.is_some()).count();
    let oldest_drift_days = rows
        .iter()
        .filter_map(|r| if r.drifted { r.days_since_review } else { None })
        .max();

    let out = SourceOutput {
        advisory: "Drift = the source's public_updated_at (or Last-Modified) is later than the topic's last_reviewed date. A drift does not mean the rules CHANGED — it means the page was updated and you should re-read it.",
        today: chrono::Local::now().format("%Y-%m-%d").to_string(),
        total: rows.len(),
        drifted,
        errors,
        oldest_drift_days,
        sources: rows,
    };

    output::print_success_or(ctx, &out, |o| {
        use comfy_table::{ContentArrangement, Table};
        use owo_colors::OwoColorize;
        println!(
            "{} — today: {} | total: {} | drifted: {} | errors: {}",
            "Source freshness".bold(),
            o.today,
            o.total,
            if o.drifted == 0 {
                o.drifted.to_string().green().to_string()
            } else {
                o.drifted.to_string().yellow().bold().to_string()
            },
            if o.errors == 0 {
                o.errors.to_string().green().to_string()
            } else {
                o.errors.to_string().red().to_string()
            }
        );
        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table.set_header(vec!["topic", "title", "last_reviewed", "fetched", "drift"]);
        for r in &o.sources {
            let drift_cell = if r.error.is_some() {
                "err".red().to_string()
            } else if r.drifted {
                format!("+{}d", r.days_since_review.unwrap_or(0))
                    .yellow()
                    .to_string()
            } else {
                "ok".green().to_string()
            };
            table.add_row(vec![
                r.topic.clone(),
                r.title.chars().take(60).collect::<String>(),
                r.last_reviewed.clone(),
                r.public_updated_at.clone().unwrap_or_default(),
                drift_cell,
            ]);
        }
        println!("{table}");
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
