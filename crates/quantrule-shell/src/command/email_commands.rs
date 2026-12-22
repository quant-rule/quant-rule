//! Document-email send and read-only preview commands.

use std::io::Write;

use quantrule_api::{ReportEmailPreview, ReportEmailReceipt};

use crate::client::{Client, encode};
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

fn with_baseline(mut path: String, baseline: Option<&str>) -> String {
    if let Some(baseline) = baseline.filter(|value| !value.is_empty()) {
        path.push_str("?baseline=");
        path.push_str(&encode(baseline));
    }
    path
}

fn emit_preview(
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    preview: &ReportEmailPreview,
) -> Result<(), RunError> {
    output::emit(
        globals.json,
        serde_json::to_value(preview)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| output::report_email_preview(writer, preview),
    )
}

fn emit_receipt(
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    receipt: &ReportEmailReceipt,
) -> Result<(), RunError> {
    output::emit(
        globals.json,
        serde_json::to_value(receipt)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| output::run_email(writer, receipt),
    )
}

pub(crate) fn run_email_preview(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
) -> Result<(), RunError> {
    let path = format!("/runs/{}/email/preview", encode(run_id));
    let response = client.get(&path)?;
    let preview: ReportEmailPreview =
        serde_json::from_slice(&response.body).map_err(|error| RunError::decode(&path, error))?;
    emit_preview(globals, stdout, &preview)
}

pub(crate) fn research_email(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    improvement_id: &str,
    baseline: Option<&str>,
) -> Result<(), RunError> {
    let path = with_baseline(
        format!("/research/runs/{}/email", encode(improvement_id)),
        baseline,
    );
    let response = client.post_empty(&path)?;
    let receipt: ReportEmailReceipt =
        serde_json::from_slice(&response.body).map_err(|error| RunError::decode(&path, error))?;
    emit_receipt(globals, stdout, &receipt)
}

pub(crate) fn research_email_preview(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    improvement_id: &str,
    baseline: Option<&str>,
) -> Result<(), RunError> {
    let path = with_baseline(
        format!("/research/runs/{}/email/preview", encode(improvement_id)),
        baseline,
    );
    let response = client.get(&path)?;
    let preview: ReportEmailPreview =
        serde_json::from_slice(&response.body).map_err(|error| RunError::decode(&path, error))?;
    emit_preview(globals, stdout, &preview)
}

pub(crate) fn simulation_email(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}/email", encode(sim_id));
    let response = client.post_empty(&path)?;
    let receipt: ReportEmailReceipt =
        serde_json::from_slice(&response.body).map_err(|error| RunError::decode(&path, error))?;
    emit_receipt(globals, stdout, &receipt)
}

pub(crate) fn simulation_email_preview(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    sim_id: &str,
) -> Result<(), RunError> {
    let path = format!("/simulation/runs/{}/email/preview", encode(sim_id));
    let response = client.get(&path)?;
    let preview: ReportEmailPreview =
        serde_json::from_slice(&response.body).map_err(|error| RunError::decode(&path, error))?;
    emit_preview(globals, stdout, &preview)
}
