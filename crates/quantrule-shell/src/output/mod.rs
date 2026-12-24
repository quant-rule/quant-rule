//! Stable printed output.
//!
//! The shell maps published numeric codes through the generated client label
//! table and prints deterministic text; it never invents a measurement.
//! Lists are sorted where the gateway's order is not part of the contract, so
//! the same response prints the same bytes. `--json` prints the gateway value
//! unchanged (canonical JSON) for the parity tests and for agents.

use std::io::{self, Write};

use serde_json::Value;

pub(crate) use ascii::AsciiWriter;
pub(crate) use layout::{footer, header};

use crate::error::RunError;

/// One filtered model-stage event batch and the report coverage.
///
/// The type is presentation, not measurement: it carries the published CSV
/// columns and values and the four report coverage fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StageEventsView {
    /// The stage run the artifact belongs to.
    pub(crate) stage_run_id: String,
    /// The timeframe short code the caller requested.
    pub(crate) timeframe: String,
    /// The CSV header, in artifact order.
    pub(crate) columns: Vec<String>,
    /// The event rows for the requested timeframe, in artifact order.
    pub(crate) events: Vec<std::collections::BTreeMap<String, String>>,
    /// The per-timeframe coverage from `report.json`.
    pub(crate) coverage: Vec<Value>,
}

impl StageEventsView {
    /// Build the canonical JSON value for `--json` and the parity fixture.
    pub(crate) fn to_value(&self) -> Value {
        serde_json::json!({
            "stage_run_id": self.stage_run_id,
            "timeframe": self.timeframe,
            "columns": self.columns,
            "events": self.events,
            "coverage": self.coverage,
        })
    }
}

/// Print one command result as text, or as JSON when `--json` is set.
///
/// # Errors
///
/// Returns [`RunError::Output`] when the writer fails, and
/// [`RunError::Decode`] when the local JSON view cannot be encoded.
pub(crate) fn emit(
    json: bool,
    value: Value,
    writer: &mut dyn Write,
    text: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), RunError> {
    if json {
        write_json_line(writer, &value)
    } else {
        text(writer).map_err(RunError::Output)?;
        writer.flush().map_err(RunError::Output)
    }
}

/// Print one command result whose text renderer already returns [`RunError`].
///
/// # Errors
///
/// Returns the text renderer's failure, or [`RunError::Output`] when the writer
/// fails.
pub(crate) fn emit_raw(
    json: bool,
    value: Value,
    writer: &mut dyn Write,
    text: impl FnOnce(&mut dyn Write) -> Result<(), RunError>,
) -> Result<(), RunError> {
    if json {
        write_json_line(writer, &value)
    } else {
        text(writer)?;
        writer.flush().map_err(RunError::Output)
    }
}

mod ascii;
mod config;
mod dataset;
mod export;
mod health;
mod history;
mod inspect;
mod json;
mod labels_generated;
mod layout;
mod models;
mod operations;
mod overview;
mod pack;
mod profile;
mod programme;
mod research;
mod run;
mod signal;
mod simulation;
mod stage;
mod verify;
mod version;
mod watch;

pub(crate) use self::config::{config_detail, config_list, config_record};
pub(crate) use self::dataset::{dataset_list, dataset_record, dataset_summary};
pub(crate) use self::export::{document_export, report_export};
pub(crate) use self::health::health;
pub(crate) use self::history::{archived, dry_run, erased, erased_unknown, history};
pub(crate) use self::inspect::{coverage, timeframes};
pub(crate) use self::json::{write_json_line, write_records};
pub(crate) use self::models::{elpm_report, model_selection, models};
pub(crate) use self::operations::operations;
pub(crate) use self::overview::overview;
pub(crate) use self::pack::{pack_fetched, pack_list, pack_record};
pub(crate) use self::profile::{Whoami, active_profile, profile, profiles, whoami};
pub(crate) use self::programme::programme;
pub(crate) use self::research::{
    baseline_detail, baseline_list, improvement_comparison, improvement_detail, improvement_list,
    invalidation_list, research_validation,
};
pub(crate) use self::run::{
    fetched, report_email_preview, run_analysis, run_annotation, run_annotations, run_charts,
    run_compare, run_detail, run_email, run_equity, run_lineage, run_list, run_report, run_submit,
    run_trades,
};
pub(crate) use self::signal::{signal_created, signal_fetched, signal_list, signal_record};
pub(crate) use self::simulation::{
    simulation_chart, simulation_check, simulation_exit_lab, simulation_list, simulation_meta,
    simulation_review, simulation_series, simulation_show,
};
pub(crate) use self::stage::{
    stage_deleted, stage_detail, stage_events, stage_explain, stage_fetched, stage_list,
    stage_submitted,
};
pub(crate) use self::verify::digest;
pub(crate) use self::version::version;
pub(crate) use self::watch::run_watch_lines;

#[cfg(test)]
mod tests {
    use super::labels_generated::{
        elpm_distribution_coverage_label, elpm_side_label, elpm_unavailable_reason_label,
    };

    #[test]
    fn elpm_code_labels_cover_every_registered_code() {
        assert_eq!(elpm_unavailable_reason_label(1), "window incomplete");
        assert_eq!(elpm_unavailable_reason_label(7), "conservation mismatch");
        assert_eq!(elpm_unavailable_reason_label(99), "unknown");
        assert_eq!(
            super::labels_generated::unknown_code_label(elpm_unavailable_reason_label(99), 99),
            "unknown(99)"
        );
        assert_eq!(elpm_distribution_coverage_label(1), "complete");
        assert_eq!(elpm_distribution_coverage_label(2), "partial");
        assert_eq!(elpm_side_label(1), "long");
        assert_eq!(elpm_side_label(2), "short");
    }
}
