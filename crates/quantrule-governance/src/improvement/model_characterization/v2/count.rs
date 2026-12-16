//! V2 non-overlap window selection in analysis-unit units.
//!
//! A matched pair is one unit keyed by its event bar; it is never counted as
//! two event/control observations. Selection is deterministic and canonical.

use std::collections::BTreeMap;

use super::extract::{MatchedPairObservation, ReadingObservation};
use super::protocol::StratumKey;

/// Select non-overlapping unit indices for one fixed offset within each stratum.
///
/// Units are grouped by `(stratum, bar)` and sorted canonically. Offset `r`
/// starts at the `r`-th distinct bar group in each stratum (if present), then
/// takes the next group at least `stride` bars after the previous selection.
#[must_use]
pub fn non_overlapping_indices(
    keys: &[(StratumKey, u64)],
    stride: u64,
    offset: usize,
) -> Vec<usize> {
    let stride = stride.max(1);
    let mut by_stratum: BTreeMap<StratumKey, BTreeMap<u64, Vec<usize>>> = BTreeMap::new();
    for (index, (stratum, bar)) in keys.iter().enumerate() {
        by_stratum
            .entry(stratum.clone())
            .or_default()
            .entry(*bar)
            .or_default()
            .push(index);
    }
    let mut selected = Vec::new();
    for by_bar in by_stratum.into_values() {
        let groups = by_bar.into_iter().collect::<Vec<_>>();
        if offset >= groups.len() {
            continue;
        }
        let mut last_bar: Option<u64> = None;
        for (bar, mut indices) in groups.into_iter().skip(offset) {
            if last_bar.is_none_or(|previous| bar >= previous.saturating_add(stride)) {
                indices.sort_unstable();
                selected.extend(indices);
                last_bar = Some(bar);
            }
        }
    }
    selected
}

/// Indices of reading observations selected by the primary non-overlap rule.
#[must_use]
pub fn non_overlapping_reading_indices(
    observations: &[ReadingObservation],
    stride: u64,
) -> Vec<usize> {
    let keys = observations
        .iter()
        .map(|observation| {
            (
                observation.stratum.clone(),
                observation.outcome.time.bar_index,
            )
        })
        .collect::<Vec<_>>();
    non_overlapping_indices(&keys, stride, 0)
}

/// Number of non-overlapping reading entries selected by the primary rule.
#[must_use]
pub fn non_overlapping_reading_count(observations: &[ReadingObservation], stride: u64) -> usize {
    non_overlapping_reading_indices(observations, stride).len()
}

/// Indices of matched pairs selected by the primary non-overlap rule.
///
/// Each pair contributes exactly one key at its event bar, never two rows.
#[must_use]
pub fn non_overlapping_pair_indices(pairs: &[MatchedPairObservation], stride: u64) -> Vec<usize> {
    let keys = pairs
        .iter()
        .map(|pair| (pair.stratum.clone(), pair.event.time.bar_index))
        .collect::<Vec<_>>();
    non_overlapping_indices(&keys, stride, 0)
}

/// Number of non-overlapping matched-pair windows selected by the primary rule.
#[must_use]
pub fn non_overlapping_pair_count(pairs: &[MatchedPairObservation], stride: u64) -> usize {
    non_overlapping_pair_indices(pairs, stride).len()
}
