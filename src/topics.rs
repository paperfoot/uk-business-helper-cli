//! Embedded topic data: SEIS, EIS, R&D relief, EMI, etc.
//!
//! Each topic is a TOML file under data/topics/, baked into the binary via
//! include_str! so ukbiz works fully offline. The agent reads structured
//! guidance — headlines, checklists, timelines, traps, citations, freshness
//! queries — and reasons over it.

use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Topic {
    pub slug: String,
    pub title: String,
    pub last_reviewed: String,
    pub summary: String,
    #[serde(default)]
    pub when_to_use: String,
    #[serde(default)]
    pub headlines: Vec<String>,
    #[serde(default, rename = "citation")]
    pub citations: Vec<Citation>,
    #[serde(default, rename = "threshold")]
    pub thresholds: Vec<Threshold>,
    #[serde(default, rename = "checklist")]
    pub checklists: Vec<Checklist>,
    #[serde(default, rename = "trap")]
    pub traps: Vec<Trap>,
    #[serde(default, rename = "timeline_rule")]
    pub timeline_rules: Vec<TimelineRule>,
    #[serde(default, rename = "question_set")]
    pub question_sets: Vec<QuestionSet>,
    #[serde(default, rename = "freshness_query")]
    pub freshness_queries: Vec<FreshnessQuery>,
    #[serde(default)]
    pub decision_advice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Citation {
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub publisher: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Threshold {
    pub key: String,
    pub value: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub authority: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checklist {
    pub section: String,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trap {
    pub trap: String,
    #[serde(default)]
    pub why: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineRule {
    pub trigger: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub events: Vec<TimelineEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimelineEvent {
    #[serde(default)]
    pub offset_days: Option<i64>,
    #[serde(default)]
    pub offset_months: Option<i64>,
    #[serde(default)]
    pub offset_years: Option<i64>,
    pub label: String,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionSet {
    pub section: String,
    pub questions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreshnessQuery {
    pub query: String,
    #[serde(default)]
    pub verify: String,
}

// ── Embedded topic data ────────────────────────────────────────────────────

struct EmbeddedTopic {
    slug: &'static str,
    #[allow(dead_code)]
    title: &'static str,
    toml: &'static str,
}

const EMBEDDED: &[EmbeddedTopic] = &[
    EmbeddedTopic {
        slug: "seis",
        title: "Seed Enterprise Investment Scheme (SEIS)",
        toml: include_str!("../data/topics/seis.toml"),
    },
    EmbeddedTopic {
        slug: "eis",
        title: "Enterprise Investment Scheme (EIS)",
        toml: include_str!("../data/topics/eis.toml"),
    },
    EmbeddedTopic {
        slug: "rd-tax-relief",
        title: "R&D Tax Relief (merged RDEC + ERIS)",
        toml: include_str!("../data/topics/rd-tax-relief.toml"),
    },
    EmbeddedTopic {
        slug: "emi",
        title: "Enterprise Management Incentives (EMI) share options",
        toml: include_str!("../data/topics/emi.toml"),
    },
    EmbeddedTopic {
        slug: "patent-box",
        title: "Patent Box — 10% Corporation Tax on patent profits",
        toml: include_str!("../data/topics/patent-box.toml"),
    },
    EmbeddedTopic {
        slug: "advance-assurance",
        title: "HMRC Venture Capital Schemes Advance Assurance",
        toml: include_str!("../data/topics/advance-assurance.toml"),
    },
    EmbeddedTopic {
        slug: "share-issue",
        title: "Issuing shares — Companies Act paperwork",
        toml: include_str!("../data/topics/share-issue.toml"),
    },
    EmbeddedTopic {
        slug: "compliance-statements",
        title: "SEIS1 / EIS1 compliance and SEIS3 / EIS3 certificates",
        toml: include_str!("../data/topics/compliance-statements.toml"),
    },
    EmbeddedTopic {
        slug: "companies-house-basics",
        title: "Companies House — incorporation, filings, PSC, directors",
        toml: include_str!("../data/topics/companies-house-basics.toml"),
    },
    EmbeddedTopic {
        slug: "utr-corp-tax",
        title: "Corporation Tax UTR and HMRC registration",
        toml: include_str!("../data/topics/utr-corp-tax.toml"),
    },
    EmbeddedTopic {
        slug: "fundraising",
        title: "UK startup fundraising — instruments, sequencing, paperwork",
        toml: include_str!("../data/topics/fundraising.toml"),
    },
];

// ── API ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct TopicSummary {
    pub slug: String,
    pub title: String,
    pub last_reviewed: String,
    pub summary: String,
}

pub fn list_topic_summaries() -> Vec<TopicSummary> {
    EMBEDDED
        .iter()
        .filter_map(|e| {
            load_topic(e.slug).ok().map(|t| TopicSummary {
                slug: t.slug,
                title: t.title,
                last_reviewed: t.last_reviewed,
                summary: t.summary,
            })
        })
        .collect()
}

pub fn list_slugs() -> Vec<&'static str> {
    EMBEDDED.iter().map(|e| e.slug).collect()
}

pub fn load_topic(slug: &str) -> Result<Topic, AppError> {
    let entry = EMBEDDED.iter().find(|e| e.slug == slug).ok_or_else(|| {
        let available = list_slugs().join(", ");
        AppError::InvalidInput(format!(
            "unknown topic '{slug}'. Available: {available}"
        ))
    })?;
    toml::from_str::<Topic>(entry.toml).map_err(|e| {
        AppError::Config(format!(
            "failed to parse embedded topic '{slug}': {e}"
        ))
    })
}

pub fn load_all_topics() -> Result<Vec<Topic>, AppError> {
    EMBEDDED.iter().map(|e| load_topic(e.slug)).collect()
}
