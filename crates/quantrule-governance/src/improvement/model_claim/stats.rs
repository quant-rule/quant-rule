//! Claim statistics shared by the typed model-claim evaluator.

use std::collections::BTreeMap;

use super::Entry;
use crate::research::random::Random;

pub(super) struct Effect {
    pub(super) value: Option<f64>,
    pub(super) lcb: Option<f64>,
    pub(super) ratio: Option<f64>,
    pub(super) rank_ic: Option<f64>,
    pub(super) top_bottom_ratio: Option<f64>,
    pub(super) random_p: Option<f64>,
}

pub(super) fn random_p(entries: &[Entry], all: &[Entry], seed: u64, draws: usize) -> Option<f64> {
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
    let at_least = values.iter().filter(|value| **value >= conditional).count();
    Some((1 + at_least) as f64 / (values.len() + 1) as f64)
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

pub(super) fn mean_se(entries: &[Entry], horizon: i64) -> f64 {
    let mut grouped: BTreeMap<usize, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        grouped.entry(entry.bundle).or_default().push(entry);
    }
    let n = entries.len() as f64;
    let mut variance = 0.0;
    for values in grouped.values_mut() {
        values.sort_by_key(|entry| entry.bar);
        let mut groups: Vec<Vec<&Entry>> = Vec::new();
        let mut current: Vec<&Entry> = Vec::new();
        for entry in values.iter() {
            if !current.is_empty()
                && entry.bar - current.last().map_or(entry.bar, |value| value.bar) >= horizon
            {
                groups.push(std::mem::take(&mut current));
            }
            current.push(entry);
        }
        if !current.is_empty() {
            groups.push(current);
        }
        let j = groups.len();
        if j <= 1 {
            continue;
        }
        let probability = entries.iter().map(|entry| entry.outcome).sum::<f64>() / n;
        let residual: f64 = groups
            .iter()
            .map(|group| {
                let sum: f64 = group.iter().map(|entry| entry.outcome).sum();
                (sum - probability * group.len() as f64).powi(2)
            })
            .sum();
        variance += (j as f64 / (j as f64 - 1.0)) * residual / (n * n);
    }
    variance.sqrt()
}

pub(super) fn cluster_count(entries: &[Entry], horizon: i64) -> usize {
    let mut grouped: BTreeMap<usize, Vec<i64>> = BTreeMap::new();
    for entry in entries {
        grouped.entry(entry.bundle).or_default().push(entry.bar);
    }
    grouped
        .values_mut()
        .map(|bars| {
            bars.sort_unstable();
            let mut clusters = 0;
            let mut previous = None;
            for bar in bars {
                if previous.is_none_or(|previous| *bar - previous >= horizon) {
                    clusters += 1;
                }
                previous = Some(*bar);
            }
            clusters
        })
        .sum()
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
