//! Verdict and campaign-corrected verdict rules for typed claims.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::stats::{Effect, spearman};
use super::{Claim, Entry};

pub(super) fn risk_stability(entries: &[Entry]) -> Value {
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

pub(super) fn risk_coverage_ok(claim: &Claim, effect: &Effect) -> bool {
    let target_coverage = claim
        .calibration
        .as_ref()
        .and_then(Value::as_object)
        .and_then(|calibration| calibration.get("target_coverage"))
        .and_then(Value::as_f64);
    target_coverage.is_none_or(|minimum| effect.coverage.is_some_and(|value| value >= minimum))
}

pub(super) fn event_directional_verdict(
    claim: &Claim,
    effect: &Effect,
    lcb: Option<f64>,
    ucb: Option<f64>,
) -> Value {
    let minimum = claim.min_effect.unwrap_or(0.0);
    if claim.expected_direction == "decrease" {
        let effect_ok = effect.value.is_some_and(|value| value <= -minimum);
        let bound_ok = ucb.is_none_or(|value| value < 0.0);
        json!(if effect_ok && bound_ok {
            "pass"
        } else {
            "fail"
        })
    } else {
        let effect_ok = effect.value.is_some_and(|value| value >= minimum);
        let bound_ok = lcb.is_none_or(|value| value > 0.0);
        json!(if effect_ok && bound_ok {
            "pass"
        } else {
            "fail"
        })
    }
}

pub(super) fn verdict_for(claim: &Claim, entries: &[Entry], effect: &Effect) -> Value {
    if entries.len() < 200 {
        return json!("insufficient");
    }
    if claim.claim_type == "risk" {
        if claim.kind == "event" {
            let coverage_ok = risk_coverage_ok(claim, effect);
            let controls_ok = effect.random_p.is_some_and(|p_value| p_value <= 0.05);
            if !coverage_ok || !controls_ok {
                return json!("fail");
            }
            return event_directional_verdict(claim, effect, effect.lcb, effect.ucb);
        }
        let calibration = claim.calibration.as_ref().and_then(Value::as_object);
        let min_rank_ic = calibration
            .and_then(|calibration| calibration.get("min_rank_ic"))
            .and_then(Value::as_f64);
        let min_ratio = calibration
            .and_then(|calibration| calibration.get("min_ratio"))
            .and_then(Value::as_f64);
        let coverage_ok = risk_coverage_ok(claim, effect);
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
    event_directional_verdict(claim, effect, effect.lcb, effect.ucb)
}
pub(super) fn corrected_contrast_bounds(
    effect: &Effect,
    z_corrected: f64,
) -> (Option<f64>, Option<f64>) {
    let value = effect.value;
    let (Some(value), Some(lcb), Some(ucb)) = (value, effect.lcb, effect.ucb) else {
        return (None, None);
    };
    let margin = ((ucb - lcb) / 2.0) * (z_corrected / 1.96);
    (Some(value - margin), Some(value + margin))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn verdict_for_campaign(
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
    let controls_ok = if claim.kind == "event" {
        effect
            .random_p
            .is_some_and(|p_value| p_value <= corrected_alpha)
    } else {
        effect
            .random_p
            .is_none_or(|p_value| p_value <= corrected_alpha)
    };
    if claim.claim_type == "risk" {
        if !controls_ok || !risk_coverage_ok(claim, effect) {
            return json!("fail");
        }
        if claim.kind == "event" {
            return event_directional_verdict(
                claim,
                effect,
                effect_lcb_corrected,
                effect_ucb_corrected,
            );
        }
        let calibration = claim.calibration.as_ref().and_then(Value::as_object);
        let min_rank_ic = calibration
            .and_then(|calibration| calibration.get("min_rank_ic"))
            .and_then(Value::as_f64);
        let min_ratio = calibration
            .and_then(|calibration| calibration.get("min_ratio"))
            .and_then(Value::as_f64);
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
        return json!(if rank_ok && ratio_ok { "pass" } else { "fail" });
    }
    if !controls_ok {
        return json!("fail");
    }
    event_directional_verdict(claim, effect, effect_lcb_corrected, effect_ucb_corrected)
}
