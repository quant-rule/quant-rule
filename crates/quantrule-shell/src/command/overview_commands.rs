//! The trader overview command.
//!
//! One gateway read, decoded into the contract type and rendered as sections.
//! The shell never aggregates the run, research, or dataset stores itself.

use std::io::Write;

use quantrule_api::Overview;

use crate::client::Client;
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

/// Read and print the trader overview.
pub(crate) fn overview(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/overview")?;
    let overview: Overview = serde_json::from_slice(&response.body)
        .map_err(|error| RunError::decode("/overview", error))?;
    let json = serde_json::to_value(&overview)
        .map_err(|error| RunError::decode("the local JSON view", error))?;
    output::emit(globals.json, json, stdout, |writer| {
        output::overview(writer, &overview)
    })
}
