//! Persistent company profile — the agent's structured memory of a company.
//!
//! `profile template`        emit a starter company.toml
//! `profile validate <path>` schema check + freshness warnings
//! `profile merge-ch <path> --crn N`  fill public-data fields from Companies House

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::config;
use crate::error::AppError;
use crate::output::{self, Ctx};

const PROFILE_SCHEMA_VERSION: &str = "1.0.0";

// ── Schema ──────────────────────────────────────────────────────────────────

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CompanyProfile {
    pub schema_version: Option<String>,
    pub generated_at: Option<String>,
    pub last_synced_companies_house: Option<String>,
    pub company: Option<Company>,
    #[serde(default, rename = "shareholder")]
    pub shareholders: Vec<Shareholder>,
    #[serde(default, rename = "round")]
    pub rounds: Vec<Round>,
    #[serde(default, rename = "option_grant")]
    pub option_grants: Vec<OptionGrant>,
    #[serde(default)]
    pub notes: Option<Notes>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Company {
    pub crn: Option<String>,
    pub name: Option<String>,
    pub status: Option<String>,
    pub incorporated_on: Option<String>,
    pub registered_office: Option<String>,
    pub sic_codes: Option<Vec<String>>,
    pub uk_establishment: Option<bool>,
    pub unquoted: Option<bool>,
    pub trade_age_months: Option<u32>,
    pub first_commercial_sale_date: Option<String>,
    pub years_since_first_sale: Option<f64>,
    pub gross_assets_gbp: Option<u64>,
    pub fte_employees: Option<u32>,
    pub rd_intensity_pct: Option<f64>,
    pub is_loss_making_for_tax: Option<bool>,
    pub claims_eris: Option<bool>,
    pub prior_seis_raised_gbp: Option<u64>,
    pub prior_eis_raised_gbp: Option<u64>,
    pub prior_vct_raised_gbp: Option<u64>,
    pub lifetime_eis_raised_gbp: Option<u64>,
    pub intends_seis: Option<bool>,
    pub intends_eis: Option<bool>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Shareholder {
    pub name: Option<String>,
    pub kind: Option<String>, // individual | corporate | trust | nominee
    pub shares_held: Option<u64>,
    pub share_class: Option<String>,
    pub percent_capital: Option<f64>,
    pub percent_voting: Option<f64>,
    pub is_director: Option<bool>,
    pub is_psc: Option<bool>,
    pub psc_natures_of_control: Option<Vec<String>>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Round {
    pub id: Option<String>,
    pub date_planned: Option<String>,
    pub scheme: Option<String>, // seis | eis | unapproved | asa
    pub amount_gbp: Option<u64>,
    pub share_class: Option<String>,
    pub share_price_gbp: Option<f64>,
    pub fully_paid_in_cash: Option<bool>,
    pub share_class_full_risk_ordinary: Option<bool>,
    pub eis_issued_before_intended_seis: Option<bool>,
    pub annual_risk_capital_used_gbp: Option<u64>,
    #[serde(default)]
    pub investors: Vec<Investor>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Investor {
    pub name: Option<String>,
    pub amount_gbp: Option<u64>,
    pub claims_income_tax_relief: Option<bool>,
    pub post_round_holding_pct: Option<f64>,
    pub is_director_or_employee: Option<bool>,
    pub channel: Option<String>, // direct | fund | platform | accelerator
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct OptionGrant {
    pub grantee: Option<String>,
    pub grant_date: Option<String>,
    pub options_count: Option<u64>,
    pub strike_gbp: Option<f64>,
    pub amv_agreed_with_hmrc: Option<bool>,
    pub notified_within_deadline: Option<bool>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Notes {
    pub free_text: Option<String>,
}

// ── Template ────────────────────────────────────────────────────────────────

const TEMPLATE: &str = r##"# ukbiz company profile — the agent's structured memory.
# Edit this file as facts become known. Run `ukbiz profile validate <path>`
# to check the schema and freshness. Run `ukbiz profile merge-ch <path> --crn N`
# to populate public Companies House fields.

schema_version = "1.0.0"
generated_at = "{generated_at}"

[company]
crn = ""                        # 8-char Companies House registration number
name = ""
status = ""                     # active | dissolved | liquidation | etc
incorporated_on = ""            # YYYY-MM-DD
registered_office = ""
sic_codes = []
uk_establishment = true
unquoted = true

# Trade & R&D
trade_age_months = 0            # since the qualifying trade started (or 0 pre-trading)
first_commercial_sale_date = "" # YYYY-MM-DD or "" if pre-revenue
years_since_first_sale = 0.0

# Financials
gross_assets_gbp = 0
fte_employees = 0
rd_intensity_pct = 0.0          # R&D spend / total relevant expenditure × 100
is_loss_making_for_tax = false
claims_eris = false

# Prior funding (cumulative)
prior_seis_raised_gbp = 0
prior_eis_raised_gbp = 0
prior_vct_raised_gbp = 0
lifetime_eis_raised_gbp = 0

# Intent
intends_seis = false
intends_eis = false

# Repeat [[shareholder]] for each row of the cap table.
# Companies House shows officers + PSCs but NOT precise shareholdings.
# Capture exact percentages from the company's register of members.
[[shareholder]]
name = ""
kind = "individual"             # individual | corporate | trust | nominee
shares_held = 0
share_class = "Ordinary"
percent_capital = 0.0
percent_voting = 0.0
is_director = false
is_psc = false
psc_natures_of_control = []

# Planned or completed funding rounds.
[[round]]
id = "round-1"
date_planned = ""               # YYYY-MM-DD
scheme = ""                     # seis | eis | unapproved | asa | none
amount_gbp = 0
share_class = "Ordinary"
share_price_gbp = 0.0
fully_paid_in_cash = true
share_class_full_risk_ordinary = true
eis_issued_before_intended_seis = false
annual_risk_capital_used_gbp = 0

# Repeat [[round.investors]] inside a round (TOML inline-table style),
# OR list each investor under its own [[round.investors]] block:
# [[round.investors]]
# name = "..."
# amount_gbp = 0
# claims_income_tax_relief = true
# post_round_holding_pct = 0.0
# is_director_or_employee = false
# channel = "direct"

# EMI option grants (optional).
# [[option_grant]]
# grantee = ""
# grant_date = ""
# options_count = 0
# strike_gbp = 0.0
# amv_agreed_with_hmrc = false
# notified_within_deadline = false

[notes]
free_text = ""
"##;

// ── Subcommand impls ────────────────────────────────────────────────────────

#[derive(Serialize)]
struct TemplateOutput {
    schema_version: &'static str,
    written_to: Option<String>,
    bytes: usize,
    advisory: &'static str,
}

pub fn template(ctx: Ctx, out_path: Option<&str>) -> Result<(), AppError> {
    let now = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();
    let body = TEMPLATE.replace("{generated_at}", &now);

    let written_to = if let Some(p) = out_path {
        let path = PathBuf::from(p);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        std::fs::write(&path, &body)?;
        Some(path.display().to_string())
    } else {
        None
    };

    let bytes = body.len();

    if out_path.is_none() {
        // Print template directly when no --out specified.
        if matches!(ctx.format, output::Format::Human) && !ctx.quiet {
            println!("{body}");
            return Ok(());
        }
    }

    let out = TemplateOutput {
        schema_version: PROFILE_SCHEMA_VERSION,
        written_to,
        bytes,
        advisory: "Edit the file, then run `ukbiz profile validate <path>` and `ukbiz profile merge-ch <path> --crn <CRN>`.",
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        if let Some(p) = &o.written_to {
            println!(" {} {}", "+".green(), p);
            println!("   {} bytes", o.bytes);
        }
        println!("\n{}", o.advisory.dimmed());
    });

    if matches!(ctx.format, output::Format::Json) && out_path.is_none() {
        // In JSON mode without an output path we still want to expose the body.
        // We already returned via print_success_or above, so nothing more here.
    }

    Ok(())
}

#[derive(Serialize)]
struct ValidateOutput {
    path: String,
    schema_version: Option<String>,
    expected_schema_version: &'static str,
    parses: bool,
    warnings: Vec<String>,
    fields_set: usize,
    fields_missing_critical: Vec<String>,
}

fn count_fields_set(p: &CompanyProfile) -> usize {
    let mut n = 0;
    if let Some(c) = &p.company {
        if c.crn.as_deref().is_some_and(|s| !s.is_empty()) {
            n += 1;
        }
        if c.name.as_deref().is_some_and(|s| !s.is_empty()) {
            n += 1;
        }
        if c.gross_assets_gbp.is_some() {
            n += 1;
        }
        if c.fte_employees.is_some() {
            n += 1;
        }
    }
    n += p.shareholders.len();
    n += p.rounds.len();
    n += p.option_grants.len();
    n
}

fn missing_critical(p: &CompanyProfile) -> Vec<String> {
    let mut out = Vec::new();
    let c = match &p.company {
        Some(c) => c,
        None => {
            out.push("[company] table missing".into());
            return out;
        }
    };
    if c.crn.as_deref().unwrap_or("").is_empty() {
        out.push("company.crn unset".into());
    }
    if c.name.as_deref().unwrap_or("").is_empty() {
        out.push("company.name unset".into());
    }
    if c.gross_assets_gbp.is_none() {
        out.push("company.gross_assets_gbp unset (required for SEIS/EIS rules)".into());
    }
    if c.fte_employees.is_none() {
        out.push("company.fte_employees unset (required for SEIS/EIS rules)".into());
    }
    if p.shareholders.is_empty() {
        out.push("no [[shareholder]] entries — cap table empty".into());
    }
    out
}

pub fn validate(ctx: Ctx, path: &str) -> Result<(), AppError> {
    let body = std::fs::read_to_string(path).map_err(|e| {
        AppError::InvalidInput(format!("cannot read profile '{path}': {e}"))
    })?;
    let profile: CompanyProfile = toml::from_str(&body).map_err(|e| {
        AppError::InvalidInput(format!("profile TOML parse error: {e}"))
    })?;

    let mut warnings: Vec<String> = Vec::new();
    let schema_version = profile.schema_version.clone();
    if schema_version.as_deref() != Some(PROFILE_SCHEMA_VERSION) {
        warnings.push(format!(
            "schema_version is {:?}, expected {PROFILE_SCHEMA_VERSION}",
            schema_version
        ));
    }
    if let Some(ts) = &profile.last_synced_companies_house {
        if let Ok(synced) = chrono::DateTime::parse_from_rfc3339(ts) {
            let age = (chrono::Utc::now() - synced.with_timezone(&chrono::Utc)).num_days();
            if age > 30 {
                warnings.push(format!(
                    "last_synced_companies_house is {age} days old — re-run `ukbiz profile merge-ch`"
                ));
            }
        }
    } else {
        warnings.push(
            "last_synced_companies_house unset — run `ukbiz profile merge-ch <path> --crn ...`"
                .into(),
        );
    }
    if let Some(generated) = &profile.generated_at {
        if let Ok(g) = chrono::DateTime::parse_from_rfc3339(generated) {
            let age = (chrono::Utc::now() - g.with_timezone(&chrono::Utc)).num_days();
            if age > 90 {
                warnings.push(format!(
                    "profile generated {age} days ago — facts may be stale"
                ));
            }
        }
    }

    let out = ValidateOutput {
        path: path.into(),
        schema_version,
        expected_schema_version: PROFILE_SCHEMA_VERSION,
        parses: true,
        warnings,
        fields_set: count_fields_set(&profile),
        fields_missing_critical: missing_critical(&profile),
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        println!(
            "{} {} | fields set: {}",
            "validate:".bold(),
            o.path,
            o.fields_set
        );
        if !o.fields_missing_critical.is_empty() {
            println!("\n{}", "Missing critical fields:".red().bold());
            for m in &o.fields_missing_critical {
                println!("  - {m}");
            }
        }
        if !o.warnings.is_empty() {
            println!("\n{}", "Warnings:".yellow().bold());
            for w in &o.warnings {
                println!("  - {w}");
            }
        }
    });
    Ok(())
}

// ── merge-ch ────────────────────────────────────────────────────────────────

fn ch_agent() -> ureq::Agent {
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

fn base64_basic_auth(api_key: &str) -> String {
    const TABLE: &[u8] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let raw = format!("{api_key}:");
    let bytes = raw.as_bytes();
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
    format!("Basic {out}")
}

fn ch_get(
    agent: &ureq::Agent,
    api_key: &str,
    path: &str,
) -> Result<serde_json::Value, AppError> {
    let url = format!("https://api.company-information.service.gov.uk{path}");
    let mut req = agent.get(&url);
    if !api_key.is_empty() {
        req = req.set("Authorization", &base64_basic_auth(api_key));
    }
    let resp = req.call().map_err(|e| match &e {
        ureq::Error::Status(429, _) => {
            AppError::RateLimited("Companies House returned 429".into())
        }
        ureq::Error::Status(401, _) => AppError::Config(
            "Companies House returned 401 — set UKBIZ_COMPANIES_HOUSE_API_KEY".into(),
        ),
        ureq::Error::Status(404, _) => AppError::InvalidInput(format!("not found: {url}")),
        _ => AppError::Transient(format!("Companies House request failed: {e}")),
    })?;
    resp.into_json::<serde_json::Value>()
        .map_err(|e| AppError::Transient(format!("CH JSON parse: {e}")))
}

#[derive(Serialize)]
struct MergeOutput {
    path: String,
    crn: String,
    fields_updated: Vec<String>,
    last_synced_companies_house: String,
    advisory: &'static str,
}

pub fn merge_ch(ctx: Ctx, profile_path: &str, crn: &str) -> Result<(), AppError> {
    let path = Path::new(profile_path);
    let body = std::fs::read_to_string(path).map_err(|e| {
        AppError::InvalidInput(format!("cannot read profile '{}': {e}", path.display()))
    })?;
    let mut profile: CompanyProfile = toml::from_str(&body).map_err(|e| {
        AppError::InvalidInput(format!("profile TOML parse error: {e}"))
    })?;

    let cfg = config::load().unwrap_or_default();
    let env_key = std::env::var("UKBIZ_COMPANIES_HOUSE_API_KEY").unwrap_or_default();
    let api_key = if !env_key.is_empty() {
        env_key
    } else {
        cfg.companies_house.api_key.clone()
    };

    let agent = ch_agent();
    let crn_norm = crn.trim().to_ascii_uppercase();
    let crn_padded = if crn_norm.chars().all(|c| c.is_ascii_digit()) && crn_norm.len() < 8 {
        format!("{crn_norm:0>8}")
    } else {
        crn_norm.clone()
    };

    let prof_json = ch_get(&agent, &api_key, &format!("/company/{crn_padded}"))?;
    let psc_json = ch_get(
        &agent,
        &api_key,
        &format!("/company/{crn_padded}/persons-with-significant-control"),
    )
    .unwrap_or(serde_json::json!({"items": []}));
    let officers_json = ch_get(
        &agent,
        &api_key,
        &format!("/company/{crn_padded}/officers"),
    )
    .unwrap_or(serde_json::json!({"items": []}));

    let mut updated: Vec<String> = Vec::new();

    let company = profile.company.get_or_insert_with(Company::default);

    let set_str = |dst: &mut Option<String>, src: Option<&str>, name: &str, list: &mut Vec<String>| {
        if let Some(v) = src {
            *dst = Some(v.to_string());
            list.push(name.into());
        }
    };

    set_str(
        &mut company.crn,
        Some(crn_padded.as_str()),
        "company.crn",
        &mut updated,
    );
    set_str(
        &mut company.name,
        prof_json.get("company_name").and_then(|v| v.as_str()),
        "company.name",
        &mut updated,
    );
    set_str(
        &mut company.status,
        prof_json.get("company_status").and_then(|v| v.as_str()),
        "company.status",
        &mut updated,
    );
    set_str(
        &mut company.incorporated_on,
        prof_json.get("date_of_creation").and_then(|v| v.as_str()),
        "company.incorporated_on",
        &mut updated,
    );

    if let Some(addr) = prof_json.get("registered_office_address") {
        let line = format!(
            "{}, {}, {}",
            addr.get("address_line_1").and_then(|v| v.as_str()).unwrap_or(""),
            addr.get("locality").and_then(|v| v.as_str()).unwrap_or(""),
            addr.get("postal_code").and_then(|v| v.as_str()).unwrap_or(""),
        );
        company.registered_office = Some(line);
        updated.push("company.registered_office".into());
    }

    if let Some(sics) = prof_json.get("sic_codes").and_then(|v| v.as_array()) {
        let codes: Vec<String> = sics
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect();
        if !codes.is_empty() {
            company.sic_codes = Some(codes);
            updated.push("company.sic_codes".into());
        }
    }

    // Update PSCs into shareholder rows. We don't override existing rows, just
    // append PSC entries we don't already have by name.
    if let Some(items) = psc_json.get("items").and_then(|v| v.as_array()) {
        for it in items {
            let name = it
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if name.is_empty() {
                continue;
            }
            let already = profile
                .shareholders
                .iter()
                .any(|s| s.name.as_deref() == Some(&name));
            if !already {
                let natures: Vec<String> = it
                    .get("natures_of_control")
                    .and_then(|v| v.as_array())
                    .map(|a| {
                        a.iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                profile.shareholders.push(Shareholder {
                    name: Some(name.clone()),
                    kind: Some(if it.get("kind").and_then(|v| v.as_str())
                        == Some("corporate-entity-person-with-significant-control")
                    {
                        "corporate".into()
                    } else {
                        "individual".into()
                    }),
                    is_psc: Some(true),
                    psc_natures_of_control: Some(natures),
                    ..Default::default()
                });
                updated.push(format!("shareholder.{name} (from PSC)"));
            }
        }
    }

    // Mark directors among existing shareholders.
    if let Some(items) = officers_json.get("items").and_then(|v| v.as_array()) {
        for it in items {
            if it.get("resigned_on").is_some() {
                continue;
            }
            let role = it.get("officer_role").and_then(|v| v.as_str()).unwrap_or("");
            if !role.contains("director") {
                continue;
            }
            let name = it.get("name").and_then(|v| v.as_str()).unwrap_or("");
            if name.is_empty() {
                continue;
            }
            for s in &mut profile.shareholders {
                if s.name.as_deref() == Some(name) {
                    s.is_director = Some(true);
                    updated.push(format!("shareholder.{name}.is_director"));
                }
            }
        }
    }

    let synced_at = Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string();
    profile.last_synced_companies_house = Some(synced_at.clone());
    profile.schema_version = Some(PROFILE_SCHEMA_VERSION.into());

    let serialised = toml::to_string_pretty(&profile).map_err(|e| {
        AppError::Config(format!("failed to serialise updated profile: {e}"))
    })?;
    std::fs::write(path, &serialised)?;

    let out = MergeOutput {
        path: path.display().to_string(),
        crn: crn_padded,
        fields_updated: updated,
        last_synced_companies_house: synced_at,
        advisory: "Merged Companies House public-data fields into the profile. Cap-table percentages are NOT in CH — capture them from the company's register of members and edit the file by hand.",
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        println!(
            " {} merged {} fields into {}",
            "+".green(),
            o.fields_updated.len(),
            o.path
        );
        for f in &o.fields_updated {
            println!("   - {f}");
        }
        println!("\n{}", o.advisory.dimmed());
    });

    Ok(())
}
