//! Composite state-condition validation for typed context claims.
//!
//! Context claims may declare one conjunctive `state_all` list instead of the
//! legacy single `state_column` fields. Each clause is one of: a value/bound
//! condition, `match_prediction`, `oppose_prediction`, `match_column`, or
//! `oppose_column`. The evaluator applies the same clauses to the prediction
//! direction or the referenced reading.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

pub(super) fn check_state_all(
    claim: &serde_json::Map<String, Value>,
    label: &str,
    path: &Path,
    root: &Path,
    reading_columns: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(clauses) = claim.get("state_all").and_then(Value::as_array) else {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_all must be a non-empty array"),
        ));
        return;
    };
    if clauses.is_empty() {
        diagnostics.push(Diagnostic::path(
            "validation",
            path,
            root,
            format!("{label}.state_all must be a non-empty array"),
        ));
        return;
    }
    for (index, clause) in clauses.iter().enumerate() {
        let prefix = format!("{label}.state_all[{index}]");
        let Some(clause) = clause.as_object() else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{prefix} must be an object"),
            ));
            continue;
        };
        let extra: Vec<&str> = clause
            .keys()
            .map(String::as_str)
            .filter(|key| {
                ![
                    "column",
                    "values",
                    "min",
                    "max",
                    "min_exclusive",
                    "max_exclusive",
                    "match_prediction",
                    "oppose_prediction",
                    "match_column",
                    "oppose_column",
                ]
                .contains(key)
            })
            .collect();
        if !extra.is_empty() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{prefix} unknown keys: {extra:?}"),
            ));
        }
        let Some(column) = clause
            .get("column")
            .and_then(Value::as_str)
            .filter(|column| !column.trim().is_empty())
        else {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{prefix}.column must be a non-empty reading name"),
            ));
            continue;
        };
        if !reading_columns.contains(column) {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{prefix}.column is not a registered reading: {column}"),
            ));
        }
        let bool_field = |key: &str, diagnostics: &mut Vec<Diagnostic>| -> bool {
            match clause.get(key) {
                None => false,
                Some(Value::Bool(value)) => *value,
                Some(_) => {
                    diagnostics.push(Diagnostic::path(
                        "validation",
                        path,
                        root,
                        format!("{prefix}.{key} must be a boolean"),
                    ));
                    false
                }
            }
        };
        let match_prediction = bool_field("match_prediction", diagnostics);
        let oppose_prediction = bool_field("oppose_prediction", diagnostics);
        let string_column = |key: &str, diagnostics: &mut Vec<Diagnostic>| -> Option<String> {
            match clause.get(key) {
                None => None,
                Some(value) => match value.as_str().filter(|text| !text.trim().is_empty()) {
                    Some(text) => {
                        if !reading_columns.contains(text) {
                            diagnostics.push(Diagnostic::path(
                                "validation",
                                path,
                                root,
                                format!("{prefix}.{key} is not a registered reading: {text}"),
                            ));
                        }
                        Some(text.to_owned())
                    }
                    None => {
                        diagnostics.push(Diagnostic::path(
                            "validation",
                            path,
                            root,
                            format!("{prefix}.{key} must be a non-empty reading name"),
                        ));
                        None
                    }
                },
            }
        };
        let match_column = string_column("match_column", diagnostics);
        let oppose_column = string_column("oppose_column", diagnostics);
        let values = clause.get("values").and_then(Value::as_array);
        let has_min = clause.get("min").is_some();
        let has_max = clause.get("max").is_some();
        let minimum = clause.get("min").and_then(Value::as_f64);
        let maximum = clause.get("max").and_then(Value::as_f64);
        if has_min && minimum.is_none() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{prefix}.min must be a number"),
            ));
        }
        if has_max && maximum.is_none() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{prefix}.max must be a number"),
            ));
        }
        let has_bound = has_min || has_max;
        for (key, present) in [("min_exclusive", has_min), ("max_exclusive", has_max)] {
            match clause.get(key) {
                None => {}
                Some(Value::Bool(_)) if present => {}
                Some(Value::Bool(_)) => diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{prefix}.{key} requires a matching bound"),
                )),
                Some(_) => diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{prefix}.{key} must be a boolean"),
                )),
            }
        }
        let has_value_condition = values.is_some() || has_bound;
        let modes = usize::from(match_prediction)
            + usize::from(oppose_prediction)
            + usize::from(match_column.is_some())
            + usize::from(oppose_column.is_some())
            + usize::from(has_value_condition);
        if match_prediction && has_value_condition {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{prefix} must not mix match_prediction with values or bounds"),
            ));
        } else if modes != 1 {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!(
                    "{prefix} must choose exactly one of match_prediction, oppose_prediction, match_column, oppose_column, values, or bounds"
                ),
            ));
        }
        if let Some(values) = values {
            if values.is_empty()
                || values
                    .iter()
                    .any(|value| value.as_i64().is_none() && value.as_f64().is_none())
            {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{prefix}.values must be a non-empty numeric list"),
                ));
            }
            if has_bound {
                diagnostics.push(Diagnostic::path(
                    "validation",
                    path,
                    root,
                    format!("{prefix} must not mix values with min/max"),
                ));
            }
        }
        if let (Some(minimum), Some(maximum)) = (minimum, maximum)
            && minimum > maximum
        {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{prefix}.min must not exceed max"),
            ));
        }
    }
}
