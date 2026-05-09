use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct QuestionsOutput {
    topic: String,
    last_reviewed: String,
    advisory: &'static str,
    sections: Vec<topics::QuestionSet>,
}

pub fn run(ctx: Ctx, slug: &str, section_filter: Option<&str>) -> Result<(), AppError> {
    let topic = topics::load_topic(slug)?;
    let sections: Vec<topics::QuestionSet> = topic
        .question_sets
        .into_iter()
        .filter(|q| match section_filter {
            Some(f) => q.section.to_lowercase().contains(&f.to_lowercase()),
            None => true,
        })
        .collect();

    let out = QuestionsOutput {
        topic: topic.slug,
        last_reviewed: topic.last_reviewed,
        advisory: "These are the questions to put to the user/founder before recommending a course of action.",
        sections,
    };

    output::print_success_or(ctx, &out, |o| {
        use owo_colors::OwoColorize;
        println!("{} ({})", "Questions for the user".bold(), o.topic);
        for s in &o.sections {
            println!("\n{}", s.section.bold());
            for (i, q) in s.questions.iter().enumerate() {
                println!("  {}. {q}", i + 1);
            }
        }
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
