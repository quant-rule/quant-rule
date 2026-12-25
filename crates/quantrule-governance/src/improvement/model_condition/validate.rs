//! Strict field validation helpers for a model-condition document.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};

pub(super) fn optional_finite_number(
    document: &Map<String, Value>,
    path: &Path,
    key: &str,
) -> Result<Option<f64>, String> {
    match document.get(key) {
        None => Ok(None),
        Some(value) => value
            .as_f64()
            .filter(|value| value.is_finite())
            .map(Some)
            .ok_or_else(|| format!("{} {key} must be a finite number", path.display())),
    }
}

pub(super) fn optional_bool(
    document: &Map<String, Value>,
    path: &Path,
    key: &str,
) -> Result<Option<bool>, String> {
    match document.get(key) {
        None => Ok(None),
        Some(Value::Bool(value)) => Ok(Some(*value)),
        Some(_) => Err(format!("{} {key} must be a boolean", path.display())),
    }
}

pub(super) fn optional_positive_int(
    document: &Map<String, Value>,
    path: &Path,
    key: &str,
) -> Result<Option<i64>, String> {
    match document.get(key) {
        None => Ok(None),
        Some(value) => value
            .as_i64()
            .filter(|value| *value > 0)
            .map(Some)
            .ok_or_else(|| format!("{} {key} must be a positive integer", path.display())),
    }
}

pub(super) fn optional_string(
    document: &Map<String, Value>,
    path: &Path,
    key: &str,
) -> Result<Option<String>, String> {
    match document.get(key) {
        None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(format!("{} {key} must be a string", path.display())),
    }
}

pub(super) fn event_id_list(
    document: &Map<String, Value>,
    path: &Path,
    singular: &str,
    plural: &str,
) -> Result<Vec<String>, String> {
    let single = document.get(singular);
    let multiple = document.get(plural);
    if single.is_some() && multiple.is_some() {
        return Err(format!(
            "{} must not set both {singular} and {plural}",
            path.display()
        ));
    }
    if let Some(multiple) = multiple {
        let values = multiple.as_array().filter(|values| {
            !values.is_empty()
                && values
                    .iter()
                    .all(|value| value.as_str().is_some_and(|text| !text.is_empty()))
        });
        let Some(values) = values else {
            return Err(format!(
                "{} {plural} must be a non-empty string list",
                path.display()
            ));
        };
        let mut seen = BTreeSet::new();
        let mut output = Vec::new();
        for value in values {
            let value = value.as_str().unwrap_or("").to_owned();
            if !seen.insert(value.clone()) {
                return Err(format!(
                    "{} {plural} must not contain duplicates",
                    path.display()
                ));
            }
            output.push(value);
        }
        return Ok(output);
    }
    if let Some(single) = single
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
    {
        return Ok(vec![single.to_owned()]);
    }
    Err(format!(
        "{} {singular} or {plural} must name events",
        path.display()
    ))
}

pub(super) fn non_negative_int(
    document: &Map<String, Value>,
    path: &Path,
    key: &str,
    required: bool,
) -> Result<(), String> {
    match document.get(key) {
        None if !required => Ok(()),
        Some(value) if value.as_i64().is_some_and(|value| value >= 0) => Ok(()),
        _ => Err(format!(
            "{0} {key} must be a non-negative integer",
            path.display()
        )),
    }
}

pub(super) fn positive_int(
    document: &Map<String, Value>,
    path: &Path,
    key: &str,
) -> Result<(), String> {
    match document.get(key) {
        None => Ok(()),
        Some(value) if value.as_i64().is_some_and(|value| value >= 1) => Ok(()),
        _ => Err(format!(
            "{} {key} must be a positive integer",
            path.display()
        )),
    }
}

pub(super) fn member(
    document: &Map<String, Value>,
    path: &Path,
    key: &str,
    allowed: &[&str],
) -> Result<(), String> {
    match document.get(key) {
        None => Ok(()),
        Some(value) if value.as_str().is_some_and(|value| allowed.contains(&value)) => Ok(()),
        _ => Err(format!(
            "{} {key} must be one of {allowed:?}",
            path.display()
        )),
    }
}
