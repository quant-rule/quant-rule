//! The health command handler.

use std::io::Write;

use crate::client::Client;
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

pub(super) fn health(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    // `/ready` is the dependency authority. It returns `503` with the same
    // report when a required upstream is down, so the body still renders.
    let response = client.get_readiness("/ready")?;
    let report: quantrule_api::HealthReport =
        decode_json!(quantrule_api::HealthReport, response, "/ready");
    output::emit(globals.json, json_view!(&report), stdout, |writer| {
        output::health(writer, &report)
    })
}
