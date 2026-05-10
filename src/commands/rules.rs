//! List the machine-evaluable rules for one or all topics.

use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct RuleRow {
    topic: String,
    id: String,
    severity: String,
    field: String,
    op: String,
    value: serde_json::Value,
    unit: String,
    description: String,
    cite_url: Option<String>,
    applies_when: String,
}

#[derive(Serialize)]
struct RulesOutput {
    advisory: &'static str,
    count: usize,
    rules: Vec<RuleRow>,
}

pub fn run(
    ctx: Ctx,
    topic_filter: Option<&str>,
    severity_filter: Option<&str>,
) -> Result<(), AppError> {
    let topics_to_use = match topic_filter {
        Some(s) => vec![topics::load_topic(s)?],
        None => topics::load_all_topics()?,
    };

    let mut rows: Vec<RuleRow> = Vec::new();
    for topic in &topics_to_use {
        for r in &topic.rules {
            if let Some(sev) = severity_filter {
                if !r.severity.eq_ignore_ascii_case(sev) {
                    continue;
                }
            }
            let cite_url = r
                .cite_idx
                .and_then(|i| topic.citations.get(i))
                .map(|c| c.url.clone());
            rows.push(RuleRow {
                topic: topic.slug.clone(),
                id: r.id.clone(),
                severity: r.severity.clone(),
                field: r.field.clone(),
                op: r.op.clone(),
                value: r.value.clone(),
                unit: r.unit.clone(),
                description: r.description.clone(),
                cite_url,
                applies_when: r.applies_when.clone(),
            });
        }
    }

    let out = RulesOutput {
        advisory: "Rules are deterministic predicates over a `company.toml`. The CLI does not evaluate them yet (`assess` is v0.3) — but agents can read them and reason directly.",
        count: rows.len(),
        rules: rows,
    };

    output::print_success_or(ctx, &out, |o| {
        use comfy_table::{ContentArrangement, Table};
        use owo_colors::OwoColorize;
        println!("{} ({} rules)", "Machine-evaluable rules".bold(), o.count);
        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table.set_header(vec!["topic", "id", "severity", "field", "op", "value"]);
        for r in &o.rules {
            table.add_row(vec![
                r.topic.clone(),
                r.id.clone(),
                r.severity.clone(),
                r.field.clone(),
                r.op.clone(),
                r.value.to_string(),
            ]);
        }
        println!("{table}");
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
