//! State-gate validation for context claims.
//!
//! Context claims use either a conjunctive `state_all` list or the legacy
//! single `state_column` filter. The legacy path must name a registered reading
//! and carry a non-empty typed condition; an incomplete or wrong-typed gate is
//! rejected here so the evaluator cannot treat it as an unfiltered no-op.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

use super::state_all::check_state_all;

pub(super) fn check_context_state(
    claim: &serde_json::Map<String, Value>,
    label: &str,
    path: &Path,
    root: &Path,
    reading_columns: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let state_column = claim
        .get("state_column")
        .and_then(Value::as_str)
        .filter(|column| !column.trim().is_empty());
    if claim.get("state_column").is_some() && state_column.is_none() {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_column must be a non-empty reading name"),
        ));
    }
    let has_state_column = state_column.is_some();
    let has_state_all = claim.get("state_all").is_some();
    if !has_state_column && !has_state_all {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label} needs state_column or state_all"),
        ));
    }
    if has_state_column && has_state_all {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label} must not mix state_column with state_all"),
        ));
    }
    if has_state_all {
        if claim.get("state_values").is_some()
            || claim.get("state_min").is_some()
            || claim.get("state_max").is_some()
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label} must not mix state_all with state_values or bounds"),
            ));
        }
        check_state_all(claim, label, path, root, reading_columns, diagnostics);
    } else if let Some(column) = state_column {
        if !reading_columns.contains(column) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.state_column is not a registered reading: {column}"),
            ));
        }
        let values_present = claim.get("state_values").is_some();
        let min_present = claim.get("state_min").is_some();
        let max_present = claim.get("state_max").is_some();
        if values_present {
            let values = claim.get("state_values").and_then(Value::as_array);
            let valid = values.is_some_and(|values| {
                !values.is_empty()
                    && values
                        .iter()
                        .all(|value| value.as_i64().is_some() || value.as_f64().is_some())
            });
            if !valid {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{label}.state_values must be a non-empty numeric list"),
                ));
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
        if !values_present && !min_present && !max_present {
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
}
