//! Machine-readable capability manifest for ukbiz.
//!
//! agent-info is the bootstrapping endpoint: an agent calls it once and
//! learns every command, flag, exit code, envelope shape, topic, and
//! data-freshness signal.

use crate::topics;

pub fn run() {
    let name = env!("CARGO_PKG_NAME");
    let config_path = crate::config::config_path();

    let topic_summaries = topics::list_topic_summaries();
    let topic_slugs = topics::list_slugs();

    let info = serde_json::json!({
        "name": name,
        "version": env!("CARGO_PKG_VERSION"),
        "description": env!("CARGO_PKG_DESCRIPTION"),
        "purpose": "Structured guidance for AI agents helping UK startups and consultants reason about SEIS, EIS, R&D relief, EMI, share issues, Companies House, and related matters. Returns checklists, thresholds, timelines, traps, citations, and freshness queries — does NOT file anything.",
        "advisory": "ukbiz output is structured guidance, not professional advice. Always cross-check with HMRC, Companies House, and a qualified adviser before acting.",
        "topics": {
            "available": topic_slugs,
            "summaries": topic_summaries,
        },
        "commands": {
            "topics": {
                "description": "List all guidance topics",
                "aliases": ["ls"],
                "args": [],
                "options": []
            },
            "guide": {
                "description": "Get full structured guidance for one topic (headlines, summary, decision advice)",
                "args": [
                    { "name": "topic", "kind": "positional", "type": "string", "required": true, "description": "Topic slug (see `ukbiz topics`)" }
                ],
                "options": []
            },
            "checklist": {
                "description": "Extract checklist sections for a topic",
                "args": [
                    { "name": "topic", "kind": "positional", "type": "string", "required": true }
                ],
                "options": [
                    { "name": "--section", "type": "string", "required": false, "description": "Filter to one checklist section (substring match)" }
                ]
            },
            "timeline": {
                "description": "Compute key dates from an anchor date for a topic's timeline rule",
                "args": [],
                "options": [
                    { "name": "--topic", "type": "string", "required": true },
                    { "name": "--anchor", "type": "string", "required": true, "description": "Anchor date in YYYY-MM-DD" },
                    { "name": "--trigger", "type": "string", "required": false, "description": "Which timeline rule to use (matches the trigger field)" }
                ]
            },
            "thresholds": {
                "description": "Show numeric thresholds and rules across topics",
                "args": [],
                "options": [
                    { "name": "--topic", "type": "string", "required": false },
                    { "name": "--key", "type": "string", "required": false, "description": "Filter to threshold keys matching this substring" }
                ]
            },
            "citations": {
                "description": "Show authoritative URLs (mostly GOV.UK) for one or all topics",
                "args": [],
                "options": [
                    { "name": "--topic", "type": "string", "required": false }
                ]
            },
            "traps": {
                "description": "Show common mistakes to avoid for a topic",
                "args": [
                    { "name": "topic", "kind": "positional", "type": "string", "required": true }
                ],
                "options": []
            },
            "questions": {
                "description": "Show structured questions to put to the user/founder before recommending a course of action",
                "args": [
                    { "name": "topic", "kind": "positional", "type": "string", "required": true }
                ],
                "options": [
                    { "name": "--section", "type": "string", "required": false }
                ]
            },
            "freshness": {
                "description": "Show suggested search queries to verify rules/thresholds are current. With --run-search, invokes the `search` CLI.",
                "args": [
                    { "name": "topic", "kind": "positional", "type": "string", "required": false }
                ],
                "options": [
                    { "name": "--run-search", "type": "bool", "default": false, "description": "If `search` is on PATH, run the queries and include results inline" }
                ]
            },
            "source check": {
                "description": "Fetch each citation URL via GOV.UK Content API (or HTTP Last-Modified) and flag pages that have been updated since the topic's last_reviewed date. Use this BEFORE giving advice on a topic.",
                "aliases": [],
                "args": [],
                "options": [
                    { "name": "--topic", "type": "string", "required": false }
                ]
            },
            "rules": {
                "description": "List the machine-evaluable rules per topic (id, field, op, value, cite_url, severity). Foundation for `assess` (v0.3).",
                "args": [],
                "options": [
                    { "name": "--topic", "type": "string", "required": false },
                    { "name": "--severity", "type": "string", "required": false, "values": ["blocking", "warning", "info"] }
                ]
            },
            "profile template": {
                "description": "Emit a starter company.toml — the agent's persistent structured memory of the company, shareholders, rounds, and option grants",
                "args": [],
                "options": [
                    { "name": "--out", "type": "string", "required": false, "description": "Write template to this path (otherwise stdout)" }
                ]
            },
            "profile validate": {
                "description": "Schema-check a company.toml and surface freshness warnings",
                "args": [
                    { "name": "path", "kind": "positional", "type": "string", "required": true }
                ],
                "options": []
            },
            "profile merge-ch": {
                "description": "Merge Companies House public-data fields (profile, officers, PSCs) into a company.toml",
                "args": [
                    { "name": "path", "kind": "positional", "type": "string", "required": true }
                ],
                "options": [
                    { "name": "--crn", "type": "string", "required": true }
                ]
            },
            "companies-house lookup": {
                "description": "Look up a UK company by CRN — profile, officers, PSCs, optional filing history",
                "aliases": ["ch lookup"],
                "args": [
                    { "name": "crn", "kind": "positional", "type": "string", "required": true, "description": "Companies House registration number (e.g. 17197059)" }
                ],
                "options": [
                    { "name": "--officers", "type": "bool", "default": true },
                    { "name": "--psc", "type": "bool", "default": true },
                    { "name": "--filings", "type": "bool", "default": false }
                ],
                "auth": "REQUIRED: free Companies House public-data API key via UKBIZ_COMPANIES_HOUSE_API_KEY or [companies_house] api_key in config.toml. Register at https://developer.company-information.service.gov.uk/ — free, no rate-limit issues for individual users."
            },
            "doctor": {
                "description": "Check ukbiz environment: data integrity, optional CLIs, network, API keys",
                "args": [],
                "options": []
            },
            "agent-info": {
                "description": "This manifest",
                "aliases": ["info"],
                "args": [],
                "options": []
            },
            "skill install": { "description": "Install SKILL.md to ~/.claude/skills/, ~/.codex/skills/, ~/.gemini/skills/", "args": [], "options": [] },
            "skill status": { "description": "Check skill installation status across platforms", "args": [], "options": [] },
            "config show": { "description": "Display effective merged configuration", "args": [], "options": [] },
            "config path": { "description": "Show configuration file path", "args": [], "options": [] },
            "update": {
                "description": "Distribution-aware update check/apply",
                "args": [],
                "options": [
                    { "name": "--check", "type": "bool", "default": false }
                ]
            }
        },
        "global_flags": {
            "--json": { "type": "bool", "default": false, "description": "Force JSON output (auto-enabled when piped)" },
            "--quiet": { "type": "bool", "default": false, "description": "Suppress informational output" }
        },
        "exit_codes": {
            "0": "Success",
            "1": "Transient error (IO, network) — retry",
            "2": "Config error — fix setup",
            "3": "Bad input — fix arguments",
            "4": "Rate limited — wait and retry"
        },
        "envelope": {
            "version": "1",
            "success": "{ version, status, data }",
            "error": "{ version, status, error: { code, message, suggestion } }"
        },
        "config": {
            "path": config_path.display().to_string(),
            "env_prefix": format!("{}_", name.to_uppercase()),
            "keys": {
                "UKBIZ_COMPANIES_HOUSE_API_KEY": "Optional Companies House public-data API key"
            }
        },
        "auto_json_when_piped": true,
        "data_freshness": {
            "philosophy": "ukbiz embeds knowledge with a `last_reviewed` date and `version` per topic. UK rules shift with budgets and Finance Acts. The CLI offers two freshness mechanisms: `source check` (deterministic — compares each citation URL's public_updated_at against last_reviewed) and `freshness <topic> [--run-search]` (search-engine-driven sanity checks).",
            "verification_protocol": [
                "1. Read the `last_reviewed` and `version` fields in the topic.",
                "2. Run `ukbiz source check --topic <slug>` to detect any GOV.UK pages updated since last_reviewed.",
                "3. If any drift, fetch the page and re-confirm the rule before advising.",
                "4. Optional: `ukbiz freshness <topic> --run-search` to cross-check via the `search` CLI.",
                "5. For anything material, link to the GOV.UK citation and have a human verify."
            ]
        },
        "company_profile": {
            "philosophy": "Each company should have a persistent company.toml that the agent treats as memory. Generated via `profile template`, populated with public data via `profile merge-ch`, and edited by hand for facts CH does not expose (cap-table %, gross assets, FTE, prior funding).",
            "lifecycle": [
                "1. `ukbiz profile template --out company.toml` (one-time)",
                "2. `ukbiz profile merge-ch company.toml --crn <CRN>` (refresh CH fields anytime)",
                "3. Edit the file by hand for the cap table and private financials.",
                "4. `ukbiz profile validate company.toml` (run before relying on it)",
                "5. (Future v0.3) `ukbiz assess <topic> --company company.toml` to evaluate rules deterministically."
            ]
        }
    });
    println!("{}", serde_json::to_string_pretty(&info).unwrap());
}
