use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct ThresholdRow {
    topic: String,
    last_reviewed: String,
    key: String,
    value: String,
    note: String,
    authority: String,
}

#[derive(Serialize)]
struct ThresholdsOutput {
    advisory: &'static str,
    count: usize,
    thresholds: Vec<ThresholdRow>,
}

pub fn run(
    ctx: Ctx,
    topic_filter: Option<&str>,
    key_filter: Option<&str>,
) -> Result<(), AppError> {
    let topics_to_use = match topic_filter {
        Some(s) => vec![topics::load_topic(s)?],
        None => topics::load_all_topics()?,
    };

    let mut rows: Vec<ThresholdRow> = Vec::new();
    for topic in &topics_to_use {
        for th in &topic.thresholds {
            if let Some(k) = key_filter {
                if !th.key.to_lowercase().contains(&k.to_lowercase()) {
                    continue;
                }
            }
            rows.push(ThresholdRow {
                topic: topic.slug.clone(),
                last_reviewed: topic.last_reviewed.clone(),
                key: th.key.clone(),
                value: th.value.clone(),
                note: th.note.clone(),
                authority: th.authority.clone(),
            });
        }
    }

    let out = ThresholdsOutput {
        advisory: "Numeric thresholds change with budgets and Finance Acts. Run `ukbiz freshness <topic>` and verify against HMRC.",
        count: rows.len(),
        thresholds: rows,
    };

    output::print_success_or(ctx, &out, |o| {
        use comfy_table::{ContentArrangement, Table};
        use owo_colors::OwoColorize;
        println!("{} ({} rows)", "Thresholds".bold(), o.count);
        let mut table = Table::new();
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table.set_header(vec!["topic", "key", "value", "note"]);
        for r in &o.thresholds {
            table.add_row(vec![
                r.topic.clone(),
                r.key.clone(),
                r.value.clone(),
                r.note.clone(),
            ]);
        }
        println!("{table}");
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
