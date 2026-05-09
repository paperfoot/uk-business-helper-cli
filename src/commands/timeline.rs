use chrono::{Datelike, Months, NaiveDate};
use serde::Serialize;

use crate::error::AppError;
use crate::output::{self, Ctx};
use crate::topics;

#[derive(Serialize)]
struct TimelineOutput {
    topic: String,
    anchor: String,
    trigger: String,
    description: String,
    advisory: &'static str,
    events: Vec<ComputedEvent>,
}

#[derive(Serialize)]
struct ComputedEvent {
    label: String,
    date: String,
    offset_summary: String,
    source: String,
}

fn parse_date(s: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|e| {
        AppError::InvalidInput(format!(
            "invalid date '{s}' (expected YYYY-MM-DD): {e}"
        ))
    })
}

fn add_offset(
    base: NaiveDate,
    days: Option<i64>,
    months: Option<i64>,
    years: Option<i64>,
) -> Option<NaiveDate> {
    let mut d = base;
    if let Some(y) = years {
        let new_year = d.year().checked_add(y as i32)?;
        d = NaiveDate::from_ymd_opt(new_year, d.month(), d.day())
            .or_else(|| NaiveDate::from_ymd_opt(new_year, d.month(), 28))?;
    }
    if let Some(m) = months {
        if m >= 0 {
            d = d.checked_add_months(Months::new(m as u32))?;
        } else {
            d = d.checked_sub_months(Months::new((-m) as u32))?;
        }
    }
    if let Some(dy) = days {
        d = d.checked_add_signed(chrono::Duration::days(dy))?;
    }
    Some(d)
}

fn offset_summary(days: Option<i64>, months: Option<i64>, years: Option<i64>) -> String {
    let mut parts = Vec::new();
    if let Some(y) = years {
        if y != 0 {
            parts.push(format!("{y:+}y"));
        }
    }
    if let Some(m) = months {
        if m != 0 {
            parts.push(format!("{m:+}m"));
        }
    }
    if let Some(d) = days {
        if d != 0 {
            parts.push(format!("{d:+}d"));
        }
    }
    if parts.is_empty() {
        "anchor".into()
    } else {
        parts.join(" ")
    }
}

pub fn run(
    ctx: Ctx,
    slug: &str,
    anchor: &str,
    trigger_filter: Option<&str>,
) -> Result<(), AppError> {
    let topic = topics::load_topic(slug)?;
    let anchor_date = parse_date(anchor)?;

    if topic.timeline_rules.is_empty() {
        return Err(AppError::InvalidInput(format!(
            "topic '{slug}' has no timeline rules"
        )));
    }

    let rule = match trigger_filter {
        Some(t) => topic
            .timeline_rules
            .iter()
            .find(|r| r.trigger == t)
            .ok_or_else(|| {
                let available: Vec<&str> = topic
                    .timeline_rules
                    .iter()
                    .map(|r| r.trigger.as_str())
                    .collect();
                AppError::InvalidInput(format!(
                    "no timeline rule with trigger '{t}' in topic '{slug}'. Available: {}",
                    available.join(", ")
                ))
            })?
            .clone(),
        None => topic.timeline_rules[0].clone(),
    };

    let mut events = Vec::with_capacity(rule.events.len());
    for ev in &rule.events {
        let date = add_offset(anchor_date, ev.offset_days, ev.offset_months, ev.offset_years)
            .ok_or_else(|| {
                AppError::InvalidInput(format!(
                    "could not compute date from anchor {anchor} for event '{}'",
                    ev.label
                ))
            })?;
        events.push(ComputedEvent {
            label: ev.label.clone(),
            date: date.format("%Y-%m-%d").to_string(),
            offset_summary: offset_summary(ev.offset_days, ev.offset_months, ev.offset_years),
            source: ev.source.clone(),
        });
    }

    let out = TimelineOutput {
        topic: topic.slug,
        anchor: anchor.into(),
        trigger: rule.trigger,
        description: rule.description,
        advisory: "Computed dates from offsets in the topic file. Verify against current HMRC / Companies House guidance — rules and deadlines occasionally shift.",
        events,
    };

    output::print_success_or(ctx, &out, |o| {
        use comfy_table::Table;
        use owo_colors::OwoColorize;
        println!(
            "{} — anchor {} (trigger: {})",
            "Timeline".bold(),
            o.anchor,
            o.trigger
        );
        if !o.description.is_empty() {
            println!("  {}", o.description.dimmed());
        }
        println!();
        let mut table = Table::new();
        table.set_header(vec!["date", "offset", "event"]);
        for e in &o.events {
            table.add_row(vec![
                e.date.clone(),
                e.offset_summary.clone(),
                e.label.clone(),
            ]);
        }
        println!("{table}");
        println!("\n{}", o.advisory.dimmed());
    });
    Ok(())
}
