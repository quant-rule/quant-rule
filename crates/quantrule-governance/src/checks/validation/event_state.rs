//! Validation for single-reading state filters on event claims.
//!
//! Event magnitude and risk claims may condition their event entries on one
//! reading's values or inclusive bounds. `state_all` is context-only and is
//! rejected here; the evaluator applies the filter at the event's available
//! bar and drops entries whose reading is missing.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

pub(super) fn check_event_state_filter(
    claim: &serde_json::Map<String, Value>,
    label: &str,
    path: &Path,
    root: &Path,
    reading_columns: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    if claim.get("state_all").is_some() {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_all is not supported on an event claim"),
        ));
    }
    let column = claim
        .get("state_column")
        .and_then(Value::as_str)
        .filter(|column| !column.trim().is_empty());
    if claim.get("state_column").is_some() && column.is_none() {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_column must be a non-empty reading name"),
        ));
    }
    let values_present = claim.get("state_values").is_some();
    let min_present = claim.get("state_min").is_some();
    let max_present = claim.get("state_max").is_some();
    let has_condition = values_present || min_present || max_present;
    if column.is_none() {
        if has_condition {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label} state_values and state_min/state_max require state_column"),
            ));
        }
        return;
    }
    let Some(column) = column else {
        return;
    };
    if !reading_columns.contains(column) {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_column is not a registered reading: {column}"),
        ));
    }
    if values_present {
        let values = claim.get("state_values").and_then(Value::as_array);
        match values {
            None => diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.state_values must be a non-empty numeric list"),
            )),
            Some(values) if values.is_empty() => diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.state_values must be a non-empty numeric list"),
            )),
            Some(values)
                if values
                    .iter()
                    .any(|value| value.as_i64().is_none() && value.as_f64().is_none()) =>
            {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{label}.state_values must be a non-empty numeric list"),
                ));
            }
            Some(_) => {}
        }
    }
    let minimum = claim.get("state_min").and_then(Value::as_f64);
    let maximum = claim.get("state_max").and_then(Value::as_f64);
    if min_present && minimum.is_none() {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_min must be a number"),
        ));
    }
    if max_present && maximum.is_none() {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_max must be a number"),
        ));
    }
    if values_present && (min_present || max_present) {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label} must not mix state_values with state_min/state_max"),
        ));
    }
    if !has_condition {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label} needs state_values or a state bound"),
        ));
    }
    if let (Some(minimum), Some(maximum)) = (minimum, maximum)
        && minimum > maximum
    {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_min must not exceed state_max"),
        ));
    }
}
