//! Claim statistics shared by the typed model-claim evaluator.
//!
//! Contrast uncertainty uses a Newey-West Bartlett HAC variance over each
//! bundle's calendar-bar influence series at a primary bandwidth of three times
//! the declared forward horizon. Randomization uses seeded block wild sign
//! flips on centered influence blocks; indicator-risk bounds use circular
//! moving-block bootstrap and risk controls use circular block permutation of
//! time-ordered observations. Fixed `bar / horizon` blocks are never treated as
//! independent when windows cross block boundaries.

use std::collections::BTreeMap;

use super::Entry;
use crate::research::eval::ControlSummary;
use crate::research::random::Random;

#[derive(Clone)]
pub(super) struct Effect {
    pub(super) value: Option<f64>,
    pub(super) lcb: Option<f64>,
    pub(super) ucb: Option<f64>,
    pub(super) ratio: Option<f64>,
    pub(super) rank_ic: Option<f64>,
    pub(super) rank_ic_lcb: Option<f64>,
    pub(super) top_bottom_ratio: Option<f64>,
    pub(super) top_bottom_ratio_lcb: Option<f64>,
    pub(super) monotonicity: Option<f64>,
    pub(super) coverage: Option<f64>,
    pub(super) random_p: Option<f64>,
    pub(super) random_summary: Option<ControlSummary>,
    pub(super) lcb_method: Option<&'static str>,
}

/// Summarize directional Monte Carlo exceedances with resolution metadata.
fn summary_from_draws(effect: f64, draws_values: &[f64], decrease: bool) -> Option<ControlSummary> {
    if draws_values.is_empty() || !effect.is_finite() {
        return None;
    }
    let exceedances = if decrease {
        draws_values
            .iter()
            .filter(|value| **value <= effect)
            .count()
    } else {
        draws_values
            .iter()
            .filter(|value| **value >= effect)
            .count()
    };
    let valid_draws = draws_values.len();
    Some(ControlSummary {
        p: (1 + exceedances) as f64 / (valid_draws + 1) as f64,
        valid_draws,
        exceedances,
        minimum_attainable_p: 1.0 / (valid_draws + 1) as f64,
        at_resolution_boundary: exceedances == 0 || exceedances == valid_draws,
    })
}

/// Block wild sign-flip summary on centered influence block sums.
pub(super) fn block_sign_flip_summary(
    effect: f64,
    block_sums: &[f64],
    seed: u64,
    draws: usize,
    decrease: bool,
) -> Option<ControlSummary> {
    if draws == 0 || block_sums.is_empty() || !effect.is_finite() {
        return None;
    }
    let mut rng = Random::new(seed);
    let mut draws_values = Vec::with_capacity(draws);
    for _ in 0..draws {
        let mut null_effect = 0.0;
        for sum in block_sums {
            if rng.randbelow(2) == 0 {
                null_effect += *sum;
            } else {
                null_effect -= *sum;
            }
        }
        draws_values.push(null_effect);
    }
    summary_from_draws(effect, &draws_values, decrease)
}

/// Event-magnitude control summary: block wild sign flip on influence.
pub(super) fn random_summary(
    entries: &[Entry],
    all: &[Entry],
    horizon: i64,
    seed: u64,
    draws: usize,
    decrease: bool,
) -> Option<ControlSummary> {
    if draws == 0 || entries.is_empty() || all.is_empty() {
        return None;
    }
    let conditional = mean(
        &entries
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    )?;
    let baseline = mean(&all.iter().map(|entry| entry.outcome).collect::<Vec<_>>())?;
    let effect = conditional - baseline;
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
    if non_event.is_empty() {
        return None;
    }
    let event_refs: Vec<&Entry> = entries.iter().collect();
    let non_event_refs: Vec<&Entry> = non_event;
    let factor = non_event_refs.len() as f64 / all.len() as f64;
    let sums = influence_block_sums(&event_refs, &non_event_refs, factor, horizon)?;
    block_sign_flip_summary(effect, &sums, seed, draws, decrease)
}

/// Non-event control summary.
///
/// Magnitude/structure claims use a block wild sign-flip null on the high
/// minus low contrast influence. Risk claims use circular block permutation of
/// time-ordered outcome blocks so local dependence is retained.
pub(super) fn non_event_random_summary(
    entries: &[Entry],
    horizon: i64,
    seed: u64,
    draws: usize,
    decrease: bool,
    risk: bool,
) -> Option<ControlSummary> {
    if draws == 0 || entries.len() < 2 {
        return None;
    }
    if risk {
        return block_permutation_summary(entries, horizon, seed, draws, decrease, true);
    }
    let mut sorted = entries.to_vec();
    sorted.sort_by(|left, right| left.value.total_cmp(&right.value));
    let half = (sorted.len() / 2).max(1);
    let low_refs: Vec<&Entry> = sorted[..half].iter().collect();
    let high_refs: Vec<&Entry> = sorted[sorted.len() - half..].iter().collect();
    let low = mean(
        &low_refs
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    )?;
    let high = mean(
        &high_refs
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    )?;
    let effect = high - low;
    let sums = influence_block_sums(&high_refs, &low_refs, 1.0, horizon)?;
    block_sign_flip_summary(effect, &sums, seed, draws, decrease)
}

/// Circular block permutation summary for non-event risk claims.
fn block_permutation_summary(
    entries: &[Entry],
    horizon: i64,
    seed: u64,
    draws: usize,
    decrease: bool,
    risk: bool,
) -> Option<ControlSummary> {
    if entries.len() < 2 {
        return None;
    }
    let values: Vec<f64> = entries.iter().map(|entry| entry.value).collect();
    let outcomes: Vec<f64> = entries.iter().map(|entry| entry.outcome).collect();
    let observed = if risk {
        spearman(&values, &outcomes)?
    } else {
        let mut sorted_outcomes: Vec<f64> = entries.iter().map(|entry| entry.outcome).collect();
        sorted_outcomes.sort_by(f64::total_cmp);
        high_low(&sorted_outcomes)?
    };
    let block_len = usize::try_from(horizon.max(1)).unwrap_or(1).max(1);
    let mut by_bundle: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        by_bundle.entry(entry.bundle).or_default().push(index);
    }
    for indices in by_bundle.values_mut() {
        indices.sort_by_key(|index| entries[*index].bar);
    }
    let mut rng = Random::new(seed);
    let mut draws_values = Vec::with_capacity(draws);
    for _ in 0..draws {
        let mut shuffled_outcomes = vec![0.0; entries.len()];
        for indices in by_bundle.values() {
            let len = indices.len();
            if len == 0 {
                continue;
            }
            let width = block_len.min(len);
            let offset = rng.randbelow(len as u64) as usize;
            let mut blocks: Vec<Vec<f64>> = Vec::new();
            let mut taken = 0;
            while taken < len {
                let count = width.min(len - taken);
                blocks.push(
                    (0..count)
                        .map(|step| entries[indices[(offset + taken + step) % len]].outcome)
                        .collect(),
                );
                taken += count;
            }
            rng.shuffle(&mut blocks);
            let mut flat: Vec<f64> = blocks.into_iter().flatten().collect();
            flat.truncate(len);
            for (offset, outcome) in flat.into_iter().enumerate() {
                shuffled_outcomes[indices[offset]] = outcome;
            }
        }
        let statistic = if risk {
            spearman(&values, &shuffled_outcomes)
        } else {
            let mut sorted_outcomes = shuffled_outcomes.clone();
            sorted_outcomes.sort_by(f64::total_cmp);
            high_low(&sorted_outcomes)
        };
        if let Some(statistic) = statistic {
            draws_values.push(statistic);
        }
    }
    summary_from_draws(observed, &draws_values, decrease)
}

fn influence_block_sums(
    first: &[&Entry],
    second: &[&Entry],
    factor: f64,
    horizon: i64,
) -> Option<Vec<f64>> {
    if first.is_empty() || second.is_empty() || !factor.is_finite() {
        return None;
    }
    let mean_first = mean(&first.iter().map(|entry| entry.outcome).collect::<Vec<_>>())?;
    let mean_second = mean(&second.iter().map(|entry| entry.outcome).collect::<Vec<_>>())?;
    let n_first = first.len() as f64;
    let n_second = second.len() as f64;
    let block_len = horizon.max(1);
    let mut block_sums: BTreeMap<(usize, i64), f64> = BTreeMap::new();
    let mut min_bar: BTreeMap<usize, i64> = BTreeMap::new();
    for entry in first.iter().chain(second.iter()) {
        min_bar
            .entry(entry.bundle)
            .and_modify(|bar| *bar = (*bar).min(entry.bar))
            .or_insert(entry.bar);
    }
    for entry in first {
        let origin = *min_bar.get(&entry.bundle)?;
        let block = (entry.bar - origin).div_euclid(block_len);
        let influence = factor * (entry.outcome - mean_first) / n_first;
        *block_sums.entry((entry.bundle, block)).or_insert(0.0) += influence;
    }
    for entry in second {
        let origin = *min_bar.get(&entry.bundle)?;
        let block = (entry.bar - origin).div_euclid(block_len);
        let influence = -factor * (entry.outcome - mean_second) / n_second;
        *block_sums.entry((entry.bundle, block)).or_insert(0.0) += influence;
    }
    Some(block_sums.into_values().collect())
}

/// Build per-bundle, per-bar influence maps for a two-group contrast.
fn contrast_influences(
    first: &[&Entry],
    second: &[&Entry],
) -> Option<BTreeMap<usize, BTreeMap<i64, f64>>> {
    if first.is_empty() || second.is_empty() {
        return None;
    }
    let mean_first = mean(&first.iter().map(|entry| entry.outcome).collect::<Vec<_>>())?;
    let mean_second = mean(&second.iter().map(|entry| entry.outcome).collect::<Vec<_>>())?;
    let n_first = first.len() as f64;
    let n_second = second.len() as f64;
    let mut grouped: BTreeMap<usize, BTreeMap<i64, f64>> = BTreeMap::new();
    for entry in first {
        let influence = (entry.outcome - mean_first) / n_first;
        *grouped
            .entry(entry.bundle)
            .or_default()
            .entry(entry.bar)
            .or_insert(0.0) += influence;
    }
    for entry in second {
        let influence = -(entry.outcome - mean_second) / n_second;
        *grouped
            .entry(entry.bundle)
            .or_default()
            .entry(entry.bar)
            .or_insert(0.0) += influence;
    }
    Some(grouped)
}

/// Primary Newey-West Bartlett bandwidth in bars.
///
/// Bartlett weights taper covariance contributions, so a bandwidth equal to
/// the overlap horizon leaves too much covariance weight on the table under
/// strong persistence. Three horizons retains dependence while keeping the
/// bandwidth rule independent of observed outcomes.
pub(super) fn primary_bandwidth(horizon: i64) -> usize {
    usize::try_from(horizon.max(1))
        .unwrap_or(1)
        .max(1)
        .saturating_mul(3)
}

/// Newey-West Bartlett HAC standard error for a two-group mean difference.
pub(super) fn contrast_se_bandwidth(
    first: &[&Entry],
    second: &[&Entry],
    bandwidth: usize,
) -> Option<f64> {
    let grouped = contrast_influences(first, second)?;
    if bandwidth == 0 {
        return None;
    }
    let mut variance = 0.0;
    for bars in grouped.values() {
        if bars.is_empty() {
            continue;
        }
        let values: Vec<(i64, f64)> = bars.iter().map(|(bar, value)| (*bar, *value)).collect();
        let mut bundle_variance = 0.0;
        for (_, value) in &values {
            bundle_variance += value * value;
        }
        let mut covariance = 0.0;
        for right in 0..values.len() {
            let mut left = right;
            while left > 0 {
                left -= 1;
                let lag = values[right].0 - values[left].0;
                if lag <= 0 {
                    continue;
                }
                let lag_usize = usize::try_from(lag).ok()?;
                if lag_usize > bandwidth {
                    break;
                }
                let weight = 1.0 - lag_usize as f64 / (bandwidth as f64 + 1.0);
                covariance += weight * values[right].1 * values[left].1;
            }
        }
        bundle_variance += 2.0 * covariance;
        variance += bundle_variance;
    }
    (variance.is_finite() && variance > 0.0).then(|| variance.sqrt())
}

/// HAC standard error at the primary bandwidth for the claim horizon.
pub(super) fn contrast_se(first: &[&Entry], second: &[&Entry], horizon: i64) -> Option<f64> {
    contrast_se_bandwidth(first, second, primary_bandwidth(horizon))
}

/// High-low split helper for non-event magnitude/structure claims.
fn high_low(sorted_outcomes: &[f64]) -> Option<f64> {
    if sorted_outcomes.len() < 2 {
        return None;
    }
    let half = (sorted_outcomes.len() / 2).max(1);
    let low = mean(&sorted_outcomes[..half])?;
    let high = mean(&sorted_outcomes[sorted_outcomes.len() - half..])?;
    Some(high - low)
}

pub(super) fn top_bottom_ratio(entries: &[Entry]) -> Option<f64> {
    if entries.len() < 2 {
        return None;
    }
    let mut sorted = entries.to_vec();
    sorted.sort_by(|left, right| left.value.total_cmp(&right.value));
    let bucket = (sorted.len() / 5).max(1);
    let low = mean(
        &sorted[..bucket]
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    )?;
    let high = mean(
        &sorted[sorted.len() - bucket..]
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    )?;
    (low.abs() > f64::EPSILON).then_some(high / low)
}

pub(super) fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

/// Deterministic circular moving-block bootstrap lower bounds for risk rank IC
/// and top/bottom ratio. Blocks are contiguous in each bundle's bar order and
/// wrap around, so adjacent forward-window dependence is retained.
pub(super) fn risk_lcbs(
    entries: &[Entry],
    horizon: i64,
    seed: u64,
    draws: usize,
    tail_probability: f64,
) -> (Option<f64>, Option<f64>) {
    if draws == 0 || entries.len() < 2 {
        return (None, None);
    }
    let block_len = usize::try_from(horizon.max(1)).unwrap_or(1).max(1);
    let mut by_bundle: BTreeMap<usize, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        by_bundle.entry(entry.bundle).or_default().push(entry);
    }
    for bundle in by_bundle.values_mut() {
        bundle.sort_by_key(|entry| entry.bar);
    }
    let total = entries.len();
    let mut rng = Random::new(seed.wrapping_add(2));
    let mut rank_values = Vec::new();
    let mut ratio_values = Vec::new();
    for _ in 0..draws {
        let mut sampled: Vec<&Entry> = Vec::with_capacity(total);
        for bundle in by_bundle.values() {
            if bundle.is_empty() {
                continue;
            }
            let width = block_len.min(bundle.len());
            let mut taken = 0;
            while taken < bundle.len() {
                let start = rng.randbelow(bundle.len() as u64) as usize;
                for offset in 0..width {
                    if taken >= bundle.len() {
                        break;
                    }
                    sampled.push(bundle[(start + offset) % bundle.len()]);
                    taken += 1;
                }
            }
        }
        let values: Vec<f64> = sampled.iter().map(|entry| entry.value).collect();
        let outcomes: Vec<f64> = sampled.iter().map(|entry| entry.outcome).collect();
        if let Some(rank_ic) = spearman(&values, &outcomes) {
            rank_values.push(rank_ic);
        }
        let owned: Vec<Entry> = sampled.iter().map(|entry| (*entry).clone()).collect();
        if let Some(ratio) = top_bottom_ratio(&owned) {
            ratio_values.push(ratio);
        }
    }
    (
        lower_percentile(&mut rank_values, tail_probability),
        lower_percentile(&mut ratio_values, tail_probability),
    )
}

fn lower_percentile(values: &mut [f64], tail_probability: f64) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|left, right| left.total_cmp(right));
    let index = (((values.len() - 1) as f64) * tail_probability.clamp(0.0, 1.0)).floor() as usize;
    Some(values[index])
}

/// Monotonicity of the risk outcome across value-ordered quintiles.
pub(super) fn quintile_monotonicity(entries: &[Entry]) -> Option<f64> {
    if entries.len() < 2 {
        return None;
    }
    let mut sorted = entries.to_vec();
    sorted.sort_by(|left, right| left.value.total_cmp(&right.value));
    let buckets = sorted.len().min(5);
    let mut bucket_means = Vec::with_capacity(buckets);
    for bucket in 0..buckets {
        let start = bucket * sorted.len() / buckets;
        let end = (bucket + 1) * sorted.len() / buckets;
        bucket_means.push(mean(
            &sorted[start..end]
                .iter()
                .map(|entry| entry.outcome)
                .collect::<Vec<_>>(),
        )?);
    }
    if bucket_means.len() < 2 {
        return None;
    }
    let ranks: Vec<f64> = (1..=bucket_means.len()).map(|value| value as f64).collect();
    spearman(&ranks, &bucket_means)
}

pub(super) fn cluster_count(entries: &[Entry], horizon: i64) -> usize {
    let horizon = horizon.max(1);
    let mut grouped: BTreeMap<usize, Vec<i64>> = BTreeMap::new();
    for entry in entries {
        grouped.entry(entry.bundle).or_default().push(entry.bar);
    }
    let mut clusters = 0;
    for mut bars in grouped.into_values() {
        bars.sort_unstable();
        let mut previous: Option<i64> = None;
        for bar in bars {
            if previous.is_none_or(|last| bar.saturating_sub(last) >= horizon) {
                clusters += 1;
            }
            previous = Some(bar);
        }
    }
    clusters
}

pub(super) fn spearman(left: &[f64], right: &[f64]) -> Option<f64> {
    if left.len() != right.len() || left.len() < 2 {
        return None;
    }
    let left_rank = ranks(left);
    let right_rank = ranks(right);
    let mean_left = mean(&left_rank)?;
    let mean_right = mean(&right_rank)?;
    let mut covariance = 0.0;
    let mut left_variance = 0.0;
    let mut right_variance = 0.0;
    for (left, right) in left_rank.iter().zip(right_rank.iter()) {
        let left = left - mean_left;
        let right = right - mean_right;
        covariance += left * right;
        left_variance += left * left;
        right_variance += right * right;
    }
    let denominator = (left_variance * right_variance).sqrt();
    (denominator > f64::EPSILON).then_some(covariance / denominator)
}

pub(super) fn ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|left, right| values[*left].total_cmp(&values[*right]));
    let mut ranks = vec![0.0; values.len()];
    let mut index = 0;
    while index < order.len() {
        let mut end = index + 1;
        while end < order.len() && values[order[end]] == values[order[index]] {
            end += 1;
        }
        let rank = (index + end - 1) as f64 / 2.0 + 1.0;
        for position in &order[index..end] {
            ranks[*position] = rank;
        }
        index = end;
    }
    ranks
}
