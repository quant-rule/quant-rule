//! Structure path-reaction and interaction-delta evaluators. These are
//! research-only evaluation helpers; they never feed a result back into the
//! model or strategy.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::research::stats::inverse_normal_cdf;

use super::{
    Args, Claim, Entry, EventQuery, Row, SCHEMA, contrast_se, event_code, event_entries,
    indicator_entries, load_claim, mean, outcomes::READING_METRICS, parse_split, read_csv,
    read_readings, within_split,
};

pub(super) fn evaluate_interaction(claim: &Claim, args: &Args) -> Result<Value, String> {
    let target_id = claim
        .target_claim
        .clone()
        .ok_or_else(|| format!("context claim {} has no target_claim", claim.id))?;
    let mut target_args = args.clone();
    target_args.claim_id = target_id;
    let target = load_claim(&target_args)?;
    let reading_target = READING_METRICS.contains(&target.metric.as_str());
    let direction_target = !reading_target && target.claim_type == "direction";
    if !reading_target && !direction_target {
        return Err(format!(
            "interaction_delta target claim {} uses unsupported outcome metric {} or claim type {}",
            target.id, target.metric, target.claim_type
        ));
    }
    let target_event_code = if target.kind == "event" {
        let key = if target.subject.is_empty() {
            target.id.as_str()
        } else {
            target.subject.as_str()
        };
        Some(event_code(&args.registry, key)?)
    } else {
        None
    };
    let split_start = parse_split(args.split_start.as_deref(), false);
    let split_end = parse_split(args.split_end.as_deref(), true);
    let clauses = claim_state_clauses(claim)?;
    let mut in_state = Vec::new();
    let mut out_state = Vec::new();
    for (bundle_index, (_, path)) in args.bundles.iter().enumerate() {
        let rows = read_readings(path, args.timeframe)?;
        let index_by_bar: BTreeMap<i64, usize> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| (row.bar, index))
            .collect();
        let entries = if direction_target {
            directional_entries(&DirectionContext {
                bundle: bundle_index,
                path,
                rows: &rows,
                index_by_bar: &index_by_bar,
                target: &target,
                target_event_code,
                timeframe: args.timeframe,
                split_start,
                split_end,
            })?
        } else if let Some(code) = target_event_code {
            event_entries(
                bundle_index,
                &EventQuery {
                    path,
                    rows: &rows,
                    index_by_bar: &index_by_bar,
                    code,
                    timeframe: args.timeframe,
                    horizon: target.horizon,
                    metric: &target.metric,
                    split_start,
                    split_end,
                    state: None,
                },
            )?
        } else {
            indicator_entries(
                bundle_index,
                &rows,
                &target,
                target.horizon,
                &target.metric,
                split_start,
                split_end,
            )?
        };
        for entry in entries {
            let Some(index) = index_by_bar.get(&entry.bar).copied() else {
                continue;
            };
            let direction =
                if direction_target || (target_event_code.is_some() && target.kind == "event") {
                    entry.value.signum() as i64
                } else {
                    0
                };
            if state_matches(&clauses, &rows[index].values, direction) {
                in_state.push(entry);
            } else {
                out_state.push(entry);
            }
        }
    }
    if in_state.is_empty() || out_state.is_empty() {
        return Err(format!(
            "the interaction claim has no evaluable in/out state entries (in={}, out={})",
            in_state.len(),
            out_state.len()
        ));
    }
    let inside = mean(
        &in_state
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    );
    let outside = mean(
        &out_state
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    );
    let effect = inside
        .zip(outside)
        .map(|(inside, outside)| inside - outside);
    let standard_error = contrast_se(
        &in_state.iter().collect::<Vec<_>>(),
        &out_state.iter().collect::<Vec<_>>(),
        target.horizon,
    );
    let lcb = effect
        .zip(standard_error)
        .map(|(effect, se)| effect - 1.96 * se);
    let ucb = effect
        .zip(standard_error)
        .map(|(effect, se)| effect + 1.96 * se);
    let primary_cells = args.primary_cells;
    let corrected_alpha = 0.05 / primary_cells as f64;
    let z_corrected = inverse_normal_cdf(1.0 - corrected_alpha / 2.0);
    let lcb_corrected = effect
        .zip(standard_error)
        .map(|(effect, se)| effect - z_corrected * se);
    let ucb_corrected = effect
        .zip(standard_error)
        .map(|(effect, se)| effect + z_corrected * se);
    let verdict = if in_state.len() + out_state.len() < 200 {
        json!("insufficient")
    } else if claim.expected_direction == "decrease" {
        json!(
            if effect.is_some_and(|value| value <= -claim.min_effect.unwrap_or(0.0))
                && ucb.is_none_or(|value| value < 0.0)
            {
                "pass"
            } else {
                "fail"
            }
        )
    } else if effect.is_some_and(|value| value >= claim.min_effect.unwrap_or(0.0))
        && lcb.is_none_or(|value| value > 0.0)
    {
        json!("pass")
    } else {
        json!("fail")
    };
    let campaign_verdict = if in_state.len() + out_state.len() < 200 {
        json!("insufficient")
    } else if claim.expected_direction == "decrease" {
        json!(
            if effect.is_some_and(|value| value <= -claim.min_effect.unwrap_or(0.0))
                && ucb_corrected.is_none_or(|value| value < 0.0)
            {
                "pass"
            } else {
                "fail"
            }
        )
    } else if effect.is_some_and(|value| value >= claim.min_effect.unwrap_or(0.0))
        && lcb_corrected.is_none_or(|value| value > 0.0)
    {
        json!("pass")
    } else {
        json!("fail")
    };
    let limitations = if direction_target {
        json!([
            "Interaction delta compares the target direction claim's causal barrier outcome inside and outside the declared state gate.",
            "Same-bar target and stop ambiguity is excluded, never resolved in the favourable direction.",
            "It is context only and never selects a side."
        ])
    } else {
        json!([
            "Interaction delta compares the target claim's forward outcome inside and outside the declared state gate.",
            "It is context only and never selects a side."
        ])
    };
    Ok(json!({
        "schema": SCHEMA,
        "claim_id": claim.id,
        "claim_type": claim.claim_type,
        "metric": claim.metric,
        "target_claim": target.id,
        "target_metric": target.metric,
        "baseline": claim.baseline,
        "partition": args.partition,
        "horizon_bars": claim.horizon,
        "cost_bps": args.cost_bps,
        "seed": args.seed,
        "alpha": 0.05,
        "primary_cells": primary_cells,
        "corrected_alpha": corrected_alpha,
        "expected_direction": claim.expected_direction,
        "n": in_state.len() + out_state.len(),
        "effect": effect,
        "effect_lcb": lcb,
        "effect_ucb": ucb,
        "effect_lcb_corrected": lcb_corrected,
        "effect_ucb_corrected": ucb_corrected,
        "effect_ratio": null,
        "verdict": verdict,
        "campaign_verdict": campaign_verdict,
        "limitations": limitations
    }))
}

#[derive(Clone)]
struct GateClause {
    column: String,
    values: Option<Vec<f64>>,
    min_value: Option<f64>,
    max_value: Option<f64>,
    min_exclusive: bool,
    max_exclusive: bool,
    match_prediction: bool,
    oppose_prediction: bool,
    match_column: Option<String>,
    oppose_column: Option<String>,
}

fn claim_state_clauses(claim: &Claim) -> Result<Vec<GateClause>, String> {
    if let Some(state_all) = &claim.state_all {
        let clauses = state_all
            .as_array()
            .filter(|clauses| !clauses.is_empty())
            .ok_or_else(|| format!("context claim {} has invalid state_all", claim.id))?;
        let mut parsed = Vec::with_capacity(clauses.len());
        for raw in clauses {
            let object = raw.as_object().ok_or_else(|| {
                format!(
                    "context claim {} state_all clause is not an object",
                    claim.id
                )
            })?;
            let column = object
                .get("column")
                .and_then(Value::as_str)
                .filter(|column| !column.trim().is_empty())
                .ok_or_else(|| {
                    format!("context claim {} state_all clause has no column", claim.id)
                })?
                .to_owned();
            let bool_value = |key: &str| object.get(key).and_then(Value::as_bool).unwrap_or(false);
            let column_value = |key: &str| {
                object
                    .get(key)
                    .and_then(Value::as_str)
                    .filter(|value| !value.trim().is_empty())
                    .map(str::to_owned)
            };
            let values = object.get("values").map(|values| {
                values
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_f64)
                    .collect::<Vec<_>>()
            });
            parsed.push(GateClause {
                column,
                values,
                min_value: object.get("min").and_then(Value::as_f64),
                max_value: object.get("max").and_then(Value::as_f64),
                min_exclusive: bool_value("min_exclusive"),
                max_exclusive: bool_value("max_exclusive"),
                match_prediction: bool_value("match_prediction"),
                oppose_prediction: bool_value("oppose_prediction"),
                match_column: column_value("match_column"),
                oppose_column: column_value("oppose_column"),
            });
        }
        return Ok(parsed);
    }
    let column = claim.state_column.clone().ok_or_else(|| {
        format!(
            "context claim {} has no state_column or state_all",
            claim.id
        )
    })?;
    Ok(vec![GateClause {
        column,
        values: claim
            .state_values
            .as_ref()
            .map(|values| values.iter().map(|value| *value as f64).collect()),
        min_value: claim.state_min,
        max_value: claim.state_max,
        min_exclusive: false,
        max_exclusive: false,
        match_prediction: false,
        oppose_prediction: false,
        match_column: None,
        oppose_column: None,
    }])
}

fn state_matches(
    clauses: &[GateClause],
    fields: &BTreeMap<String, String>,
    direction: i64,
) -> bool {
    clauses.iter().all(|clause| {
        let Some(value) = fields
            .get(&clause.column)
            .and_then(|value| value.parse::<f64>().ok())
            .filter(|value| value.is_finite())
        else {
            return false;
        };
        if clause.match_prediction {
            return direction != 0 && value != 0.0 && value.signum() == direction as f64;
        }
        if clause.oppose_prediction {
            return direction != 0 && value != 0.0 && value.signum() == -(direction as f64);
        }
        if let Some(other) = clause
            .match_column
            .as_deref()
            .or(clause.oppose_column.as_deref())
        {
            let Some(other) = fields
                .get(other)
                .and_then(|value| value.parse::<f64>().ok())
                .filter(|value| value.is_finite())
            else {
                return false;
            };
            let opposed = clause.oppose_column.is_some();
            return value != 0.0
                && other != 0.0
                && if opposed {
                    value.signum() == -other.signum()
                } else {
                    value.signum() == other.signum()
                };
        }
        clause.values.as_ref().is_none_or(|values| {
            values
                .iter()
                .any(|candidate| (value - candidate).abs() < 1e-12)
        }) && clause.min_value.is_none_or(|minimum| {
            if clause.min_exclusive {
                value > minimum
            } else {
                value >= minimum
            }
        }) && clause.max_value.is_none_or(|maximum| {
            if clause.max_exclusive {
                value < maximum
            } else {
                value <= maximum
            }
        })
    })
}

struct DirectionContext<'a> {
    bundle: usize,
    path: &'a std::path::Path,
    rows: &'a [Row],
    index_by_bar: &'a BTreeMap<i64, usize>,
    target: &'a Claim,
    target_event_code: Option<u64>,
    timeframe: Option<i64>,
    split_start: Option<i64>,
    split_end: Option<i64>,
}

/// Build directional barrier entries for a target direction claim.
fn directional_entries(context: &DirectionContext<'_>) -> Result<Vec<Entry>, String> {
    let bundle = context.bundle;
    let path = context.path;
    let rows = context.rows;
    let index_by_bar = context.index_by_bar;
    let target = context.target;
    let target_event_code = context.target_event_code;
    let timeframe = context.timeframe;
    let split_start = context.split_start;
    let split_end = context.split_end;
    let target_atr = target.target_atr.unwrap_or(1.0);
    let stop_atr = target.stop_atr.unwrap_or(1.0);
    let horizon = usize::try_from(target.horizon.max(1))
        .map_err(|_| "the target claim horizon is too large".to_owned())?;
    let mut entries = Vec::new();
    if let Some(code) = target_event_code {
        let (header, values) = read_csv(&path.join("events.csv"))?;
        let index = |name: &str| header.iter().position(|field| field == name);
        let (Some(event_code), Some(available), Some(direction), Some(tf)) = (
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
        for row in values {
            let Ok(event) = row
                .get(event_code)
                .map_or("", String::as_str)
                .parse::<u64>()
            else {
                continue;
            };
            if event != code {
                continue;
            }
            let Ok(available) = row.get(available).map_or("", String::as_str).parse::<i64>() else {
                continue;
            };
            let Ok(timeframe_value) = row.get(tf).map_or("", String::as_str).parse::<i64>() else {
                continue;
            };
            if timeframe.is_some_and(|timeframe| timeframe != timeframe_value) {
                continue;
            }
            let direction = row
                .get(direction)
                .and_then(|value| value.parse::<i64>().ok())
                .unwrap_or(0);
            if direction == 0 {
                continue;
            }
            let Some(index) = index_by_bar.get(&available).copied() else {
                continue;
            };
            if !within_split(rows[index].timestamp, split_start, split_end) {
                continue;
            }
            let Some(outcome) =
                directional_barrier(rows, index, direction, horizon, target_atr, stop_atr)
            else {
                continue;
            };
            entries.push(Entry {
                bundle,
                bar: available,
                value: direction as f64,
                outcome,
            });
        }
        entries.sort_by_key(|entry| entry.bar);
    } else {
        let Some(column) = &target.source_column else {
            return Ok(entries);
        };
        for (index, row) in rows.iter().enumerate() {
            if !within_split(row.timestamp, split_start, split_end) {
                continue;
            }
            let Some(value) = row
                .values
                .get(column)
                .and_then(|value| value.parse::<f64>().ok())
                .filter(|value| value.is_finite())
            else {
                continue;
            };
            if value == 0.0 {
                continue;
            }
            let direction = if value > 0.0 { 1 } else { -1 };
            let Some(outcome) =
                directional_barrier(rows, index, direction, horizon, target_atr, stop_atr)
            else {
                continue;
            };
            entries.push(Entry {
                bundle,
                bar: row.bar,
                value: direction as f64,
                outcome,
            });
        }
    }
    Ok(entries)
}

/// Directional barrier outcome: +1 when the target is hit first, -1 when the
/// stop is hit first, and `None` when both are touched on the same bar or no
/// barrier is reached within the horizon.
fn directional_barrier(
    rows: &[Row],
    index: usize,
    direction: i64,
    horizon: usize,
    target_atr: f64,
    stop_atr: f64,
) -> Option<f64> {
    let entry = rows.get(index)?;
    let atr = entry.atr?;
    let end = index.checked_add(horizon)?.min(rows.len().checked_sub(1)?);
    if end <= index {
        return None;
    }
    let target = entry.close + direction as f64 * target_atr * atr;
    let stop = entry.close - direction as f64 * stop_atr * atr;
    for row in &rows[index + 1..=end] {
        let (hit_target, hit_stop) = if direction > 0 {
            (row.high >= target, row.low <= stop)
        } else {
            (row.low <= target, row.high >= stop)
        };
        if hit_target && hit_stop {
            return None;
        }
        if hit_target {
            return Some(1.0);
        }
        if hit_stop {
            return Some(-1.0);
        }
    }
    None
}
