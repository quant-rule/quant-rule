//! Effect computation for the typed model-claim evaluator.

use std::collections::BTreeMap;

use super::{
    Claim, Effect, Entry, contrast_se, mean, non_event_random_summary, quintile_monotonicity,
    random_summary, risk_lcbs, spearman, top_bottom_ratio,
};

pub(super) fn effect_for(
    claim: &Claim,
    entries: &[Entry],
    all: &[Entry],
    seed: u64,
    draws: usize,
) -> Effect {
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
        let random_summary = random_summary(
            entries,
            all,
            claim.horizon,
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
            random_p: random_summary.map(|summary| summary.p),
            random_summary,
            lcb_method: Some("hac_bartlett"),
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
        let random_summary = non_event_random_summary(
            entries,
            claim.horizon,
            seed,
            draws,
            claim.expected_direction == "decrease",
            true,
        );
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
            random_p: random_summary.map(|summary| summary.p),
            random_summary,
            lcb_method: Some("moving_block_bootstrap"),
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
    let random_summary = non_event_random_summary(
        entries,
        claim.horizon,
        seed,
        draws,
        claim.expected_direction == "decrease",
        false,
    );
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
        random_p: random_summary.map(|summary| summary.p),
        random_summary,
        lcb_method: Some("hac_bartlett"),
    }
}
