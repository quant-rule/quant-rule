//! V2 dependence-aware inference, moving-block bounds, and sign-flip nulls.
//!
//! Event and control observations enter at their own calendar times. Every
//! contributing stratum must have at least two observation times; the estimator
//! never silently drops a singleton stratum.

use std::collections::{BTreeMap, BTreeSet};

use super::extract::{ExtractedData, MatchedPairObservation, ReadingObservation};
use super::protocol::{Cell, Direction, StratumKey};
use crate::research::random::Random;

/// One stratum's calendar-grid influence series.
#[derive(Debug, Clone, PartialEq)]
pub struct StratumSeries {
    /// Analysis stratum for this series.
    pub stratum: StratumKey,
    /// Timeframe of the grid in seconds.
    pub timeframe_secs: i64,
    /// Earliest contributing observation timestamp (grid origin).
    pub origin_timestamp: i64,
    /// Group-centered influence contributions on the full bar grid, gaps as zeros.
    pub values: Vec<f64>,
    /// Distinct observation timestamps contributing to this stratum.
    pub observation_times: usize,
}

/// Effect and calendar-grid influence series for one v2 contrast.
#[derive(Debug, Clone, PartialEq)]
pub struct SeriesSet {
    /// Observed contrast effect.
    pub effect: f64,
    /// Per-stratum influence grids in canonical stratum order.
    pub series: Vec<StratumSeries>,
}

#[derive(Debug, Clone)]
struct WeightedObservation {
    stratum: StratumKey,
    timestamp: i64,
    influence: f64,
}

/// Charter dependence horizon in bars for a cell.
#[must_use]
pub const fn dependence_horizon_bars(cell: &Cell) -> u64 {
    match cell.experiment {
        'A' | 'B' | 'C' => 20,
        'D' => 40,
        'E' if cell.timeframe_secs == 900 => 80,
        'E' => 20,
        _ => 20,
    }
}

/// Pre-registered dependence scale set `{H, 2H, 3H}` in bars.
pub fn scale_set(dependence_horizon: u64) -> Result<[u64; 3], String> {
    if dependence_horizon == 0 {
        return Err("dependence horizon must be positive".to_owned());
    }
    let twice = dependence_horizon
        .checked_mul(2)
        .ok_or_else(|| "dependence scale overflow".to_owned())?;
    let thrice = dependence_horizon
        .checked_mul(3)
        .ok_or_else(|| "dependence scale overflow".to_owned())?;
    Ok([dependence_horizon, twice, thrice])
}

fn reading_series(
    observations: &[ReadingObservation],
) -> Result<(f64, Vec<WeightedObservation>), String> {
    let group = |ordinal: u8| {
        observations
            .iter()
            .filter(|observation| observation.group == ordinal)
            .collect::<Vec<_>>()
    };
    let low = group(0);
    let high = group(4);
    if low.is_empty() || high.is_empty() {
        return Err("reading contrast needs both group 0 and group 4 observations".to_owned());
    }
    let mean = |values: &[&ReadingObservation]| -> f64 {
        values
            .iter()
            .map(|observation| observation.outcome.value)
            .sum::<f64>()
            / values.len() as f64
    };
    let mean_low = mean(&low);
    let mean_high = mean(&high);
    let n_low = low.len() as f64;
    let n_high = high.len() as f64;
    let mut weighted = Vec::with_capacity(low.len() + high.len());
    for observation in low {
        weighted.push(WeightedObservation {
            stratum: observation.stratum.clone(),
            timestamp: observation.outcome.time.timestamp,
            influence: -(observation.outcome.value - mean_low) / n_low,
        });
    }
    for observation in high {
        weighted.push(WeightedObservation {
            stratum: observation.stratum.clone(),
            timestamp: observation.outcome.time.timestamp,
            influence: (observation.outcome.value - mean_high) / n_high,
        });
    }
    Ok((mean_high - mean_low, weighted))
}

fn matched_series(
    cell: &Cell,
    pairs: &[MatchedPairObservation],
) -> Result<(f64, Vec<WeightedObservation>), String> {
    if pairs.is_empty() {
        return Err("matched contrast needs at least one pair".to_owned());
    }
    let push_pair = |weighted: &mut Vec<WeightedObservation>,
                     pair: &MatchedPairObservation,
                     event_weight: f64,
                     control_weight: f64,
                     mean_event: f64,
                     mean_control: f64| {
        weighted.push(WeightedObservation {
            stratum: pair.stratum.clone(),
            timestamp: pair.event.time.timestamp,
            influence: event_weight * (pair.event.value - mean_event),
        });
        weighted.push(WeightedObservation {
            stratum: pair.stratum.clone(),
            timestamp: pair.control.time.timestamp,
            influence: control_weight * (pair.control.value - mean_control),
        });
    };
    if cell.experiment == 'C' {
        if let Some(pair) = pairs.iter().find(|pair| pair.group > 1) {
            return Err(format!("invalid C pair group {}", pair.group));
        }
        let high = pairs
            .iter()
            .filter(|pair| pair.group == 1)
            .collect::<Vec<_>>();
        let low = pairs
            .iter()
            .filter(|pair| pair.group == 0)
            .collect::<Vec<_>>();
        if high.is_empty() || low.is_empty() {
            return Err("C interaction needs both high and low pair groups".to_owned());
        }
        let mean = |pairs: &[&MatchedPairObservation], event: bool| -> f64 {
            pairs
                .iter()
                .map(|pair| {
                    if event {
                        pair.event.value
                    } else {
                        pair.control.value
                    }
                })
                .sum::<f64>()
                / pairs.len() as f64
        };
        let event_high = mean(&high, true);
        let control_high = mean(&high, false);
        let event_low = mean(&low, true);
        let control_low = mean(&low, false);
        let n_high = high.len() as f64;
        let n_low = low.len() as f64;
        let effect = (event_high - control_high) - (event_low - control_low);
        let mut weighted = Vec::with_capacity(pairs.len() * 2);
        for pair in high {
            push_pair(
                &mut weighted,
                pair,
                1.0 / n_high,
                -1.0 / n_high,
                event_high,
                control_high,
            );
        }
        for pair in low {
            push_pair(
                &mut weighted,
                pair,
                -1.0 / n_low,
                1.0 / n_low,
                event_low,
                control_low,
            );
        }
        Ok((effect, weighted))
    } else {
        if let Some(pair) = pairs.iter().find(|pair| pair.group != 1) {
            return Err(format!("invalid matched pair group {}", pair.group));
        }
        let mean = |event: bool| -> f64 {
            pairs
                .iter()
                .map(|pair| {
                    if event {
                        pair.event.value
                    } else {
                        pair.control.value
                    }
                })
                .sum::<f64>()
                / pairs.len() as f64
        };
        let mean_event = mean(true);
        let mean_control = mean(false);
        let n = pairs.len() as f64;
        let mut weighted = Vec::with_capacity(pairs.len() * 2);
        for pair in pairs {
            push_pair(
                &mut weighted,
                pair,
                1.0 / n,
                -1.0 / n,
                mean_event,
                mean_control,
            );
        }
        Ok((mean_event - mean_control, weighted))
    }
}

fn build_series(
    effect: f64,
    weighted: Vec<WeightedObservation>,
    timeframe_secs: i64,
) -> Result<SeriesSet, String> {
    let mut by_stratum: BTreeMap<StratumKey, Vec<(i64, f64)>> = BTreeMap::new();
    for item in weighted {
        by_stratum
            .entry(item.stratum)
            .or_default()
            .push((item.timestamp, item.influence));
    }
    let mut series = Vec::with_capacity(by_stratum.len());
    for (stratum, items) in by_stratum {
        let times = items
            .iter()
            .map(|(timestamp, _)| *timestamp)
            .collect::<BTreeSet<_>>();
        if times.len() < 2 {
            return Err(format!(
                "contributing stratum {} {} {}s has fewer than two observation times",
                stratum.instrument, stratum.year, stratum.timeframe_secs
            ));
        }
        let origin = *times
            .first()
            .ok_or_else(|| "empty stratum time set".to_owned())?;
        let last = *times
            .last()
            .ok_or_else(|| "empty stratum time set".to_owned())?;
        let span = last
            .checked_sub(origin)
            .ok_or_else(|| "timestamp span overflow".to_owned())?;
        if span < 0 || span % timeframe_secs != 0 {
            return Err(format!(
                "stratum {} {} has off-grid timestamps",
                stratum.instrument, stratum.year
            ));
        }
        for (timestamp, _) in &items {
            let delta = timestamp
                .checked_sub(origin)
                .ok_or_else(|| "timestamp span overflow".to_owned())?;
            if delta < 0 || delta % timeframe_secs != 0 {
                return Err(format!(
                    "stratum {} {} has off-grid timestamps",
                    stratum.instrument, stratum.year
                ));
            }
        }
        let length = usize::try_from(span / timeframe_secs)
            .ok()
            .and_then(|value| value.checked_add(1))
            .ok_or_else(|| "influence grid is too long".to_owned())?;
        let mut values = vec![0.0; length];
        for (timestamp, influence) in &items {
            if !influence.is_finite() {
                return Err("non-finite influence contribution".to_owned());
            }
            let delta = timestamp - origin;
            let index = usize::try_from(delta / timeframe_secs)
                .map_err(|_| "influence index overflow".to_owned())?;
            values[index] += *influence;
        }
        series.push(StratumSeries {
            timeframe_secs,
            origin_timestamp: origin,
            values,
            observation_times: times.len(),
            stratum,
        });
    }
    if series.is_empty() {
        return Err("contrast has no contributing strata".to_owned());
    }
    Ok(SeriesSet { effect, series })
}

impl SeriesSet {
    /// Build the primary contrast series for a reading, matched, or C cell.
    pub fn from_extracted(cell: &Cell, data: &ExtractedData) -> Result<Self, String> {
        match (cell.is_reading_cell(), cell.experiment == 'C', data) {
            (true, _, ExtractedData::Reading(observations)) => {
                let (effect, weighted) = reading_series(observations)?;
                build_series(effect, weighted, cell.timeframe_secs)
            }
            (false, _, ExtractedData::Matched(pairs)) => {
                let (effect, weighted) = matched_series(cell, pairs)?;
                build_series(effect, weighted, cell.timeframe_secs)
            }
            _ => Err("extracted data kind does not match the cell design".to_owned()),
        }
    }

    /// Newey-West Bartlett HAC variance at a bandwidth in bars.
    #[must_use]
    pub fn hac_variance(&self, bandwidth_bars: u64) -> Option<f64> {
        if bandwidth_bars == 0 || self.series.is_empty() {
            return None;
        }
        let bandwidth = usize::try_from(bandwidth_bars).ok()?;
        let mut total = 0.0;
        for stratum in &self.series {
            let values = &stratum.values;
            if values.len() < 2 {
                return None;
            }
            let max_lag = bandwidth.min(values.len() - 1);
            let mut variance = 0.0;
            for lag in 0..=max_lag {
                let weight = 1.0 - lag as f64 / (bandwidth as f64 + 1.0);
                let mut covariance = 0.0;
                if lag == 0 {
                    for value in values {
                        covariance += value * value;
                    }
                } else {
                    for index in 0..values.len() - lag {
                        covariance += values[index] * values[index + lag];
                    }
                    covariance *= 2.0;
                }
                variance += weight * covariance;
            }
            total += variance;
        }
        (total.is_finite() && total > 0.0).then_some(total)
    }

    /// HAC lower confidence bound `effect - z * SE` at a bandwidth in bars.
    #[must_use]
    pub fn hac_lcb(&self, bandwidth_bars: u64, z: f64) -> Option<f64> {
        let variance = self.hac_variance(bandwidth_bars)?;
        if !z.is_finite() {
            return None;
        }
        let lcb = self.effect - z * variance.sqrt();
        lcb.is_finite().then_some(lcb)
    }

    /// HAC upper confidence bound `effect + z * SE` at a bandwidth in bars.
    #[must_use]
    pub fn hac_ucb(&self, bandwidth_bars: u64, z: f64) -> Option<f64> {
        let variance = self.hac_variance(bandwidth_bars)?;
        if !z.is_finite() {
            return None;
        }
        let ucb = self.effect + z * variance.sqrt();
        ucb.is_finite().then_some(ucb)
    }

    /// Circular moving-block bootstrap lower confidence bound.
    ///
    /// `bootstrap_seed` is the caller's bootstrap stream (protocol seed + 2).
    #[must_use]
    pub fn moving_block_lcb(
        &self,
        block_bars: u64,
        draws: usize,
        bootstrap_seed: u64,
        alpha_corr: f64,
    ) -> Option<f64> {
        self.moving_block_bound(
            block_bars,
            draws,
            bootstrap_seed,
            alpha_corr,
            alpha_corr / 2.0,
        )
    }

    /// Circular moving-block bootstrap upper confidence bound.
    ///
    /// `bootstrap_seed` is the caller's bootstrap stream (protocol seed + 2).
    #[must_use]
    pub fn moving_block_ucb(
        &self,
        block_bars: u64,
        draws: usize,
        bootstrap_seed: u64,
        alpha_corr: f64,
    ) -> Option<f64> {
        self.moving_block_bound(
            block_bars,
            draws,
            bootstrap_seed,
            alpha_corr,
            1.0 - alpha_corr / 2.0,
        )
    }

    fn moving_block_bound(
        &self,
        block_bars: u64,
        draws: usize,
        bootstrap_seed: u64,
        alpha_corr: f64,
        quantile: f64,
    ) -> Option<f64> {
        if draws == 0 || block_bars == 0 || self.series.is_empty() {
            return None;
        }
        if !alpha_corr.is_finite() || alpha_corr <= 0.0 || alpha_corr >= 1.0 {
            return None;
        }
        let block_len = usize::try_from(block_bars).ok()?;
        let mut plans = Vec::with_capacity(self.series.len());
        for stratum in &self.series {
            let length = stratum.values.len();
            if length < 2 || block_len > length {
                return None;
            }
            let full = circular_sums(&stratum.values, block_len);
            let remainder = length % block_len;
            let rem = (remainder > 0).then(|| circular_sums(&stratum.values, remainder));
            plans.push(BlockPlan {
                full,
                rem,
                full_blocks: length / block_len,
                remainder,
                total_blocks: length.div_ceil(block_len),
            });
        }
        let mut rng = Random::new(bootstrap_seed);
        let mut effects = Vec::with_capacity(draws);
        for _ in 0..draws {
            let mut deviation = 0.0;
            for plan in &plans {
                let modulus = u64::try_from(plan.full.len()).ok()?;
                for block in 0..plan.total_blocks {
                    let start = rng.randbelow(modulus) as usize;
                    let value = if plan.remainder > 0 && block == plan.full_blocks {
                        *plan.rem.as_ref()?.get(start)?
                    } else {
                        *plan.full.get(start)?
                    };
                    deviation += value;
                }
            }
            effects.push(self.effect + deviation);
        }
        effects.sort_by(f64::total_cmp);
        let index = ((effects.len() - 1) as f64 * quantile).floor() as usize;
        effects
            .get(index)
            .copied()
            .filter(|value| value.is_finite())
    }

    /// Stratified block wild sign-flip randomization p-value.
    ///
    /// `seed` is the randomization stream (protocol seed).
    #[must_use]
    pub fn randomization_p(&self, block_bars: u64, draws: usize, seed: u64) -> Option<f64> {
        self.randomization_p_for(block_bars, draws, seed, Direction::Positive)
    }

    /// Direction-aware stratified block wild sign-flip randomization p-value.
    ///
    /// Positive cells test the upper tail and negative cells test the lower
    /// tail of the sign-flipped null distribution.
    #[must_use]
    pub fn randomization_p_for(
        &self,
        block_bars: u64,
        draws: usize,
        seed: u64,
        direction: Direction,
    ) -> Option<f64> {
        if draws == 0 || block_bars == 0 || self.series.is_empty() {
            return None;
        }
        let block_len = usize::try_from(block_bars).ok()?;
        let mut block_sums = Vec::new();
        for stratum in &self.series {
            let values = &stratum.values;
            if values.len() < 2 {
                return None;
            }
            for block in values.chunks(block_len) {
                block_sums.push(block.iter().sum::<f64>());
            }
        }
        if block_sums.is_empty() {
            return None;
        }
        let mut rng = Random::new(seed);
        let mut extreme = 0_usize;
        for _ in 0..draws {
            let mut null_effect = 0.0;
            for sum in &block_sums {
                if rng.randbelow(2) == 0 {
                    null_effect += *sum;
                } else {
                    null_effect -= *sum;
                }
            }
            let is_extreme = match direction {
                Direction::Positive => null_effect >= self.effect,
                Direction::Negative => null_effect <= self.effect,
            };
            if is_extreme {
                extreme += 1;
            }
        }
        Some((1 + extreme) as f64 / (draws as f64 + 1.0))
    }
}

struct BlockPlan {
    full: Vec<f64>,
    rem: Option<Vec<f64>>,
    full_blocks: usize,
    remainder: usize,
    total_blocks: usize,
}

fn circular_sums(values: &[f64], length: usize) -> Vec<f64> {
    let count = values.len();
    let mut prefix = Vec::with_capacity(count * 2 + 1);
    let mut running = 0.0;
    prefix.push(0.0);
    for index in 0..count * 2 {
        running += values[index % count];
        prefix.push(running);
    }
    (0..count)
        .map(|start| prefix[start + length] - prefix[start])
        .collect()
}
