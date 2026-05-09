use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct ChecklistOutput {
    topic: String,
    last_reviewed: String,
    advisory: &'static str,
    sections: Vec<topics::Checklist>,
}

pub fn run(ctx: Ctx, slug: &str, section_filter: Option<&str>) -> Result<(), AppError> {
    let topic = topics::load_topic(slug)?;
    let sections: Vec<topics::Checklist> = topic
        .checklists
        .into_iter()
        .filter(|c| match section_filter {
            Some(f) => c.section.to_lowercase().contains(&f.to_lowercase()),
            None => true,
        })
        .collect();

    if sections.is_empty() {
        if let Some(f) = section_filter {
            return Err(AppError::InvalidInput(format!(
                "no checklist section in topic '{slug}' matches '{f}'"
            )));
        }
    }

    let out = ChecklistOutput {
        topic: topic.slug,
        last_reviewed: topic.last_reviewed,
        advisory: "Checklist items are guidance — verify each against current HMRC / Companies House rules.",
        sections,
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        println!("{} ({})", "Checklist".bold(), o.topic);
        for s in &o.sections {
            println!("\n{}", s.section.bold());
            for item in &s.items {
                println!("  [ ] {item}");
            }
        }
        println!("\n{}", format!("Last reviewed: {}", o.last_reviewed).dimmed());
    });
    Ok(())
}
