//! Structure path-reaction and interaction-delta evaluators. These are
//! research-only evaluation helpers; they never feed a result back into the
//! model or strategy.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::research::stats::inverse_normal_cdf;

use super::{
    Args, Claim, Entry, EventQuery, Row, SCHEMA, contrast_se, event_code, event_entries,
    indicator_entries, load_claim, mean, metadata,
    outcomes::{READING_METRICS, window_end},
    parse_split, read_csv, read_readings,
    readers::bundle_instrument,
    replication,
};

pub(super) fn evaluate_interaction(claim: &Claim, args: &Args) -> Result<Value, String> {
    let target_id = claim
        .target_claim
        .clone()
        .ok_or_else(|| format!("context claim {} has no target_claim", claim.id))?;
    let mut target_args = args.clone();
    target_args.claim_id = target_id;
    let target = load_claim(&target_args)?;
    // `path_reaction` is the structure alias for the forward range outcome,
    // exactly as in the reading-claim evaluator.
    let target_metric = if target.metric == "path_reaction" {
        "range_atr"
    } else {
        target.metric.as_str()
    };
    let reading_target = READING_METRICS.contains(&target_metric);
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
    let mut instruments = Vec::new();
    let mut purged = 0_usize;
    for (bundle_index, (label, path)) in args.bundles.iter().enumerate() {
        instruments.push(bundle_instrument(label, path));
        let rows = read_readings(path, args.timeframe)?;
        let index_by_bar: BTreeMap<i64, usize> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| (row.bar, index))
            .collect();
        let (entries, bundle_purged) = if direction_target {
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
                    metric: target_metric,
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
                target_metric,
                split_start,
                split_end,
            )?
        };
        purged += bundle_purged;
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
    let in_refs: Vec<&Entry> = in_state.iter().collect();
    let out_refs: Vec<&Entry> = out_state.iter().collect();
    let standard_error = contrast_se(&in_refs, &out_refs, target.horizon);
    let primary_cells = args.primary_cells;
    let corrected_alpha = 0.05 / primary_cells as f64;
    let z_corrected = inverse_normal_cdf(1.0 - corrected_alpha / 2.0);
    let dependence =
        metadata::hac_dependence(&in_refs, &out_refs, 1.0, target.horizon, z_corrected);
    let lcb = effect
        .zip(standard_error)
        .map(|(effect, se)| effect - 1.96 * se);
    let ucb = effect
        .zip(standard_error)
        .map(|(effect, se)| effect + 1.96 * se);
    let lcb_corrected = effect
        .zip(standard_error)
        .map(|(effect, se)| effect - z_corrected * se);
    let ucb_corrected = effect
        .zip(standard_error)
        .map(|(effect, se)| effect + z_corrected * se);
    let replication = replication::evaluate_interaction(claim, &in_state, &out_state, &instruments);
    let replication_ok = replication.positive_instruments >= args.min_instruments;
    let verdict = if in_state.len() + out_state.len() < 200 {
        json!("insufficient")
    } else if claim.expected_direction == "decrease" {
        json!(
            if effect.is_some_and(|value| value <= -claim.min_effect.unwrap_or(0.0))
                && ucb.is_some_and(|value| value < 0.0)
            {
                "pass"
            } else {
                "fail"
            }
        )
    } else if effect.is_some_and(|value| value >= claim.min_effect.unwrap_or(0.0))
        && lcb.is_some_and(|value| value > 0.0)
    {
        json!("pass")
    } else {
        json!("fail")
    };
    let verdict = if !replication_ok && verdict == json!("pass") {
        json!("fail")
    } else {
        verdict
    };
    let campaign_verdict = if in_state.len() + out_state.len() < 200 {
        json!("insufficient")
    } else if claim.expected_direction == "decrease" {
        json!(
            if effect.is_some_and(|value| value <= -claim.min_effect.unwrap_or(0.0))
                && ucb_corrected.is_some_and(|value| value < 0.0)
            {
                "pass"
            } else {
                "fail"
            }
        )
    } else if effect.is_some_and(|value| value >= claim.min_effect.unwrap_or(0.0))
        && lcb_corrected.is_some_and(|value| value > 0.0)
    {
        json!("pass")
    } else {
        json!("fail")
    };
    let campaign_verdict = if !replication_ok && campaign_verdict == json!("pass") {
        json!("fail")
    } else {
        campaign_verdict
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
        "purged": purged,
        "replication": replication.positive_instruments,
        "min_instruments": args.min_instruments,
        "instrument_effects": replication.instruments,
        "effect": effect,
        "effect_lcb": lcb,
        "effect_ucb": ucb,
        "effect_lcb_corrected": lcb_corrected,
        "effect_ucb_corrected": ucb_corrected,
        "effect_ratio": null,
        "dependence": dependence,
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
        return clauses
            .iter()
            .map(|raw| parse_state_all_clause(claim, raw))
            .collect();
    }
    let column = claim
        .state_column
        .as_deref()
        .map(str::trim)
        .filter(|column| !column.is_empty())
        .ok_or_else(|| {
            format!(
                "context claim {} has no state_column or state_all",
                claim.id
            )
        })?;
    let has_values = claim.state_values.is_some();
    let has_min = claim.state_min.is_some();
    let has_max = claim.state_max.is_some();
    if has_values && (has_min || has_max) {
        return Err(format!(
            "context claim {} must not mix state_values with state_min/state_max",
            claim.id
        ));
    }
    if !has_values && !has_min && !has_max {
        return Err(format!(
            "context claim {} needs state_values or a state bound",
            claim.id
        ));
    }
    if let (Some(minimum), Some(maximum)) = (claim.state_min, claim.state_max)
        && minimum > maximum
    {
        return Err(format!(
            "context claim {} state_min must not exceed state_max",
            claim.id
        ));
    }
    Ok(vec![GateClause {
        column: column.to_owned(),
        values: claim.state_values.clone(),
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

fn parse_state_all_clause(claim: &Claim, raw: &Value) -> Result<GateClause, String> {
    let object = raw.as_object().ok_or_else(|| {
        format!(
            "context claim {} state_all clause is not an object",
            claim.id
        )
    })?;
    for key in object.keys() {
        if ![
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
        .contains(&key.as_str())
        {
            return Err(format!(
                "context claim {} state_all clause has unknown field {key}",
                claim.id
            ));
        }
    }
    let column = object
        .get("column")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|column| !column.is_empty())
        .ok_or_else(|| format!("context claim {} state_all clause has no column", claim.id))?
        .to_owned();
    let boolean = |key: &str| -> Result<bool, String> {
        match object.get(key) {
            None => Ok(false),
            Some(Value::Bool(value)) => Ok(*value),
            Some(_) => Err(format!(
                "context claim {} state_all clause {key} must be a boolean",
                claim.id
            )),
        }
    };
    let match_prediction = boolean("match_prediction")?;
    let oppose_prediction = boolean("oppose_prediction")?;
    let column_value = |key: &str| -> Result<Option<String>, String> {
        match object.get(key) {
            None => Ok(None),
            Some(value) => value
                .as_str()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
                .map(Some)
                .ok_or_else(|| {
                    format!(
                        "context claim {} state_all clause {key} must be a non-empty reading name",
                        claim.id
                    )
                }),
        }
    };
    let match_column = column_value("match_column")?;
    let oppose_column = column_value("oppose_column")?;
    let values = match object.get("values") {
        None => None,
        Some(value) => {
            let values = value.as_array().ok_or_else(|| {
                format!(
                    "context claim {} state_all clause values must be a non-empty numeric list",
                    claim.id
                )
            })?;
            if values.is_empty() {
                return Err(format!(
                    "context claim {} state_all clause values must be a non-empty numeric list",
                    claim.id
                ));
            }
            let mut parsed = Vec::with_capacity(values.len());
            for value in values {
                let number = value
                    .as_f64()
                    .or_else(|| value.as_i64().map(|value| value as f64))
                    .ok_or_else(|| {
                        format!(
                            "context claim {} state_all clause values must be a non-empty numeric list",
                            claim.id
                        )
                    })?;
                parsed.push(number);
            }
            Some(parsed)
        }
    };
    let minimum_value = match object.get("min") {
        None => None,
        Some(value) => Some(value.as_f64().ok_or_else(|| {
            format!(
                "context claim {} state_all clause min must be a number",
                claim.id
            )
        })?),
    };
    let maximum_value = match object.get("max") {
        None => None,
        Some(value) => Some(value.as_f64().ok_or_else(|| {
            format!(
                "context claim {} state_all clause max must be a number",
                claim.id
            )
        })?),
    };
    let exclusive = |key: &str, has_bound: bool| -> Result<bool, String> {
        match object.get(key) {
            None => Ok(false),
            Some(Value::Bool(value)) if has_bound => Ok(*value),
            Some(Value::Bool(_)) => Err(format!(
                "context claim {} state_all clause {key} requires a matching bound",
                claim.id
            )),
            Some(_) => Err(format!(
                "context claim {} state_all clause {key} must be a boolean",
                claim.id
            )),
        }
    };
    let min_exclusive = exclusive("min_exclusive", minimum_value.is_some())?;
    let max_exclusive = exclusive("max_exclusive", maximum_value.is_some())?;
    if values.is_some() && (minimum_value.is_some() || maximum_value.is_some()) {
        return Err(format!(
            "context claim {} state_all clause must not mix values with min/max",
            claim.id
        ));
    }
    let has_value_condition =
        values.is_some() || minimum_value.is_some() || maximum_value.is_some();
    let modes = usize::from(match_prediction)
        + usize::from(oppose_prediction)
        + usize::from(match_column.is_some())
        + usize::from(oppose_column.is_some())
        + usize::from(has_value_condition);
    if modes != 1 {
        return Err(format!(
            "context claim {} state_all clause must choose exactly one of match_prediction, oppose_prediction, match_column, oppose_column, values, or bounds",
            claim.id
        ));
    }
    if let (Some(minimum), Some(maximum)) = (minimum_value, maximum_value)
        && minimum > maximum
    {
        return Err(format!(
            "context claim {} state_all clause min must not exceed max",
            claim.id
        ));
    }
    Ok(GateClause {
        column,
        values,
        min_value: minimum_value,
        max_value: maximum_value,
        min_exclusive,
        max_exclusive,
        match_prediction,
        oppose_prediction,
        match_column,
        oppose_column,
    })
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
        let has_condition =
            clause.values.is_some() || clause.min_value.is_some() || clause.max_value.is_some();
        let values_ok = clause.values.as_ref().is_none_or(|values| {
            values
                .iter()
                .any(|candidate| (value - candidate).abs() < 1e-12)
        });
        let min_ok = clause.min_value.is_none_or(|minimum| {
            if clause.min_exclusive {
                value > minimum
            } else {
                value >= minimum
            }
        });
        let max_ok = clause.max_value.is_none_or(|maximum| {
            if clause.max_exclusive {
                value < maximum
            } else {
                value <= maximum
            }
        });
        has_condition && values_ok && min_ok && max_ok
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
fn directional_entries(context: &DirectionContext<'_>) -> Result<(Vec<Entry>, usize), String> {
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
    let horizon = target.horizon;
    let mut entries = Vec::new();
    let mut purged = 0_usize;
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
            let Some(end) = directional_window(rows, index, horizon, split_start, split_end) else {
                purged += 1;
                continue;
            };
            let Some(outcome) =
                directional_barrier(rows, index, direction, end, target_atr, stop_atr)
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
            return Ok((entries, purged));
        };
        for (index, row) in rows.iter().enumerate() {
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
            let Some(end) = directional_window(rows, index, horizon, split_start, split_end) else {
                purged += 1;
                continue;
            };
            let Some(outcome) =
                directional_barrier(rows, index, direction, end, target_atr, stop_atr)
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
    Ok((entries, purged))
}

pub(super) fn directional_window(
    rows: &[Row],
    index: usize,
    horizon: i64,
    split_start: Option<i64>,
    split_end: Option<i64>,
) -> Option<usize> {
    let entry = rows.get(index)?;
    if split_start.is_some() || split_end.is_some() {
        let timestamp = entry.timestamp?;
        if split_start.is_some_and(|start| timestamp < start)
            || split_end.is_some_and(|end| timestamp > end)
        {
            return None;
        }
    }
    let end = window_end(rows, index, horizon)?;
    if let Some(split_end) = split_end {
        let exit_timestamp = rows[end].timestamp?;
        if exit_timestamp > split_end {
            return None;
        }
    }
    Some(end)
}

/// Directional barrier outcome: +1 when the target is hit first, -1 when the
/// stop is hit first, and `None` when both are touched on the same bar or no
/// barrier is reached within the horizon.
fn directional_barrier(
    rows: &[Row],
    index: usize,
    direction: i64,
    end: usize,
    target_atr: f64,
    stop_atr: f64,
) -> Option<f64> {
    let entry = rows.get(index)?;
    let atr = entry.atr?;
    if end <= index || end >= rows.len() {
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
