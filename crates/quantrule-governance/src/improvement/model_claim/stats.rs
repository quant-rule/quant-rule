//! Claim statistics shared by the typed model-claim evaluator.

use std::collections::BTreeMap;

use super::Entry;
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
    pub(super) lcb_method: Option<&'static str>,
}

pub(super) fn random_p(
    entries: &[Entry],
    all: &[Entry],
    seed: u64,
    draws: usize,
    decrease: bool,
) -> Option<f64> {
    if draws == 0 || all.is_empty() {
        return None;
    }
    let conditional = mean(
        &entries
            .iter()
            .map(|entry| entry.outcome)
            .collect::<Vec<_>>(),
    )?;
    let population: Vec<usize> = (0..all.len()).collect();
    let mut rng = Random::new(seed);
    let mut values = Vec::with_capacity(draws);
    for _ in 0..draws {
        let sample = rng.sample(&population, entries.len());
        let outcomes: Vec<f64> = sample.iter().map(|index| all[*index].outcome).collect();
        if let Some(mean) = mean(&outcomes) {
            values.push(mean);
        }
    }
    if values.is_empty() {
        return None;
    }
    let extreme = if decrease {
        values.iter().filter(|value| **value <= conditional).count()
    } else {
        values.iter().filter(|value| **value >= conditional).count()
    };
    Some((1 + extreme) as f64 / (values.len() + 1) as f64)
}

/// Deterministic permutation control for a non-event claim.
///
/// Non-event magnitude/context claims compare the high half with the low half
/// of the reading values; risk claims use the rank IC. Permuting outcomes among
/// the observed reading values yields a deterministic one-sided p-value without
/// depending on wall-clock time or unordered iteration.
pub(super) fn non_event_random_p(
    entries: &[Entry],
    seed: u64,
    draws: usize,
    decrease: bool,
    risk: bool,
) -> Option<f64> {
    if draws == 0 || entries.len() < 2 {
        return None;
    }
    let values: Vec<f64> = entries.iter().map(|entry| entry.value).collect();
    let outcomes: Vec<f64> = entries.iter().map(|entry| entry.outcome).collect();
    let observed = if risk {
        spearman(&values, &outcomes)?
    } else {
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_by(|left, right| {
            entries[*left]
                .value
                .total_cmp(&entries[*right].value)
                .then_with(|| left.cmp(right))
        });
        let sorted: Vec<f64> = order.iter().map(|index| outcomes[*index]).collect();
        high_low(&sorted)?
    };
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by(|left, right| {
        entries[*left]
            .value
            .total_cmp(&entries[*right].value)
            .then_with(|| left.cmp(right))
    });
    let mut rng = Random::new(seed);
    let mut extreme = 0_usize;
    let mut valid = 0_usize;
    for _ in 0..draws {
        let mut shuffled = outcomes.clone();
        rng.shuffle(&mut shuffled);
        let statistic = if risk {
            spearman(&values, &shuffled)
        } else {
            let sorted: Vec<f64> = order.iter().map(|index| shuffled[*index]).collect();
            high_low(&sorted)
        };
        let Some(statistic) = statistic else {
            continue;
        };
        valid += 1;
        let hit = if decrease {
            statistic <= observed
        } else {
            statistic >= observed
        };
        if hit {
            extreme += 1;
        }
    }
    (valid > 0).then(|| (1 + extreme) as f64 / (valid + 1) as f64)
}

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

/// Cluster-robust standard error for the difference between two means.
///
/// The two slices are disjoint groups compared as `mean(first) - mean(second)`.
/// Entries sharing a bundle and horizon block form a cluster; the contrast
/// influence is summed per cluster, so dependence between observations in the
/// same block contributes to the variance instead of being treated as
/// independent. Returns `None` when no bundle has at least two blocks.
pub(super) fn contrast_se(first: &[&Entry], second: &[&Entry], horizon: i64) -> Option<f64> {
    if first.is_empty() || second.is_empty() {
        return None;
    }
    let mean_first = mean(&first.iter().map(|entry| entry.outcome).collect::<Vec<_>>())?;
    let mean_second = mean(&second.iter().map(|entry| entry.outcome).collect::<Vec<_>>())?;
    let n_first = first.len() as f64;
    let n_second = second.len() as f64;
    let horizon = horizon.max(1);
    let mut grouped: BTreeMap<usize, BTreeMap<i64, f64>> = BTreeMap::new();
    for entry in first {
        let influence = (entry.outcome - mean_first) / n_first;
        *grouped
            .entry(entry.bundle)
            .or_default()
            .entry(entry.bar.div_euclid(horizon))
            .or_insert(0.0) += influence;
    }
    for entry in second {
        let influence = -(entry.outcome - mean_second) / n_second;
        *grouped
            .entry(entry.bundle)
            .or_default()
            .entry(entry.bar.div_euclid(horizon))
            .or_insert(0.0) += influence;
    }
    let mut variance = 0.0;
    let mut defined = false;
    for blocks in grouped.values() {
        let j = blocks.len();
        if j <= 1 {
            continue;
        }
        defined = true;
        let residual: f64 = blocks.values().map(|sum| sum * sum).sum();
        variance += (j as f64 / (j as f64 - 1.0)) * residual;
    }
    defined.then(|| variance.sqrt())
}

/// Deterministic cluster-bootstrap lower bounds for the risk rank IC and
/// top/bottom ratio. Clusters are `(bundle, bar / horizon)` blocks, resampled
/// with replacement.
pub(super) fn risk_lcbs(
    entries: &[Entry],
    horizon: i64,
    seed: u64,
    draws: usize,
    tail_probability: f64,
) -> (Option<f64>, Option<f64>) {
    if draws == 0 || entries.is_empty() {
        return (None, None);
    }
    let horizon = horizon.max(1);
    let mut grouped: BTreeMap<(usize, i64), Vec<usize>> = BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        grouped
            .entry((entry.bundle, entry.bar.div_euclid(horizon)))
            .or_default()
            .push(index);
    }
    let clusters: Vec<Vec<usize>> = grouped.into_values().collect();
    if clusters.len() < 2 {
        return (None, None);
    }
    let mut rng = Random::new(seed.wrapping_add(2));
    let mut rank_values = Vec::new();
    let mut ratio_values = Vec::new();
    for _ in 0..draws {
        let mut sampled = Vec::new();
        for _ in 0..clusters.len() {
            let index = rng.randbelow(clusters.len() as u64) as usize;
            for entry_index in &clusters[index] {
                sampled.push(entries[*entry_index].clone());
            }
        }
        let values: Vec<f64> = sampled.iter().map(|entry| entry.value).collect();
        let outcomes: Vec<f64> = sampled.iter().map(|entry| entry.outcome).collect();
        if let Some(rank_ic) = spearman(&values, &outcomes) {
            rank_values.push(rank_ic);
        }
        if let Some(ratio) = top_bottom_ratio(&sampled) {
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
    let mut grouped: BTreeMap<usize, BTreeMap<i64, ()>> = BTreeMap::new();
    for entry in entries {
        grouped
            .entry(entry.bundle)
            .or_default()
            .insert(entry.bar.div_euclid(horizon), ());
    }
    grouped.values().map(BTreeMap::len).sum()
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
