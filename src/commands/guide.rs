use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct GuideOutput {
    advisory: &'static str,
    topic: topics::Topic,
}

pub fn run(ctx: Ctx, slug: &str) -> Result<(), AppError> {
    let topic = topics::load_topic(slug)?;
    let out = GuideOutput {
        advisory: "Structured guidance, not professional advice. Last reviewed date is in the topic. Run `ukbiz freshness <topic>` to see what to verify.",
        topic,
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        let t = &o.topic;
        println!("{} {}", t.title.bold(), format!("({})", t.slug).dimmed());
        println!(
            "Last reviewed: {} | Citations: {} | Thresholds: {} | Checklists: {} | Traps: {}",
            t.last_reviewed,
            t.citations.len(),
            t.thresholds.len(),
            t.checklists.len(),
            t.traps.len(),
        );
        println!();
        println!("{}", "Summary".bold());
        println!("  {}", t.summary);
        if !t.when_to_use.is_empty() {
            println!();
            println!("{}", "When to use".bold());
            println!("  {}", t.when_to_use);
        }
        if !t.headlines.is_empty() {
            println!();
            println!("{}", "Headlines".bold());
            for h in &t.headlines {
                println!("  - {h}");
            }
        }
        if !t.decision_advice.is_empty() {
            println!();
            println!("{}", "Decision advice".bold());
            println!("  {}", t.decision_advice);
        }
        println!();
        println!(
            "{}",
            "Run `ukbiz checklist|thresholds|timeline|traps|questions|citations|freshness <topic>` for details."
                .dimmed()
        );
        println!("{}", o.advisory.dimmed());
    });
    Ok(())
}
