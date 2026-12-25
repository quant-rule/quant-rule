//! The `research`, `baseline`, and `invalidation` family parsers.

use quantrule_api::{
    ImprovementDecision, ImprovementPartition, ImprovementRunState, ImprovementTier,
};
use serde_json::Value;

use super::{parse_limit, parse_options, single, usage};
use crate::command::generated;
use crate::command::types::{Command, ParseError};

pub(super) fn parse_research(args: &[String]) -> Result<Command, ParseError> {
    let family = crate::command::help::family_usage("research");
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(family.clone()))?;
    match name.as_str() {
        "create" => {
            let line = usage("research create");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("research create"),
                generated::flag_names("research create"),
            )?;
            options.expect_positionals(0, usage)?;
            let tier = parse_tier(options.required("tier", usage)?, usage)?;
            let partition = parse_partition(options.required("partition", usage)?, usage)?;
            let green_criteria =
                parse_green_criteria(options.required("green-criteria", usage)?, usage)?;
            let seed = options
                .value("seed")
                .map(|value| parse_seed(value, usage))
                .transpose()?
                .unwrap_or(0);
            let analytics = options
                .value("analytics")
                .map(|value| parse_bool(value, usage))
                .transpose()?;
            Ok(Command::ResearchCreate {
                tier,
                hypothesis: options.required("hypothesis", usage)?.to_owned(),
                partition,
                data_version: options.required("data-version", usage)?.to_owned(),
                config_id: options.required("config", usage)?.to_owned(),
                criteria_id: options.value("criteria").map(str::to_owned),
                green_criteria,
                baseline: options.value("baseline").map(str::to_owned),
                code_commit: options.required("code-commit", usage)?.to_owned(),
                seed,
                analytics,
                confirm_holdout: options.flag("confirm-holdout"),
            })
        }
        "validate" => {
            let line = usage("research validate");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("research validate"),
                generated::flag_names("research validate"),
            )?;
            options.expect_positionals(0, usage)?;
            let tier = parse_tier(options.required("tier", usage)?, usage)?;
            let partition = parse_partition(options.required("partition", usage)?, usage)?;
            let green_criteria =
                parse_green_criteria(options.required("green-criteria", usage)?, usage)?;
            let seed = options
                .value("seed")
                .map(|value| parse_seed(value, usage))
                .transpose()?
                .unwrap_or(0);
            let analytics = options
                .value("analytics")
                .map(|value| parse_bool(value, usage))
                .transpose()?;
            Ok(Command::ResearchValidate {
                tier,
                hypothesis: options.required("hypothesis", usage)?.to_owned(),
                partition,
                data_version: options.required("data-version", usage)?.to_owned(),
                config_id: options.required("config", usage)?.to_owned(),
                criteria_id: options.value("criteria").map(str::to_owned),
                green_criteria,
                baseline: options.value("baseline").map(str::to_owned),
                code_commit: options.required("code-commit", usage)?.to_owned(),
                seed,
                analytics,
                confirm_holdout: options.flag("confirm-holdout"),
            })
        }
        "submit" => {
            let line = usage("research submit");
            let usage = line.as_str();
            single(rest, usage).map(|improvement_id| Command::ResearchSubmit { improvement_id })
        }
        "list" => {
            let line = usage("research list");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("research list"),
                generated::flag_names("research list"),
            )?;
            options.expect_positionals(0, usage)?;
            let tier = options
                .value("tier")
                .map(|value| parse_tier(value, usage))
                .transpose()?;
            let state = options
                .value("state")
                .map(|value| parse_state(value, usage))
                .transpose()?;
            let limit = options
                .value("limit")
                .map(|value| parse_limit(value, usage))
                .transpose()?;
            Ok(Command::ResearchList { tier, state, limit })
        }
        "show" => {
            let line = usage("research show");
            let usage = line.as_str();
            single(rest, usage).map(|improvement_id| Command::ResearchShow { improvement_id })
        }
        "compare" => {
            let line = usage("research compare");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("research compare"),
                generated::flag_names("research compare"),
            )?;
            options.expect_positionals(1, usage)?;
            Ok(Command::ResearchCompare {
                improvement_id: options
                    .positional(0, "the improvement id", usage)?
                    .to_owned(),
                baseline: options.value("baseline").map(str::to_owned),
            })
        }
        "export" => {
            let line = usage("research export");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("research export"),
                generated::flag_names("research export"),
            )?;
            options.expect_positionals(1, usage)?;
            if options.required("format", usage)? != "pdf" {
                return Err(ParseError::Usage(format!("--format expects pdf\n{usage}")));
            }
            Ok(Command::ResearchExport {
                improvement_id: options
                    .positional(0, "the improvement id", usage)?
                    .to_owned(),
                baseline: options.value("baseline").map(str::to_owned),
                out: std::path::PathBuf::from(options.required("out", usage)?),
            })
        }
        "email" => {
            let preview = rest.first().map(String::as_str) == Some("preview");
            let command_name = if preview {
                "research email preview"
            } else {
                "research email"
            };
            let line = usage(command_name);
            let usage = line.as_str();
            let args = if preview { &rest[1..] } else { rest };
            let options = parse_options(
                args,
                usage,
                generated::option_names(command_name),
                generated::flag_names(command_name),
            )?;
            options.expect_positionals(1, usage)?;
            let improvement_id = options
                .positional(0, "the improvement id", usage)?
                .to_owned();
            let baseline = options.value("baseline").map(str::to_owned);
            if preview {
                Ok(Command::ResearchEmailPreview {
                    improvement_id,
                    baseline,
                })
            } else {
                Ok(Command::ResearchEmail {
                    improvement_id,
                    baseline,
                })
            }
        }
        "decide" => {
            let line = usage("research decide");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("research decide"),
                generated::flag_names("research decide"),
            )?;
            options.expect_positionals(1, usage)?;
            Ok(Command::ResearchDecide {
                improvement_id: options
                    .positional(0, "the improvement id", usage)?
                    .to_owned(),
                decision: parse_decision(options.required("decision", usage)?, usage)?,
                note: options.required("note", usage)?.to_owned(),
                confirm_consequence: options.flag("confirm-consequence"),
            })
        }
        other => Err(ParseError::Usage(format!(
            "unknown research command '{other}'\n{family}"
        ))),
    }
}

pub(super) fn parse_baseline(args: &[String]) -> Result<Command, ParseError> {
    let family = crate::command::help::family_usage("baseline");
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(family.clone()))?;
    match name.as_str() {
        "list" => {
            let line = usage("baseline list");
            super::no_arguments(rest, line.as_str()).map(|()| Command::BaselineList)
        }
        "show" => {
            let line = usage("baseline show");
            let usage = line.as_str();
            let tier = parse_tier(&single(rest, usage)?, usage)?;
            Ok(Command::BaselineShow { tier })
        }
        other => Err(ParseError::Usage(format!(
            "unknown baseline command '{other}'\n{family}"
        ))),
    }
}

pub(super) fn parse_invalidation(args: &[String]) -> Result<Command, ParseError> {
    let family = crate::command::help::family_usage("invalidation");
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(family.clone()))?;
    match name.as_str() {
        "list" => {
            let line = usage("invalidation list");
            super::no_arguments(rest, line.as_str()).map(|()| Command::InvalidationList)
        }
        other => Err(ParseError::Usage(format!(
            "unknown invalidation command '{other}'\n{family}"
        ))),
    }
}

fn parse_tier(value: &str, usage: &str) -> Result<ImprovementTier, ParseError> {
    ImprovementTier::parse(value).ok_or_else(|| {
        ParseError::Usage(format!(
            "--tier expects model, strategy, or portfolio\n{usage}"
        ))
    })
}

fn parse_partition(value: &str, usage: &str) -> Result<ImprovementPartition, ParseError> {
    ImprovementPartition::parse(value).ok_or_else(|| {
        ParseError::Usage(format!(
            "--partition expects model_dev, model_validation, model_confirmation, strategy_dev, strategy_validation, portfolio_dev, or portfolio_holdout\n{usage}"
        ))
    })
}

fn parse_state(value: &str, usage: &str) -> Result<ImprovementRunState, ParseError> {
    ImprovementRunState::parse(value).ok_or_else(|| {
        ParseError::Usage(format!(
            "--state expects created, submitted, or decided\n{usage}"
        ))
    })
}

fn parse_decision(value: &str, usage: &str) -> Result<ImprovementDecision, ParseError> {
    ImprovementDecision::parse(value).ok_or_else(|| {
        ParseError::Usage(format!(
            "--decision expects accepted, rejected, no-edge, invalidated, or new-hypothesis\n{usage}"
        ))
    })
}

fn parse_green_criteria(value: &str, usage: &str) -> Result<Value, ParseError> {
    let value: Value = serde_json::from_str(value).map_err(|_| {
        ParseError::Usage(format!("--green-criteria expects a JSON object\n{usage}"))
    })?;
    if !value.is_object() {
        return Err(ParseError::Usage(format!(
            "--green-criteria expects a JSON object\n{usage}"
        )));
    }
    Ok(value)
}

fn parse_seed(value: &str, usage: &str) -> Result<u64, ParseError> {
    value
        .parse::<u64>()
        .map_err(|_| ParseError::Usage(format!("--seed expects a non-negative integer\n{usage}")))
}

fn parse_bool(value: &str, usage: &str) -> Result<bool, ParseError> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ParseError::Usage(format!(
            "--analytics expects true or false\n{usage}"
        ))),
    }
}
