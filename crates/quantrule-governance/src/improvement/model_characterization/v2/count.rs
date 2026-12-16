//! V2 non-overlap window selection in analysis-unit units.
//!
//! A matched pair is one unit keyed by its event bar; it is never counted as
//! two event/control observations. Selection is deterministic and canonical.

use super::extract::{MatchedPairObservation, ReadingObservation};
use super::protocol::StratumKey;

fn select_indices(keys: &[(StratumKey, u64)], stride: u64) -> Vec<usize> {
    let stride = stride.max(1);
    let mut order = (0..keys.len()).collect::<Vec<_>>();
    order.sort_by(|left, right| {
        (&keys[*left].0, keys[*left].1, *left).cmp(&(&keys[*right].0, keys[*right].1, *right))
    });
    let mut selected = Vec::new();
    let mut current_stratum: Option<&StratumKey> = None;
    let mut last_bar: Option<u64> = None;
    let mut index = 0_usize;
    while index < order.len() {
        let first = order[index];
        let stratum = &keys[first].0;
        let bar = keys[first].1;
        let mut end = index;
        while end < order.len() && keys[order[end]].0 == *stratum && keys[order[end]].1 == bar {
            end += 1;
        }
        let same_stratum = current_stratum == Some(stratum);
        let eligible =
            !same_stratum || last_bar.is_none_or(|previous| bar >= previous.saturating_add(stride));
        if eligible {
            selected.extend_from_slice(&order[index..end]);
            current_stratum = Some(stratum);
            last_bar = Some(bar);
        }
        index = end;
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
    select_indices(&keys, stride)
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
    select_indices(&keys, stride)
}

/// Number of non-overlapping matched-pair windows selected by the primary rule.
#[must_use]
pub fn non_overlapping_pair_count(pairs: &[MatchedPairObservation], stride: u64) -> usize {
    non_overlapping_pair_indices(pairs, stride).len()
}
