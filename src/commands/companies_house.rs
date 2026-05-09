//! Companies House public-data lookups.
//!
//! Uses the free Companies House public-data REST API. An API key is
//! optional but recommended for higher rate limits — set
//! UKBIZ_COMPANIES_HOUSE_API_KEY=... or [companies_house] api_key in
//! config.toml.

use serde::Serialize;
use std::time::Duration;

use crate::config;
use crate::error::AppError;
use crate::output::{self, Ctx};

const CH_BASE: &str = "https://api.company-information.service.gov.uk";

#[derive(Serialize)]
struct CompanyOutput {
    crn: String,
    profile: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    officers: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    psc: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    filing_history: Option<serde_json::Value>,
    advisory: &'static str,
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

fn ch_get(
    agent: &ureq::Agent,
    api_key: &str,
    path: &str,
) -> Result<serde_json::Value, AppError> {
    let url = format!("{CH_BASE}{path}");
    let mut req = agent.get(&url);
    if !api_key.is_empty() {
        let auth = format!(
            "Basic {}",
            base64_encode(format!("{api_key}:").as_bytes())
        );
        req = req.set("Authorization", &auth);
    }
    let resp = req.call().map_err(|e| match &e {
        ureq::Error::Status(429, _) => {
            AppError::RateLimited("Companies House API returned 429".into())
        }
        ureq::Error::Status(401, _) => AppError::Config(
            "Companies House API returned 401 — get a free key at https://developer.company-information.service.gov.uk/ then `export UKBIZ_COMPANIES_HOUSE_API_KEY=...` (or set [companies_house] api_key in config.toml)".into(),
        ),
        ureq::Error::Status(404, _) => AppError::InvalidInput(format!("CRN not found at {url}")),
        ureq::Error::Status(s, _) => {
            AppError::Transient(format!("Companies House returned status {s} for {url}"))
        }
        _ => AppError::Transient(format!("Companies House request failed: {e}")),
    })?;
    resp.into_json::<serde_json::Value>().map_err(|e| {
        AppError::Transient(format!("failed to parse Companies House JSON: {e}"))
    })
}

// Tiny base64 (the base64 crate would be cleaner; keep dependencies minimal).
fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((bytes.len() + 2) / 3) * 4);
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | (bytes[i + 2] as u32);
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
        out.push(TABLE[(n & 0x3F) as usize] as char);
        i += 3;
    }
    let remaining = bytes.len() - i;
    if remaining > 0 {
        let mut buf = [0u8; 3];
        buf[..remaining].copy_from_slice(&bytes[i..]);
        let n = ((buf[0] as u32) << 16) | ((buf[1] as u32) << 8) | (buf[2] as u32);
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        if remaining == 2 {
            out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
            out.push('=');
        } else {
            out.push('=');
            out.push('=');
        }
    }
    out
}

fn validate_crn(crn: &str) -> Result<String, AppError> {
    let trimmed = crn.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput("CRN cannot be empty".into()));
    }
    let upper = trimmed.to_ascii_uppercase();
    if !upper
        .chars()
        .all(|c| c.is_ascii_alphanumeric())
    {
        return Err(AppError::InvalidInput(format!(
            "CRN '{crn}' has invalid characters — expect alphanumeric only"
        )));
    }
    // CH CRNs are typically 8 chars (digits or 2-letter prefix + 6 digits).
    if upper.len() < 6 || upper.len() > 8 {
        return Err(AppError::InvalidInput(format!(
            "CRN '{crn}' has unusual length ({}) — expect 6-8 chars",
            upper.len()
        )));
    }
    // Pad numeric-only short CRNs to 8 (legacy IDs sometimes lack leading zeros).
    if upper.chars().all(|c| c.is_ascii_digit()) && upper.len() < 8 {
        return Ok(format!("{:0>8}", upper));
    }
    Ok(upper)
}

pub fn lookup(
    ctx: Ctx,
    crn: &str,
    officers: bool,
    psc: bool,
    filings: bool,
) -> Result<(), AppError> {
    let crn = validate_crn(crn)?;
    let cfg = config::load().unwrap_or_default();
    let env_key = std::env::var("UKBIZ_COMPANIES_HOUSE_API_KEY").unwrap_or_default();
    let api_key = if !env_key.is_empty() {
        env_key
    } else {
        cfg.companies_house.api_key.clone()
    };

    let agent = agent();

    let profile = ch_get(&agent, &api_key, &format!("/company/{crn}"))?;

    let officers_json = if officers {
        Some(ch_get(
            &agent,
            &api_key,
            &format!("/company/{crn}/officers"),
        )?)
    } else {
        None
    };

    let psc_json = if psc {
        Some(ch_get(
            &agent,
            &api_key,
            &format!("/company/{crn}/persons-with-significant-control"),
        )?)
    } else {
        None
    };

    let filings_json = if filings {
        Some(ch_get(
            &agent,
            &api_key,
            &format!("/company/{crn}/filing-history?items_per_page=35"),
        )?)
    } else {
        None
    };

    let out = CompanyOutput {
        crn: crn.clone(),
        profile,
        officers: officers_json,
        psc: psc_json,
        filing_history: filings_json,
        advisory: "Companies House data is the public register snapshot. The company's own register of members is the authoritative ownership record — verify with the company before relying on cap-table figures.",
    };

    output::print_success_or(ctx, &out, |o| {
        use comfy_table::Table;
        use owo_colors::OwoColorize;
        let p = &o.profile;
        let name = p.get("company_name").and_then(|v| v.as_str()).unwrap_or("?");
        let status = p.get("company_status").and_then(|v| v.as_str()).unwrap_or("?");
        let inc_date = p
            .get("date_of_creation")
            .and_then(|v| v.as_str())
            .unwrap_or("?");
        println!(
            "{} ({})\n  status: {} | incorporated: {}",
            name.bold(),
            o.crn,
            status,
            inc_date
        );
        if let Some(addr) = p.get("registered_office_address") {
            let line = format!(
                "{}, {}, {}",
                addr.get("address_line_1").and_then(|v| v.as_str()).unwrap_or(""),
                addr.get("locality").and_then(|v| v.as_str()).unwrap_or(""),
                addr.get("postal_code").and_then(|v| v.as_str()).unwrap_or(""),
            );
            println!("  registered office: {line}");
        }
        if let Some(sics) = p.get("sic_codes").and_then(|v| v.as_array()) {
            let sic_str: Vec<String> = sics
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect();
            if !sic_str.is_empty() {
                println!("  SIC codes: {}", sic_str.join(", "));
            }
        }
        if let Some(officers) = &o.officers {
            if let Some(items) = officers.get("items").and_then(|v| v.as_array()) {
                let active: Vec<&serde_json::Value> = items
                    .iter()
                    .filter(|i| i.get("resigned_on").is_none())
                    .collect();
                println!("\n{} ({} active)", "Officers".bold(), active.len());
                let mut table = Table::new();
                table.set_header(vec!["name", "role", "appointed"]);
                for it in active {
                    table.add_row(vec![
                        it.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        it.get("officer_role").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        it.get("appointed_on").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    ]);
                }
                println!("{table}");
            }
        }
        if let Some(psc) = &o.psc {
            if let Some(items) = psc.get("items").and_then(|v| v.as_array()) {
                println!("\n{} ({})", "Persons with significant control".bold(), items.len());
                for it in items {
                    let name = it
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("(corporate/trust)");
                    let nature = it
                        .get("natures_of_control")
                        .and_then(|v| v.as_array())
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        })
                        .unwrap_or_default();
                    println!("  - {name}: {nature}");
                }
            }
        }
        if let Some(fh) = &o.filing_history {
            if let Some(items) = fh.get("items").and_then(|v| v.as_array()) {
                println!("\n{} ({} latest)", "Filing history".bold(), items.len());
                for it in items.iter().take(10) {
                    println!(
                        "  {} {} {}",
                        it.get("date").and_then(|v| v.as_str()).unwrap_or(""),
                        it.get("type").and_then(|v| v.as_str()).unwrap_or(""),
                        it.get("description").and_then(|v| v.as_str()).unwrap_or(""),
                    );
                }
            }
        }
        println!("\n{}", o.advisory.dimmed());
    });

    Ok(())
}
