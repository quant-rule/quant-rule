//! Metric aggregation, controls, folds, and prediction parsing for the
//! model-prediction command.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::eval::{
    optional_float, outcome_for, read_csv, state_clause_matches, state_matches_for, year_of,
};
use super::{Args, BundleData, Entry, Metrics, Prediction, Row, StateGate};
use crate::research::eval;
use crate::research::random::Random;

pub(super) fn evaluate_metrics(
    bundles: &[BundleData],
    entries: &[Entry],
    args: &Args,
    z: f64,
    state_only: bool,
) -> Metrics {
    let scoped: Vec<&Entry> = if state_only {
        entries.iter().filter(|entry| entry.state_ok).collect()
    } else {
        entries.iter().collect()
    };
    let stats = eval::cluster_stats(
        &scoped
            .iter()
            .map(|entry| (entry.bundle, entry.bar, entry.outcome.hit))
            .collect::<Vec<_>>(),
        args.horizon,
    );
    let hits = scoped.iter().filter(|entry| entry.outcome.hit).count();
    let base = weighted_base(&scoped, state_only);
    let hit_rate = stats.hit_rate;
    let lift = hit_rate.zip(base).map(|(hit, base)| hit - base);
    let (lift_lcb, lcb_method) = if let Some(se) = stats.se {
        (eval::lower(lift, Some(se), z), "cluster")
    } else {
        (None, "cluster")
    };
    let back_lag = args.back_lag.unwrap_or(args.horizon);
    let mut back_hits = 0;
    let mut back_total = 0;
    for entry in &scoped {
        let bundle = &bundles[entry.bundle];
        let Some(index) = bundle.index_by_bar.get(&(entry.bar - back_lag)).copied() else {
            continue;
        };
        if state_only
            && bundle
                .state_gate
                .as_ref()
                .is_some_and(|gate| !state_matches_for(&bundle.rows[index], gate, entry.direction))
        {
            continue;
        }
        if let Some(outcome) = outcome_for(&bundle.rows, index, entry.direction, args) {
            back_total += 1;
            back_hits += usize::from(outcome.hit);
        }
    }
    let back_rate = (back_total > 0).then(|| back_hits as f64 / back_total as f64);
    let random_draws = random_control(bundles, args, state_only);
    let shuffle_draws = shuffle_control(&scoped, args);
    let random_summary = hit_rate.and_then(|hit| eval::control_summary(hit, &random_draws));
    let shuffle_summary = hit_rate.and_then(|hit| eval::control_summary(hit, &shuffle_draws));
    let raw_predictions = bundles.iter().map(|bundle| bundle.raw_predictions).sum();
    Metrics {
        scope: if state_only { "state" } else { "unconditional" },
        n: stats.n,
        predictions: raw_predictions,
        coverage: if raw_predictions > 0 {
            stats.n as f64 / raw_predictions as f64
        } else {
            0.0
        },
        purged: bundles.iter().map(|bundle| bundle.purged).sum(),
        gaps: bundles.iter().map(|bundle| bundle.gaps).sum(),
        clusters: stats.clusters,
        hits,
        hit_rate,
        base_rate: base,
        lift,
        lift_lcb,
        lcb_method,
        cluster_se: stats.se,
        random_mean: mean_optional(&random_draws),
        random_p95: eval::percentile(&random_draws, 0.95),
        random_p: random_summary.map(|summary| summary.p),
        random_summary,
        shuffle_mean: mean_optional(&shuffle_draws),
        shuffle_p95: eval::percentile(&shuffle_draws, 0.95),
        shuffle_p: shuffle_summary.map(|summary| summary.p),
        shuffle_summary,
        back_lag_rate: back_rate,
        back_lag_n: back_total,
        back_lag_lift: back_rate.zip(base).map(|(rate, base)| rate - base),
        replication: positive_instruments(bundles, args, state_only),
        instruments: instrument_metrics(bundles, args, state_only),
        folds: fold_metrics(&scoped, args, state_only),
        regime_folds: regime_folds(bundles, &scoped, args, state_only),
    }
}

fn weighted_base(entries: &[&Entry], state_only: bool) -> Option<f64> {
    let values: Vec<f64> = entries
        .iter()
        .filter_map(|entry| {
            if state_only {
                entry.state_base_rate
            } else {
                entry.base_rate
            }
        })
        .collect();
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

pub(super) fn random_control(
    bundles: &[BundleData],
    args: &Args,
    state_only: bool,
) -> Vec<Option<f64>> {
    if args.random_draws == 0 {
        return Vec::new();
    }
    let block_len = usize::try_from(args.horizon.max(1)).unwrap_or(1).max(1);
    let mut base_hits: Vec<Vec<(i64, Vec<bool>)>> = Vec::with_capacity(bundles.len());
    for bundle in bundles {
        let base = if state_only {
            bundle.state_base.as_ref()
        } else {
            Some(&bundle.base)
        };
        let mut by_direction = Vec::new();
        if let Some(base) = base {
            for direction in [-1_i64, 1_i64] {
                let Some(stats) = base.get(&direction) else {
                    continue;
                };
                let hits: Vec<bool> = stats
                    .valid_indices
                    .iter()
                    .filter_map(|index| {
                        outcome_for(&bundle.rows, *index, direction, args)
                            .map(|outcome| outcome.hit)
                    })
                    .collect();
                if !hits.is_empty() {
                    by_direction.push((direction, hits));
                }
            }
        }
        base_hits.push(by_direction);
    }
    let mut rng = Random::new(args.seed);
    let mut draws = Vec::new();
    for _ in 0..args.random_draws {
        let mut hits = 0;
        let mut total = 0;
        for (bundle, base) in bundles.iter().zip(&base_hits) {
            let mut counts = BTreeMap::new();
            for entry in bundle
                .entries
                .iter()
                .filter(|entry| !state_only || entry.state_ok)
            {
                *counts.entry(entry.direction).or_insert(0_usize) += 1;
            }
            for (direction, hits_vec) in base {
                let Some(count) = counts.get(direction).copied() else {
                    continue;
                };
                if count == 0 || hits_vec.is_empty() {
                    continue;
                }
                let width = block_len.min(hits_vec.len());
                let mut sampled = 0;
                while sampled < count {
                    let start = rng.randbelow(hits_vec.len() as u64) as usize;
                    for offset in 0..width {
                        if sampled >= count {
                            break;
                        }
                        hits += usize::from(hits_vec[(start + offset) % hits_vec.len()]);
                        total += 1;
                        sampled += 1;
                    }
                }
            }
        }
        draws.push((total > 0).then(|| hits as f64 / total as f64));
    }
    draws
}

pub(super) fn shuffle_control(entries: &[&Entry], args: &Args) -> Vec<Option<f64>> {
    if args.shuffle_draws == 0 {
        return Vec::new();
    }
    let block_len = usize::try_from(args.horizon.max(1)).unwrap_or(1).max(1);
    let mut rng = Random::new(args.seed + 1);
    let mut by_bundle: BTreeMap<usize, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        by_bundle.entry(entry.bundle).or_default().push(entry);
    }
    for values in by_bundle.values_mut() {
        values.sort_by_key(|entry| entry.bar);
    }
    let mut draws = Vec::new();
    for _ in 0..args.shuffle_draws {
        let mut hits = 0;
        let mut total = 0;
        for values in by_bundle.values() {
            let mut blocks: Vec<Vec<i64>> = values
                .chunks(block_len)
                .map(|chunk| chunk.iter().map(|entry| entry.direction).collect())
                .collect();
            rng.shuffle(&mut blocks);
            let directions: Vec<i64> = blocks.into_iter().flatten().collect();
            for (entry, direction) in values.iter().zip(directions) {
                if let Some(hit) = entry.hit_by_direction.get(&direction) {
                    hits += usize::from(*hit);
                    total += 1;
                }
            }
        }
        draws.push((total > 0).then(|| hits as f64 / total as f64));
    }
    draws
}

fn mean_optional(values: &[Option<f64>]) -> Option<f64> {
    let valid: Vec<f64> = values.iter().filter_map(|value| *value).collect();
    (!valid.is_empty()).then(|| valid.iter().sum::<f64>() / valid.len() as f64)
}

fn instrument_entries<'a>(
    bundles: &'a [BundleData],
    state_only: bool,
) -> BTreeMap<String, Vec<&'a Entry>> {
    let mut grouped: BTreeMap<String, Vec<&'a Entry>> = BTreeMap::new();
    for bundle in bundles {
        for entry in &bundle.entries {
            if !state_only || entry.state_ok {
                grouped
                    .entry(bundle.instrument.clone())
                    .or_default()
                    .push(entry);
            }
        }
    }
    grouped
}

pub(super) fn positive_instruments(bundles: &[BundleData], args: &Args, state_only: bool) -> usize {
    instrument_entries(bundles, state_only)
        .values()
        .filter(|entries| {
            instrument_metric(entries, args, state_only)["positive"].as_bool() == Some(true)
        })
        .count()
}

fn instrument_metric(entries: &[&Entry], args: &Args, state_only: bool) -> Value {
    let stats = eval::cluster_stats(
        &entries
            .iter()
            .map(|entry| (entry.bundle, entry.bar, entry.outcome.hit))
            .collect::<Vec<_>>(),
        args.horizon,
    );
    let base = weighted_base(entries, state_only);
    let lift = stats.hit_rate.zip(base).map(|(hit, base)| hit - base);
    json!({
        "n": stats.n, "clusters": stats.clusters, "hit_rate": stats.hit_rate,
        "base_rate": base, "lift": lift,
        "positive": stats.n >= args.min_instrument_events && lift.is_some_and(|lift| lift > 0.0)
    })
}

pub(super) fn instrument_metrics(
    bundles: &[BundleData],
    args: &Args,
    state_only: bool,
) -> BTreeMap<String, Value> {
    instrument_entries(bundles, state_only)
        .into_iter()
        .map(|(instrument, entries)| (instrument, instrument_metric(&entries, args, state_only)))
        .collect()
}

pub(super) fn regime_folds(
    bundles: &[BundleData],
    entries: &[&Entry],
    args: &Args,
    state_only: bool,
) -> BTreeMap<String, Value> {
    let mut grouped: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        if let Some(regime) = &bundles[entry.bundle].regime {
            grouped.entry(regime.clone()).or_default().push(*entry);
        }
    }
    let mut result = BTreeMap::new();
    for (regime, values) in grouped {
        let stats = eval::cluster_stats(
            &values
                .iter()
                .map(|entry| (entry.bundle, entry.bar, entry.outcome.hit))
                .collect::<Vec<_>>(),
            args.horizon,
        );
        let base_values: Vec<f64> = values
            .iter()
            .filter_map(|entry| {
                if state_only {
                    entry.state_fold_base_rate
                } else {
                    entry.fold_base_rate
                }
            })
            .collect();
        let base = (!base_values.is_empty())
            .then(|| base_values.iter().sum::<f64>() / base_values.len() as f64);
        result.insert(
            regime,
            json!({
                "n": stats.n, "clusters": stats.clusters, "hit_rate": stats.hit_rate,
                "base_rate": base, "lift": stats.hit_rate.zip(base).map(|(hit, base)| hit - base)
            }),
        );
    }
    result
}

fn fold_metrics(entries: &[&Entry], args: &Args, state_only: bool) -> BTreeMap<String, Value> {
    let mut grouped: BTreeMap<i64, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        if let Some(year) = entry.timestamp.and_then(year_of) {
            grouped.entry(year).or_default().push(entry);
        }
    }
    let mut result = BTreeMap::new();
    for (year, values) in grouped {
        let stats = eval::cluster_stats(
            &values
                .iter()
                .map(|entry| (entry.bundle, entry.bar, entry.outcome.hit))
                .collect::<Vec<_>>(),
            args.horizon,
        );
        let base_values: Vec<f64> = values
            .iter()
            .filter_map(|entry| {
                if state_only {
                    entry.state_fold_base_rate
                } else {
                    entry.fold_base_rate
                }
            })
            .collect();
        let base = (!base_values.is_empty())
            .then(|| base_values.iter().sum::<f64>() / base_values.len() as f64);
        result.insert(
            year.to_string(),
            json!({
                "n": stats.n, "clusters": stats.clusters, "hit_rate": stats.hit_rate,
                "base_rate": base, "lift": stats.hit_rate.zip(base).map(|(hit, base)| hit - base)
            }),
        );
    }
    result
}

pub(super) fn reading_predictions(rows: &[Row], column: &str) -> Result<Vec<Prediction>, String> {
    let Some(first) = rows.first() else {
        return Ok(Vec::new());
    };
    if !first.states.contains_key(column) {
        return Err(format!(
            "readings header is missing prediction column: {column}"
        ));
    }
    let mut predictions = Vec::new();
    for row in rows {
        let Some(value) = row
            .states
            .get(column)
            .and_then(|value| optional_float(value))
        else {
            continue;
        };
        let prediction = if value > 0.0 {
            1
        } else if value < 0.0 {
            -1
        } else {
            0
        };
        predictions.push(Prediction {
            timeframe: row.timeframe,
            bar: row.bar,
            timestamp: row.timestamp,
            prediction,
        });
    }
    Ok(predictions)
}

pub(super) fn event_predictions(
    root: &Path,
    event_code: u64,
    timeframe: i64,
    rows: &[Row],
) -> Result<Vec<Prediction>, String> {
    let path = root.join("events.csv");
    let (header, values) = read_csv(&path)?;
    let index = |name: &str| header.iter().position(|field| field == name);
    let (Some(code), Some(available), Some(direction), Some(tf)) = (
        index("event_code"),
        index("available_bar_index"),
        index("direction_code"),
        index("timeframe_secs"),
    ) else {
        return Err(format!(
            "{}: events header is missing required columns",
            path.display()
        ));
    };
    let timestamps: BTreeMap<i64, Option<i64>> =
        rows.iter().map(|row| (row.bar, row.timestamp)).collect();
    let mut by_bar: BTreeMap<i64, i64> = BTreeMap::new();
    for row in values {
        let Ok(row_code) = row.get(code).map_or("", String::as_str).parse::<u64>() else {
            continue;
        };
        if row_code != event_code {
            continue;
        }
        let Ok(row_timeframe) = row.get(tf).map_or("", String::as_str).parse::<i64>() else {
            continue;
        };
        if row_timeframe != timeframe {
            continue;
        }
        let Ok(bar) = row.get(available).map_or("", String::as_str).parse::<i64>() else {
            continue;
        };
        let direction = row
            .get(direction)
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(0);
        *by_bar.entry(bar).or_insert(0) += direction.signum();
    }
    let mut predictions = Vec::new();
    for (bar, value) in by_bar {
        let prediction = value.signum();
        predictions.push(Prediction {
            timeframe,
            bar,
            timestamp: timestamps.get(&bar).copied().flatten(),
            prediction,
        });
    }
    Ok(predictions)
}

/// Whether a CSV row matches every state clause.
pub(in crate::improvement) fn state_matches_csv(
    fields: &BTreeMap<String, String>,
    gate: &StateGate,
) -> bool {
    gate.clauses
        .iter()
        .all(|clause| state_clause_matches(clause, fields, 0))
}
