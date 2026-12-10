//! The deterministic human-versus-oracle mark comparison.
//!
//! Both mark sets are published records. This module pairs them on the window,
//! bar, action, and side, then compares the recorded quality. The result is a
//! presentation of those records: no model reading, no canonical digest, and no
//! route into the signal path.
//!
//! The client used to perform this pairing in TypeScript. Keeping it here gives
//! the browser and the shell one authority, and the same rows always produce
//! the same order.

use std::collections::{BTreeMap, BTreeSet};

use quantrule_api::{
    Mark, MarkAction, MarkOrigin, MarkQuality, Side, SimulationId, SimulationReview,
    SimulationReviewCell, SimulationReviewPair, SimulationReviewWindow,
};

use crate::records::MarkRecord;

const QUALITIES: [MarkQuality; 3] = [MarkQuality::Good, MarkQuality::Bad, MarkQuality::Neutral];

fn is_human(mark: &MarkRecord) -> bool {
    mark.origin == MarkOrigin::Human
}

/// Pair and compare one run's human and oracle marks.
#[must_use]
pub fn build(sim_id: &str, marks: &[MarkRecord]) -> SimulationReview {
    let mut human: BTreeMap<(u64, u64, i8, i8), Vec<&MarkRecord>> = BTreeMap::new();
    let mut oracle: BTreeMap<(u64, u64, i8, i8), Vec<&MarkRecord>> = BTreeMap::new();
    for mark in marks {
        let group = if is_human(mark) {
            &mut human
        } else {
            &mut oracle
        };
        group.entry(anchor(mark)).or_default().push(mark);
    }

    let keys: BTreeSet<(u64, u64, i8, i8)> = human.keys().chain(oracle.keys()).copied().collect();
    let mut matched: Vec<SimulationReviewPair> = Vec::new();
    let mut human_only: Vec<&MarkRecord> = Vec::new();
    let mut oracle_only: Vec<&MarkRecord> = Vec::new();

    for key in keys {
        let mut human_marks = human.remove(&key).unwrap_or_default();
        let mut oracle_marks = oracle.remove(&key).unwrap_or_default();
        human_marks.sort_by_key(|mark| mark_order(mark));
        oracle_marks.sort_by_key(|mark| mark_order(mark));

        let mut unused_human: Vec<&MarkRecord> = Vec::new();
        let mut unused_oracle: Vec<&MarkRecord> = Vec::new();
        // Pair the same quality first so an anchor with several marks keeps its
        // agreements on the diagonal; only the remainder can be a disagreement.
        for quality in QUALITIES {
            let left: Vec<&MarkRecord> = human_marks
                .iter()
                .copied()
                .filter(|mark| mark.quality == quality)
                .collect();
            let right: Vec<&MarkRecord> = oracle_marks
                .iter()
                .copied()
                .filter(|mark| mark.quality == quality)
                .collect();
            let shared = left.len().min(right.len());
            for index in 0..shared {
                if let (Some(human_mark), Some(oracle_mark)) = (left.get(index), right.get(index)) {
                    matched.push(pair(human_mark, oracle_mark, true));
                }
            }
            unused_human.extend(left.into_iter().skip(shared));
            unused_oracle.extend(right.into_iter().skip(shared));
        }

        let remaining = unused_human.len().min(unused_oracle.len());
        for index in 0..remaining {
            if let (Some(human_mark), Some(oracle_mark)) =
                (unused_human.get(index), unused_oracle.get(index))
            {
                matched.push(pair(human_mark, oracle_mark, false));
            }
        }
        human_only.extend(unused_human.into_iter().skip(remaining));
        oracle_only.extend(unused_oracle.into_iter().skip(remaining));
    }

    matched.sort_by_key(pair_order);
    human_only.sort_by_key(|mark| (mark.chart, mark.bar, mark.mark_id.clone()));
    oracle_only.sort_by_key(|mark| (mark.chart, mark.bar, mark.mark_id.clone()));

    let mut cells = Vec::with_capacity(9);
    for human_quality in QUALITIES {
        for oracle_quality in QUALITIES {
            cells.push(SimulationReviewCell {
                human: human_quality,
                oracle: oracle_quality,
                pairs: Vec::new(),
            });
        }
    }
    for item in &matched {
        let human_rank = quality_rank(item.human.quality);
        let oracle_rank = quality_rank(item.oracle.quality);
        if let Some(cell) = cells.get_mut(human_rank * 3 + oracle_rank) {
            cell.pairs.push(item.clone());
        }
    }

    let mut windows: BTreeMap<u64, SimulationReviewWindow> = BTreeMap::new();
    let window = |chart: u64| SimulationReviewWindow {
        chart,
        human: 0,
        oracle: 0,
        matched: 0,
        agreed: 0,
        disagreed: 0,
        human_only: 0,
        oracle_only: 0,
    };
    for mark in marks {
        windows
            .entry(mark.chart)
            .or_insert_with(|| window(mark.chart));
    }
    for item in &matched {
        let entry = windows
            .entry(item.chart)
            .or_insert_with(|| window(item.chart));
        entry.matched += 1;
        if item.agree {
            entry.agreed += 1;
        } else {
            entry.disagreed += 1;
        }
    }
    for mark in &human_only {
        windows
            .entry(mark.chart)
            .or_insert_with(|| window(mark.chart))
            .human_only += 1;
    }
    for mark in &oracle_only {
        windows
            .entry(mark.chart)
            .or_insert_with(|| window(mark.chart))
            .oracle_only += 1;
    }
    for mark in marks {
        let entry = windows
            .entry(mark.chart)
            .or_insert_with(|| window(mark.chart));
        if is_human(mark) {
            entry.human += 1;
        } else {
            entry.oracle += 1;
        }
    }

    SimulationReview {
        sim_id: SimulationId(sim_id.to_owned()),
        cells,
        agreed: matched.iter().filter(|item| item.agree).cloned().collect(),
        disagreed: matched.iter().filter(|item| !item.agree).cloned().collect(),
        matched,
        human_only: human_only.into_iter().map(mark_view).collect(),
        oracle_only: oracle_only.into_iter().map(mark_view).collect(),
        windows: windows.into_values().collect(),
    }
}

fn anchor(mark: &MarkRecord) -> (u64, u64, i8, i8) {
    (
        mark.chart,
        mark.bar,
        action_rank(mark.action),
        side_rank(mark.side),
    )
}

const fn action_rank(action: MarkAction) -> i8 {
    match action {
        MarkAction::Entry => 0,
        MarkAction::Exit => 1,
    }
}

const fn side_rank(side: Side) -> i8 {
    match side {
        Side::Long => 0,
        Side::Short => 1,
    }
}

const fn quality_rank(quality: MarkQuality) -> usize {
    match quality {
        MarkQuality::Good => 0,
        MarkQuality::Bad => 1,
        MarkQuality::Neutral => 2,
    }
}

fn mark_order(mark: &MarkRecord) -> (usize, String) {
    (quality_rank(mark.quality), mark.mark_id.clone())
}

fn pair_order(item: &SimulationReviewPair) -> (u64, u64, i8, i8) {
    (
        item.chart,
        item.bar,
        action_rank(item.action),
        side_rank(item.side),
    )
}

fn pair(human: &MarkRecord, oracle: &MarkRecord, agree: bool) -> SimulationReviewPair {
    SimulationReviewPair {
        chart: human.chart,
        bar: human.bar,
        action: human.action,
        side: human.side,
        human: mark_view(human),
        oracle: mark_view(oracle),
        agree,
    }
}

fn mark_view(mark: &MarkRecord) -> Mark {
    Mark {
        mark_id: mark.mark_id.clone(),
        chart: mark.chart.to_string(),
        bar: mark.bar,
        marked_time_utc: mark.marked_time_utc.clone(),
        action: mark.action,
        quality: mark.quality,
        side: mark.side,
        origin: mark.origin,
        note: mark.note.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::build;
    use crate::records::MarkRecord;
    use quantrule_api::{MarkAction, MarkOrigin, MarkQuality, Side};

    fn mark(
        id: &str,
        chart: u64,
        bar: u64,
        origin: MarkOrigin,
        quality: MarkQuality,
    ) -> MarkRecord {
        MarkRecord {
            mark_id: id.to_owned(),
            chart,
            bar,
            marked_time_utc: "2024-01-01T00:00:00Z".to_owned(),
            action: MarkAction::Entry,
            quality,
            side: Side::Long,
            origin,
            note: String::new(),
            created_at: "2024-01-01T00:00:00Z".to_owned(),
        }
    }

    #[test]
    fn an_empty_pair_set_is_reported_as_no_match() {
        let review = build("sim-1", &[]);
        assert!(review.matched.is_empty());
        assert!(review.cells.iter().all(|cell| cell.pairs.is_empty()));
        assert!(review.windows.is_empty());
    }

    #[test]
    fn same_quality_pairs_first_then_the_remainder_disagrees() {
        let marks = vec![
            mark("h1", 0, 1, MarkOrigin::Human, MarkQuality::Good),
            mark("h2", 0, 1, MarkOrigin::Human, MarkQuality::Bad),
            mark("o1", 0, 1, MarkOrigin::Oracle, MarkQuality::Good),
        ];
        let review = build("sim-1", &marks);
        assert_eq!(review.matched.len(), 1);
        assert_eq!(review.agreed.len(), 1);
        assert_eq!(review.disagreed.len(), 0);
        assert_eq!(review.human_only.len(), 1);
        assert_eq!(review.human_only[0].mark_id, "h2");
        assert_eq!(review.windows[0].human, 2);
        assert_eq!(review.windows[0].oracle, 1);
        assert_eq!(review.windows[0].matched, 1);
        assert_eq!(review.windows[0].human_only, 1);
    }

    #[test]
    fn a_quality_mismatch_is_a_disagreement() {
        let marks = vec![
            mark("h1", 0, 1, MarkOrigin::Human, MarkQuality::Good),
            mark("o1", 0, 1, MarkOrigin::Oracle, MarkQuality::Bad),
        ];
        let review = build("sim-1", &marks);
        assert_eq!(review.matched.len(), 1);
        assert!(!review.matched[0].agree);
        assert_eq!(review.disagreed.len(), 1);
        assert_eq!(review.windows[0].disagreed, 1);
        assert_eq!(review.cells[1].pairs.len(), 1, "good x bad cell");
    }

    #[test]
    fn an_unmatched_mark_never_claims_agreement() {
        let marks = vec![
            mark("h1", 0, 1, MarkOrigin::Human, MarkQuality::Good),
            mark("o1", 0, 2, MarkOrigin::Oracle, MarkQuality::Good),
        ];
        let review = build("sim-1", &marks);
        assert!(review.matched.is_empty());
        assert_eq!(review.human_only.len(), 1);
        assert_eq!(review.oracle_only.len(), 1);
        assert_eq!(review.windows[0].matched, 0);
    }
}
