//! The `config` family parser.

use std::path::PathBuf;

use super::{no_arguments, parse_options, single, usage};
use crate::command::generated;
use crate::command::types::{Command, ParseError};

pub(super) fn parse_config(args: &[String]) -> Result<Command, ParseError> {
    const FAMILY: &str = "usage: config list|show <config_id>|inspect <config_id>|upload <directory> [--name <name>]";
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(String::from(FAMILY)))?;
    match name.as_str() {
        "list" => {
            let line = usage("config list");
            no_arguments(rest, line.as_str()).map(|()| Command::ConfigList)
        }
        "show" => {
            let line = usage("config show");
            let usage = line.as_str();
            single(rest, usage).map(|config_id| Command::ConfigShow { config_id })
        }
        "inspect" => {
            let line = usage("config inspect");
            let usage = line.as_str();
            single(rest, usage).map(|config_id| Command::ConfigInspect { config_id })
        }
        "upload" => {
            let line = usage("config upload");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("config upload"),
                generated::flag_names("config upload"),
            )?;
            options.expect_positionals(1, usage)?;
            Ok(Command::ConfigUpload {
                directory: PathBuf::from(options.positional(0, "the directory", usage)?),
                name: options.value("name").map(str::to_owned),
            })
        }
        other => Err(ParseError::Usage(format!(
            "unknown config command '{other}'\n{FAMILY}"
        ))),
    }
}
