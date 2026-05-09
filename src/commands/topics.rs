use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct TopicsOutput {
    count: usize,
    advisory: &'static str,
    topics: Vec<topics::TopicSummary>,
}

pub fn run(ctx: Ctx) -> Result<(), AppError> {
    let summaries = topics::list_topic_summaries();
    let out = TopicsOutput {
        count: summaries.len(),
        advisory: "ukbiz returns structured guidance, not professional advice. Verify with HMRC, Companies House, and a qualified adviser before acting.",
        topics: summaries,
    };

    output::print_success_or(ctx, &out, |o| {
        use comfy_table::Table;
        use owo_colors::OwoColorize;
        println!("{}\n", "ukbiz topics".bold());
        let mut table = Table::new();
        table.set_header(vec!["slug", "title", "last_reviewed"]);
        for t in &o.topics {
            table.add_row(vec![
                t.slug.clone(),
                t.title.clone(),
                t.last_reviewed.clone(),
            ]);
        }
        println!("{table}");
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
