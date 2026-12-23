//! Cross-instrument replication accounting for typed reading claims.
//!
//! A reading claim passes its replication gate only when the required number of
//! distinct instrument identities show the declared effect direction. Bundle
//! labels with a year suffix or duplicate instrument-years collapse to one
//! instrument, matching the directional evaluator's identity policy.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::stats;
use super::{Claim, Entry};

#[derive(Clone)]
pub(super) struct Replication {
    pub(super) positive_instruments: usize,
    pub(super) instruments: Vec<Value>,
}

/// Count distinct instruments with an effect in the declared direction.
pub(super) fn evaluate(
    claim: &Claim,
    entries: &[Entry],
    all_entries: &[Entry],
    instruments: &[String],
) -> Replication {
    let mut entries_by_instrument: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    let mut all_by_instrument: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        if let Some(instrument) = instruments.get(entry.bundle) {
            entries_by_instrument
                .entry(instrument.as_str())
                .or_default()
                .push(entry);
        }
    }
    for entry in all_entries {
        if let Some(instrument) = instruments.get(entry.bundle) {
            all_by_instrument
                .entry(instrument.as_str())
                .or_default()
                .push(entry);
        }
    }
    let mut positive = 0_usize;
    let mut output = Vec::new();
    for (instrument, values) in entries_by_instrument {
        let effects = instrument_effect(claim, &values, all_by_instrument.get(instrument));
        let is_positive = effects
            .effect
            .is_some_and(|value| meets_declared_direction(claim, value));
        if is_positive {
            positive += 1;
        }
        output.push(json!({
            "instrument": instrument,
            "n": values.len(),
            "effect": effects.effect,
            "rank_ic": effects.rank_ic,
            "positive": is_positive,
        }));
    }
    Replication {
        positive_instruments: positive,
        instruments: output,
    }
}

fn meets_declared_direction(claim: &Claim, value: f64) -> bool {
    let mut threshold = claim.min_effect.unwrap_or(0.0);
    if claim.claim_type == "risk" && claim.kind != "event" {
        let rank_threshold = claim
            .calibration
            .as_ref()
            .and_then(Value::as_object)
            .and_then(|calibration| calibration.get("min_rank_ic"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if rank_threshold > threshold {
            threshold = rank_threshold;
        }
    }
    let threshold = threshold.max(0.0);
    if claim.expected_direction == "decrease" {
        value < 0.0 && value <= -threshold
    } else {
        value > 0.0 && value >= threshold
    }
}

struct InstrumentEffect {
    effect: Option<f64>,
    rank_ic: Option<f64>,
}

fn instrument_effect(
    claim: &Claim,
    values: &[&Entry],
    all_values: Option<&Vec<&Entry>>,
) -> InstrumentEffect {
    if values.is_empty() {
        return InstrumentEffect {
            effect: None,
            rank_ic: None,
        };
    }
    if claim.kind == "event" {
        let conditional =
            stats::mean(&values.iter().map(|entry| entry.outcome).collect::<Vec<_>>());
        let baseline = all_values
            .filter(|all| !all.is_empty())
            .and_then(|all| stats::mean(&all.iter().map(|entry| entry.outcome).collect::<Vec<_>>()))
            .or(conditional);
        return InstrumentEffect {
            effect: conditional.zip(baseline).map(|(a, b)| a - b),
            rank_ic: None,
        };
    }
    if claim.claim_type == "risk" {
        let left: Vec<f64> = values.iter().map(|entry| entry.value).collect();
        let right: Vec<f64> = values.iter().map(|entry| entry.outcome).collect();
        let rank_ic = stats::spearman(&left, &right);
        return InstrumentEffect {
            effect: rank_ic,
            rank_ic,
        };
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.value.total_cmp(&right.value));
    let half = (sorted.len() / 2).max(1);
    if sorted.len() < 2 {
        return InstrumentEffect {
            effect: None,
            rank_ic: None,
        };
    }
    let low = stats::mean(
        &sorted[..half]
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    );
    let high = stats::mean(
        &sorted[sorted.len() - half..]
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    );
    InstrumentEffect {
        effect: high.zip(low).map(|(a, b)| a - b),
        rank_ic: None,
    }
}
/// Count distinct instruments whose in-state minus out-state effect follows
/// the claim's declared direction.
pub(super) fn evaluate_interaction(
    claim: &Claim,
    in_state: &[Entry],
    out_state: &[Entry],
    instruments: &[String],
) -> Replication {
    let mut inside_by_instrument: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    let mut outside_by_instrument: BTreeMap<&str, Vec<&Entry>> = BTreeMap::new();
    for entry in in_state {
        if let Some(instrument) = instruments.get(entry.bundle) {
            inside_by_instrument
                .entry(instrument.as_str())
                .or_default()
                .push(entry);
        }
    }
    for entry in out_state {
        if let Some(instrument) = instruments.get(entry.bundle) {
            outside_by_instrument
                .entry(instrument.as_str())
                .or_default()
                .push(entry);
        }
    }
    let mut names: Vec<&str> = inside_by_instrument
        .keys()
        .chain(outside_by_instrument.keys())
        .copied()
        .collect();
    names.sort_unstable();
    names.dedup();
    let mut positive = 0_usize;
    let mut output = Vec::new();
    for instrument in names {
        let inside = inside_by_instrument.get(instrument);
        let outside = outside_by_instrument.get(instrument);
        let inside_mean = inside.and_then(|values| {
            stats::mean(&values.iter().map(|entry| entry.outcome).collect::<Vec<_>>())
        });
        let outside_mean = outside.and_then(|values| {
            stats::mean(&values.iter().map(|entry| entry.outcome).collect::<Vec<_>>())
        });
        let effect = inside_mean
            .zip(outside_mean)
            .map(|(inside, outside)| inside - outside);
        let is_positive = effect.is_some_and(|value| meets_declared_direction(claim, value));
        if is_positive {
            positive += 1;
        }
        output.push(json!({
            "instrument": instrument,
            "n_in": inside.map_or(0, Vec::len),
            "n_out": outside.map_or(0, Vec::len),
            "effect": effect,
            "positive": is_positive,
        }));
    }
    Replication {
        positive_instruments: positive,
        instruments: output,
    }
}
