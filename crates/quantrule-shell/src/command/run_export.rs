//! Report export for the shell.
//!
//! The export reads the same published report the browser reads; it never
//! recomputes a metric. The document is a presentation of the published rows,
//! so the shell and the browser can share the capability without sharing a
//! formatter.

use std::io::Write;

use quantrule_api::RunReport;

use crate::client::{Client, encode};
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

/// Export one run's published report.
pub(crate) fn run_export(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_id: &str,
    format: &str,
    out: Option<&std::path::Path>,
) -> Result<(), RunError> {
    if format == "pdf" {
        return crate::command::document_export::run_export_pdf(
            client, globals, stdout, run_id, out,
        );
    }
    let path = format!("/runs/{}/report", encode(run_id));
    let response = client.get(&path)?;
    let report: RunReport =
        serde_json::from_slice(&response.body).map_err(|error| RunError::decode(&path, error))?;
    if globals.json {
        let value = serde_json::to_value(&report)
            .map_err(|error| RunError::decode("the local JSON view", error))?;
        if let Some(target) = out {
            let mut buffer = Vec::new();
            output::report_export(&mut buffer, &report, format).map_err(RunError::Output)?;
            crate::command::document_export::atomic_write(target, &buffer)?;
        }
        return output::emit(globals.json, value, stdout, |_| Ok(()));
    }
    if let Some(target) = out {
        let mut buffer = Vec::new();
        output::report_export(&mut buffer, &report, format).map_err(RunError::Output)?;
        crate::command::document_export::atomic_write(target, &buffer)?;
        writeln!(stdout, "saved_to: {}", target.display()).map_err(RunError::Output)?;
        return writeln!(stdout, "bytes: {}", buffer.len()).map_err(RunError::Output);
    }
    output::report_export(stdout, &report, format).map_err(RunError::Output)
}
