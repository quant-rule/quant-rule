//! Readings CSV loading for the model-claim evaluator.
//!
//! The loader keeps all reading columns as strings so a claim can select its
//! own source and state columns without the evaluator inventing a schema.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::improvement::model_eval;

use super::Row;

/// Resolve a bundle's canonical instrument identity from provenance or its
/// normalized label (`INSTRUMENT-YYYY`/`INSTRUMENT_YYYY` -> `INSTRUMENT`).
pub(super) fn bundle_instrument(label: &str, path: &Path) -> String {
    let provenance = fs::read_to_string(path.join("provenance.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    if let Some(document) = provenance.as_ref() {
        for pointer in [
            "/instrument",
            "/spec/instrument",
            "/config/data/instrument",
            "/config/instrument",
        ] {
            if let Some(value) = document
                .pointer(pointer)
                .and_then(serde_json::Value::as_str)
                .map(str::trim)
                .filter(|text| !text.is_empty())
            {
                return value.to_owned();
            }
        }
    }
    let trimmed = label.trim();
    if let Some((stem, suffix)) = trimmed.rsplit_once(['-', '_'])
        && !stem.is_empty()
        && suffix.len() == 4
        && suffix.bytes().all(|byte| byte.is_ascii_digit())
    {
        return stem.to_owned();
    }
    trimmed.to_owned()
}

pub(super) fn read_readings(path: &Path, timeframe: Option<i64>) -> Result<Vec<Row>, String> {
    let (header, rows) = read_csv(&path.join("readings.csv"))?;
    let index = |name: &str| header.iter().position(|field| field == name);
    let (Some(tf), Some(bar), Some(close), Some(high), Some(low)) = (
        index("timeframe_secs"),
        index("bar"),
        index("close"),
        index("high"),
        index("low"),
    ) else {
        return Err(format!(
            "{}: readings header is missing required columns",
            path.display()
        ));
    };
    let Some(timestamp) = index("timestamp") else {
        return Err(format!(
            "{}: readings header is missing required timestamp column",
            path.display()
        ));
    };
    let atr = index("atr");
    let mut values = Vec::new();
    for row in rows {
        let (Ok(timeframe_value), Ok(bar_value), Ok(close_value), Ok(high_value), Ok(low_value)) = (
            row.get(tf).map_or("", String::as_str).parse::<i64>(),
            row.get(bar).map_or("", String::as_str).parse::<i64>(),
            row.get(close).map_or("", String::as_str).parse::<f64>(),
            row.get(high).map_or("", String::as_str).parse::<f64>(),
            row.get(low).map_or("", String::as_str).parse::<f64>(),
        ) else {
            continue;
        };
        if timeframe.is_some_and(|timeframe| timeframe != timeframe_value) {
            continue;
        }
        let mut fields = BTreeMap::new();
        for (index, column) in header.iter().enumerate() {
            if let Some(value) = row.get(index) {
                fields.insert(column.clone(), value.clone());
            }
        }
        values.push(Row {
            bar: bar_value,
            timestamp: row.get(timestamp).and_then(|value| value.parse().ok()),
            timeframe_secs: timeframe_value,
            close: close_value,
            high: high_value,
            low: low_value,
            atr: atr
                .and_then(|index| row.get(index))
                .and_then(|value| value.parse().ok())
                .filter(|value: &f64| value.is_finite() && *value > 0.0),
            values: fields,
        });
    }
    let timeframe_secs = timeframe
        .or_else(|| values.first().map(|row| row.timeframe_secs))
        .unwrap_or(0);
    let shape: Vec<(i64, Option<i64>)> =
        values.iter().map(|row| (row.bar, row.timestamp)).collect();
    model_eval::validate_series(
        &format!("{}/readings.csv", path.display()),
        timeframe_secs,
        &shape,
    )?;
    Ok(values)
}

pub(super) fn read_csv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut lines = text.lines();
    let header = lines
        .next()
        .unwrap_or("")
        .split(',')
        .map(|value| value.trim().trim_matches('"').to_owned())
        .collect();
    Ok((
        header,
        lines
            .map(|line| {
                line.split(',')
                    .map(|value| value.trim().trim_matches('"').to_owned())
                    .collect()
            })
            .collect(),
    ))
}
