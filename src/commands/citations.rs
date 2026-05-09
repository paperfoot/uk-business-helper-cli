use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct CitationRow {
    topic: String,
    title: String,
    url: String,
    publisher: String,
}

#[derive(Serialize)]
struct CitationsOutput {
    advisory: &'static str,
    count: usize,
    citations: Vec<CitationRow>,
}

pub fn run(ctx: Ctx, topic_filter: Option<&str>) -> Result<(), AppError> {
    let topics_to_use = match topic_filter {
        Some(s) => vec![topics::load_topic(s)?],
        None => topics::load_all_topics()?,
    };

    let mut rows: Vec<CitationRow> = Vec::new();
    for topic in &topics_to_use {
        for c in &topic.citations {
            rows.push(CitationRow {
                topic: topic.slug.clone(),
                title: c.title.clone(),
                url: c.url.clone(),
                publisher: c.publisher.clone(),
            });
        }
    }

    let out = CitationsOutput {
        advisory: "These are the canonical authoritative URLs at last review. GOV.UK URLs are stable; HMRC manual URLs occasionally move.",
        count: rows.len(),
        citations: rows,
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        println!("{} ({} entries)", "Citations".bold(), o.count);
        for c in &o.citations {
            println!("\n  {} {}", "•".bold(), c.title);
            println!("    {}", c.url.blue());
            if !c.publisher.is_empty() {
                println!(
                    "    {} (topic: {})",
                    c.publisher.dimmed(),
                    c.topic.dimmed()
                );
            }
        }
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
