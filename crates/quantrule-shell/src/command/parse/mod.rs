//! The shell command parser.
//!
//! Interactive input and OS argv resolve to the same [`Invocation`]. The parser
//! owns tokenization, the global flags, and the per-command grammar; it does not
//! open a file, reach the network, or compute a value.

use std::collections::{BTreeMap, BTreeSet};

use super::generated;
use super::help::{is_command, usage as registered_usage};
use super::types::{Command, GlobalOptions, HelpTopic, Invocation, ParseError};

mod history;
mod parse_pack;
mod parse_research;
mod parse_signal;
mod parse_stage;
use self::history::parse_history;
use self::parse_pack::parse_pack;
use self::parse_research::{parse_baseline, parse_invalidation, parse_research};
use self::parse_signal::parse_signal;
use self::parse_stage::parse_stage;
use crate::token::BearerToken;

/// The `usage: ...` line for a registered command.
///
/// The line comes from the help registry, which is the checked command
/// contract; the parser keeps no second copy. A name the registry does not list
/// is a parser defect, and the fallback still names the command rather than
/// panicking the client.
fn usage(name: &str) -> String {
    format!("usage: {}", registered_usage(name).unwrap_or(name))
}

/// Parse an already-split argv, after the binary name.
///
/// # Errors
///
/// Returns [`ParseError`] when a global flag, command, argument, or option is
/// invalid.
pub(crate) fn parse_argv(argv: &[String]) -> Result<Option<Invocation>, ParseError> {
    let (globals, rest) = extract_globals(argv)?;
    if rest.is_empty() {
        return Ok(None);
    }
    let command = parse_command(&rest)?;
    let name = command_name(&rest);
    Ok(Some(Invocation {
        globals,
        name,
        command,
    }))
}

/// The longest registered command name that prefixes the arguments.
fn command_name(args: &[String]) -> &'static str {
    let mut best = "";
    for command in generated::COMMANDS {
        let words: Vec<&str> = command.name.split_whitespace().collect();
        if words.len() <= args.len()
            && words
                .iter()
                .zip(args)
                .all(|(word, argument)| *word == argument)
            && command.name.len() > best.len()
        {
            best = command.name;
        }
    }
    if best.is_empty() { "help" } else { best }
}

/// Parse one interactive line.
///
/// # Errors
///
/// Returns the same failures as [`parse_argv`].
pub(crate) fn parse_line(line: &str) -> Result<Option<Invocation>, ParseError> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    parse_argv(&tokenize(trimmed)?)
}

/// Split a line into tokens, honouring single and double quotes.
fn tokenize(input: &str) -> Result<Vec<String>, ParseError> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut in_token = false;

    for character in input.chars() {
        match quote {
            Some(delimiter) if character == delimiter => {
                quote = None;
                in_token = true;
            }
            Some(_) => {
                current.push(character);
                in_token = true;
            }
            None if character == '"' || character == '\'' => {
                quote = Some(character);
                in_token = true;
            }
            None if character.is_whitespace() => {
                if in_token {
                    tokens.push(std::mem::take(&mut current));
                    in_token = false;
                }
            }
            None => {
                current.push(character);
                in_token = true;
            }
        }
    }

    if quote.is_some() {
        return Err(ParseError::Usage(String::from(
            "unterminated quoted argument",
        )));
    }
    if in_token {
        tokens.push(current);
    }
    Ok(tokens)
}

/// The longest registered command name prefixing the tokens kept so far.
fn command_prefix(tokens: &[String]) -> Option<&'static str> {
    let mut best: Option<&'static str> = None;
    for command in generated::COMMANDS {
        let words: Vec<&str> = command.name.split_whitespace().collect();
        if words.len() <= tokens.len()
            && words
                .iter()
                .zip(tokens)
                .all(|(word, argument)| *word == argument.as_str())
            && best.is_none_or(|name| command.name.len() > name.len())
        {
            best = Some(command.name);
        }
    }
    best
}

/// Whether a command option consumes the following token as its value.
fn option_takes_next(command: Option<&str>, token: &str) -> bool {
    let Some(command) = command else {
        return false;
    };
    if token.contains('=') {
        return false;
    }
    let Some(name) = token.strip_prefix("--") else {
        return false;
    };
    !name.is_empty() && generated::option_names(command).contains(&name)
}

/// Remove the global flags from anywhere in the invocation.
///
/// The scan uses the registered command's option table so a literal value that
/// spells a global flag (for example `--note --json`) stays a value of that
/// option. `--` ends option parsing; tokens after it are passed through as-is.
fn extract_globals(argv: &[String]) -> Result<(GlobalOptions, Vec<String>), ParseError> {
    let mut globals = GlobalOptions::default();
    let mut rest = Vec::with_capacity(argv.len());
    let mut index = 0;

    while index < argv.len() {
        let token = argv[index].as_str();
        if token == "--" {
            rest.extend(argv[index..].iter().cloned());
            break;
        }
        if token == "--json" {
            globals.json = true;
            index += 1;
            continue;
        }
        if token == "--color" {
            globals.color = true;
            index += 1;
            continue;
        }
        if token == "--plain" {
            globals.plain = true;
            index += 1;
            continue;
        }
        if let Some(value) = token.strip_prefix("--profile=") {
            set_profile(&mut globals, value)?;
            index += 1;
            continue;
        }
        if token == "--profile" {
            let value = argv
                .get(index + 1)
                .ok_or_else(|| ParseError::Usage(String::from("--profile requires a value")))?;
            set_profile(&mut globals, value)?;
            index += 2;
            continue;
        }
        if let Some(value) = token.strip_prefix("--token=") {
            set_token(&mut globals, value)?;
            index += 1;
            continue;
        }
        if token == "--token" {
            let value = argv
                .get(index + 1)
                .ok_or_else(|| ParseError::Usage(String::from("--token requires a value")))?;
            set_token(&mut globals, value)?;
            index += 2;
            continue;
        }
        if option_takes_next(command_prefix(&rest), token) {
            rest.push(token.to_owned());
            if let Some(value) = argv.get(index + 1) {
                rest.push(value.clone());
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }
        rest.push(token.to_owned());
        index += 1;
    }

    if globals.plain {
        globals.color = false;
    }
    Ok((globals, rest))
}

fn set_profile(globals: &mut GlobalOptions, value: &str) -> Result<(), ParseError> {
    if globals.profile.is_some() {
        return Err(ParseError::Usage(String::from(
            "--profile was supplied twice",
        )));
    }
    quantrule_api::ProfileId::parse(value)
        .map_err(|error| ParseError::Usage(format!("--profile {error}")))?;
    globals.profile = Some(value.to_owned());
    Ok(())
}

fn set_token(globals: &mut GlobalOptions, value: &str) -> Result<(), ParseError> {
    if globals.token.is_some() {
        return Err(ParseError::Usage(String::from(
            "--token was supplied twice",
        )));
    }
    let token = BearerToken::parse(value)
        .map_err(|reason| ParseError::Usage(format!("--token {reason}")))?;
    globals.token = Some(token);
    Ok(())
}

/// The options a subcommand accepts.
struct Options<'a> {
    positionals: Vec<&'a str>,
    values: BTreeMap<&'a str, &'a str>,
    flags: BTreeSet<&'a str>,
}

impl<'a> Options<'a> {
    fn value(&self, name: &str) -> Option<&'a str> {
        self.values.get(name).copied()
    }

    fn required(&self, name: &str, usage: &str) -> Result<&'a str, ParseError> {
        self.value(name)
            .ok_or_else(|| ParseError::Usage(format!("--{name} is required\n{usage}")))
    }

    fn flag(&self, name: &str) -> bool {
        self.flags.contains(name)
    }

    fn positional(&self, index: usize, name: &str, usage: &str) -> Result<&'a str, ParseError> {
        self.positionals
            .get(index)
            .copied()
            .ok_or_else(|| ParseError::Usage(format!("{name} is required\n{usage}")))
    }

    fn expect_positionals(&self, count: usize, usage: &str) -> Result<(), ParseError> {
        if self.positionals.len() > count {
            return Err(ParseError::Usage(format!(
                "unexpected argument '{}'\n{usage}",
                self.positionals[count]
            )));
        }
        Ok(())
    }
}

fn parse_options<'a>(
    args: &'a [String],
    usage: &str,
    value_names: &[&str],
    flag_names: &[&str],
) -> Result<Options<'a>, ParseError> {
    let mut options = Options {
        positionals: Vec::new(),
        values: BTreeMap::new(),
        flags: BTreeSet::new(),
    };
    let mut index = 0;
    let mut literal = false;

    while index < args.len() {
        let token = args[index].as_str();
        if literal {
            options.positionals.push(token);
            index += 1;
            continue;
        }
        if token == "--" {
            literal = true;
            index += 1;
            continue;
        }
        if let Some(body) = token.strip_prefix("--") {
            let (name, inline) = match body.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (body, None),
            };
            if flag_names.contains(&name) {
                if inline.is_some() {
                    return Err(ParseError::Usage(format!(
                        "--{name} takes no value\n{usage}"
                    )));
                }
                options.flags.insert(name);
                index += 1;
                continue;
            }
            if value_names.contains(&name) {
                let value = match inline {
                    Some(value) => {
                        index += 1;
                        value
                    }
                    None => {
                        let value = args.get(index + 1).ok_or_else(|| {
                            ParseError::Usage(format!("--{name} requires a value\n{usage}"))
                        })?;
                        index += 2;
                        value.as_str()
                    }
                };
                if options.values.insert(name, value).is_some() {
                    return Err(ParseError::Usage(format!(
                        "--{name} was supplied twice\n{usage}"
                    )));
                }
                continue;
            }
            return Err(ParseError::Usage(format!(
                "unknown option '--{name}'\n{usage}"
            )));
        }
        options.positionals.push(token);
        index += 1;
    }

    Ok(options)
}

fn parse_model(args: &[String]) -> Result<Command, ParseError> {
    let (name, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(crate::command::help::family_usage("model")))?;
    match name.as_str() {
        "selection" => {
            let line = usage("model selection");
            single(rest, line.as_str()).map(|config_id| Command::ModelSelection { config_id })
        }
        "elpm" => {
            let line = usage("model elpm");
            let usage = line.as_str();
            let options = parse_options(
                rest,
                usage,
                generated::option_names("model elpm"),
                generated::flag_names("model elpm"),
            )?;
            options.expect_positionals(2, usage)?;
            let data_version = options.positional(0, "data_version", usage)?.to_owned();
            let config_id = options.positional(1, "config_id", usage)?.to_owned();
            let timeframe = options.required("timeframe", usage)?.to_owned();
            if timeframe.is_empty() {
                return Err(ParseError::Usage(format!(
                    "--timeframe must not be empty\n{usage}"
                )));
            }
            let bar =
                match options.value("bar") {
                    Some(value) => {
                        let parsed = value.parse::<u64>().map_err(|_| {
                            ParseError::Usage(format!("--bar must be an integer\n{usage}"))
                        })?;
                        Some(usize::try_from(parsed).map_err(|_| {
                            ParseError::Usage(format!("--bar is too large\n{usage}"))
                        })?)
                    }
                    None => None,
                };
            Ok(Command::ModelElpm {
                data_version,
                config_id,
                timeframe,
                bar,
            })
        }
        _ => Err(ParseError::Usage(crate::command::help::family_usage(
            "model",
        ))),
    }
}

/// Parse an option value from the argv.
fn parse_command(rest: &[String]) -> Result<Command, ParseError> {
    let (name, args) = rest
        .split_first()
        .ok_or_else(|| ParseError::Usage(String::from("no command; type help")))?;
    match name.as_str() {
        "completion" => {
            let line = usage("completion");
            single(args, line.as_str()).map(|shell| Command::Completion { shell })
        }
        "programme" => {
            let line = usage("programme");
            no_arguments(args, line.as_str()).map(|()| Command::Programme)
        }
        "models" => {
            let line = usage("models");
            no_arguments(args, line.as_str()).map(|()| Command::Models)
        }
        "model" => parse_model(args),
        "overview" => {
            let line = usage("overview");
            no_arguments(args, line.as_str()).map(|()| Command::Overview)
        }
        "health" => {
            let line = usage("health");
            no_arguments(args, line.as_str()).map(|()| Command::Health)
        }
        "version" => {
            let line = usage("version");
            no_arguments(args, line.as_str()).map(|()| Command::Version)
        }
        "auth" => parse_auth(args),
        "account" => parse_account(args),
        "operations" => {
            let line = usage("operations");
            no_arguments(args, line.as_str()).map(|()| Command::Operations)
        }
        "dataset" => parse_dataset(args),
        "config" => parse_config(args),
        "run" => parse_run(args),
        "stage" => parse_stage(args),
        "pack" => parse_pack(args),
        "signal" => parse_signal(args),
        "research" => parse_research(args),
        "baseline" => parse_baseline(args),
        "invalidation" => parse_invalidation(args),
        "inspect" => parse_inspect(args),
        "verify" => single(args, registered_usage("verify").unwrap_or("verify"))
            .map(|run_id| Command::Verify { run_id }),
        "profile" => parse_profile(args),
        "simulation" => parse_simulation(args),
        "history" => parse_history(args),
        "help" => parse_help(args).map(Command::Help),
        "quit" => no_arguments(args, "usage: quit").map(|()| Command::Quit),
        other => Err(ParseError::Unknown(other.to_owned())),
    }
}

fn no_arguments(args: &[String], usage: &str) -> Result<(), ParseError> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(ParseError::Usage(format!(
            "unexpected argument '{}'\n{usage}",
            args[0]
        )))
    }
}

fn single(args: &[String], usage: &str) -> Result<String, ParseError> {
    let options = parse_options(args, usage, &[], &[])?;
    options.expect_positionals(1, usage)?;
    Ok(options.positional(0, "an argument", usage)?.to_owned())
}

fn pair(args: &[String], usage: &str) -> Result<(String, String), ParseError> {
    let options = parse_options(args, usage, &[], &[])?;
    options.expect_positionals(2, usage)?;
    Ok((
        options
            .positional(0, "the first argument", usage)?
            .to_owned(),
        options
            .positional(1, "the second argument", usage)?
            .to_owned(),
    ))
}

mod config;
mod dataset;
mod inspect;
mod profile;
mod run;
mod simulation;

use self::config::parse_config;
use self::dataset::parse_dataset;
use self::inspect::parse_inspect;
use self::profile::parse_profile;
use self::run::parse_run;
use self::simulation::parse_simulation;
fn parse_auth(args: &[String]) -> Result<Command, ParseError> {
    let family = crate::command::help::family_usage("auth");
    let (sub, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(family.clone()))?;
    match sub.as_str() {
        "status" => no_arguments(
            rest,
            registered_usage("auth status").unwrap_or("usage: auth status"),
        )
        .map(|()| Command::AuthStatus),
        "login" => single(
            rest,
            registered_usage("auth login").unwrap_or("usage: auth login <email>"),
        )
        .map(|email| Command::AuthLogin { email }),
        "verify" => single(
            rest,
            registered_usage("auth verify").unwrap_or("usage: auth verify <code>"),
        )
        .map(|code| Command::AuthVerify { code }),
        "logout" => no_arguments(
            rest,
            registered_usage("auth logout").unwrap_or("usage: auth logout"),
        )
        .map(|()| Command::AuthLogout),
        "whoami" => no_arguments(
            rest,
            registered_usage("auth whoami").unwrap_or("usage: auth whoami"),
        )
        .map(|()| Command::AuthWhoami),
        "session" => parse_auth_session(rest),
        "token" => parse_auth_token(rest),
        other => Err(ParseError::Usage(format!(
            "unknown auth command '{other}'; use auth status, login, verify, logout, whoami, session, or token"
        ))),
    }
}

fn parse_auth_session(args: &[String]) -> Result<Command, ParseError> {
    let family = crate::command::help::family_usage("auth session");
    let (sub, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(family.clone()))?;
    match sub.as_str() {
        "list" => no_arguments(
            rest,
            registered_usage("auth session list").unwrap_or("usage: auth session list"),
        )
        .map(|()| Command::AuthSessionList),
        "revoke" => single(
            rest,
            registered_usage("auth session revoke")
                .unwrap_or("usage: auth session revoke <session-id>"),
        )
        .map(|session_id| Command::AuthSessionRevoke { session_id }),
        other => Err(ParseError::Usage(format!(
            "unknown session command '{other}'; use list or revoke"
        ))),
    }
}

fn parse_auth_token(args: &[String]) -> Result<Command, ParseError> {
    let family = crate::command::help::family_usage("auth token");
    let (sub, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(family.clone()))?;
    match sub.as_str() {
        "create" => {
            let line = registered_usage("auth token create")
                .unwrap_or("usage: auth token create <name> [--expires-days <integer>]");
            let options = parse_options(rest, line, &["expires-days"], &[])?;
            options.expect_positionals(1, line)?;
            let name = options.positional(0, "a token name", line)?.to_owned();
            let expires_in_days = options
                .value("expires-days")
                .map(|value| {
                    value.parse::<u32>().map_err(|_| {
                        ParseError::Usage(format!("--expires-days expects an integer\n{line}"))
                    })
                })
                .transpose()?;
            if let Some(days) = expires_in_days
                && !(1..=365).contains(&days)
            {
                return Err(ParseError::Usage(format!(
                    "--expires-days must be between 1 and 365\n{line}"
                )));
            }
            Ok(Command::AuthTokenCreate {
                name,
                expires_in_days,
            })
        }
        "list" => no_arguments(
            rest,
            registered_usage("auth token list").unwrap_or("usage: auth token list"),
        )
        .map(|()| Command::AuthTokenList),
        "revoke" => single(
            rest,
            registered_usage("auth token revoke")
                .unwrap_or("usage: auth token revoke <session-id>"),
        )
        .map(|session_id| Command::AuthTokenRevoke { session_id }),
        other => Err(ParseError::Usage(format!(
            "unknown token command '{other}'; use create, list, or revoke"
        ))),
    }
}

fn parse_account(args: &[String]) -> Result<Command, ParseError> {
    let (sub, rest) = args
        .split_first()
        .ok_or_else(|| ParseError::Usage(String::from("usage: account <show|notify>")))?;
    match sub.as_str() {
        "show" => no_arguments(
            rest,
            registered_usage("account show").unwrap_or("usage: account show"),
        )
        .map(|()| Command::AccountShow),
        "notify" => {
            let line = registered_usage("account notify").unwrap_or(
                "usage: account notify [--run-succeeded on|off] [--run-failed on|off] [--research-decided on|off]",
            );
            let options = parse_options(
                rest,
                line,
                &["run-succeeded", "run-failed", "research-decided"],
                &[],
            )?;
            options.expect_positionals(0, line)?;
            let run_succeeded = options
                .value("run-succeeded")
                .map(|value| parse_on_off(value, "run-succeeded", line))
                .transpose()?;
            let run_failed = options
                .value("run-failed")
                .map(|value| parse_on_off(value, "run-failed", line))
                .transpose()?;
            let research_decided = options
                .value("research-decided")
                .map(|value| parse_on_off(value, "research-decided", line))
                .transpose()?;
            if run_succeeded.is_none() && run_failed.is_none() && research_decided.is_none() {
                return Err(ParseError::Usage(format!(
                    "set at least one notification preference\n{line}"
                )));
            }
            Ok(Command::AccountNotify {
                run_succeeded,
                run_failed,
                research_decided,
            })
        }
        other => Err(ParseError::Usage(format!(
            "unknown account command '{other}'; use show or notify"
        ))),
    }
}

fn parse_on_off(value: &str, name: &str, usage: &str) -> Result<bool, ParseError> {
    match value {
        "on" | "true" => Ok(true),
        "off" | "false" => Ok(false),
        _ => Err(ParseError::Usage(format!(
            "--{name} expects on or off\n{usage}"
        ))),
    }
}

fn parse_help(args: &[String]) -> Result<HelpTopic, ParseError> {
    let line = usage("help");
    let usage = line.as_str();
    if args.is_empty() {
        return Ok(HelpTopic::Short);
    }
    if args.len() == 1 {
        match args[0].as_str() {
            "all" => return Ok(HelpTopic::All),
            "glossary" => return Ok(HelpTopic::Glossary),
            "workflows" => return Ok(HelpTopic::Workflows),
            "groups" => return Ok(HelpTopic::Groups),
            "panels" => return Ok(HelpTopic::Panels),
            "metrics" => return Ok(HelpTopic::Metrics),
            "charts" => return Ok(HelpTopic::Charts),
            "colors" => return Ok(HelpTopic::Colors),
            "layout" => return Ok(HelpTopic::Layout),
            "user" => return Ok(HelpTopic::User),
            _ => {}
        }
    }
    if matches!(
        args[0].as_str(),
        "all"
            | "glossary"
            | "workflows"
            | "groups"
            | "panels"
            | "metrics"
            | "charts"
            | "colors"
            | "layout"
            | "user"
    ) {
        return Err(ParseError::Usage(usage.to_owned()));
    }
    let name = args.join(" ");
    if is_command(&name) {
        Ok(HelpTopic::Command(name))
    } else {
        Err(ParseError::Help(format!(
            "unknown help topic '{name}'; use help all"
        )))
    }
}

pub(super) fn parse_number(value: &str, name: &str, usage: &str) -> Result<f64, ParseError> {
    let number = value
        .parse::<f64>()
        .map_err(|_| ParseError::Usage(format!("{name} expects a number\n{usage}")))?;
    if !number.is_finite() {
        return Err(ParseError::Usage(format!(
            "{name} expects a finite number\n{usage}"
        )));
    }
    Ok(number)
}

pub(super) fn parse_u64(value: &str, name: &str, usage: &str) -> Result<u64, ParseError> {
    value
        .parse::<u64>()
        .map_err(|_| ParseError::Usage(format!("{name} expects a non-negative integer\n{usage}")))
}

fn parse_limit(value: &str, usage: &str) -> Result<usize, ParseError> {
    parse_limit_up_to(value, usage, 200)
}

fn parse_limit_up_to(value: &str, usage: &str, max: usize) -> Result<usize, ParseError> {
    let limit = value
        .parse::<usize>()
        .map_err(|_| ParseError::Usage(format!("--limit expects an integer\n{usage}")))?;
    if !(1..=max).contains(&limit) {
        return Err(ParseError::Usage(format!(
            "--limit must be between 1 and {max}\n{usage}"
        )));
    }
    Ok(limit)
}

/// The `run trades` contract allows more rows than the table commands.
fn parse_trades_limit(value: &str, usage: &str) -> Result<usize, ParseError> {
    parse_limit_up_to(value, usage, 1000)
}

/// Parse one content id before any gateway call.
fn parse_digest(
    value: &str,
    label: &str,
    usage: &str,
) -> Result<quantrule_api::Digest, ParseError> {
    quantrule_api::Digest::parse(value)
        .map_err(|error| ParseError::Usage(format!("{label} {error}\n{usage}")))
}

#[cfg(test)]
mod tests;
