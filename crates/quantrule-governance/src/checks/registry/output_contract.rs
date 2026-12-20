//! Validate an additive typed sparse indicator output contract.

use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

use super::{finding, non_empty_string, required_and_unknown};

pub(super) fn check(
    path: &Path,
    root: &Path,
    label: &str,
    value: &Value,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(object) = value.as_object() else {
        diagnostics.push(finding(path, root, format!("{label} must be an object")));
        return;
    };
    let required: [&str; 11] = [
        "schema",
        "kind",
        "records",
        "key",
        "signed_bin_index",
        "mass_unit",
        "ordering",
        "uniqueness",
        "zero_mass_records",
        "availability",
        "grid_binding",
    ];
    let allowed: [&str; 11] = required;
    required_and_unknown(path, root, label, object, &required, &allowed, diagnostics);
    if object.get("schema").and_then(Value::as_str) != Some("quantrule.indicator-typed-output/v1") {
        diagnostics.push(finding(
            path,
            root,
            format!("{label}.schema must be quantrule.indicator-typed-output/v1"),
        ));
    }
    if object.get("kind").and_then(Value::as_str) != Some("sparse_distribution") {
        diagnostics.push(finding(
            path,
            root,
            format!("{label}.kind must be sparse_distribution"),
        ));
    }
    for field in ["records", "key"] {
        let valid = object
            .get(field)
            .and_then(Value::as_array)
            .is_some_and(|items| {
                !items.is_empty()
                    && items
                        .iter()
                        .all(|item| item.as_str().is_some_and(|text| !text.is_empty()))
            });
        if !valid {
            diagnostics.push(finding(
                path,
                root,
                format!("{label}.{field} must be a non-empty string array"),
            ));
        }
    }
    if !object
        .get("signed_bin_index")
        .is_some_and(Value::is_boolean)
    {
        diagnostics.push(finding(
            path,
            root,
            format!("{label}.signed_bin_index must be a boolean"),
        ));
    }
    for field in [
        "mass_unit",
        "ordering",
        "uniqueness",
        "zero_mass_records",
        "availability",
        "grid_binding",
    ] {
        if !non_empty_string(object.get(field)) {
            diagnostics.push(finding(
                path,
                root,
                format!("{label}.{field} must be a non-empty string"),
            ));
        }
    }
}
