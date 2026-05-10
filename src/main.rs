//! ukbiz — agent-friendly UK startup guidance CLI.
//!
//! Returns structured guidance, checklists, timelines, traps, and citations
//! for SEIS, EIS, R&D relief, EMI, share issues, Companies House filings,
//! and related UK startup matters. The binary is the tool, the schema, and
//! the documentation — all in one artifact.

mod cli;
mod commands;
mod config;
mod error;
mod output;
mod topics;

use clap::Parser;

use cli::{
    Cli, Commands, CompaniesHouseAction, ConfigAction, ProfileAction, SkillAction, SourceAction,
};
use output::{Ctx, Format};

fn has_json_flag() -> bool {
    std::env::args_os().any(|a| a == "--json")
}

fn main() {
    let json_flag = has_json_flag();

    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            if matches!(
                e.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) {
                let format = Format::detect(json_flag);
                match format {
                    Format::Json => {
                        output::print_help_json(e);
                        std::process::exit(0);
                    }
                    Format::Human => e.exit(),
                }
            }
            let format = Format::detect(json_flag);
            output::print_clap_error(format, &e);
            std::process::exit(3);
        }
    };

    let ctx = Ctx::new(cli.json, cli.quiet);

    let result = match cli.command {
        Commands::Topics => commands::topics::run(ctx),
        Commands::Guide { topic } => commands::guide::run(ctx, &topic),
        Commands::Checklist { topic, section } => {
            commands::checklist::run(ctx, &topic, section.as_deref())
        }
        Commands::Timeline {
            topic,
            anchor,
            trigger,
        } => commands::timeline::run(ctx, &topic, &anchor, trigger.as_deref()),
        Commands::Thresholds { topic, key } => {
            commands::thresholds::run(ctx, topic.as_deref(), key.as_deref())
        }
        Commands::Citations { topic } => commands::citations::run(ctx, topic.as_deref()),
        Commands::Traps { topic } => commands::traps::run(ctx, &topic),
        Commands::Questions { topic, section } => {
            commands::questions::run(ctx, &topic, section.as_deref())
        }
        Commands::Freshness { topic, run_search } => {
            commands::freshness::run(ctx, topic.as_deref(), run_search)
        }
        Commands::Source { action } => match action {
            SourceAction::Check { topic } => commands::source_check::run(ctx, topic.as_deref()),
        },
        Commands::Rules { topic, severity } => {
            commands::rules::run(ctx, topic.as_deref(), severity.as_deref())
        }
        Commands::Profile { action } => match action {
            ProfileAction::Template { out } => commands::profile::template(ctx, out.as_deref()),
            ProfileAction::Validate { path } => commands::profile::validate(ctx, &path),
            ProfileAction::MergeCh { path, crn } => commands::profile::merge_ch(ctx, &path, &crn),
        },
        Commands::CompaniesHouse { action } => match action {
            CompaniesHouseAction::Lookup {
                crn,
                officers,
                psc,
                filings,
            } => commands::companies_house::lookup(ctx, &crn, officers, psc, filings),
        },
        Commands::Doctor => commands::doctor::run(ctx),
        Commands::AgentInfo => {
            commands::agent_info::run();
            Ok(())
        }
        Commands::Skill { action } => match action {
            SkillAction::Install => commands::skill::install(ctx),
            SkillAction::Status => commands::skill::status(ctx),
        },
        Commands::Config { action } => match action {
            ConfigAction::Show => config::load().and_then(|cfg| commands::config::show(ctx, &cfg)),
            ConfigAction::Path => commands::config::path(ctx),
        },
        Commands::Update { check } => {
            config::load().and_then(|cfg| commands::update::run(ctx, check, &cfg))
        }
        Commands::Contract { code } => commands::contract::run(ctx, code),
    };

    if let Err(e) = result {
        output::print_error(ctx.format, &e);
        std::process::exit(e.exit_code());
    }
}
