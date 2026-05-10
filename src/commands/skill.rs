use serde::Serialize;
use std::path::PathBuf;

use crate::error::AppError;
use crate::output::{self, Ctx};

fn skill_content() -> String {
    let name = env!("CARGO_PKG_NAME");
    format!(
        r#"---
name: {name}
description: >
  Structured guidance for UK startup and consulting matters: SEIS, EIS,
  R&D tax relief (merged RDEC + ERIS), EMI options, Patent Box, advance
  assurance, share issues, SEIS1/EIS1 compliance, Corporation Tax UTR,
  and Companies House lookups. Use whenever the user asks about UK
  early-stage company tax reliefs, fundraising paperwork, share
  certificates, HMRC venture capital schemes, or Companies House data.
  Always returns structured guidance — never files anything with HMRC
  or Companies House. Run `{name} agent-info` for the full manifest.
---

# {name} — UK startup advisory CLI for AI agents

`{name}` is a self-contained guidance CLI. It returns structured
checklists, thresholds, timelines, traps, citations, and freshness
queries — the agent reasons over them and advises the user. The CLI
itself does NOT file or apply for anything.

## Fast path

```bash
{name} agent-info                              # full capability manifest
{name} topics                                  # list available topics
{name} guide seis                              # full SEIS guidance
{name} thresholds --topic seis                 # numeric limits with citations
{name} timeline --topic seis --anchor 2026-06-01  # date math
{name} traps eis                               # common mistakes
{name} questions seis                          # what to ask the founder

# Deterministic freshness (preferred):
{name} source check --topic seis               # GOV.UK Content API drift
# Search-engine sanity check (fallback):
{name} freshness seis --run-search

# Machine-evaluable rules:
{name} rules --topic seis                      # rule schema for v0.3 `assess`

# Persistent company memory:
{name} profile template --out company.toml
{name} profile merge-ch company.toml --crn 17197059
{name} profile validate company.toml

{name} companies-house lookup 17197059
{name} doctor                                  # environment check
```

## Topics covered

- `seis` — Seed Enterprise Investment Scheme
- `eis` — Enterprise Investment Scheme
- `rd-tax-relief` — merged RDEC + ERIS (post 1 Apr 2024)
- `emi` — Enterprise Management Incentives share options
- `patent-box` — 10% CT on patent profits
- `advance-assurance` — HMRC pre-investment confirmation
- `share-issue` — Companies Act paperwork (SH01, certificates, PSC)
- `compliance-statements` — SEIS1/EIS1 + SEIS3/EIS3 certificates
- `companies-house-basics` — confirmation statement, accounts, PSC
- `utr-corp-tax` — Corporation Tax UTR, CT600, payment timing
- `fundraising` — UK fundraising instruments, sequencing, term sheets

## How to consult this CLI as an agent

1. **Load guidance first**. `{name} guide <topic>` for headlines + summary
   + decision advice. The `headlines` are the non-negotiable rules.
2. **Pre-flight freshness**. Before quoting any threshold, run
   `{name} source check --topic <slug>`. This hits the GOV.UK Content
   API and tells you if any cited page has been updated since the
   topic's `last_reviewed` date. If something drifted, re-read it.
3. **Persistent company memory**. For any company you'll work with
   across sessions, agree on a `company.toml` location. Use:
   `{name} profile template --out company.toml`,
   `{name} profile merge-ch company.toml --crn <CRN>`,
   then edit by hand for cap-table %, gross assets, FTE, prior funding.
4. **Interview using structured questions**. `{name} questions <topic>`.
   Don't assume facts.
5. **Compute deadlines**. `{name} timeline --topic <t> --anchor <date>`
   from share-issue or accounting-period-end.
6. **Reason over rules**. `{name} rules --topic <t>` returns the
   machine-evaluable predicates with stable IDs and citation URLs.
   `{name} assess` is v0.3 — until then, evaluate the rules yourself
   against the company's `company.toml`.
7. **Warn on traps**. `{name} traps <topic>` before any irreversible
   action (issuing shares, signing investor docs, filing with HMRC).
8. **Verify with Companies House**. `{name} companies-house lookup
   <crn>` for status, officers, PSCs, SIC codes, filings.

## Output format

- Pipe to `jq` for JSON (auto-detected when stdout is not a TTY).
- TTY mode prints colored tables for human readability.
- Every response includes an `advisory` field reminding the consumer
  this is structured guidance, not professional advice.

## Knowledge freshness

Each topic has a `last_reviewed` date. UK tax rules change with
budgets and Finance Acts. The agent should:

- Note the `last_reviewed` date in any answer that relies on a
  specific threshold.
- Run `{name} freshness <topic>` and follow up with the `search`
  CLI when the answer turns on a number, deadline, or eligibility
  rule.
- Defer to GOV.UK citations (linked in every output) for anything
  material.

## Standard cmds

- `{name} agent-info` — capability manifest
- `{name} doctor` — environment diagnostics
- `{name} skill install` — write this SKILL.md to all detected
  agent platforms (Claude Code, Codex, Gemini)
- `{name} skill status` — check installation
- `{name} config path` — print config file path
- `{name} update --check` — check for newer release

## Optional configuration

- `UKBIZ_COMPANIES_HOUSE_API_KEY` — optional, raises Companies House
  rate limits. Free at https://developer.company-information.service.gov.uk/
"#
    )
}

struct SkillTarget {
    name: &'static str,
    path: PathBuf,
}

fn home() -> PathBuf {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

fn skill_targets() -> Vec<SkillTarget> {
    let h = home();
    let app = env!("CARGO_PKG_NAME");
    vec![
        SkillTarget {
            name: "Claude Code",
            path: h.join(format!(".claude/skills/{app}")),
        },
        SkillTarget {
            name: "Codex CLI",
            path: h.join(format!(".codex/skills/{app}")),
        },
        SkillTarget {
            name: "Gemini CLI",
            path: h.join(format!(".gemini/skills/{app}")),
        },
    ]
}

#[derive(Serialize)]
struct InstallResult {
    platform: String,
    path: String,
    status: String,
}

pub fn install(ctx: Ctx) -> Result<(), AppError> {
    let content = skill_content();
    let mut results: Vec<InstallResult> = Vec::new();

    for target in &skill_targets() {
        let skill_path = target.path.join("SKILL.md");

        if skill_path.exists() && std::fs::read_to_string(&skill_path).is_ok_and(|c| c == content) {
            results.push(InstallResult {
                platform: target.name.into(),
                path: skill_path.display().to_string(),
                status: "already_current".into(),
            });
            continue;
        }

        std::fs::create_dir_all(&target.path)?;
        std::fs::write(&skill_path, &content)?;
        results.push(InstallResult {
            platform: target.name.into(),
            path: skill_path.display().to_string(),
            status: "installed".into(),
        });
    }

    output::print_success_or(ctx, &results, |r| {
        use owo_colors::OwoColorize;
        for item in r {
            let marker = if item.status == "installed" { "+" } else { "=" };
            println!(
                " {} {} -> {}",
                marker.green(),
                item.platform.bold(),
                item.path.dimmed()
            );
        }
    });

    Ok(())
}

#[derive(Serialize)]
struct SkillStatus {
    platform: String,
    installed: bool,
    current: bool,
}

pub fn status(ctx: Ctx) -> Result<(), AppError> {
    let content = skill_content();
    let mut results: Vec<SkillStatus> = Vec::new();

    for target in &skill_targets() {
        let skill_path = target.path.join("SKILL.md");
        let (installed, current) = if skill_path.exists() {
            let current = std::fs::read_to_string(&skill_path).is_ok_and(|c| c == content);
            (true, current)
        } else {
            (false, false)
        };
        results.push(SkillStatus {
            platform: target.name.into(),
            installed,
            current,
        });
    }

    output::print_success_or(ctx, &results, |r| {
        use comfy_table::Table;
        use owo_colors::OwoColorize;
        let mut table = Table::new();
        table.set_header(vec!["Platform", "Installed", "Current"]);
        for item in r {
            table.add_row(vec![
                item.platform.clone(),
                if item.installed {
                    "Yes".green().to_string()
                } else {
                    "No".red().to_string()
                },
                if item.current {
                    "Yes".green().to_string()
                } else {
                    "No".dimmed().to_string()
                },
            ]);
        }
        println!("{table}");
    });

    Ok(())
}
