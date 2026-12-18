//! Typed model-claim evaluation.
//!
//! The model publishes a causal as-of state and one typed claim per indicator
//! or event. `model-prediction` owns the directional barrier evaluation; this
//! module dispatches a registered claim to the evaluation that matches its
//! type. It reads a recorded bundle and never feeds a result back into the
//! model or a strategy.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{feasibility, model_eval, model_prediction, store};
use crate::research::stats::inverse_normal_cdf;
use interaction::evaluate_interaction;
use outcomes::{READING_METRICS, outcome_for};
use stats::{
    Effect, cluster_count, contrast_se, mean, quintile_monotonicity, random_p, risk_lcbs, spearman,
    top_bottom_ratio,
};

const SCHEMA: &str = "quantrule.model-claim/v1";

#[derive(Clone)]
struct Args {
    bundles: Vec<(String, PathBuf)>,
    claim_id: String,
    registry: PathBuf,
    claims: PathBuf,
    partition: String,
    split_start: Option<String>,
    split_end: Option<String>,
    timeframe: Option<i64>,
    cost_bps: f64,
    seed: u64,
    primary_cells: usize,
    random_draws: usize,
    shuffle_draws: usize,
    min_instruments: usize,
    out: PathBuf,
}

#[derive(Clone)]
struct Claim {
    id: String,
    subject: String,
    kind: String,
    claim_type: String,
    metric: String,
    horizon: i64,
    target_atr: Option<f64>,
    stop_atr: Option<f64>,
    baseline: Option<String>,
    source_column: Option<String>,
    target_claim: Option<String>,
    state_column: Option<String>,
    state_all: Option<Value>,
    state_values: Option<Vec<i64>>,
    state_min: Option<f64>,
    state_max: Option<f64>,
    min_effect: Option<f64>,
    calibration: Option<Value>,
    expected_direction: String,
}

#[derive(Clone)]
struct Row {
    bar: i64,
    timestamp: Option<i64>,
    timeframe_secs: i64,
    close: f64,
    high: f64,
    low: f64,
    atr: Option<f64>,
    values: BTreeMap<String, String>,
}

#[derive(Clone)]
struct Entry {
    bundle: usize,
    bar: i64,
    value: f64,
    outcome: f64,
}

/// Run `qr-governance improvement model-claim`.
///
/// # Errors
///
/// Returns a message for invalid input, an unsupported claim type, or a write
/// failure.
pub fn run(args: &[String]) -> Result<(), String> {
    let parsed = parse_args(args)?;
    let claim = load_claim(&parsed)?;
    fs::create_dir_all(&parsed.out)
        .map_err(|error| format!("cannot create {}: {error}", parsed.out.display()))?;
    let document = match claim.claim_type.as_str() {
        "context" if claim.metric == "interaction_delta" => evaluate_interaction(&claim, &parsed)?,
        "direction" | "context" => direction::evaluate(&claim, &parsed)?,
        "magnitude" | "risk" => evaluate_reading_claim(&claim, &parsed)?,
        "structure" => evaluate_reading_claim(&claim, &parsed)?,
        "diagnostic" => return Err("a diagnostic claim has no tradeable evaluation".to_owned()),
        "legacy" => return Err("a legacy claim is not evaluable; classify it first".to_owned()),
        other => return Err(format!("unknown claim type {other}")),
    };
    store::write_json(&parsed.out.join("claim.json"), &document)?;
    fs::write(parsed.out.join("claim.md"), output::markdown(&document))
        .map_err(|error| format!("cannot write claim.md: {error}"))?;
    println!(
        "ok {} {} verdict={} -> {}",
        claim.id,
        claim.claim_type,
        document["verdict"].as_str().unwrap_or(""),
        parsed.out.display()
    );
    Ok(())
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut bundles = Vec::new();
    let mut claim_id = None;
    let mut registry = PathBuf::from("docs/registry/indicators.json");
    let mut claims = PathBuf::from("docs/registry/validation.json");
    let mut partition = "model_dev".to_owned();
    let mut split_start = None;
    let mut split_end = None;
    let mut timeframe = None;
    let mut cost_bps = 0.0;
    let mut seed = 0_u64;
    let mut primary_cells = 1_usize;
    let mut random_draws = 1000_usize;
    let mut shuffle_draws = 1000_usize;
    let mut min_instruments = 1_usize;
    let mut out = None;
    let mut index = 0;
    while index < args.len() {
        let name = args[index].as_str();
        let value = |index: &mut usize| -> Result<String, String> {
            *index += 1;
            args.get(*index)
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match name {
            "--bundle" => {
                let raw = value(&mut index)?;
                let (label, path) = raw
                    .split_once('=')
                    .ok_or_else(|| "--bundle must be NAME=DIR".to_owned())?;
                if label.trim().is_empty() || path.trim().is_empty() {
                    return Err("--bundle must be NAME=DIR".to_owned());
                }
                bundles.push((label.trim().to_owned(), PathBuf::from(path.trim())));
            }
            "--claim-id" => claim_id = Some(value(&mut index)?),
            "--registry" => registry = PathBuf::from(value(&mut index)?),
            "--claims" => claims = PathBuf::from(value(&mut index)?),
            "--partition" => partition = value(&mut index)?,
            "--split-start" => split_start = Some(value(&mut index)?),
            "--split-end" => split_end = Some(value(&mut index)?),
            "--timeframe" => {
                timeframe = Some(
                    value(&mut index)?
                        .parse()
                        .map_err(|_| "--timeframe must be an integer".to_owned())?,
                );
            }
            "--cost-bps" => {
                cost_bps = value(&mut index)?
                    .parse()
                    .map_err(|_| "--cost-bps must be a number".to_owned())?;
            }
            "--seed" => {
                seed = value(&mut index)?
                    .parse()
                    .map_err(|_| "--seed must be an integer".to_owned())?;
            }
            "--primary-cells" => {
                primary_cells = value(&mut index)?
                    .parse()
                    .map_err(|_| "--primary-cells must be an integer".to_owned())?;
            }
            "--random-draws" => {
                random_draws = value(&mut index)?
                    .parse()
                    .map_err(|_| "--random-draws must be an integer".to_owned())?;
            }
            "--shuffle-draws" => {
                shuffle_draws = value(&mut index)?
                    .parse()
                    .map_err(|_| "--shuffle-draws must be an integer".to_owned())?;
            }
            "--min-instruments" => {
                min_instruments = value(&mut index)?
                    .parse()
                    .map_err(|_| "--min-instruments must be an integer".to_owned())?;
            }
            "--out" => out = Some(PathBuf::from(value(&mut index)?)),
            other => return Err(format!("unknown argument {other}")),
        }
        index += 1;
    }
    let Some(claim_id) = claim_id.filter(|value| !value.trim().is_empty()) else {
        return Err("--claim-id is required".to_owned());
    };
    let Some(out) = out else {
        return Err("--out is required".to_owned());
    };
    if bundles.is_empty() {
        return Err("--bundle is required".to_owned());
    }
    if primary_cells == 0 {
        return Err("--primary-cells must be positive".to_owned());
    }
    Ok(Args {
        bundles,
        claim_id,
        registry,
        claims,
        partition,
        split_start,
        split_end,
        timeframe,
        cost_bps,
        seed,
        primary_cells,
        random_draws,
        shuffle_draws,
        min_instruments,
        out,
    })
}

fn load_claim(args: &Args) -> Result<Claim, String> {
    let document = store::read_json(&args.claims)?;
    let flat = claim_loader::load_claim_value(&document, &args.claim_id)?;
    let claim = &flat;
    let text = |field: &str| claim.get(field).and_then(Value::as_str).map(str::to_owned);
    let number = |field: &str| claim.get(field).and_then(Value::as_f64);
    let claim_type = text("claim_type").unwrap_or_default();
    let horizon = claim
        .get("horizon_bars")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if claim_type != "legacy" && claim_type != "diagnostic" && horizon <= 0.0 {
        return Err(format!(
            "claim {} has no positive horizon_bars",
            args.claim_id
        ));
    }
    let values = claim
        .get("state_values")
        .and_then(Value::as_array)
        .map(|values| values.iter().filter_map(Value::as_i64).collect::<Vec<_>>());
    Ok(Claim {
        id: args.claim_id.clone(),
        subject: text("subject").unwrap_or_else(|| args.claim_id.clone()),
        kind: text("kind").unwrap_or_default(),
        claim_type,
        metric: text("metric").unwrap_or_default(),
        horizon: horizon as i64,
        target_atr: number("target_atr"),
        stop_atr: number("stop_atr"),
        baseline: text("baseline"),
        source_column: text("source_column"),
        target_claim: text("target_claim"),
        state_column: text("state_column"),
        state_all: claim
            .get("state_all")
            .cloned()
            .filter(|value| !value.is_null()),
        state_values: values,
        state_min: number("state_min"),
        state_max: number("state_max"),
        min_effect: number("min_effect"),
        calibration: claim.get("calibration").cloned(),
        expected_direction: text("expected_direction").unwrap_or_else(|| "increase".to_owned()),
    })
}

fn evaluate_reading_claim(claim: &Claim, args: &Args) -> Result<Value, String> {
    if claim.claim_type == "context" && claim.metric == "interaction_delta" {
        return evaluate_interaction(claim, args);
    }
    let metric = if claim.metric == "path_reaction" {
        "range_atr"
    } else {
        claim.metric.as_str()
    };
    if !READING_METRICS.contains(&metric) {
        return Err(format!(
            "claim {} has unsupported metric {}; supported metrics are {}",
            claim.id,
            claim.metric,
            READING_METRICS.join(", ")
        ));
    }
    let event_code = if claim.kind == "event" {
        let key = if claim.subject.is_empty() {
            claim.id.as_str()
        } else {
            claim.subject.as_str()
        };
        Some(event_code(&args.registry, key)?)
    } else {
        None
    };
    let split_start = parse_split(args.split_start.as_deref(), false);
    let split_end = parse_split(args.split_end.as_deref(), true);
    let mut bundles = Vec::new();
    for (bundle_index, (name, path)) in args.bundles.iter().enumerate() {
        let rows = read_readings(path, args.timeframe)?;
        let index_by_bar: BTreeMap<i64, usize> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| (row.bar, index))
            .collect();
        let entries = if let Some(code) = event_code {
            event_entries(
                bundle_index,
                &EventQuery {
                    path,
                    rows: &rows,
                    index_by_bar: &index_by_bar,
                    code,
                    timeframe: args.timeframe,
                    horizon: claim.horizon,
                    metric,
                    split_start,
                    split_end,
                },
            )?
        } else {
            indicator_entries(
                bundle_index,
                &rows,
                claim,
                claim.horizon,
                metric,
                split_start,
                split_end,
            )?
        };
        let all_entries = all_bar_entries(
            bundle_index,
            &rows,
            claim.horizon,
            metric,
            split_start,
            split_end,
        )?;
        bundles.push(BundleData {
            name: name.clone(),
            entries,
            all_entries,
        });
    }
    let entries: Vec<Entry> = bundles
        .iter()
        .flat_map(|bundle| bundle.entries.clone())
        .collect();
    if entries.is_empty() {
        return Err("the claim has no evaluable entries".to_owned());
    }
    let all_entries: Vec<Entry> = bundles
        .iter()
        .flat_map(|bundle| bundle.all_entries.clone())
        .collect();
    let effect = effect_for(claim, &entries, &all_entries, args.seed, args.random_draws);
    let verdict = verdict_for(claim, &entries, &effect);
    let alpha = 0.05;
    let corrected_alpha = alpha / args.primary_cells as f64;
    let z_corrected = inverse_normal_cdf(1.0 - corrected_alpha / 2.0);
    let (effect_lcb_corrected, effect_ucb_corrected) =
        corrected_contrast_bounds(&effect, z_corrected);
    let (rank_ic_lcb_corrected, top_bottom_ratio_lcb_corrected) =
        if claim.claim_type == "risk" && claim.kind != "event" {
            stats::risk_lcbs(
                &entries,
                claim.horizon,
                args.seed,
                args.random_draws,
                corrected_alpha / 2.0,
            )
        } else {
            (None, None)
        };
    let campaign_verdict = verdict_for_campaign(
        claim,
        &entries,
        &effect,
        effect_lcb_corrected,
        effect_ucb_corrected,
        rank_ic_lcb_corrected,
        top_bottom_ratio_lcb_corrected,
        corrected_alpha,
    );
    Ok(json!({
        "schema": SCHEMA,
        "claim_id": claim.id,
        "claim_type": claim.claim_type,
        "metric": claim.metric,
        "baseline": claim.baseline,
        "target_claim": claim.target_claim,
        "partition": args.partition,
        "horizon_bars": claim.horizon,
        "cost_bps": args.cost_bps,
        "seed": args.seed,
        "alpha": alpha,
        "primary_cells": args.primary_cells,
        "corrected_alpha": corrected_alpha,
        "n": entries.len(),
        "clusters": cluster_count(&entries, claim.horizon),
        "effect": effect.value,
        "effect_lcb": effect.lcb,
        "effect_ucb": effect.ucb,
        "effect_lcb_corrected": effect_lcb_corrected,
        "effect_ucb_corrected": effect_ucb_corrected,
        "effect_ratio": effect.ratio,
        "lcb_method": effect.lcb_method,
        "coverage": effect.coverage,
        "rank_ic": effect.rank_ic,
        "expected_direction": claim.expected_direction,
        "rank_ic_lcb": effect.rank_ic_lcb,
        "rank_ic_lcb_corrected": rank_ic_lcb_corrected,
        "top_bottom_ratio": effect.top_bottom_ratio,
        "top_bottom_ratio_lcb": effect.top_bottom_ratio_lcb,
        "top_bottom_ratio_lcb_corrected": top_bottom_ratio_lcb_corrected,
        "monotonicity": effect.monotonicity,
        "random_p": effect.random_p,
        "stability": if claim.claim_type == "risk" { risk_stability(&entries) } else { Value::Null },
        "instruments": bundles.iter().map(|bundle| {
            let values: Vec<f64> = bundle.entries.iter().map(|entry| entry.value).collect();
            let outcomes: Vec<f64> = bundle.entries.iter().map(|entry| entry.outcome).collect();
            json!({
                "name": bundle.name,
                "n": bundle.entries.len(),
                "mean": mean(&bundle.entries.iter().map(|entry| entry.outcome).collect::<Vec<_>>()),
                "rank_ic": spearman(&values, &outcomes),
            })
        }).collect::<Vec<_>>(),
        "verdict": verdict,
        "campaign_verdict": campaign_verdict,
        "criteria": {
            "min_effect": claim.min_effect,
            "calibration": claim.calibration,
        },
        "limitations": [
            "Magnitude and risk claims are evaluated on the recorded readings/events; no execution or P&L.",
            "Rank and ratio metrics are descriptive; the calibration threshold is the pre-registered criterion.",
            "A missing reading or a non-positive ATR yields no entry, not a fabricated zero."
        ]
    }))
}

struct BundleData {
    name: String,
    entries: Vec<Entry>,
    all_entries: Vec<Entry>,
}

fn read_readings(path: &Path, timeframe: Option<i64>) -> Result<Vec<Row>, String> {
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

fn indicator_entries(
    bundle: usize,
    rows: &[Row],
    claim: &Claim,
    horizon: i64,
    metric: &str,
    split_start: Option<i64>,
    split_end: Option<i64>,
) -> Result<Vec<Entry>, String> {
    let Some(column) = &claim.source_column else {
        return Ok(Vec::new());
    };
    let mut entries = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let Some(value) = row
            .values
            .get(column)
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite())
        else {
            continue;
        };
        let Some(outcome) = outcome_for(rows, index, horizon, metric)? else {
            continue;
        };
        if !within_split(row.timestamp, split_start, split_end) {
            continue;
        }
        entries.push(Entry {
            bundle,
            bar: row.bar,
            value,
            outcome,
        });
    }
    Ok(entries)
}

fn all_bar_entries(
    bundle: usize,
    rows: &[Row],
    horizon: i64,
    metric: &str,
    split_start: Option<i64>,
    split_end: Option<i64>,
) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let Some(outcome) = outcome_for(rows, index, horizon, metric)? else {
            continue;
        };
        if !within_split(row.timestamp, split_start, split_end) {
            continue;
        }
        entries.push(Entry {
            bundle,
            bar: row.bar,
            value: 0.0,
            outcome,
        });
    }
    Ok(entries)
}

struct EventQuery<'a> {
    path: &'a Path,
    rows: &'a [Row],
    index_by_bar: &'a BTreeMap<i64, usize>,
    code: u64,
    timeframe: Option<i64>,
    horizon: i64,
    metric: &'a str,
    split_start: Option<i64>,
    split_end: Option<i64>,
}

fn event_entries(bundle: usize, query: &EventQuery<'_>) -> Result<Vec<Entry>, String> {
    let (header, values) = read_csv(&query.path.join("events.csv"))?;
    let index = |name: &str| header.iter().position(|field| field == name);
    let (Some(event_code), Some(available), Some(direction), Some(tf)) = (
        index("event_code"),
        index("available_bar_index"),
        index("direction_code"),
        index("timeframe_secs"),
    ) else {
        return Err(format!(
            "{}: events header is missing required columns",
            query.path.display()
        ));
    };
    let mut entries = Vec::new();
    for row in values {
        let Ok(event) = row
            .get(event_code)
            .map_or("", String::as_str)
            .parse::<u64>()
        else {
            continue;
        };
        if event != query.code {
            continue;
        }
        let Ok(available) = row.get(available).map_or("", String::as_str).parse::<i64>() else {
            continue;
        };
        let Ok(timeframe_value) = row.get(tf).map_or("", String::as_str).parse::<i64>() else {
            continue;
        };
        if query
            .timeframe
            .is_some_and(|timeframe| timeframe != timeframe_value)
        {
            continue;
        }
        let direction = row
            .get(direction)
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(0);
        let Some(index) = query.index_by_bar.get(&available).copied() else {
            continue;
        };
        let Some(outcome) = outcome_for(query.rows, index, query.horizon, query.metric)? else {
            continue;
        };
        let timestamp = query.rows[index].timestamp;
        if !within_split(timestamp, query.split_start, query.split_end) {
            continue;
        }
        entries.push(Entry {
            bundle,
            bar: available,
            value: direction as f64,
            outcome,
        });
    }
    entries.sort_by_key(|entry| entry.bar);
    Ok(entries)
}

fn within_split(timestamp: Option<i64>, start: Option<i64>, end: Option<i64>) -> bool {
    timestamp.is_some_and(|timestamp| {
        start.is_none_or(|start| timestamp >= start) && end.is_none_or(|end| timestamp <= end)
    })
}

fn parse_split(value: Option<&str>, end: bool) -> Option<i64> {
    let value = value?;
    let days = feasibility::parse_date_text(value)?;
    Some(days * 86_400 + if end { 86_399 } else { 0 })
}

fn effect_for(claim: &Claim, entries: &[Entry], all: &[Entry], seed: u64, draws: usize) -> Effect {
    let coverage = (!all.is_empty()).then(|| entries.len() as f64 / all.len() as f64);
    if claim.kind == "event" {
        let conditional = mean(
            &entries
                .iter()
                .map(|entry| entry.outcome)
                .collect::<Vec<_>>(),
        );
        let baseline = mean(&all.iter().map(|entry| entry.outcome).collect::<Vec<_>>());
        let value = conditional
            .zip(baseline)
            .map(|(conditional, baseline)| conditional - baseline);
        let ratio = conditional
            .zip(baseline)
            .and_then(|(conditional, baseline)| {
                (baseline.abs() > f64::EPSILON).then_some(conditional / baseline)
            });
        let random_p = random_p(
            entries,
            all,
            seed,
            draws,
            claim.expected_direction == "decrease",
        );
        let mut event_counts: BTreeMap<(usize, i64), usize> = BTreeMap::new();
        for entry in entries {
            *event_counts.entry((entry.bundle, entry.bar)).or_insert(0) += 1;
        }
        let mut non_event = Vec::new();
        for entry in all {
            if let Some(count) = event_counts.get_mut(&(entry.bundle, entry.bar))
                && *count > 0
            {
                *count -= 1;
                continue;
            }
            non_event.push(entry);
        }
        let event_refs: Vec<&Entry> = entries.iter().collect();
        let (lcb, ucb) = if all.is_empty() || non_event.is_empty() {
            (None, None)
        } else {
            let factor = non_event.len() as f64 / all.len() as f64;
            value
                .zip(contrast_se(&event_refs, &non_event, claim.horizon))
                .map(|(value, se)| {
                    let margin = 1.96 * se * factor;
                    (Some(value - margin), Some(value + margin))
                })
                .unwrap_or((None, None))
        };
        return Effect {
            value,
            lcb,
            ucb,
            ratio,
            rank_ic: None,
            rank_ic_lcb: None,
            top_bottom_ratio: None,
            top_bottom_ratio_lcb: None,
            monotonicity: None,
            coverage,
            random_p,
            lcb_method: Some("cluster_contrast"),
        };
    }
    let values: Vec<f64> = entries.iter().map(|entry| entry.value).collect();
    let outcomes: Vec<f64> = entries.iter().map(|entry| entry.outcome).collect();
    let rank_ic = spearman(&values, &outcomes);
    let top_bottom_ratio = top_bottom_ratio(entries);
    if claim.claim_type == "risk" {
        let (rank_ic_lcb, top_bottom_ratio_lcb) =
            risk_lcbs(entries, claim.horizon, seed, draws, 0.025);
        let monotonicity = quintile_monotonicity(entries);
        return Effect {
            value: rank_ic,
            lcb: rank_ic_lcb,
            ucb: None,
            ratio: None,
            rank_ic,
            rank_ic_lcb,
            top_bottom_ratio,
            top_bottom_ratio_lcb,
            monotonicity,
            coverage,
            random_p: None,
            lcb_method: Some("cluster_bootstrap"),
        };
    }
    let mut sorted = entries.to_vec();
    sorted.sort_by(|left, right| left.value.total_cmp(&right.value));
    let half = (sorted.len() / 2).max(1);
    let low_refs: Vec<&Entry> = sorted[..half].iter().collect();
    let high_refs: Vec<&Entry> = sorted[sorted.len() - half..].iter().collect();
    let low = mean(
        &sorted[..half]
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    );
    let high = mean(
        &sorted[sorted.len() - half..]
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    );
    let difference = high.zip(low).map(|(high, low)| high - low);
    let ratio = high
        .zip(low)
        .and_then(|(high, low)| (low.abs() > f64::EPSILON).then_some(high / low));
    let (lcb, ucb) = difference
        .zip(contrast_se(&high_refs, &low_refs, claim.horizon))
        .map(|(value, se)| (Some(value - 1.96 * se), Some(value + 1.96 * se)))
        .unwrap_or((None, None));
    Effect {
        value: difference,
        lcb,
        ucb,
        ratio,
        rank_ic,
        rank_ic_lcb: None,
        top_bottom_ratio,
        top_bottom_ratio_lcb: None,
        monotonicity: None,
        coverage,
        random_p: None,
        lcb_method: Some("cluster_contrast"),
    }
}

fn risk_stability(entries: &[Entry]) -> Value {
    let mut grouped: BTreeMap<usize, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        grouped.entry(entry.bundle).or_default().push(entry);
    }
    let mut total = 0_usize;
    let mut positive = 0_usize;
    for values in grouped.values() {
        let left: Vec<f64> = values.iter().map(|entry| entry.value).collect();
        let right: Vec<f64> = values.iter().map(|entry| entry.outcome).collect();
        if let Some(rank_ic) = spearman(&left, &right) {
            total += 1;
            if rank_ic > 0.0 {
                positive += 1;
            }
        }
    }
    json!({
        "bundles": total,
        "positive_rank_ic_bundles": positive,
        "positive_share": (total > 0).then(|| positive as f64 / total as f64),
    })
}

fn verdict_for(claim: &Claim, entries: &[Entry], effect: &Effect) -> Value {
    if entries.len() < 200 {
        return json!("insufficient");
    }
    if claim.claim_type == "risk" {
        let calibration = claim.calibration.as_ref().and_then(Value::as_object);
        let target_coverage = calibration
            .and_then(|calibration| calibration.get("target_coverage"))
            .and_then(Value::as_f64);
        let min_rank_ic = calibration
            .and_then(|calibration| calibration.get("min_rank_ic"))
            .and_then(Value::as_f64);
        let min_ratio = calibration
            .and_then(|calibration| calibration.get("min_ratio"))
            .and_then(Value::as_f64);
        let coverage_ok = target_coverage
            .is_none_or(|minimum| effect.coverage.is_some_and(|value| value >= minimum));
        let rank_ok = min_rank_ic.is_none_or(|minimum| {
            effect.rank_ic.is_some_and(|value| value >= minimum)
                && effect.rank_ic_lcb.is_some_and(|value| value > 0.0)
        });
        let ratio_ok = min_ratio.is_none_or(|minimum| {
            effect
                .top_bottom_ratio
                .is_some_and(|value| value >= minimum)
                && effect.top_bottom_ratio_lcb.is_some_and(|value| value > 1.0)
        });
        return json!(if coverage_ok && rank_ok && ratio_ok {
            "pass"
        } else {
            "fail"
        });
    }
    let minimum = claim.min_effect.unwrap_or(0.0);
    if claim.expected_direction == "decrease" {
        let effect_ok = effect.value.is_some_and(|value| value <= -minimum);
        let ucb_ok = effect.ucb.is_none_or(|value| value < 0.0);
        return json!(if effect_ok && ucb_ok { "pass" } else { "fail" });
    }
    let effect_ok = effect.value.is_some_and(|value| value >= minimum);
    let lcb_ok = effect.lcb.is_none_or(|value| value > 0.0);
    json!(if effect_ok && lcb_ok { "pass" } else { "fail" })
}
fn corrected_contrast_bounds(effect: &Effect, z_corrected: f64) -> (Option<f64>, Option<f64>) {
    let value = effect.value;
    let (Some(value), Some(lcb), Some(ucb)) = (value, effect.lcb, effect.ucb) else {
        return (None, None);
    };
    let margin = ((ucb - lcb) / 2.0) * (z_corrected / 1.96);
    (Some(value - margin), Some(value + margin))
}

#[allow(clippy::too_many_arguments)]
fn verdict_for_campaign(
    claim: &Claim,
    entries: &[Entry],
    effect: &Effect,
    effect_lcb_corrected: Option<f64>,
    effect_ucb_corrected: Option<f64>,
    rank_ic_lcb_corrected: Option<f64>,
    top_bottom_ratio_lcb_corrected: Option<f64>,
    corrected_alpha: f64,
) -> Value {
    if entries.len() < 200 {
        return json!("insufficient");
    }
    if claim.claim_type == "risk" {
        let calibration = claim.calibration.as_ref().and_then(Value::as_object);
        let target_coverage = calibration
            .and_then(|calibration| calibration.get("target_coverage"))
            .and_then(Value::as_f64);
        let min_rank_ic = calibration
            .and_then(|calibration| calibration.get("min_rank_ic"))
            .and_then(Value::as_f64);
        let min_ratio = calibration
            .and_then(|calibration| calibration.get("min_ratio"))
            .and_then(Value::as_f64);
        let coverage_ok = target_coverage
            .is_none_or(|minimum| effect.coverage.is_some_and(|value| value >= minimum));
        let rank_ok = min_rank_ic.is_none_or(|minimum| {
            effect.rank_ic.is_some_and(|value| value >= minimum)
                && rank_ic_lcb_corrected.is_some_and(|value| value > 0.0)
        });
        let ratio_ok = min_ratio.is_none_or(|minimum| {
            effect
                .top_bottom_ratio
                .is_some_and(|value| value >= minimum)
                && top_bottom_ratio_lcb_corrected.is_some_and(|value| value > 1.0)
        });
        return json!(if coverage_ok && rank_ok && ratio_ok {
            "pass"
        } else {
            "fail"
        });
    }
    let minimum = claim.min_effect.unwrap_or(0.0);
    let controls_ok = effect
        .random_p
        .is_none_or(|p_value| p_value <= corrected_alpha);
    if !controls_ok {
        return json!("fail");
    }
    if claim.expected_direction == "decrease" {
        let effect_ok = effect.value.is_some_and(|value| value <= -minimum);
        let ucb_ok = effect_ucb_corrected.is_none_or(|value| value < 0.0);
        return json!(if effect_ok && ucb_ok { "pass" } else { "fail" });
    }
    let effect_ok = effect.value.is_some_and(|value| value >= minimum);
    let lcb_ok = effect_lcb_corrected.is_none_or(|value| value > 0.0);
    json!(if effect_ok && lcb_ok { "pass" } else { "fail" })
}

fn event_code(registry: &Path, id: &str) -> Result<u64, String> {
    let document = store::read_json(registry)?;
    document
        .get("events")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|event| event.get("id").and_then(Value::as_str) == Some(id))
        .and_then(|event| event.get("code"))
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("event {id} is not registered"))
}

fn read_csv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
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

mod claim_loader;
mod direction;
mod interaction;
mod outcomes;
mod output;

mod stats;

#[cfg(test)]
mod tests;
