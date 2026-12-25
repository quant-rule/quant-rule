//! V2 per-stratum preflight/power, five-group gate, and full cell verdicts.
//!
//! Counts and MDE are evaluated for every declared instrument-year stratum
//! before outcomes. Outcome evaluation covers all pre-registered dependence
//! scales, all fixed non-overlap offsets, the sign-flip control, and the
//! five-group monotonicity report for reading cells.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::count::non_overlapping_indices;
use super::extract::{ExtractedCellV2, ExtractedData, MatchedPairObservation, ReadingObservation};
use super::inference::{SeriesSet, dependence_horizon_bars};
use super::protocol::{Cell, Direction, Protocol, StratumKey};
use crate::research::stats::inverse_normal_cdf;

/// Per-stratum count and power report.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StratumReport {
    pub(crate) stratum: StratumKey,
    pub(crate) entries: usize,
    pub(crate) matched_pairs: usize,
    pub(crate) high_pairs: usize,
    pub(crate) low_pairs: usize,
    pub(crate) group_counts: [usize; 5],
    pub(crate) time_blocks: usize,
    pub(crate) non_overlapping_windows: usize,
    pub(crate) count_passes: bool,
    pub(crate) mde: Option<f64>,
    pub(crate) power_passes: bool,
}

/// Aggregate count-only preflight and power report for one cell.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PreflightReport {
    pub(crate) strata: Vec<StratumReport>,
    pub(crate) count_passes: bool,
    pub(crate) power_passes: bool,
    pub(crate) z_alpha: f64,
    pub(crate) z_power: f64,
}

/// Five-group monotonicity report for a reading cell.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FiveGroupReport {
    pub(crate) pooled_means: [Option<f64>; 5],
    pub(crate) adjacent_differences: [Option<f64>; 4],
    pub(crate) monotonicity_passes: bool,
    pub(crate) per_stratum: Vec<(StratumKey, [Option<f64>; 5])>,
}

struct OffsetResult {
    offset: usize,
    units: usize,
    effect: Option<f64>,
    se: Option<f64>,
    lcb: Option<f64>,
    ucb: Option<f64>,
    passes: bool,
}

fn forward_stride(cell: &Cell) -> u64 {
    u64::try_from(cell.horizon_bars).unwrap_or(1).max(1)
}

fn declared_strata(protocol: &Protocol, cell: &Cell) -> Vec<StratumKey> {
    protocol
        .cohort
        .strata
        .iter()
        .filter(|stratum| stratum.timeframe_secs == cell.timeframe_secs)
        .cloned()
        .collect()
}

fn time_blocks(timestamps: &[i64], timeframe_secs: i64, block_bars: u64) -> usize {
    let Some(&first) = timestamps.iter().min() else {
        return 0;
    };
    let span = timeframe_secs.saturating_mul(i64::try_from(block_bars).unwrap_or(i64::MAX));
    if span <= 0 {
        return 0;
    }
    timestamps
        .iter()
        .map(|timestamp| (timestamp.saturating_sub(first)) / span)
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

fn mde_from_variance(variance: f64, z_alpha: f64, z_power: f64) -> Option<f64> {
    if !variance.is_finite() || variance <= 0.0 {
        return None;
    }
    let mde = (z_alpha + z_power) * variance.sqrt();
    mde.is_finite().then_some(mde)
}

fn reading_mde(
    cell: &Cell,
    high_count: usize,
    low_count: usize,
    z_alpha: f64,
    z_power: f64,
) -> Option<f64> {
    let sigma = cell.power.sigma?;
    if high_count == 0 || low_count == 0 {
        return None;
    }
    let variance = sigma
        * sigma
        * cell.power.design_effect
        * (1.0 / high_count as f64 + 1.0 / low_count as f64);
    mde_from_variance(variance, z_alpha, z_power)
}

fn matched_mde(cell: &Cell, pair_count: usize, z_alpha: f64, z_power: f64) -> Option<f64> {
    let sigma = cell.power.sigma_difference?;
    if pair_count == 0 {
        return None;
    }
    let variance = sigma * sigma * cell.power.design_effect / pair_count as f64;
    mde_from_variance(variance, z_alpha, z_power)
}

fn interaction_mde(
    cell: &Cell,
    high_count: usize,
    low_count: usize,
    z_alpha: f64,
    z_power: f64,
) -> Option<f64> {
    let high_sigma = cell.power.sigma_difference_high?;
    let low_sigma = cell.power.sigma_difference_low?;
    if high_count == 0 || low_count == 0 {
        return None;
    }
    let variance = cell.power.design_effect
        * (high_sigma * high_sigma / high_count as f64 + low_sigma * low_sigma / low_count as f64);
    mde_from_variance(variance, z_alpha, z_power)
}

fn group_means_from<'a>(
    observations: impl Iterator<Item = &'a ReadingObservation>,
) -> [Option<f64>; 5] {
    let mut sums = [0.0_f64; 5];
    let mut counts = [0_usize; 5];
    for observation in observations {
        let index = usize::from(observation.group);
        if index < 5 {
            sums[index] += observation.outcome.value;
            counts[index] += 1;
        }
    }
    std::array::from_fn(|index| (counts[index] > 0).then(|| sums[index] / counts[index] as f64))
}

fn monotonic(means: &[Option<f64>; 5], direction: Direction) -> (bool, [Option<f64>; 4]) {
    let mut differences = [None; 4];
    for index in 0..4 {
        differences[index] = match (means[index], means[index + 1]) {
            (Some(left), Some(right)) => Some(right - left),
            _ => None,
        };
    }
    let all_defined = means.iter().all(Option::is_some);
    let passes = all_defined
        && differences
            .iter()
            .all(|difference| match (difference, direction) {
                (Some(value), Direction::Positive) => *value >= 0.0,
                (Some(value), Direction::Negative) => *value <= 0.0,
                (None, _) => false,
            });
    (passes, differences)
}

/// Compute the per-stratum count preflight and power report.
pub(crate) fn preflight_report(
    cell: &Cell,
    protocol: &Protocol,
    data: &ExtractedData,
) -> PreflightReport {
    let z_alpha = protocol.z_corrected;
    let z_power = inverse_normal_cdf(0.80);
    let h_dep = dependence_horizon_bars(cell);
    let block_bars = h_dep.saturating_mul(2);
    let stride = forward_stride(cell);
    let declared = declared_strata(protocol, cell);
    let reading = cell.is_reading_cell() && matches!(data, ExtractedData::Reading(_));
    let matched = !cell.is_reading_cell() && matches!(data, ExtractedData::Matched(_));
    let mut strata = Vec::with_capacity(declared.len());
    if reading {
        if let ExtractedData::Reading(observations) = data {
            let mut by_stratum: BTreeMap<StratumKey, Vec<&ReadingObservation>> = BTreeMap::new();
            for observation in observations {
                by_stratum
                    .entry(observation.stratum.clone())
                    .or_default()
                    .push(observation);
            }
            for stratum in declared {
                let empty = Vec::new();
                let list = by_stratum.get(&stratum).unwrap_or(&empty);
                let mut group_counts = [0_usize; 5];
                let mut timestamps = Vec::with_capacity(list.len());
                for observation in list {
                    let group = usize::from(observation.group);
                    if group < 5 {
                        group_counts[group] += 1;
                    }
                    timestamps.push(observation.outcome.time.timestamp);
                }
                let unassigned = list
                    .iter()
                    .filter(|observation| usize::from(observation.group) >= 5)
                    .count();
                let keys = list
                    .iter()
                    .map(|observation| (stratum.clone(), observation.outcome.time.bar_index))
                    .collect::<Vec<_>>();
                let non_overlapping_windows = non_overlapping_indices(&keys, stride, 0).len();
                let blocks = time_blocks(&timestamps, cell.timeframe_secs, block_bars);
                let count_passes = entries_pass(
                    list.len(),
                    unassigned,
                    blocks,
                    non_overlapping_windows,
                    protocol,
                ) && group_counts.iter().all(|count| *count > 0);
                let mde = reading_mde(cell, group_counts[4], group_counts[0], z_alpha, z_power);
                let power_passes = mde.is_some_and(|value| value <= cell.min_effect);
                strata.push(StratumReport {
                    stratum,
                    entries: list.len(),
                    matched_pairs: 0,
                    high_pairs: 0,
                    low_pairs: 0,
                    group_counts,
                    time_blocks: blocks,
                    non_overlapping_windows,
                    count_passes,
                    mde,
                    power_passes,
                });
            }
        }
    } else if matched && let ExtractedData::Matched(pairs) = data {
        let mut by_stratum: BTreeMap<StratumKey, Vec<&MatchedPairObservation>> = BTreeMap::new();
        for pair in pairs {
            by_stratum
                .entry(pair.stratum.clone())
                .or_default()
                .push(pair);
        }
        for stratum in declared {
            let empty = Vec::new();
            let list = by_stratum.get(&stratum).unwrap_or(&empty);
            let mut timestamps = Vec::with_capacity(list.len() * 2);
            let mut high_pairs = 0_usize;
            let mut low_pairs = 0_usize;
            for pair in list {
                timestamps.push(pair.event.time.timestamp);
                timestamps.push(pair.control.time.timestamp);
                if pair.group == 1 {
                    high_pairs += 1;
                } else if pair.group == 0 {
                    low_pairs += 1;
                }
            }
            let keys = list
                .iter()
                .map(|pair| (stratum.clone(), pair.event.time.bar_index))
                .collect::<Vec<_>>();
            let non_overlapping_windows = non_overlapping_indices(&keys, stride, 0).len();
            let blocks = time_blocks(&timestamps, cell.timeframe_secs, block_bars);
            let group_complete = cell.experiment != 'C' || (high_pairs > 0 && low_pairs > 0);
            let count_passes = list.len() >= protocol.min_entries
                && list.len() >= protocol.min_matched_pairs
                && blocks >= protocol.min_clusters
                && non_overlapping_windows >= protocol.min_non_overlap
                && group_complete;
            let mde = if cell.experiment == 'C' {
                interaction_mde(cell, high_pairs, low_pairs, z_alpha, z_power)
            } else {
                matched_mde(cell, list.len(), z_alpha, z_power)
            };
            let power_passes = mde.is_some_and(|value| value <= cell.min_effect);
            strata.push(StratumReport {
                stratum,
                entries: list.len(),
                matched_pairs: list.len(),
                high_pairs,
                low_pairs,
                group_counts: [0; 5],
                time_blocks: blocks,
                non_overlapping_windows,
                count_passes,
                mde,
                power_passes,
            });
        }
    }
    let count_passes = !strata.is_empty() && strata.iter().all(|report| report.count_passes);
    let power_passes = !strata.is_empty() && strata.iter().all(|report| report.power_passes);
    PreflightReport {
        strata,
        count_passes,
        power_passes,
        z_alpha,
        z_power,
    }
}

fn entries_pass(
    entries: usize,
    unassigned: usize,
    blocks: usize,
    non_overlapping_windows: usize,
    protocol: &Protocol,
) -> bool {
    unassigned == 0
        && entries >= protocol.min_entries
        && blocks >= protocol.min_clusters
        && non_overlapping_windows >= protocol.min_non_overlap
}

/// Compute the five-group means and monotonicity gate for a reading cell.
pub(crate) fn five_group_report(
    cell: &Cell,
    protocol: &Protocol,
    data: &ExtractedData,
) -> Option<FiveGroupReport> {
    let ExtractedData::Reading(observations) = data else {
        return None;
    };
    if !cell.is_reading_cell() {
        return None;
    }
    let pooled_means = group_means_from(observations.iter());
    let (monotonicity_passes, adjacent_differences) = monotonic(&pooled_means, cell.direction);
    let mut per_stratum = Vec::new();
    for stratum in declared_strata(protocol, cell) {
        let means = group_means_from(
            observations
                .iter()
                .filter(|observation| observation.stratum == stratum),
        );
        per_stratum.push((stratum, means));
    }
    Some(FiveGroupReport {
        pooled_means,
        adjacent_differences,
        monotonicity_passes,
        per_stratum,
    })
}

fn offset_result(
    cell: &Cell,
    data: &ExtractedData,
    stride: u64,
    offset: usize,
    primary_scale: u64,
    z: f64,
) -> OffsetResult {
    match data {
        ExtractedData::Reading(observations) if cell.is_reading_cell() => {
            let keys = observations
                .iter()
                .map(|observation| {
                    (
                        observation.stratum.clone(),
                        observation.outcome.time.bar_index,
                    )
                })
                .collect::<Vec<_>>();
            let indices = non_overlapping_indices(&keys, stride, offset);
            let subset = indices
                .iter()
                .filter_map(|index| observations.get(*index).cloned())
                .collect::<Vec<_>>();
            let series = SeriesSet::from_extracted(cell, &ExtractedData::Reading(subset)).ok();
            from_series(
                indices.len(),
                series,
                primary_scale,
                z,
                offset,
                cell.direction,
            )
        }
        ExtractedData::Matched(pairs) if !cell.is_reading_cell() => {
            let keys = pairs
                .iter()
                .map(|pair| (pair.stratum.clone(), pair.event.time.bar_index))
                .collect::<Vec<_>>();
            let indices = non_overlapping_indices(&keys, stride, offset);
            let subset = indices
                .iter()
                .filter_map(|index| pairs.get(*index).cloned())
                .collect::<Vec<_>>();
            let series = SeriesSet::from_extracted(cell, &ExtractedData::Matched(subset)).ok();
            from_series(
                indices.len(),
                series,
                primary_scale,
                z,
                offset,
                cell.direction,
            )
        }
        _ => OffsetResult {
            offset,
            units: 0,
            effect: None,
            se: None,
            lcb: None,
            ucb: None,
            passes: false,
        },
    }
}

fn from_series(
    units: usize,
    series: Option<SeriesSet>,
    primary_scale: u64,
    z: f64,
    offset: usize,
    direction: Direction,
) -> OffsetResult {
    let Some(series) = series else {
        return OffsetResult {
            offset,
            units,
            effect: None,
            se: None,
            lcb: None,
            ucb: None,
            passes: false,
        };
    };
    let se = series.hac_variance(primary_scale).map(f64::sqrt);
    let lcb = series.hac_lcb(primary_scale, z);
    let ucb = series.hac_ucb(primary_scale, z);
    let passes = match direction {
        Direction::Positive => series.effect > 0.0 && lcb.is_some_and(|value| value > 0.0),
        Direction::Negative => series.effect < 0.0 && ucb.is_some_and(|value| value < 0.0),
    };
    OffsetResult {
        offset,
        units,
        effect: Some(series.effect),
        se,
        lcb,
        ucb,
        passes,
    }
}

fn preflight_json(report: &PreflightReport) -> Value {
    let strata = report
        .strata
        .iter()
        .map(|stratum| {
            json!({
                "instrument": stratum.stratum.instrument,
                "year": stratum.stratum.year,
                "timeframe_secs": stratum.stratum.timeframe_secs,
                "entries": stratum.entries,
                "matched_pairs": stratum.matched_pairs,
                "high_pairs": stratum.high_pairs,
                "low_pairs": stratum.low_pairs,
                "group_counts": stratum.group_counts.to_vec(),
                "time_blocks": stratum.time_blocks,
                "non_overlapping_windows": stratum.non_overlapping_windows,
                "count_passes": stratum.count_passes,
                "mde": stratum.mde,
                "power_passes": stratum.power_passes
            })
        })
        .collect::<Vec<_>>();
    json!({
        "passes": report.count_passes,
        "strata": strata
    })
}

fn power_json(cell: &Cell, report: &PreflightReport) -> Value {
    json!({
        "passes": report.power_passes,
        "z_alpha": report.z_alpha,
        "z_power": report.z_power,
        "corrected_alpha_note": "z_alpha uses the protocol Bonferroni-corrected alpha",
        "min_effect": cell.min_effect,
        "variance_source": cell.power.variance_source,
        "design_effect": cell.power.design_effect,
        "sigma": cell.power.sigma,
        "sigma_difference": cell.power.sigma_difference,
        "sigma_difference_high": cell.power.sigma_difference_high,
        "sigma_difference_low": cell.power.sigma_difference_low
    })
}

fn five_group_json(report: &FiveGroupReport) -> Value {
    let per_stratum = report
        .per_stratum
        .iter()
        .map(|(stratum, means)| {
            json!({
                "instrument": stratum.instrument,
                "year": stratum.year,
                "timeframe_secs": stratum.timeframe_secs,
                "means": means.to_vec()
            })
        })
        .collect::<Vec<_>>();
    json!({
        "pooled_means": report.pooled_means.to_vec(),
        "adjacent_differences": report.adjacent_differences.to_vec(),
        "monotonicity_passes": report.monotonicity_passes,
        "per_stratum": per_stratum
    })
}

/// Evaluate one v2 cell and return its deterministic result object.
pub fn evaluate_cell(cell: &Cell, protocol: &Protocol, extracted: &ExtractedCellV2) -> Value {
    let preflight = preflight_report(cell, protocol, &extracted.data);
    let mut document = json!({
        "cell_id": cell.cell_id,
        "claim_id": cell.claim_id,
        "experiment": cell.experiment.to_string(),
        "metric": cell.metric,
        "timeframe_secs": cell.timeframe_secs,
        "horizon_bars": cell.horizon_bars,
        "min_effect": cell.min_effect,
        "direction": match cell.direction {
            Direction::Positive => "positive",
            Direction::Negative => "negative",
        },
        "purge": {
            "gap_or_missing_window": extracted.purge.gap_or_missing_window,
            "year_or_partition_boundary": extracted.purge.year_or_partition_boundary,
            "unavailable_outcome": extracted.purge.unavailable_outcome
        },
        "missing_reading": extracted.missing_reading,
        "unmatched_events": extracted.unmatched_events,
        "preflight": preflight_json(&preflight),
        "power": power_json(cell, &preflight)
    });
    if !preflight.count_passes || !preflight.power_passes {
        document["status"] = json!("underpowered");
        document["outcome_computed"] = json!(false);
        return document;
    }
    let series = match SeriesSet::from_extracted(cell, &extracted.data) {
        Ok(series) => series,
        Err(error) => {
            document["status"] = json!("inconclusive");
            document["reason"] = json!(error);
            document["outcome_computed"] = json!(false);
            return document;
        }
    };
    let h_dep = dependence_horizon_bars(cell);
    let scales = protocol
        .method
        .scale_multiples
        .iter()
        .filter_map(|multiple| h_dep.checked_mul(*multiple))
        .collect::<Vec<_>>();
    let mut hac_defined = !scales.is_empty();
    let hac = scales
        .iter()
        .map(|scale| {
            let se = series.hac_variance(*scale).map(f64::sqrt);
            let lcb = series.hac_lcb(*scale, protocol.z_corrected);
            let ucb = series.hac_ucb(*scale, protocol.z_corrected);
            if se.is_none() || lcb.is_none() || ucb.is_none() {
                hac_defined = false;
            }
            let passes = match cell.direction {
                Direction::Positive => lcb.is_some_and(|value| value > 0.0),
                Direction::Negative => ucb.is_some_and(|value| value < 0.0),
            };
            json!({
                "scale_bars": scale,
                "se": se,
                "lcb": lcb,
                "ucb": ucb,
                "passes": passes
            })
        })
        .collect::<Vec<_>>();
    let mut bootstrap_defined = !scales.is_empty();
    let bootstrap = scales
        .iter()
        .map(|scale| {
            let lcb = series.moving_block_lcb(
                *scale,
                protocol.draws,
                protocol.seed.wrapping_add(2),
                protocol.corrected_alpha,
            );
            let ucb = series.moving_block_ucb(
                *scale,
                protocol.draws,
                protocol.seed.wrapping_add(2),
                protocol.corrected_alpha,
            );
            if lcb.is_none() || ucb.is_none() {
                bootstrap_defined = false;
            }
            let passes = match cell.direction {
                Direction::Positive => lcb.is_some_and(|value| value > 0.0),
                Direction::Negative => ucb.is_some_and(|value| value < 0.0),
            };
            json!({
                "block_bars": scale,
                "lcb": lcb,
                "ucb": ucb,
                "passes": passes
            })
        })
        .collect::<Vec<_>>();
    let mut randomization_defined = !scales.is_empty();
    let p_floor = 1.0 / (protocol.draws as f64 + 1.0);
    let randomization = scales
        .iter()
        .map(|scale| {
            let p =
                series.randomization_p_for(*scale, protocol.draws, protocol.seed, cell.direction);
            if p.is_none() {
                randomization_defined = false;
            }
            json!({
                "block_bars": scale,
                "p": p,
                "resolution_floor": p_floor,
                "passes": p.is_some_and(|value| value <= protocol.corrected_alpha)
            })
        })
        .collect::<Vec<_>>();
    let primary_scale = h_dep.saturating_mul(protocol.method.primary_scale_multiple.max(1));
    let stride = forward_stride(cell);
    let non_overlap = (0..stride as usize)
        .map(|offset| {
            let result = offset_result(
                cell,
                &extracted.data,
                stride,
                offset,
                primary_scale,
                protocol.z_corrected,
            );
            json!({
                "offset": result.offset,
                "units": result.units,
                "effect": result.effect,
                "se": result.se,
                "lcb": result.lcb,
                "ucb": result.ucb,
                "passes": result.passes
            })
        })
        .collect::<Vec<_>>();
    let five = if cell.is_reading_cell() {
        five_group_report(cell, protocol, &extracted.data)
    } else {
        None
    };
    let five_json = five.as_ref().map_or(Value::Null, five_group_json);
    let monotonicity_passes = !cell.is_reading_cell()
        || five
            .as_ref()
            .is_some_and(|report| report.monotonicity_passes);
    let effect_meets_min = match cell.direction {
        Direction::Positive => series.effect >= cell.min_effect,
        Direction::Negative => series.effect <= -cell.min_effect,
    };
    let hac_passes = hac_defined && hac.iter().all(|item| item["passes"] == json!(true));
    let bootstrap_passes =
        bootstrap_defined && bootstrap.iter().all(|item| item["passes"] == json!(true));
    let randomization_passes = randomization_defined
        && randomization
            .iter()
            .all(|item| item["passes"] == json!(true));
    let non_overlap_passes =
        !non_overlap.is_empty() && non_overlap.iter().all(|item| item["passes"] == json!(true));
    let defined = hac_defined && bootstrap_defined && randomization_defined;
    let passes = defined
        && effect_meets_min
        && hac_passes
        && bootstrap_passes
        && randomization_passes
        && non_overlap_passes
        && monotonicity_passes;
    document["status"] = json!(if !defined {
        "inconclusive"
    } else if passes {
        "pass"
    } else {
        "fail"
    });
    document["outcome_computed"] = json!(true);
    document["effect"] = json!(series.effect);
    document["dependence_horizon_bars"] = json!(h_dep);
    document["primary_scale_bars"] = json!(primary_scale);
    document["hac"] = json!(hac);
    document["bootstrap"] = json!(bootstrap);
    document["randomization"] = json!(randomization);
    document["non_overlap"] = json!(non_overlap);
    document["five_group"] = five_json;
    document["criteria"] = json!({
        "preflight_counts": preflight.count_passes,
        "power": preflight.power_passes,
        "effect_meets_min": effect_meets_min,
        "hac": hac_passes,
        "bootstrap": bootstrap_passes,
        "randomization": randomization_passes,
        "non_overlap": non_overlap_passes,
        "five_group_monotonicity": monotonicity_passes
    });
    document
}
