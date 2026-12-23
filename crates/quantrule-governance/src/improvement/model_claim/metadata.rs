//! Additive dependence-method and Monte Carlo resolution output fields.
//!
//! The helpers here only report how an existing bound or control was computed;
//! they do not change verdicts or model readings. Output additions keep older
//! artifacts readable while exposing bandwidth sensitivity and control
//! resolution floors.

use serde_json::{Map, Value, json};

use super::stats;
use super::{Claim, Entry};
use crate::research::eval::ControlSummary;

/// Insert random-control resolution fields into a claim document.
pub(super) fn insert_random_metadata(
    object: &mut Map<String, Value>,
    summary: Option<ControlSummary>,
) {
    let values = summary.map_or_else(
        || {
            json!({
                "random_valid_draws": Value::Null,
                "random_exceedances": Value::Null,
                "random_min_attainable_p": Value::Null,
                "random_at_resolution_boundary": Value::Null,
            })
        },
        |summary| {
            json!({
                "random_valid_draws": summary.valid_draws,
                "random_exceedances": summary.exceedances,
                "random_min_attainable_p": summary.minimum_attainable_p,
                "random_at_resolution_boundary": summary.at_resolution_boundary,
            })
        },
    );
    if let Some(fields) = values.as_object() {
        for (key, value) in fields {
            object.insert(key.clone(), value.clone());
        }
    }
}

/// Report the HAC method, primary bandwidth, and pre-declared sensitivity.
pub(super) fn dependence_summary(
    claim: &Claim,
    entries: &[Entry],
    all: &[Entry],
    horizon: i64,
    z_corrected: f64,
) -> Value {
    if claim.claim_type == "risk" && claim.kind != "event" {
        return json!({
            "method": "moving_block_bootstrap",
            "block_bars": horizon,
            "scales": Value::Null,
        });
    }
    if claim.kind == "event" {
        let mut event_counts: std::collections::BTreeMap<(usize, i64), usize> =
            std::collections::BTreeMap::new();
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
        if entries.is_empty() || non_event.is_empty() {
            return json!({
                "method": "hac_bartlett",
                "bandwidth_bars": stats::primary_bandwidth(horizon),
                "scales": Value::Null,
            });
        }
        let event_refs: Vec<&Entry> = entries.iter().collect();
        let non_event_refs: Vec<&Entry> = non_event;
        let factor = non_event_refs.len() as f64 / all.len() as f64;
        return hac_dependence(&event_refs, &non_event_refs, factor, horizon, z_corrected);
    }
    if entries.len() < 2 {
        return json!({
            "method": "hac_bartlett",
            "bandwidth_bars": stats::primary_bandwidth(horizon),
            "scales": Value::Null,
        });
    }
    let mut sorted = entries.to_vec();
    sorted.sort_by(|left, right| left.value.total_cmp(&right.value));
    let half = (sorted.len() / 2).max(1);
    let high_refs: Vec<&Entry> = sorted[sorted.len() - half..].iter().collect();
    let low_refs: Vec<&Entry> = sorted[..half].iter().collect();
    hac_dependence(&high_refs, &low_refs, 1.0, horizon, z_corrected)
}

/// HAC method block with `H`, `2H`, and `3H` bandwidth sensitivity.
pub(super) fn hac_dependence(
    first: &[&Entry],
    second: &[&Entry],
    factor: f64,
    horizon: i64,
    z_corrected: f64,
) -> Value {
    let first_mean = stats::mean(&first.iter().map(|entry| entry.outcome).collect::<Vec<_>>());
    let second_mean = stats::mean(&second.iter().map(|entry| entry.outcome).collect::<Vec<_>>());
    let base_effect = first_mean
        .zip(second_mean)
        .map(|(first, second)| factor * (first - second));
    let horizon_scale = usize::try_from(horizon.max(1)).unwrap_or(1).max(1);
    let primary = stats::primary_bandwidth(horizon);
    let scales: Vec<Value> = [1_usize, 2, 3]
        .into_iter()
        .map(|multiple| {
            let scale = horizon_scale.saturating_mul(multiple);
            let se = stats::contrast_se_bandwidth(first, second, scale).map(|se| se * factor);
            json!({
                "bandwidth_bars": scale as i64,
                "primary": scale == primary,
                "se": se,
                "lcb_corrected": base_effect.zip(se).map(|(effect, se)| effect - z_corrected * se),
                "ucb_corrected": base_effect.zip(se).map(|(effect, se)| effect + z_corrected * se),
            })
        })
        .collect();
    json!({
        "method": "hac_bartlett",
        "bandwidth_bars": primary,
        "scales": scales,
    })
}
