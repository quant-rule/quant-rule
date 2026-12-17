//! Command parsing and execution for the shell.
//!
//! The shell is a gateway client. It parses one command, makes one HTTP call,
//! and renders the contract type the gateway returns. It opens no engine, reads
//! no local database, and computes no measurement.

mod artifact_commands;
mod auth_commands;
mod completion;
mod dispatch;
// The generated contract is wired in stages: this work item consumes the help
// and parser tables; the route, response, and hash tables are consumed by the
// later parity work items, so the rest is intentionally unused until then.
#[allow(dead_code)]
pub(crate) mod generated;
pub(crate) mod help;
mod model_commands;
mod overview_commands;
mod parse;
mod programme_commands;
mod research_commands;
mod run_export;
mod run_watch;
pub(crate) mod stage;
mod stage_commands;
pub(crate) mod types;

#[cfg(test)]
mod tests;

pub(crate) use self::dispatch::execute;
pub(crate) use self::parse::{parse_argv, parse_line};
pub(crate) use self::types::{Command, GlobalOptions};
