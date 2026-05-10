use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "ukbiz",
    version,
    about = "Agent-friendly guidance CLI for UK startup matters: SEIS, EIS, R&D relief, EMI, share issues, Companies House",
    long_about = "ukbiz is a self-contained guidance CLI for AI agents helping UK startups and consultants. \
It does NOT file anything with HMRC or Companies House — it returns structured guidance, checklists, \
timelines, traps, and citations that an agent can reason over.\n\n\
Knowledge is embedded in the binary with a 'last_reviewed' date per topic. Use `ukbiz freshness` \
to see suggested searches that verify thresholds and rules are current. If `search` is on PATH, \
ukbiz can run those searches for you.\n\n\
This is structured guidance, not professional advice. Always cross-check with HMRC, Companies House, \
and a qualified adviser before acting.",
    after_long_help = "Tips:\n\
  - Run `ukbiz topics` to see all available guidance topics.\n\
  - `ukbiz guide <topic>` returns the full structured guidance for one topic.\n\
  - Use `--json` (or pipe) to get machine-readable output; the binary auto-detects.\n\
  - Pair with the `search` CLI to verify currency: `ukbiz freshness seis --run-search`.\n\
  - Companies House lookups are free and unauthenticated up to 600 req / 5 min.\n\n\
Examples:\n\
  ukbiz topics\n\
  ukbiz guide seis\n\
  ukbiz checklist seis --section 'Eligibility — company'\n\
  ukbiz timeline --topic seis --anchor 2026-06-01 --trigger share_issue\n\
  ukbiz thresholds --topic seis\n\
  ukbiz traps eis\n\
  ukbiz questions seis\n\
  ukbiz freshness seis\n\
  ukbiz companies-house lookup 17197059\n\
  ukbiz doctor\n\
  ukbiz agent-info"
)]
pub struct Cli {
    /// Force JSON output even in a terminal
    #[arg(long, global = true)]
    pub json: bool,

    /// Suppress informational human output
    #[arg(long, global = true)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List all guidance topics
    #[command(visible_alias = "ls")]
    Topics,

    /// Get full structured guidance for one topic
    Guide {
        /// Topic slug, e.g. seis, eis, rd-tax-relief
        topic: String,
    },

    /// Extract just the checklists for a topic
    Checklist {
        /// Topic slug
        topic: String,
        /// Filter to one section (substring match)
        #[arg(long)]
        section: Option<String>,
    },

    /// Compute key dates from an anchor date for a topic's timeline rule
    Timeline {
        /// Topic slug
        #[arg(long)]
        topic: String,
        /// Anchor date in ISO format (YYYY-MM-DD)
        #[arg(long)]
        anchor: String,
        /// Which timeline rule to use (matches the trigger field). If omitted, uses the first.
        #[arg(long)]
        trigger: Option<String>,
    },

    /// Show numeric thresholds and rules
    Thresholds {
        /// Filter to one topic. If omitted, returns thresholds across all topics.
        #[arg(long)]
        topic: Option<String>,
        /// Filter to one threshold key (substring match)
        #[arg(long)]
        key: Option<String>,
    },

    /// Show citations / authoritative URLs
    Citations {
        /// Filter to one topic. If omitted, returns citations across all topics.
        #[arg(long)]
        topic: Option<String>,
    },

    /// Show common traps to avoid
    Traps {
        /// Topic slug
        topic: String,
    },

    /// Show structured question sets — what to ask the user before acting
    Questions {
        /// Topic slug
        topic: String,
        /// Filter to one section (substring match)
        #[arg(long)]
        section: Option<String>,
    },

    /// Show freshness queries — what to search to verify rules are current
    Freshness {
        /// Topic slug. If omitted, returns freshness queries across all topics.
        topic: Option<String>,
        /// If `search` CLI is on PATH, run the queries and include first results
        #[arg(long)]
        run_search: bool,
    },

    /// Source check — fetch GOV.UK Content API for each citation and flag drift
    #[command(name = "source")]
    Source {
        #[command(subcommand)]
        action: SourceAction,
    },

    /// List the machine-evaluable rules per topic
    Rules {
        /// Filter to one topic
        #[arg(long)]
        topic: Option<String>,
        /// Filter by severity (blocking | warning | info)
        #[arg(long)]
        severity: Option<String>,
    },

    /// Manage a persistent company.toml profile (the agent's structured memory)
    Profile {
        #[command(subcommand)]
        action: ProfileAction,
    },

    /// Companies House public-data API operations
    #[command(name = "companies-house", visible_alias = "ch")]
    CompaniesHouse {
        #[command(subcommand)]
        action: CompaniesHouseAction,
    },

    /// Check ukbiz's environment: data integrity, optional CLIs, network
    Doctor,

    /// Machine-readable capability manifest
    #[command(visible_alias = "info")]
    AgentInfo,

    /// Manage skill file installation across agent platforms
    Skill {
        #[command(subcommand)]
        action: SkillAction,
    },

    /// Show or locate the configuration file
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Distribution-aware update check/apply
    Update {
        /// Check only, don't install
        #[arg(long)]
        check: bool,
    },

    /// Hidden: deterministic exit-code trigger for contract tests
    #[command(hide = true)]
    Contract {
        /// Exit code to trigger (0-4)
        code: i32,
    },
}

#[derive(Subcommand)]
pub enum SourceAction {
    /// Check each citation URL against its source-of-truth and flag drift
    Check {
        /// Filter to one topic
        #[arg(long)]
        topic: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum ProfileAction {
    /// Emit a starter company.toml. With --out <path>, write it to that file.
    Template {
        /// Optional path to write the template to (otherwise stdout)
        #[arg(long)]
        out: Option<String>,
    },
    /// Schema-check a profile and surface freshness warnings
    Validate {
        /// Path to company.toml
        path: String,
    },
    /// Merge Companies House public-data fields into a profile
    #[command(name = "merge-ch")]
    MergeCh {
        /// Path to company.toml
        path: String,
        /// Companies House CRN to merge from
        #[arg(long)]
        crn: String,
    },
}

#[derive(Subcommand)]
pub enum CompaniesHouseAction {
    /// Look up a company by CRN (number) — returns headline data, officers, PSCs, filings
    Lookup {
        /// 8-character Companies House CRN (e.g. 17197059)
        crn: String,
        /// Include officer list
        #[arg(long, default_value_t = true)]
        officers: bool,
        /// Include persons-with-significant-control list
        #[arg(long, default_value_t = true)]
        psc: bool,
        /// Include filing history (last 35)
        #[arg(long, default_value_t = false)]
        filings: bool,
    },
}

#[derive(Subcommand)]
pub enum SkillAction {
    /// Write skill file to all detected agent platforms
    Install,
    /// Check which platforms have the skill installed
    Status,
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Display effective merged configuration
    Show,
    /// Print configuration file path
    Path,
}
