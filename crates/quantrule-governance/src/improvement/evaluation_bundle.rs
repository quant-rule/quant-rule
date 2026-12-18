//! Compose closed domain-model artifacts into one research evaluation bundle.
//!
//! A domain artifact is a closed slice: it publishes only its own readings and
//! owned events. Research evaluation of a typed claim still needs the shared
//! ATR outcome denominator and, for a context premise, state columns or target
//! events owned by another model line. This module joins already-published
//! artifacts on their common bar identity without recomputing any measurement.
//! It is research tooling and never changes a model artifact or model output.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SCHEMA: &str = "quantrule.evaluation-bundle/v1";
const REQUIRED_READINGS: [&str; 8] = [
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
];
const OPTIONAL_IDENTITY: [&str; 1] = ["available_at"];
const REQUIRED_EVENTS: [&str; 5] = [
    "timeframe_secs",
    "event_index",
    "event_code",
    "occurred_bar_index",
    "available_bar_index",
];

type Csv = (Vec<String>, Vec<Vec<String>>);

struct MergedReadings {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    common: Vec<String>,
}

/// Run `qr-governance improvement evaluation-bundle`.
///
/// # Errors
///
/// Returns a message for invalid arguments, an unreadable source artifact, a
/// conflicting base row/column, or a write failure.
pub fn run(args: &[String]) -> Result<(), String> {
    let (sources, out) = parse_args(args)?;
    let manifest = build(&sources, &out)?;
    println!(
        "ok evaluation bundle readings={} events={} -> {}",
        manifest["readings_rows"],
        manifest["events_rows"],
        out.display()
    );
    Ok(())
}

fn parse_args(args: &[String]) -> Result<(Vec<(String, PathBuf)>, PathBuf), String> {
    let mut sources = Vec::new();
    let mut out = None;
    let mut labels = BTreeSet::new();
    let mut index = 0;
    while index < args.len() {
        let name = args[index].as_str();
        let mut value = || -> Result<String, String> {
            index += 1;
            args.get(index)
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match name {
            "--source" => {
                let raw = value()?;
                let (label, path) = raw
                    .split_once('=')
                    .ok_or_else(|| "--source must be NAME=DIR".to_owned())?;
                let label = label.trim();
                let path = path.trim();
                if label.is_empty() || path.is_empty() {
                    return Err("--source must be NAME=DIR".to_owned());
                }
                if !labels.insert(label.to_owned()) {
                    return Err(format!("--source repeats label {label}"));
                }
                sources.push((label.to_owned(), PathBuf::from(path)));
            }
            "--out" => out = Some(PathBuf::from(value()?)),
            other => return Err(format!("unknown argument {other}")),
        }
        index += 1;
    }
    let Some(out) = out else {
        return Err("--out is required".to_owned());
    };
    if sources.is_empty() {
        return Err("at least one --source NAME=DIR is required".to_owned());
    }
    sources.sort_by(|left, right| left.0.cmp(&right.0));
    Ok((sources, out))
}

fn build(sources: &[(String, PathBuf)], out: &Path) -> Result<Value, String> {
    let mut sources = sources.to_vec();
    sources.sort_by(|left, right| left.0.cmp(&right.0));
    let sources = &sources;
    fs::create_dir_all(out).map_err(|error| format!("cannot create {}: {error}", out.display()))?;
    let loaded_readings: Vec<(String, PathBuf, Csv)> = sources
        .iter()
        .map(|(label, path)| {
            let csv = read_csv(&path.join("readings.csv"))?;
            Ok((label.clone(), path.clone(), csv))
        })
        .collect::<Result<_, String>>()?;
    let readings = merge_readings(&loaded_readings)?;
    let loaded_events: Vec<(String, PathBuf, Csv)> = sources
        .iter()
        .map(|(label, path)| {
            let csv = read_csv(&path.join("events.csv"))?;
            Ok((label.clone(), path.clone(), csv))
        })
        .collect::<Result<_, String>>()?;
    let events = merge_events(&loaded_events)?;
    let readings_bytes = render_csv(&readings.columns, &readings.rows);
    let events_bytes = render_csv(&events.0, &events.1);
    fs::write(out.join("readings.csv"), &readings_bytes)
        .map_err(|error| format!("cannot write readings.csv: {error}"))?;
    fs::write(out.join("events.csv"), &events_bytes)
        .map_err(|error| format!("cannot write events.csv: {error}"))?;
    let mut source_values = Vec::new();
    for (label, path) in sources {
        let mut value = json!({
            "name": label,
            "readings_sha256": file_digest(&path.join("readings.csv"))?,
            "events_sha256": file_digest(&path.join("events.csv"))?,
        });
        let provenance = path.join("provenance.json");
        if provenance.is_file() {
            value["provenance_sha256"] = json!(file_digest(&provenance)?);
        }
        source_values.push(value);
    }
    let manifest = json!({
        "schema": SCHEMA,
        "sources": source_values,
        "common_columns": readings.common,
        "readings_columns": readings.columns.len(),
        "readings_rows": readings.rows.len(),
        "readings_sha256": sha256_hex(&readings_bytes),
        "events_columns": events.0.len(),
        "events_rows": events.1.len(),
        "events_sha256": sha256_hex(&events_bytes),
    });
    fs::write(
        out.join("evaluation-manifest.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&manifest)
                .map_err(|error| format!("cannot encode manifest: {error}"))?
        ),
    )
    .map_err(|error| format!("cannot write evaluation-manifest.json: {error}"))?;
    Ok(manifest)
}

fn merge_readings(sources: &[(String, PathBuf, Csv)]) -> Result<MergedReadings, String> {
    let first = &sources[0];
    let header = &first.2.0;
    for column in REQUIRED_READINGS {
        if !header.iter().any(|value| value == column) {
            return Err(format!(
                "{}: readings header is missing required column {column}",
                first.1.join("readings.csv").display()
            ));
        }
    }
    let has_available_at = header.iter().any(|value| value == "available_at");
    if has_available_at
        && !OPTIONAL_IDENTITY
            .iter()
            .all(|column| header.contains(&(*column).to_owned()))
    {
        return Err("available_at must be present in every source artifact or none".to_owned());
    }
    for (label, path, (other_header, _)) in sources {
        for column in REQUIRED_READINGS {
            if !other_header.iter().any(|value| value == column) {
                return Err(format!(
                    "{label} ({}): readings header is missing required column {column}",
                    path.join("readings.csv").display()
                ));
            }
        }
        if other_header.iter().any(|value| value == "available_at") != has_available_at {
            return Err(format!(
                "{label}: available_at must be present in every source artifact or none"
            ));
        }
    }
    let mut common: Vec<String> = REQUIRED_READINGS
        .iter()
        .map(|column| (*column).to_owned())
        .collect();
    if has_available_at {
        common.extend(OPTIONAL_IDENTITY.iter().map(|column| (*column).to_owned()));
    }
    let common_set: BTreeSet<&str> = common.iter().map(String::as_str).collect();
    let mut extra_columns: BTreeSet<String> = BTreeSet::new();
    for (label, path, (other_header, _)) in sources {
        let mut seen_here = BTreeSet::new();
        for column in other_header {
            if common_set.contains(column.as_str()) {
                continue;
            }
            if !seen_here.insert(column.clone()) {
                return Err(format!("{label} repeats reading column {column}"));
            }
            if !extra_columns.insert(column.clone()) {
                return Err(format!(
                    "reading column {column} is published by more than one source (including {} {})",
                    label,
                    path.join("readings.csv").display()
                ));
            }
        }
    }
    let mut columns = common.clone();
    columns.extend(extra_columns.iter().cloned());
    let column_index =
        |header: &[String], name: &str| header.iter().position(|value| value == name);
    let mut keyed: BTreeMap<(i64, i64), BTreeMap<String, String>> = BTreeMap::new();
    let mut key_sources: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for (label, path, (source_header, source_rows)) in sources {
        let indexes: BTreeMap<&str, usize> = columns
            .iter()
            .filter_map(|column| {
                column_index(source_header, column).map(|position| (column.as_str(), position))
            })
            .collect();
        let source_extras: Vec<&str> = extra_columns
            .iter()
            .filter(|column| column_index(source_header, column).is_some())
            .map(String::as_str)
            .collect();
        let mut seen_keys = BTreeSet::new();
        for row in source_rows {
            let timeframe = parse_i64(
                row.get(indexes["timeframe_secs"])
                    .map_or("", String::as_str),
                label,
                path,
                "timeframe_secs",
            )?;
            let bar = parse_i64(
                row.get(indexes["bar"]).map_or("", String::as_str),
                label,
                path,
                "bar",
            )?;
            let key = (timeframe, bar);
            if !seen_keys.insert(key) {
                return Err(format!(
                    "{label} ({}): duplicate readings row at timeframe {timeframe} bar {bar}",
                    path.join("readings.csv").display()
                ));
            }
            *key_sources.entry(key).or_insert(0) += 1;
            let mut common_values = Vec::with_capacity(common.len());
            for column in &common {
                let position = indexes
                    .get(column.as_str())
                    .copied()
                    .ok_or_else(|| format!("{label}: readings header lacks {column}"))?;
                common_values.push((
                    column.clone(),
                    row.get(position).cloned().unwrap_or_default(),
                ));
            }
            let Some(existing) = keyed.get_mut(&key) else {
                let mut merged = BTreeMap::new();
                for (column, value) in common_values {
                    merged.insert(column, value);
                }
                for column in &source_extras {
                    let position = indexes[column];
                    merged.insert(
                        (*column).to_owned(),
                        row.get(position).cloned().unwrap_or_default(),
                    );
                }
                keyed.insert(key, merged);
                continue;
            };
            for (column, value) in common_values {
                if existing.get(&column) != Some(&value) {
                    return Err(format!(
                        "{label} ({}): base reading {column} differs from another source at timeframe {timeframe} bar {bar}",
                        path.join("readings.csv").display()
                    ));
                }
            }
            for column in &source_extras {
                let position = indexes[column];
                let value = row.get(position).cloned().unwrap_or_default();
                if existing
                    .insert((*column).to_owned(), value.clone())
                    .is_some_and(|previous| previous != value)
                {
                    return Err(format!(
                        "{label}: duplicate reading column {column} at timeframe {timeframe} bar {bar}"
                    ));
                }
            }
        }
    }
    if let Some((key, count)) = key_sources
        .iter()
        .find(|(_, count)| **count != sources.len())
    {
        return Err(format!(
            "every source must publish the same readings rows; timeframe {} bar {} appears in {count} of {} sources",
            key.0,
            key.1,
            sources.len()
        ));
    }
    let output_rows: Vec<Vec<String>> = keyed
        .values()
        .map(|row| {
            columns
                .iter()
                .map(|column| row.get(column).cloned().unwrap_or_default())
                .collect()
        })
        .collect();
    Ok(MergedReadings {
        columns,
        rows: output_rows,
        common,
    })
}

fn merge_events(sources: &[(String, PathBuf, Csv)]) -> Result<Csv, String> {
    let first_header = &sources[0].2.0;
    for column in REQUIRED_EVENTS {
        if !first_header.iter().any(|value| value == column) {
            return Err(format!(
                "{}: events header is missing required column {column}",
                sources[0].1.join("events.csv").display()
            ));
        }
    }
    for (label, path, (header, _)) in sources.iter().skip(1) {
        if header != first_header {
            return Err(format!(
                "{label} ({}): events header differs from {}",
                path.join("events.csv").display(),
                sources[0].1.join("events.csv").display()
            ));
        }
    }
    let index = |name: &str| {
        first_header
            .iter()
            .position(|value| value == name)
            .unwrap_or(0)
    };
    let event_index = index("event_index");
    let mut rows: Vec<Vec<String>> = Vec::new();
    for (_, _, (_, source_rows)) in sources {
        rows.extend(source_rows.iter().cloned());
    }
    let mut sort_columns: Vec<usize> = [
        "timeframe_secs",
        "available_bar_index",
        "occurred_bar_index",
        "event_code",
        "direction_code",
        "source_code",
        "occurred_at",
    ]
    .iter()
    .filter_map(|column| first_header.iter().position(|value| value == column))
    .collect();
    sort_columns.dedup();
    rows.sort_by(|left, right| {
        for column in &sort_columns {
            let left_value = left.get(*column).map_or("", String::as_str);
            let right_value = right.get(*column).map_or("", String::as_str);
            let order = numeric_or_text(left_value, right_value);
            if order != std::cmp::Ordering::Equal {
                return order;
            }
        }
        left.cmp(right)
    });
    let mut counts: BTreeMap<String, i64> = BTreeMap::new();
    for row in &mut rows {
        let timeframe = row
            .get(index("timeframe_secs"))
            .cloned()
            .unwrap_or_else(|| "0".to_owned());
        if let Some(position) = row.get_mut(event_index) {
            let next = counts.entry(timeframe).or_insert(0);
            *position = next.to_string();
            *next += 1;
        }
    }
    Ok((first_header.clone(), rows))
}

fn numeric_or_text(left: &str, right: &str) -> std::cmp::Ordering {
    match (left.parse::<i64>(), right.parse::<i64>()) {
        (Ok(left), Ok(right)) => left.cmp(&right),
        _ => left.cmp(right),
    }
}

fn parse_i64(value: &str, label: &str, path: &Path, column: &str) -> Result<i64, String> {
    value.parse::<i64>().map_err(|_| {
        format!(
            "{label} ({}): {column} is not an integer: {value}",
            path.join("readings.csv").display()
        )
    })
}

fn read_csv(path: &Path) -> Result<Csv, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| format!("{} has no header", path.display()))?
        .split(',')
        .map(|value| value.trim().trim_matches('"').to_owned())
        .collect();
    let rows = lines
        .map(|line| {
            line.split(',')
                .map(|value| value.trim().trim_matches('"').to_owned())
                .collect()
        })
        .collect();
    Ok((header, rows))
}

fn render_csv(header: &[String], rows: &[Vec<String>]) -> Vec<u8> {
    let mut text = String::new();
    text.push_str(&header.join(","));
    text.push('\n');
    for row in rows {
        text.push_str(&row.join(","));
        text.push('\n');
    }
    text.into_bytes()
}

fn file_digest(path: &Path) -> Result<String, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    Ok(sha256_hex(&bytes))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut digest = Sha256::new();
    digest.update(bytes);
    format!("{:x}", digest.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    fn root(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "qr-evaluation-bundle-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temp tree");
        path
    }

    fn artifact(root: &Path, name: &str, readings: &str, events: &str) -> PathBuf {
        let path = root.join(name);
        fs::create_dir_all(&path).expect("artifact dir");
        fs::write(path.join("readings.csv"), readings).expect("readings");
        fs::write(path.join("events.csv"), events).expect("events");
        path
    }

    const EVENTS: &str = "timeframe_secs,event_index,event_code,occurred_bar_index,available_bar_index,direction_code,source_code,occurred_at\n";
    const READINGS: &str = "timeframe_secs,bar,timestamp,open,high,low,close,volume,available_at";
    const EVENTS_A: &str = "timeframe_secs,event_index,event_code,occurred_bar_index,available_bar_index,direction_code,source_code,occurred_at\n3600,0,10,1,1,1,1,100\n";
    const EVENTS_B: &str = "timeframe_secs,event_index,event_code,occurred_bar_index,available_bar_index,direction_code,source_code,occurred_at\n3600,0,9,0,0,-1,1,99\n";

    #[test]
    fn joins_columns_and_events_independent_of_source_order() {
        let base = root("join");
        let a = artifact(
            &base,
            "a",
            &format!("{READINGS},ema\n3600,0,10,100,101,99,100,1,100,1\n"),
            EVENTS_A,
        );
        let b = artifact(
            &base,
            "b",
            &format!("{READINGS},atr\n3600,0,10,100,101,99,100,1,100,2\n"),
            EVENTS_B,
        );
        let out_one = base.join("out-one");
        let out_two = base.join("out-two");
        build(
            &[("a".to_owned(), a.clone()), ("b".to_owned(), b.clone())],
            &out_one,
        )
        .expect("first build");
        build(&[("b".to_owned(), b), ("a".to_owned(), a)], &out_two).expect("reordered build");
        let readings = fs::read(out_one.join("readings.csv")).expect("readings");
        assert_eq!(
            readings,
            fs::read(out_two.join("readings.csv")).expect("readings")
        );
        let text = String::from_utf8(readings).expect("utf8");
        assert_eq!(
            text.lines().next(),
            Some("timeframe_secs,bar,timestamp,open,high,low,close,volume,available_at,atr,ema")
        );
        let events =
            String::from_utf8(fs::read(out_one.join("events.csv")).expect("events")).expect("utf8");
        let lines: Vec<&str> = events.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[1].contains(",9,"));
        assert!(lines[1].starts_with("3600,0,9,"));
        assert!(lines[2].starts_with("3600,1,10,"));
        let manifest: Value = serde_json::from_slice(
            &fs::read(out_one.join("evaluation-manifest.json")).expect("manifest"),
        )
        .expect("json");
        assert_eq!(manifest["schema"], SCHEMA);
        assert_eq!(manifest["readings_rows"], 1);
        assert_eq!(manifest["events_rows"], 2);
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn rejects_conflicting_base_values_and_duplicate_columns() {
        let base = root("conflict");
        let a = artifact(
            &base,
            "a",
            &format!("{READINGS},ema\n3600,0,10,100,101,99,100,1,100,1\n"),
            EVENTS,
        );
        let mismatched = artifact(
            &base,
            "b",
            &format!("{READINGS},atr\n3600,0,10,100,102,99,100,1,100,2\n"),
            EVENTS,
        );
        let error = build(
            &[
                ("a".to_owned(), a.clone()),
                ("b".to_owned(), mismatched.clone()),
            ],
            &base.join("out-one"),
        )
        .expect_err("base mismatch");
        assert!(error.contains("base reading high differs"), "{error}");
        let duplicate = artifact(
            &base,
            "c",
            &format!("{READINGS},ema\n3600,0,10,100,101,99,100,1,100,3\n"),
            EVENTS,
        );
        let error = build(
            &[("a".to_owned(), a), ("c".to_owned(), duplicate)],
            &base.join("out-two"),
        )
        .expect_err("duplicate column");
        assert!(error.contains("ema"), "{error}");
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn requires_identical_event_headers_and_required_columns() {
        let base = root("headers");
        let a = artifact(
            &base,
            "a",
            &format!("{READINGS},ema\n3600,0,10,100,101,99,100,1,100,1\n"),
            EVENTS_A,
        );
        let different = artifact(
            &base,
            "b",
            &format!("{READINGS},atr\n3600,0,10,100,101,99,100,1,100,1\n"),
            "timeframe_secs,event_index,event_code,occurred_bar_index,available_bar_index,direction_code,source_code\n",
        );
        let error = build(
            &[("a".to_owned(), a), ("b".to_owned(), different)],
            &base.join("out"),
        )
        .expect_err("header mismatch");
        assert!(error.contains("events header differs"), "{error}");
        let missing = artifact(
            &base,
            "c",
            "timeframe_secs,bar,timestamp,open,high,low,close\n3600,0,10,100,101,99,100\n",
            EVENTS,
        );
        let error = build(&[("c".to_owned(), missing)], &base.join("out-missing"))
            .expect_err("missing required reading column");
        assert!(error.contains("volume"), "{error}");
        let _ = fs::remove_dir_all(base);
    }

    #[test]
    fn argument_parser_requires_sources_and_out_and_sorts_labels() {
        let error = parse_args(&[]).expect_err("missing args");
        assert!(error.contains("--out"), "{error}");
        let (sources, out) = parse_args(&[
            "--source".to_owned(),
            "b=/tmp/b".to_owned(),
            "--source".to_owned(),
            "a=/tmp/a".to_owned(),
            "--out".to_owned(),
            "/tmp/out".to_owned(),
        ])
        .expect("parsed");
        assert_eq!(sources[0].0, "a");
        assert_eq!(out, PathBuf::from("/tmp/out"));
        let duplicate = parse_args(&[
            "--source".to_owned(),
            "a=/tmp/a".to_owned(),
            "--source".to_owned(),
            "a=/tmp/b".to_owned(),
            "--out".to_owned(),
            "/tmp/out".to_owned(),
        ])
        .expect_err("duplicate label");
        assert!(duplicate.contains("repeats label"), "{duplicate}");
    }
}
