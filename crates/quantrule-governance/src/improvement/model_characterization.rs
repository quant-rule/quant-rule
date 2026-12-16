//! Deterministic RVOL claim-family protocol, metrics, and inference helpers.
//!
//! This module implements the frozen statistical rules from
//! `PROGRAM-2026-12-16-01` Revision 2: exact segment outcomes, block ids,
//! cluster-robust contrast SE, block bootstrap, stratified randomization and
//! chunk-shuffle controls, non-overlapping sensitivity, purging, count-only
//! preflight, and the separate power/MDE gate. It reads no clock and uses only
//! the repository's deterministic MT19937 generator.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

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

/// One frozen primary claim cell.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// Claim id.
    pub claim_id: String,
    /// Claim cell id, for example `RVOL-CHAR-A-ABS`.
    pub cell_id: String,
    /// Experiment letter `A`, `B`, `C`, `D`, or `E`.
    pub experiment: char,
    /// Metric name.
    pub metric: String,
    /// Timeframe in seconds.
    pub timeframe_secs: i64,
    /// Forward horizon in bars.
    pub horizon_bars: i64,
    /// Minimum effect in ATR.
    pub min_effect: f64,
    /// Exact D intervals, when applicable.
    pub intervals: Vec<(usize, usize)>,
    /// The cell's exact D interval, when applicable.
    pub interval: Option<(usize, usize)>,
    /// Frozen four value-group cut points for an A cell.
    pub cutpoints: Vec<f64>,
    /// Frozen matching tolerance for a B or C cell.
    pub tolerance: Option<f64>,
    /// Frozen high/low reading threshold for a C cell.
    pub threshold: Option<f64>,
}

/// A validated frozen family protocol.
#[derive(Debug, Clone, PartialEq)]
pub struct Protocol {
    /// Family-wise alpha.
    pub family_alpha: f64,
    /// Number of primary cells.
    pub primary_cells: usize,
    /// Bonferroni corrected alpha.
    pub corrected_alpha: f64,
    /// Exact two-sided normal critical value `z_(1 - alpha_corr/2)`.
    pub z_corrected: f64,
    /// Randomization/shuffle/bootstrap draws per control.
    pub draws: usize,
    /// Recorded domain seed.
    pub seed: u64,
    /// Count-only preflight minima.
    pub min_entries: usize,
    /// Minimum clusters.
    pub min_clusters: usize,
    /// Minimum non-overlapping windows.
    pub min_non_overlap: usize,
    /// Minimum matched pairs.
    pub min_matched_pairs: usize,
    /// Frozen pre-outcome variance assumption.
    pub variance_sigma: f64,
    /// Frozen design-effect convention.
    pub design_effect: f64,
    /// Frozen primary cells.
    pub cells: Vec<Cell>,
}

impl Protocol {
    /// Parse and validate a frozen protocol document.
    pub fn parse(value: &Value) -> Result<Self, Vec<String>> {
        let mut errors = Vec::new();
        if value.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
            errors.push(format!("schema must be {SCHEMA}"));
        }
        if value.get("correction").and_then(Value::as_str) != Some("bonferroni") {
            errors.push("correction must be bonferroni".to_owned());
        }
        let family_alpha = value
            .get("family_alpha")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if !(0.0..1.0).contains(&family_alpha) || family_alpha == 0.0 {
            errors.push("family_alpha must be in (0, 1)".to_owned());
        }
        let primary_cells = value
            .get("primary_cells")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        let draws = value.get("draws").and_then(Value::as_u64).unwrap_or(0) as usize;
        if draws < MIN_DRAWS {
            errors.push(format!("draws must be at least {MIN_DRAWS}"));
        }
        let seed = value
            .get("seed")
            .and_then(Value::as_u64)
            .unwrap_or(u64::MAX);
        if seed == u64::MAX {
            errors.push("seed must be a non-negative integer".to_owned());
        }
        let Some(raw_cells) = value.get("cells").and_then(Value::as_array) else {
            errors.push("cells must be an array".to_owned());
            return Err(errors);
        };
        if primary_cells != raw_cells.len() || primary_cells == 0 {
            errors.push("primary_cells must equal the number of frozen cells".to_owned());
        }
        let mut cells = Vec::with_capacity(raw_cells.len());
        let mut seen = BTreeSet::new();
        for (index, raw) in raw_cells.iter().enumerate() {
            let cell = match parse_cell(raw, index, &mut errors) {
                Some(cell) => cell,
                None => continue,
            };
            if !seen.insert(cell.cell_id.clone()) {
                errors.push(format!(
                    "cells[{index}].cell_id duplicate: {}",
                    cell.cell_id
                ));
            }
            cells.push(cell);
        }
        let min = |key: &str, errors: &mut Vec<String>| {
            let value = value
                .get(key)
                .and_then(Value::as_u64)
                .map(|value| value as usize)
                .unwrap_or(0);
            if value == 0 {
                errors.push(format!("{key} must be a positive integer"));
            }
            value
        };
        let min_entries = min("min_entries", &mut errors);
        let min_clusters = min("min_clusters", &mut errors);
        let min_non_overlap = min("min_non_overlap", &mut errors);
        let min_matched_pairs = min("min_matched_pairs", &mut errors);
        let variance_sigma = value
            .get("variance_sigma")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if !variance_sigma.is_finite() || variance_sigma <= 0.0 {
            errors.push("variance_sigma must be a positive finite number".to_owned());
        }
        let design_effect = value
            .get("design_effect")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if !design_effect.is_finite() || design_effect <= 0.0 {
            errors.push("design_effect must be a positive finite number".to_owned());
        }
        let corrected_alpha = if primary_cells > 0 {
            family_alpha / primary_cells as f64
        } else {
            0.0
        };
        let z_corrected = inverse_normal_cdf(1.0 - corrected_alpha / 2.0);
        let protocol = Self {
            family_alpha,
            primary_cells,
            corrected_alpha,
            z_corrected,
            draws,
            seed: if seed == u64::MAX { 0 } else { seed },
            min_entries,
            min_clusters,
            min_non_overlap,
            min_matched_pairs,
            variance_sigma,
            design_effect,
            cells,
        };
        if errors.is_empty() {
            Ok(protocol)
        } else {
            Err(errors)
        }
    }
}

fn parse_cell(raw: &Value, index: usize, errors: &mut Vec<String>) -> Option<Cell> {
    let Some(object) = raw.as_object() else {
        errors.push(format!("cells[{index}] must be an object"));
        return None;
    };
    let text = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_owned);
    let claim_id = text("claim_id").unwrap_or_default();
    let cell_id = text("cell_id").unwrap_or_default();
    let experiment = text("experiment").and_then(|value| value.chars().next());
    let metric = text("metric").unwrap_or_default();
    let timeframe = text("timeframe").unwrap_or_default();
    let timeframe_secs = match timeframe.as_str() {
        "15m" => 900,
        "1h" => 3600,
        "4h" => {
            errors.push(format!(
                "cells[{index}].timeframe 4h is deferred and rejected"
            ));
            return None;
        }
        _ => {
            errors.push(format!("cells[{index}].timeframe must be 15m or 1h"));
            return None;
        }
    };
    if claim_id.trim().is_empty() {
        errors.push(format!("cells[{index}].claim_id must be non-empty"));
    }
    if cell_id.trim().is_empty() {
        errors.push(format!("cells[{index}].cell_id must be non-empty"));
    }
    let horizon = object
        .get("horizon_hours")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let horizon_bars = match (experiment, timeframe_secs) {
        (Some('A' | 'B' | 'C'), 3600) if horizon == 20.0 => 20,
        (Some('D'), 3600) if horizon == 40.0 => 40,
        (Some('E'), 900) if horizon == 20.0 => 80,
        (Some('E'), 3600) if horizon == 20.0 => 20,
        _ => {
            errors.push(format!(
                "cells[{index}] horizon/timeframe is not supported by the frozen protocol"
            ));
            0
        }
    };
    let min_effect = object
        .get("min_effect")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if !min_effect.is_finite() || min_effect <= 0.0 {
        errors.push(format!("cells[{index}].min_effect must be positive"));
    }
    let intervals = match experiment {
        Some('D') => {
            let expected = [(1_usize, 5_usize), (6, 10), (11, 20), (21, 40)];
            let metric_ok = matches!(metric.as_str(), "segment_return_atr" | "segment_range_atr");
            if !metric_ok {
                errors.push(format!(
                    "cells[{index}] D metric must be an exact segment metric"
                ));
            }
            expected.to_vec()
        }
        Some('A' | 'B' | 'C' | 'E') => {
            if !matches!(metric.as_str(), "abs_return_atr" | "range_atr") {
                errors.push(format!(
                    "cells[{index}] metric must be abs_return_atr or range_atr"
                ));
            }
            Vec::new()
        }
        _ => {
            errors.push(format!(
                "cells[{index}].experiment must be A, B, C, D, or E"
            ));
            Vec::new()
        }
    };
    let interval = if experiment == Some('D') {
        explicit_interval(object, &cell_id).or_else(|| {
            errors.push(format!(
                "cells[{index}] D cell needs an exact interval (1-5, 6-10, 11-20, or 21-40)"
            ));
            None
        })
    } else {
        None
    };
    let cutpoints = object
        .get("cutpoints")
        .and_then(Value::as_array)
        .map(|values| values.iter().filter_map(Value::as_f64).collect::<Vec<_>>())
        .unwrap_or_default();
    if (experiment == Some('A') || (experiment == Some('E') && claim_id.contains("-A-")))
        && (cutpoints.len() != 4 || cutpoints.windows(2).any(|pair| pair[0] >= pair[1]))
    {
        errors.push(format!(
            "cells[{index}] A cell needs four strictly increasing cutpoints"
        ));
    }
    let tolerance = object.get("tolerance").and_then(Value::as_f64);
    if matches!(experiment, Some('B' | 'C'))
        && !tolerance.is_some_and(|value| value.is_finite() && value > 0.0)
    {
        errors.push(format!(
            "cells[{index}] B/C cell needs a positive tolerance"
        ));
    }
    let threshold = object.get("threshold").and_then(Value::as_f64);
    if experiment == Some('C') && !threshold.is_some_and(|value| value.is_finite() && value > 0.0) {
        errors.push(format!("cells[{index}] C cell needs a positive threshold"));
    }
    Some(Cell {
        claim_id,
        cell_id,
        experiment: experiment.unwrap_or('?'),
        metric,
        timeframe_secs,
        horizon_bars,
        min_effect,
        intervals,
        interval,
        cutpoints,
        tolerance,
        threshold,
    })
}

fn explicit_interval(
    object: &serde_json::Map<String, Value>,
    cell_id: &str,
) -> Option<(usize, usize)> {
    if let Some(text) = object.get("interval").and_then(Value::as_str)
        && let Some((a, b)) = text.split_once('-')
        && let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>())
        && matches!((a, b), (1, 5) | (6, 10) | (11, 20) | (21, 40))
    {
        return Some((a, b));
    }
    for suffix in ["1-5", "6-10", "11-20", "21-40"] {
        if cell_id.ends_with(suffix) {
            let (a, b) = suffix.split_once('-')?;
            return Some((a.parse().ok()?, b.parse().ok()?));
        }
    }
    None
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

fn stratified_blocks(ordered: &[Observation]) -> BTreeMap<StratumKey, Vec<(i64, Vec<usize>)>> {
    let mut by_stratum: BTreeMap<StratumKey, BTreeMap<i64, Vec<usize>>> = BTreeMap::new();
    for (index, observation) in ordered.iter().enumerate() {
        by_stratum
            .entry(observation.stratum.clone())
            .or_default()
            .entry(observation.block_id)
            .or_default()
            .push(index);
    }
    by_stratum
        .into_iter()
        .map(|(stratum, blocks)| (stratum, blocks.into_iter().collect()))
        .collect()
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
    let blocks = stratified_blocks(&ordered);
    let mut rng = Random::new(seed.wrapping_add(2));
    let mut values = Vec::with_capacity(draws);
    for _ in 0..draws {
        let mut sampled = Vec::new();
        for strata_blocks in blocks.values() {
            if strata_blocks.is_empty() {
                continue;
            }
            let k = strata_blocks.len();
            for _ in 0..k {
                let index = rng.randbelow(k as u64) as usize;
                for observation_index in &strata_blocks[index].1 {
                    sampled.push(ordered[*observation_index].clone());
                }
            }
        }
        if let Some(contrast) = contrast(&sampled, 0.0) {
            values.push(contrast.effect);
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
    let blocks = stratified_blocks(&ordered);
    let mut rng = Random::new(seed);
    let mut extreme = 0_usize;
    for _ in 0..draws {
        let mut sampled = Vec::new();
        for strata_blocks in blocks.values() {
            if strata_blocks.is_empty() {
                continue;
            }
            let k = strata_blocks.len();
            for _ in 0..k {
                let index = rng.randbelow(k as u64) as usize;
                for observation_index in &strata_blocks[index].1 {
                    sampled.push(ordered[*observation_index].clone());
                }
            }
        }
        if let Some((effect, _)) = contrast_effect_se(&canonical(&sampled))
            && effect >= observed
        {
            extreme += 1;
        }
    }
    Some((1 + extreme) as f64 / (draws as f64 + 1.0))
}

/// Stratified contiguous-chunk outcome shuffle p-value.
pub fn shuffle_p(observations: &[Observation], seed: u64, draws: usize) -> Option<f64> {
    if draws == 0 || observations.is_empty() {
        return None;
    }
    let ordered = canonical(observations);
    let observed = contrast_effect_se(&ordered)?.0;
    let blocks = stratified_blocks(&ordered);
    let mut rng = Random::new(seed.wrapping_add(1));
    let mut extreme = 0_usize;
    for _ in 0..draws {
        let mut permuted = ordered.clone();
        for (stratum, strata_blocks) in &blocks {
            let mut chunks: Vec<Vec<f64>> = strata_blocks
                .iter()
                .map(|(_, indices)| {
                    indices
                        .iter()
                        .map(|index| ordered[*index].value)
                        .collect::<Vec<_>>()
                })
                .collect();
            rng.shuffle(&mut chunks);
            let mut shuffled_outcomes = Vec::new();
            for chunk in chunks {
                shuffled_outcomes.extend(chunk);
            }
            let mut indices: Vec<usize> = permuted
                .iter()
                .enumerate()
                .filter(|(_, observation)| &observation.stratum == stratum)
                .map(|(index, _)| index)
                .collect();
            indices.sort_by_key(|index| ordered[*index].bar_index);
            for (slot, index) in indices.into_iter().enumerate() {
                if let Some(value) = shuffled_outcomes.get(slot) {
                    permuted[index].value = *value;
                }
            }
        }
        if let Some((effect, _)) = contrast_effect_se(&canonical(&permuted))
            && effect >= observed
        {
            extreme += 1;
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
mod runner;
pub use extract::{ExtractedCell, extract_cell, provenance_instrument};
pub use runner::run_cli;

#[cfg(test)]
mod tests;
