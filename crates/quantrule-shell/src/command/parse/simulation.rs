//! The `simulation` family parser.

use quantrule_api::{Digest, MarkAction, MarkOrigin, MarkQuality, Side, SimulationStatus};

use super::{parse_limit, parse_number, parse_options, parse_u64, single, usage};
use crate::command::generated;
use crate::command::types::{Command, ParseError};

pub(super) fn parse_simulation(args: &[String]) -> Result<Command, ParseError> {
    let family = crate::command::help::family_usage("simulation");
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(family.clone()))?;
    match name.as_str() {
        "list" => {
            let line = usage("simulation list");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation list"),
                generated::flag_names("simulation list"),
            )?;
            options.expect_positionals(0, usage)?;
            let status = options
                .value("status")
                .map(|value| parse_simulation_status(value, usage))
                .transpose()?;
            let limit = options
                .value("limit")
                .map(|value| parse_limit(value, usage))
                .transpose()?;
            Ok(Command::SimulationList { status, limit })
        }
        "create" => {
            let line = usage("simulation create");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation create"),
                generated::flag_names("simulation create"),
            )?;
            options.expect_positionals(0, usage)?;
            let bundle = Digest::parse(options.required("bundle", usage)?)
                .map_err(|error| ParseError::Usage(format!("--bundle {error}")))?;
            Ok(Command::SimulationCreate {
                premise: options.required("premise", usage)?.to_owned(),
                bundle,
                inputs: options.value("inputs").unwrap_or("").to_owned(),
                seed: parse_u64(options.required("seed", usage)?, "--seed", usage)?,
                criteria: options.required("criteria", usage)?.to_owned(),
            })
        }
        "show" => {
            let line = usage("simulation show");
            let usage = line.as_str();
            single(rest, usage).map(|sim_id| Command::SimulationShow { sim_id })
        }
        "windows" => {
            let line = usage("simulation windows");
            let usage = line.as_str();
            single(rest, usage).map(|sim_id| Command::SimulationWindows { sim_id })
        }
        "series" => {
            let line = usage("simulation series");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation series"),
                generated::flag_names("simulation series"),
            )?;
            options.expect_positionals(1, usage)?;
            Ok(Command::SimulationSeries {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                chart: parse_u64(options.required("chart", usage)?, "--chart", usage)?,
                candles: options
                    .value("candles")
                    .map(|value| parse_count(value, "--candles", usage, 1))
                    .transpose()?,
                context_bars: options
                    .value("context-bars")
                    .map(|value| parse_count_bounded(value, "--context-bars", usage, 0, 10_000))
                    .transpose()?,
            })
        }
        "chart" => {
            let line = usage("simulation chart");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation chart"),
                generated::flag_names("simulation chart"),
            )?;
            options.expect_positionals(1, usage)?;
            let out = options.value("out").map(std::path::PathBuf::from);
            let stdout = options.flag("stdout");
            if out.is_none() && !stdout {
                return Err(ParseError::Usage(format!(
                    "--out or --stdout is required\n{usage}"
                )));
            }
            Ok(Command::SimulationChart {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                chart: parse_u64(options.required("chart", usage)?, "--chart", usage)?,
                candles: options
                    .value("candles")
                    .map(|value| parse_count(value, "--candles", usage, 1))
                    .transpose()?,
                context_bars: options
                    .value("context-bars")
                    .map(|value| parse_count_bounded(value, "--context-bars", usage, 0, 10_000))
                    .transpose()?,
                origin: options
                    .value("origin")
                    .map(|value| parse_chart_origin(value, usage))
                    .transpose()?,
                out,
                stdout,
            })
        }
        "meta" => {
            let line = usage("simulation meta");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation meta"),
                generated::flag_names("simulation meta"),
            )?;
            options.expect_positionals(1, usage)?;
            Ok(Command::SimulationMeta {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                origin: options
                    .value("origin")
                    .map(|value| parse_meta_origin(value, usage))
                    .transpose()?,
            })
        }
        "unmark" => {
            let line = usage("simulation unmark");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation unmark"),
                generated::flag_names("simulation unmark"),
            )?;
            options.expect_positionals(2, usage)?;
            Ok(Command::SimulationUnmark {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                mark_id: options.positional(1, "the mark id", usage)?.to_owned(),
            })
        }
        "mark" => {
            let line = usage("simulation mark");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation mark"),
                generated::flag_names("simulation mark"),
            )?;
            options.expect_positionals(1, usage)?;
            Ok(Command::SimulationMark {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                chart: options.required("chart", usage)?.to_owned(),
                bar: parse_u64(options.required("bar", usage)?, "--bar", usage)?,
                action: parse_mark_action(options.required("action", usage)?, usage)?,
                quality: parse_mark_quality(options.required("quality", usage)?, usage)?,
                side: parse_side(options.required("side", usage)?, usage)?,
                note: options.value("note").unwrap_or("").to_owned(),
            })
        }
        "marks" => {
            let line = usage("simulation marks");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation marks"),
                generated::flag_names("simulation marks"),
            )?;
            options.expect_positionals(1, usage)?;
            let origin = match options.value("origin") {
                None | Some("all") => None,
                Some(value) => Some(parse_mark_origin(value, usage)?),
            };
            Ok(Command::SimulationMarks {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                origin,
            })
        }
        "oracle" => {
            let line = usage("simulation oracle");
            let usage = line.as_str();
            single(rest, usage).map(|sim_id| Command::SimulationOracle { sim_id })
        }
        "review" => {
            let line = usage("simulation review");
            let usage = line.as_str();
            single(rest, usage).map(|sim_id| Command::SimulationReview { sim_id })
        }
        "export" => {
            let line = usage("simulation export");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation export"),
                generated::flag_names("simulation export"),
            )?;
            options.expect_positionals(1, usage)?;
            if options.required("format", usage)? != "pdf" {
                return Err(ParseError::Usage(format!("--format expects pdf\n{usage}")));
            }
            Ok(Command::SimulationExport {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                out: std::path::PathBuf::from(options.required("out", usage)?),
            })
        }
        "email" => {
            if rest.first().map(String::as_str) == Some("preview") {
                let line = usage("simulation email preview");
                let usage = line.as_str();
                return single(&rest[1..], usage)
                    .map(|sim_id| Command::SimulationEmailPreview { sim_id });
            }
            let line = usage("simulation email");
            let usage = line.as_str();
            single(rest, usage).map(|sim_id| Command::SimulationEmail { sim_id })
        }
        "check" => {
            if rest.first().map(String::as_str) == Some("show") {
                let line = usage("simulation check show");
                let usage = line.as_str();
                let options = parse_options(
                    &rest[1..],
                    usage,
                    generated::option_names("simulation check show"),
                    generated::flag_names("simulation check show"),
                )?;
                options.expect_positionals(1, usage)?;
                return Ok(Command::SimulationCheckShow {
                    sim_id: options
                        .positional(0, "the simulation id", usage)?
                        .to_owned(),
                });
            }
            let line = usage("simulation check");
            let usage = line.as_str();
            single(rest, usage).map(|sim_id| Command::SimulationCheck { sim_id })
        }
        "exit-lab" => {
            let line = usage("simulation exit-lab");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation exit-lab"),
                generated::flag_names("simulation exit-lab"),
            )?;
            options.expect_positionals(1, usage)?;
            let horizon_bars = options
                .value("horizon-bars")
                .map(|value| parse_count_bounded(value, "--horizon-bars", usage, 1, 10_000))
                .transpose()?;
            let target_atr = options
                .value("target-atr")
                .map(|value| parse_number(value, "--target-atr", usage))
                .transpose()?;
            let stop_atr = options
                .value("stop-atr")
                .map(|value| parse_number(value, "--stop-atr", usage))
                .transpose()?;
            let partial_atr = options
                .value("partial-atr")
                .map(|value| parse_number(value, "--partial-atr", usage))
                .transpose()?;
            let cost_bps = options
                .value("cost-bps")
                .map(|value| parse_number(value, "--cost-bps", usage))
                .transpose()?;
            Ok(Command::SimulationExitLab {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                horizon_bars,
                target_atr,
                stop_atr,
                partial_atr,
                cost_bps,
            })
        }
        "decide" => {
            let line = usage("simulation decide");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("simulation decide"),
                generated::flag_names("simulation decide"),
            )?;
            options.expect_positionals(2, usage)?;
            let decision = options
                .positional(1, "a decision (test, refine, or stop)", usage)?
                .to_owned();
            if !matches!(decision.as_str(), "test" | "refine" | "stop") {
                return Err(ParseError::Usage(format!(
                    "the decision must be test, refine, or stop\n{usage}"
                )));
            }
            Ok(Command::SimulationDecide {
                sim_id: options
                    .positional(0, "the simulation id", usage)?
                    .to_owned(),
                decision,
                note: options.value("note").unwrap_or("").to_owned(),
            })
        }
        other => Err(ParseError::Usage(format!(
            "unknown simulation command '{other}'\n{family}"
        ))),
    }
}

fn parse_simulation_status(value: &str, usage: &str) -> Result<SimulationStatus, ParseError> {
    match value {
        "draft" => Ok(SimulationStatus::Draft),
        "marking" => Ok(SimulationStatus::Marking),
        "reviewed" => Ok(SimulationStatus::Reviewed),
        "checked" => Ok(SimulationStatus::Checked),
        "decided" => Ok(SimulationStatus::Decided),
        _ => Err(ParseError::Usage(format!(
            "--status expects draft, marking, reviewed, checked, or decided\n{usage}"
        ))),
    }
}

fn parse_mark_action(value: &str, usage: &str) -> Result<MarkAction, ParseError> {
    match value {
        "entry" => Ok(MarkAction::Entry),
        "exit" => Ok(MarkAction::Exit),
        _ => Err(ParseError::Usage(format!(
            "--action expects entry or exit\n{usage}"
        ))),
    }
}

fn parse_mark_quality(value: &str, usage: &str) -> Result<MarkQuality, ParseError> {
    match value {
        "good" => Ok(MarkQuality::Good),
        "bad" => Ok(MarkQuality::Bad),
        "neutral" => Ok(MarkQuality::Neutral),
        _ => Err(ParseError::Usage(format!(
            "--quality expects good, bad, or neutral\n{usage}"
        ))),
    }
}

fn parse_side(value: &str, usage: &str) -> Result<Side, ParseError> {
    match value {
        "long" => Ok(Side::Long),
        "short" => Ok(Side::Short),
        _ => Err(ParseError::Usage(format!(
            "--side expects long or short\n{usage}"
        ))),
    }
}

fn parse_mark_origin(value: &str, usage: &str) -> Result<MarkOrigin, ParseError> {
    match value {
        "human" => Ok(MarkOrigin::Human),
        "oracle" => Ok(MarkOrigin::Oracle),
        _ => Err(ParseError::Usage(format!(
            "--origin expects human or oracle\n{usage}"
        ))),
    }
}

fn parse_count(value: &str, name: &str, usage: &str, minimum: usize) -> Result<usize, ParseError> {
    let count = value
        .parse::<usize>()
        .map_err(|_| ParseError::Usage(format!("{name} expects an integer\n{usage}")))?;
    if count < minimum {
        return Err(ParseError::Usage(format!(
            "{name} must be at least {minimum}\n{usage}"
        )));
    }
    Ok(count)
}

/// Parse a count against the inclusive bounds in the command contract.
fn parse_count_bounded(
    value: &str,
    name: &str,
    usage: &str,
    minimum: usize,
    maximum: usize,
) -> Result<usize, ParseError> {
    let count = parse_count(value, name, usage, minimum)?;
    if count > maximum {
        return Err(ParseError::Usage(format!(
            "{name} must be at most {maximum}\n{usage}"
        )));
    }
    Ok(count)
}

fn parse_chart_origin(value: &str, usage: &str) -> Result<String, ParseError> {
    match value {
        "human" | "oracle" | "all" => Ok(value.to_owned()),
        other => Err(ParseError::Usage(format!(
            "--origin expects human, oracle, or all, not {other:?}\n{usage}"
        ))),
    }
}

fn parse_meta_origin(value: &str, usage: &str) -> Result<String, ParseError> {
    match value {
        "human" | "all" => Ok(value.to_owned()),
        other => Err(ParseError::Usage(format!(
            "--origin expects human or all, not {other:?}\n{usage}"
        ))),
    }
}
