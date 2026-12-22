//! The `run` family parser.

use quantrule_api::RunState;

use super::{pair, parse_limit, parse_options, parse_trades_limit, parse_u64, single, usage};
use crate::command::generated;
use crate::command::types::{Command, ParseError};

pub(super) fn parse_run(args: &[String]) -> Result<Command, ParseError> {
    let family = crate::command::help::family_usage("run");
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(family.clone()))?;
    match name.as_str() {
        "submit" => {
            let line = usage("run submit");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("run submit"),
                generated::flag_names("run submit"),
            )?;
            options.expect_positionals(2, usage)?;
            Ok(Command::RunSubmit {
                data_version: options.positional(0, "the data_version", usage)?.to_owned(),
                config_id: options.positional(1, "the config_id", usage)?.to_owned(),
                model_artifact_id: options.value("model-artifact").map(str::to_owned),
            })
        }
        "status" => {
            let line = usage("run status");
            let usage = line.as_str();
            single(rest, usage).map(|run_id| Command::RunStatus { run_id })
        }
        "watch" => {
            let line = usage("run watch");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("run watch"),
                generated::flag_names("run watch"),
            )?;
            options.expect_positionals(1, usage)?;
            let interval = options
                .value("interval")
                .map(|value| parse_u64(value, "--interval", usage))
                .transpose()?
                .unwrap_or(2);
            let timeout = options
                .value("timeout")
                .map(|value| parse_u64(value, "--timeout", usage))
                .transpose()?
                .unwrap_or(300);
            if !(1..=60).contains(&interval) {
                return Err(ParseError::Usage(format!(
                    "--interval must be between 1 and 60 seconds\n{usage}"
                )));
            }
            if !(1..=3600).contains(&timeout) {
                return Err(ParseError::Usage(format!(
                    "--timeout must be between 1 and 3600 seconds\n{usage}"
                )));
            }
            Ok(Command::RunWatch {
                run_id: options.positional(0, "the run_id", usage)?.to_owned(),
                interval,
                timeout,
            })
        }
        "annotate" => {
            let line = usage("run annotate");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("run annotate"),
                generated::flag_names("run annotate"),
            )?;
            options.expect_positionals(1, usage)?;
            let note = options.value("note").map(str::to_owned);
            let tags: Vec<String> = options
                .value("tags")
                .map(|value| {
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|tag| !tag.is_empty())
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default();
            if note.as_deref().is_none_or(|value| value.trim().is_empty()) && tags.is_empty() {
                return Err(ParseError::Usage(format!(
                    "run annotate needs --note or --tags\n{usage}"
                )));
            }
            Ok(Command::RunAnnotate {
                run_id: options.positional(0, "the run_id", usage)?.to_owned(),
                note,
                tags,
            })
        }
        "annotations" => {
            let line = usage("run annotations");
            let usage = line.as_str();
            single(rest, usage).map(|run_id| Command::RunAnnotations { run_id })
        }
        "report" => {
            let line = usage("run report");
            let usage = line.as_str();
            single(rest, usage).map(|run_id| Command::RunReport { run_id })
        }
        "analysis" => {
            let line = usage("run analysis");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("run analysis"),
                generated::flag_names("run analysis"),
            )?;
            options.expect_positionals(1, usage)?;
            let section = options.value("section").map(str::to_owned);
            if let Some(section) = section.as_deref()
                && !matches!(
                    section,
                    "summary"
                        | "trades"
                        | "returns"
                        | "risk"
                        | "risk_adjusted"
                        | "benchmark"
                        | "costs"
                        | "statistics"
                        | "exposure"
                        | "regime"
                        | "robustness"
                )
            {
                return Err(ParseError::Usage(format!(
                    "--section expects a known analysis section\n{usage}"
                )));
            }
            Ok(Command::RunAnalysis {
                run_id: options.positional(0, "the run_id", usage)?.to_owned(),
                section,
            })
        }
        "charts" => {
            let line = usage("run charts");
            let usage = line.as_str();
            pair(rest, usage).map(|(run_id, directory)| Command::RunCharts {
                run_id,
                directory: directory.into(),
            })
        }
        "email" => {
            if rest.first().map(String::as_str) == Some("preview") {
                let line = usage("run email preview");
                let usage = line.as_str();
                return single(&rest[1..], usage).map(|run_id| Command::RunEmailPreview { run_id });
            }
            let line = usage("run email");
            let usage = line.as_str();
            single(rest, usage).map(|run_id| Command::RunEmail { run_id })
        }
        "export" => {
            let line = usage("run export");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("run export"),
                generated::flag_names("run export"),
            )?;
            options.expect_positionals(1, usage)?;
            let format = options.required("format", usage)?;
            if !matches!(format, "markdown" | "csv" | "pdf") {
                return Err(ParseError::Usage(format!(
                    "--format expects markdown, csv, or pdf\n{usage}"
                )));
            }
            Ok(Command::RunExport {
                run_id: options.positional(0, "the run_id", usage)?.to_owned(),
                format: format.to_owned(),
                out: options.value("out").map(std::path::PathBuf::from),
            })
        }
        "trades" => {
            let line = usage("run trades");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("run trades"),
                generated::flag_names("run trades"),
            )?;
            options.expect_positionals(1, usage)?;
            let limit = options
                .value("limit")
                .map(|value| parse_trades_limit(value, usage))
                .transpose()?;
            Ok(Command::RunTrades {
                run_id: options.positional(0, "the run_id", usage)?.to_owned(),
                limit,
            })
        }
        "equity" => {
            let line = usage("run equity");
            let usage = line.as_str();
            single(rest, usage).map(|run_id| Command::RunEquity { run_id })
        }
        "compare" => {
            let line = usage("run compare");
            let usage = line.as_str();
            pair(rest, usage).map(|(candidate_run_id, baseline_run_id)| Command::RunCompare {
                candidate_run_id,
                baseline_run_id,
            })
        }
        "list" => {
            let line = usage("run list");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("run list"),
                generated::flag_names("run list"),
            )?;
            options.expect_positionals(0, usage)?;
            let status = options
                .value("status")
                .map(|value| parse_run_state(value, usage))
                .transpose()?;
            let limit = options
                .value("limit")
                .map(|value| parse_limit(value, usage))
                .transpose()?;
            Ok(Command::RunList { status, limit })
        }
        "fetch" => {
            let line = usage("run fetch");
            let usage = line.as_str();
            pair(rest, usage).map(|(run_id, directory)| Command::RunFetch {
                run_id,
                directory: directory.into(),
            })
        }
        "cancel" => {
            let line = usage("run cancel");
            let usage = line.as_str();
            single(rest, usage).map(|run_id| Command::RunCancel { run_id })
        }
        "lineage" => {
            let line = usage("run lineage");
            let usage = line.as_str();
            single(rest, usage).map(|run_id| Command::RunLineage { run_id })
        }
        other => Err(ParseError::Usage(format!(
            "unknown run command '{other}'\n{family}"
        ))),
    }
}

fn parse_run_state(value: &str, usage: &str) -> Result<RunState, ParseError> {
    RunState::parse(value).ok_or_else(|| {
        ParseError::Usage(format!(
            "--status expects queued, running, succeeded, failed, or cancelled\n{usage}"
        ))
    })
}
