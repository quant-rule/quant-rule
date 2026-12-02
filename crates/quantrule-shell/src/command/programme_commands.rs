//! The read-only programme command.

use std::io::Write;

use quantrule_api::Programme;

use crate::client::Client;
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

/// Read and print the programme and charter context.
pub(crate) fn programme(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/programme")?;
    let programme: Programme = serde_json::from_slice(&response.body)
        .map_err(|error| RunError::decode("/programme", error))?;
    let json = serde_json::to_value(&programme)
        .map_err(|error| RunError::decode("the local JSON view", error))?;
    output::emit(globals.json, json, stdout, |writer| {
        output::programme(writer, &programme)
    })
}
