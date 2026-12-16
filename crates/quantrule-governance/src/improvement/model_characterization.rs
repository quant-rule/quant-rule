//! Deterministic RVOL claim-family protocol, metrics, and inference helpers.
//!
//! This module implements the frozen statistical rules from
//! `PROGRAM-2026-12-16-01` Revision 2: exact segment outcomes, block ids,
//! cluster-robust contrast SE, block bootstrap, stratified randomization and
//! chunk-shuffle controls, non-overlapping sensitivity, purging, count-only
//! preflight, and the separate power/MDE gate. It reads no clock and uses only
//! the repository's deterministic MT19937 generator. The `v2` submodule carries
//! the separately versioned remediation types; v1 behavior and outputs remain
//! frozen for historical reproduction.

use std::collections::{BTreeMap, BTreeSet};

use crate::research::random::Random;
use crate::research::stats::inverse_normal_cdf;

/// The protocol schema.
pub const SCHEMA: &str = "quantrule.model-characterization/v1";

/// Minimum draws for every randomization, shuffle, or bootstrap control.
pub const MIN_DRAWS: usize = 100_000;

/// One stratum key: provenance instrument id, calendar year, timeframe.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StratumKey {
    /// Provenance instrument id.
    pub instrument: String,
    /// Calendar year in UTC.
    pub year: i32,
    /// Timeframe in seconds.
    pub timeframe: i64,
}

/// One observation for a contrast.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    /// Analysis stratum.
    pub stratum: StratumKey,
    /// Block id from `floor(entry_bar_index / L)`.
    pub block_id: i64,
    /// Entry bar index.
    pub bar_index: u64,
    /// Positive group (`true`) or negative/control group (`false`).
    pub positive: bool,
    /// Forward outcome in ATR.
    pub value: f64,
}

/// A two-group contrast and its cluster-robust uncertainty.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contrast {
    /// Positive minus negative mean.
    pub effect: f64,
    /// Cluster-robust standard error.
    pub se: f64,
    /// Corrected lower confidence bound (`effect - z * se`).
    pub lcb: f64,
}

/// The block id for an entry bar and claim-specific block length.
#[must_use]
pub fn block_id(entry_bar_index: u64, block_len: u64) -> i64 {
    i64::try_from(entry_bar_index / block_len.max(1)).unwrap_or(i64::MAX)
}

/// The fixed claim-specific block length in bars.
#[must_use]
pub const fn block_len(experiment: char, timeframe_secs: i64) -> u64 {
    match experiment {
        'A' | 'B' | 'C' => 20,
        'D' => 40,
        'E' if timeframe_secs == 900 => 80,
        'E' => 20,
        _ => 20,
    }
}

/// Exact `SegmentReturn_{a,b}` from the entry bar.
#[must_use]
pub fn segment_return_atr(
    closes: &[f64],
    atr_t: f64,
    entry_bar: usize,
    a: usize,
    b: usize,
) -> Option<f64> {
    if a == 0 || b < a || !atr_t.is_finite() || atr_t <= 0.0 {
        return None;
    }
    let start = entry_bar.checked_add(a)?.checked_sub(1)?;
    let end = entry_bar.checked_add(b)?;
    let first = *closes.get(start)?;
    let last = *closes.get(end)?;
    if !first.is_finite() || !last.is_finite() {
        return None;
    }
    Some((last - first).abs() / atr_t)
}

/// Exact `SegmentRange_{a,b}` from the entry bar.
#[must_use]
pub fn segment_range_atr(
    highs: &[f64],
    lows: &[f64],
    atr_t: f64,
    entry_bar: usize,
    a: usize,
    b: usize,
) -> Option<f64> {
    if a == 0 || b < a || !atr_t.is_finite() || atr_t <= 0.0 {
        return None;
    }
    let start = entry_bar.checked_add(a)?;
    let end = entry_bar.checked_add(b)?;
    let high_slice = highs.get(start..=end)?;
    let low_slice = lows.get(start..=end)?;
    let high = high_slice
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .fold(f64::NEG_INFINITY, f64::max);
    let low = low_slice
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .fold(f64::INFINITY, f64::min);
    if !high.is_finite() || !low.is_finite() || high_slice.len() != end - start + 1 {
        return None;
    }
    Some((high - low) / atr_t)
}

/// Whole-horizon absolute return from the entry close.
#[must_use]
pub fn forward_return_atr(
    closes: &[f64],
    atr_t: f64,
    entry_bar: usize,
    horizon: usize,
) -> Option<f64> {
    if !atr_t.is_finite() || atr_t <= 0.0 || horizon == 0 {
        return None;
    }
    let start = *closes.get(entry_bar)?;
    let end = *closes.get(entry_bar.checked_add(horizon)?)?;
    if !start.is_finite() || !end.is_finite() {
        return None;
    }
    Some((end - start).abs() / atr_t)
}

/// Whole-horizon high-low range from the entry bar.
#[must_use]
pub fn forward_range_atr(
    highs: &[f64],
    lows: &[f64],
    atr_t: f64,
    entry_bar: usize,
    horizon: usize,
) -> Option<f64> {
    if !atr_t.is_finite() || atr_t <= 0.0 || horizon == 0 {
        return None;
    }
    let start = entry_bar.checked_add(1)?;
    let end = entry_bar.checked_add(horizon)?;
    let high_slice = highs.get(start..=end)?;
    let low_slice = lows.get(start..=end)?;
    let high = high_slice.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let low = low_slice.iter().copied().fold(f64::INFINITY, f64::min);
    if !high.is_finite() || !low.is_finite() {
        return None;
    }
    Some((high - low) / atr_t)
}

fn canonical(observations: &[Observation]) -> Vec<Observation> {
    let mut ordered = observations.to_vec();
    ordered.sort_by(|left, right| {
        (&left.stratum, left.bar_index, left.block_id, left.positive).cmp(&(
            &right.stratum,
            right.bar_index,
            right.block_id,
            right.positive,
        ))
    });
    ordered
}

fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

/// The cluster-robust two-group contrast at a corrected lower bound.
#[must_use]
pub fn contrast(observations: &[Observation], z: f64) -> Option<Contrast> {
    let ordered = canonical(observations);
    let (effect, se) = contrast_effect_se(&ordered)?;
    Some(Contrast {
        effect,
        se,
        lcb: effect - z * se,
    })
}

fn contrast_effect_se(ordered: &[Observation]) -> Option<(f64, f64)> {
    let positives = ordered
        .iter()
        .filter(|observation| observation.positive)
        .map(|observation| observation.value)
        .collect::<Vec<_>>();
    let negatives = ordered
        .iter()
        .filter(|observation| !observation.positive)
        .map(|observation| observation.value)
        .collect::<Vec<_>>();
    let mean_positive = mean(&positives)?;
    let mean_negative = mean(&negatives)?;
    let n_positive = positives.len() as f64;
    let n_negative = negatives.len() as f64;
    let mut clusters: BTreeMap<(StratumKey, i64), f64> = BTreeMap::new();
    for observation in ordered {
        let influence = if observation.positive {
            (observation.value - mean_positive) / n_positive
        } else {
            -(observation.value - mean_negative) / n_negative
        };
        *clusters
            .entry((observation.stratum.clone(), observation.block_id))
            .or_insert(0.0) += influence;
    }
    let mut by_stratum: BTreeMap<StratumKey, Vec<f64>> = BTreeMap::new();
    for ((stratum, _), sum) in clusters {
        by_stratum.entry(stratum).or_default().push(sum);
    }
    let mut variance = 0.0;
    let mut defined = false;
    for sums in by_stratum.values() {
        let j = sums.len();
        if j <= 1 {
            continue;
        }
        defined = true;
        let residual = sums.iter().map(|sum| sum * sum).sum::<f64>();
        variance += (j as f64 / (j as f64 - 1.0)) * residual;
    }
    defined.then(|| (mean_positive - mean_negative, variance.sqrt()))
}

#[derive(Clone, Copy)]
struct BlockStat {
    pos_sum: f64,
    pos_count: u64,
    neg_sum: f64,
    neg_count: u64,
}

fn block_stats(ordered: &[Observation]) -> Vec<Vec<BlockStat>> {
    let mut by_stratum: BTreeMap<StratumKey, BTreeMap<i64, BlockStat>> = BTreeMap::new();
    for observation in ordered {
        let entry = by_stratum
            .entry(observation.stratum.clone())
            .or_default()
            .entry(observation.block_id)
            .or_insert(BlockStat {
                pos_sum: 0.0,
                pos_count: 0,
                neg_sum: 0.0,
                neg_count: 0,
            });
        if observation.positive {
            entry.pos_sum += observation.value;
            entry.pos_count += 1;
        } else {
            entry.neg_sum += observation.value;
            entry.neg_count += 1;
        }
    }
    by_stratum
        .into_values()
        .map(|blocks| blocks.into_values().collect())
        .collect()
}

fn resampled_effect(blocks: &[Vec<BlockStat>], rng: &mut Random) -> Option<f64> {
    let mut pos_sum = 0.0;
    let mut pos_count = 0_u64;
    let mut neg_sum = 0.0;
    let mut neg_count = 0_u64;
    for strata_blocks in blocks {
        let k = strata_blocks.len();
        if k == 0 {
            continue;
        }
        for _ in 0..k {
            let index = rng.randbelow(k as u64) as usize;
            let block = strata_blocks[index];
            pos_sum += block.pos_sum;
            pos_count += block.pos_count;
            neg_sum += block.neg_sum;
            neg_count += block.neg_count;
        }
    }
    if pos_count == 0 || neg_count == 0 {
        return None;
    }
    Some(pos_sum / pos_count as f64 - neg_sum / neg_count as f64)
}

/// Stratified block-bootstrap lower bound at `alpha_corr / 2`.
pub fn block_bootstrap_lcb(
    observations: &[Observation],
    seed: u64,
    draws: usize,
    alpha_corr: f64,
) -> Option<f64> {
    if draws == 0 || observations.is_empty() {
        return None;
    }
    let ordered = canonical(observations);
    let blocks = block_stats(&ordered);
    let mut rng = Random::new(seed.wrapping_add(2));
    let mut values = Vec::with_capacity(draws);
    for _ in 0..draws {
        if let Some(effect) = resampled_effect(&blocks, &mut rng) {
            values.push(effect);
        }
    }
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let quantile = (alpha_corr / 2.0).clamp(0.0, 1.0);
    let index = ((values.len() - 1) as f64 * quantile).floor() as usize;
    Some(values[index])
}

/// Stratified block-randomization upper-tail p-value.
pub fn randomization_p(observations: &[Observation], seed: u64, draws: usize) -> Option<f64> {
    if draws == 0 || observations.is_empty() {
        return None;
    }
    let ordered = canonical(observations);
    let observed = contrast_effect_se(&ordered)?.0;
    let blocks = block_stats(&ordered);
    let mut rng = Random::new(seed);
    let mut extreme = 0_usize;
    for _ in 0..draws {
        if let Some(effect) = resampled_effect(&blocks, &mut rng)
            && effect >= observed
        {
            extreme += 1;
        }
    }
    Some((1 + extreme) as f64 / (draws as f64 + 1.0))
}

struct ShuffleStratum {
    chunks: Vec<Vec<f64>>,
    labels: Vec<bool>,
    order: Vec<usize>,
}

/// Stratified contiguous-chunk outcome shuffle p-value.
pub fn shuffle_p(observations: &[Observation], seed: u64, draws: usize) -> Option<f64> {
    if draws == 0 || observations.is_empty() {
        return None;
    }
    let ordered = canonical(observations);
    let observed = contrast_effect_se(&ordered)?.0;
    let mut strata: BTreeMap<StratumKey, ShuffleStratum> = BTreeMap::new();
    let mut by_stratum: BTreeMap<StratumKey, BTreeMap<i64, Vec<usize>>> = BTreeMap::new();
    for (index, observation) in ordered.iter().enumerate() {
        by_stratum
            .entry(observation.stratum.clone())
            .or_default()
            .entry(observation.block_id)
            .or_default()
            .push(index);
    }
    for (stratum, blocks) in by_stratum {
        let mut chunks = Vec::with_capacity(blocks.len());
        for indices in blocks.into_values() {
            chunks.push(indices.iter().map(|index| ordered[*index].value).collect());
        }
        let labels = ordered
            .iter()
            .filter(|observation| observation.stratum == stratum)
            .map(|observation| observation.positive)
            .collect::<Vec<_>>();
        let order = (0..chunks.len()).collect::<Vec<_>>();
        strata.insert(
            stratum,
            ShuffleStratum {
                chunks,
                labels,
                order,
            },
        );
    }
    let mut rng = Random::new(seed.wrapping_add(1));
    let mut extreme = 0_usize;
    for _ in 0..draws {
        let mut pos_sum = 0.0;
        let mut pos_count = 0_u64;
        let mut neg_sum = 0.0;
        let mut neg_count = 0_u64;
        for stratum in strata.values_mut() {
            for (index, slot) in stratum.order.iter_mut().enumerate() {
                *slot = index;
            }
            rng.shuffle(&mut stratum.order);
            let mut slot = 0_usize;
            for &chunk_index in &stratum.order {
                for &value in &stratum.chunks[chunk_index] {
                    match stratum.labels.get(slot).copied() {
                        Some(true) => {
                            pos_sum += value;
                            pos_count += 1;
                        }
                        Some(false) => {
                            neg_sum += value;
                            neg_count += 1;
                        }
                        None => {}
                    }
                    slot += 1;
                }
            }
        }
        if pos_count > 0 && neg_count > 0 {
            let effect = pos_sum / pos_count as f64 - neg_sum / neg_count as f64;
            if effect >= observed {
                extreme += 1;
            }
        }
    }
    Some((1 + extreme) as f64 / (draws as f64 + 1.0))
}

/// The p-value resolution floor for a draw count.
#[must_use]
pub fn p_resolution_floor(draws: usize) -> f64 {
    1.0 / (draws as f64 + 1.0)
}

/// Non-overlapping entry selection with a fixed minimum stride.
#[must_use]
pub fn non_overlapping(observations: &[Observation], stride: u64) -> Vec<Observation> {
    let ordered = canonical(observations);
    let mut selected = Vec::new();
    let mut index = 0;
    while index < ordered.len() {
        let stratum = &ordered[index].stratum;
        let bar = ordered[index].bar_index;
        let mut end = index;
        while end < ordered.len()
            && ordered[end].stratum == *stratum
            && ordered[end].bar_index == bar
        {
            end += 1;
        }
        let eligible = selected
            .iter()
            .rev()
            .find(|observation: &&Observation| observation.stratum == *stratum)
            .is_none_or(|previous| bar >= previous.bar_index.saturating_add(stride));
        if eligible {
            selected.extend_from_slice(&ordered[index..end]);
        }
        index = end;
    }
    selected
}

/// Whether a forward window crosses a boundary or recorded gap.
#[must_use]
pub fn is_purged(
    entry_bar: u64,
    forward_bars: u64,
    next_boundary_bar: Option<u64>,
    gaps: &[(u64, u64)],
) -> bool {
    let window_end = entry_bar.saturating_add(forward_bars);
    if next_boundary_bar.is_some_and(|boundary| window_end >= boundary) {
        return true;
    }
    gaps.iter()
        .any(|(gap_start, gap_end)| *gap_start <= window_end && *gap_end > entry_bar)
}

/// One matched event-control pair.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchedPair {
    /// Event observation.
    pub event: Observation,
    /// Matched control observation.
    pub control: Observation,
}

/// One point offered to matching: a matching value and an outcome observation.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchPoint {
    /// Observation carrying the outcome value and analysis identity.
    pub observation: Observation,
    /// The reading value used for nearest matching.
    pub match_value: f64,
}

/// Deterministic one-to-one matching by nearest matching value inside `tolerance`.
///
/// Ties break by earliest control bar. Events and controls are matched within
/// the same stratum, one-to-one without replacement. Returns the matched pairs
/// and the count of unmatched events.
#[must_use]
pub fn match_points(
    events: &[MatchPoint],
    controls: &[MatchPoint],
    tolerance: f64,
) -> (Vec<MatchedPair>, usize) {
    let mut events = events.to_vec();
    events.sort_by(|left, right| {
        (
            &left.observation.stratum,
            left.observation.bar_index,
            left.match_value.total_cmp(&right.match_value),
        )
            .cmp(&(
                &right.observation.stratum,
                right.observation.bar_index,
                right.match_value.total_cmp(&left.match_value),
            ))
    });
    let mut controls = controls.to_vec();
    controls.sort_by(|left, right| {
        (&left.observation.stratum, left.observation.bar_index)
            .cmp(&(&right.observation.stratum, right.observation.bar_index))
    });
    let mut used = BTreeSet::new();
    let mut pairs = Vec::new();
    let mut unmatched = 0_usize;
    for event in events {
        let mut best: Option<(usize, f64)> = None;
        for (index, control) in controls.iter().enumerate() {
            if used.contains(&index) || control.observation.stratum != event.observation.stratum {
                continue;
            }
            let difference = (control.match_value - event.match_value).abs();
            if difference > tolerance {
                continue;
            }
            match best {
                None => best = Some((index, difference)),
                Some((best_index, best_difference)) => {
                    let better = difference < best_difference
                        || (difference == best_difference
                            && control.observation.bar_index
                                < controls[best_index].observation.bar_index);
                    if better {
                        best = Some((index, difference));
                    }
                }
            }
        }
        match best {
            Some((index, _)) => {
                used.insert(index);
                pairs.push(MatchedPair {
                    event: event.observation,
                    control: controls[index].observation.clone(),
                });
            }
            None => unmatched += 1,
        }
    }
    (pairs, unmatched)
}

/// Match event and control observations using each observation's `value` as
/// the matching key. Convenience wrapper for callers where matching and outcome
/// share one value.
#[must_use]
pub fn match_controls(
    events: &[Observation],
    controls: &[Observation],
    tolerance: f64,
) -> (Vec<MatchedPair>, usize) {
    let events = events
        .iter()
        .cloned()
        .map(|observation| MatchPoint {
            match_value: observation.value,
            observation,
        })
        .collect::<Vec<_>>();
    let controls = controls
        .iter()
        .cloned()
        .map(|observation| MatchPoint {
            match_value: observation.value,
            observation,
        })
        .collect::<Vec<_>>();
    match_points(&events, &controls, tolerance)
}

/// Count-only feasibility preflight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preflight {
    /// Eligible entries.
    pub entries: usize,
    /// Defined clusters.
    pub clusters: usize,
    /// Non-overlapping windows.
    pub non_overlapping_windows: usize,
    /// Matched pairs.
    pub matched_pairs: usize,
}

impl Preflight {
    /// Count only from observations; no outcome statistic is computed.
    #[must_use]
    pub fn count(observations: &[Observation], stride: u64, matched: bool) -> Self {
        let clusters = observations
            .iter()
            .map(|observation| (observation.stratum.clone(), observation.block_id))
            .collect::<BTreeSet<_>>()
            .len();
        let non_overlapping_windows = non_overlapping(observations, stride).len();
        let positives = observations.iter().filter(|o| o.positive).count();
        let negatives = observations.len().saturating_sub(positives);
        Self {
            entries: observations.len(),
            clusters,
            non_overlapping_windows,
            matched_pairs: if matched { positives.min(negatives) } else { 0 },
        }
    }

    /// Whether every frozen minimum passes.
    #[must_use]
    pub fn passes(&self, protocol: &Protocol, matched: bool) -> bool {
        self.entries >= protocol.min_entries
            && self.clusters >= protocol.min_clusters
            && self.non_overlapping_windows >= protocol.min_non_overlap
            && (!matched || self.matched_pairs >= protocol.min_matched_pairs)
    }
}

/// Minimum detectable effect at corrected two-sided alpha and 80% power.
#[must_use]
pub fn mde(sigma: f64, n: usize, design_effect: f64, alpha_corr: f64, power: f64) -> Option<f64> {
    if n == 0
        || !sigma.is_finite()
        || sigma <= 0.0
        || !design_effect.is_finite()
        || design_effect <= 0.0
        || !(0.0..1.0).contains(&alpha_corr)
        || !(0.0..1.0).contains(&power)
    {
        return None;
    }
    let z_alpha = inverse_normal_cdf(1.0 - alpha_corr / 2.0);
    let z_power = inverse_normal_cdf(power);
    Some((z_alpha + z_power) * sigma * (design_effect / n as f64).sqrt())
}

/// Whether the power/MDE gate passes for a declared minimum effect.
#[must_use]
pub fn power_gate(
    min_effect: f64,
    sigma: f64,
    n: usize,
    design_effect: f64,
    alpha_corr: f64,
) -> bool {
    mde(sigma, n, design_effect, alpha_corr, 0.80).is_some_and(|mde| mde <= min_effect)
}

mod extract;
mod protocol;
mod runner;
pub mod v2;
pub use extract::{ExtractedCell, extract_cell, provenance_instrument};
pub use protocol::{Cell, Protocol};
pub use runner::run_cli;

#[cfg(test)]
mod tests;
