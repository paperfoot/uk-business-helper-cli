use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct TrapsOutput {
    topic: String,
    last_reviewed: String,
    advisory: &'static str,
    count: usize,
    traps: Vec<topics::Trap>,
}

pub fn run(ctx: Ctx, slug: &str) -> Result<(), AppError> {
    let topic = topics::load_topic(slug)?;
    let out = TrapsOutput {
        topic: topic.slug,
        last_reviewed: topic.last_reviewed,
        advisory: "These are the most common ways teams get this wrong. Check before issuing shares, signing investor docs, or submitting to HMRC.",
        count: topic.traps.len(),
        traps: topic.traps,
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        println!("{} ({}) — {} traps", "Common traps".bold(), o.topic, o.count);
        for t in &o.traps {
            println!("\n  {} {}", "!".red().bold(), t.trap.bold());
            if !t.why.is_empty() {
                println!("    {}", t.why.dimmed());
            }
        }
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
