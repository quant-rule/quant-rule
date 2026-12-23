//! Deterministic synthetic calibration tests for the directional evaluator.

use std::collections::BTreeMap;

use super::{args, row_at};
use crate::improvement::model_prediction::eval::outcome_for;
use crate::improvement::model_prediction::eval_metrics::evaluate_metrics;
use crate::improvement::model_prediction::{BaseStats, BundleData, Entry, Metrics, Row};
use crate::research::random::Random;

fn normal(rng: &mut Random) -> f64 {
    (0..12).map(|_| rng.random()).sum::<f64>() - 6.0
}

fn ar1_rows(seed: u64, phi: f64, count: usize) -> Vec<Row> {
    let mut rng = Random::new(seed);
    let mut previous = 0.0;
    let mut close = 100.0;
    (0..count)
        .map(|bar| {
            let shock = normal(&mut rng);
            let value = phi * previous + shock;
            previous = value;
            close += value;
            row_at(bar as i64, close, close + 0.5, close - 0.5, 1.0)
        })
        .collect()
}

fn known_trend_rows(count: usize) -> Vec<Row> {
    let mut close = 100.0;
    (0..count)
        .map(|bar| {
            let slope = if (bar / 40) % 2 == 0 { 0.2 } else { -0.2 };
            close += slope;
            row_at(bar as i64, close, close + 0.5, close - 0.5, 1.0)
        })
        .collect()
}

fn synthetic_metrics(seed: u64, rows: Vec<Row>, predictions: Vec<i64>, draws: usize) -> Metrics {
    let mut evaluator_args = args("forward");
    evaluator_args.horizon = 5;
    evaluator_args.random_draws = draws;
    evaluator_args.shuffle_draws = draws;
    evaluator_args.seed = seed;
    let index_by_bar: BTreeMap<i64, usize> = rows
        .iter()
        .enumerate()
        .map(|(index, row)| (row.bar, index))
        .collect();
    let base: BTreeMap<i64, BaseStats> = [-1_i64, 1_i64]
        .into_iter()
        .map(|direction| {
            let mut valid_indices = Vec::new();
            let mut hits = 0_usize;
            for index in 0..rows.len() {
                if let Some(outcome) = outcome_for(&rows, index, direction, &evaluator_args) {
                    valid_indices.push(index);
                    hits += usize::from(outcome.hit);
                }
            }
            let rate =
                (!valid_indices.is_empty()).then(|| hits as f64 / valid_indices.len() as f64);
            (
                direction,
                BaseStats {
                    rate,
                    valid_indices,
                    by_year: BTreeMap::new(),
                },
            )
        })
        .collect();
    let mut entries = Vec::new();
    for (index, direction) in predictions.into_iter().enumerate() {
        let Some(outcome) = outcome_for(&rows, index, direction, &evaluator_args) else {
            continue;
        };
        let mut hit_by_direction = BTreeMap::new();
        for side in [-1_i64, 1_i64] {
            if let Some(side_outcome) = outcome_for(&rows, index, side, &evaluator_args) {
                hit_by_direction.insert(side, side_outcome.hit);
            }
        }
        entries.push(Entry {
            bundle: 0,
            bar: rows[index].bar,
            timestamp: rows[index].timestamp,
            direction,
            outcome,
            base_rate: base.get(&direction).and_then(|stats| stats.rate),
            fold_base_rate: None,
            hit_by_direction,
            state_ok: true,
            state_base_rate: base.get(&direction).and_then(|stats| stats.rate),
            state_fold_base_rate: None,
        });
    }
    let bundle = BundleData {
        instrument: "BTCUSDT".to_owned(),
        regime: None,
        gaps: 0,
        rows,
        index_by_bar,
        raw_predictions: entries.len(),
        entries,
        base,
        purged: 0,
        state_base: None,
        state_gate: None,
    };
    let scoped: Vec<Entry> = bundle.entries.clone();
    evaluate_metrics(&[bundle], &scoped, &evaluator_args, 1.96, false)
}

#[test]
fn calibration_directional_controls_are_null_calibrated_across_dependence() {
    let reps = 80_usize;
    let draws = 80_usize;
    let alpha = 0.05;
    for phi in [0.0_f64, 0.8, 0.95] {
        let mut random_rejections = 0_usize;
        let mut shuffle_rejections = 0_usize;
        for rep in 0..reps {
            let rows = ar1_rows(180_000 + rep as u64, phi, 160);
            let mut rng = Random::new(240_000 + rep as u64);
            let predictions: Vec<i64> = (0..160)
                .map(|_| if rng.randbelow(2) == 0 { 1 } else { -1 })
                .collect();
            let metrics = synthetic_metrics(90_000 + rep as u64, rows, predictions, draws);
            if metrics.random_p.is_some_and(|p| p <= alpha) {
                random_rejections += 1;
            }
            if metrics.shuffle_p.is_some_and(|p| p <= alpha) {
                shuffle_rejections += 1;
            }
        }
        let random_rate = random_rejections as f64 / reps as f64;
        let shuffle_rate = shuffle_rejections as f64 / reps as f64;
        assert!(
            random_rate <= 0.15,
            "phi {phi}: random control false-positive rate {random_rate}"
        );
        assert!(
            shuffle_rate <= 0.15,
            "phi {phi}: shuffle control false-positive rate {shuffle_rate}"
        );
    }
}

#[test]
fn calibration_directional_controls_detect_a_known_positive_effect() {
    let rows = known_trend_rows(240);
    let predictions: Vec<i64> = (0..240)
        .map(|index| if (index / 40) % 2 == 0 { 1 } else { -1 })
        .collect();
    let first = synthetic_metrics(77, rows.clone(), predictions.clone(), 120);
    let second = synthetic_metrics(77, rows, predictions, 120);
    assert_eq!(first.random_p, second.random_p);
    assert_eq!(first.shuffle_p, second.shuffle_p);
    assert_eq!(first.hit_rate, second.hit_rate);
    assert!(
        first.random_p.is_some_and(|p| p <= 0.05),
        "known positive directional effect random_p={:?}",
        first.random_p
    );
    assert!(
        first.shuffle_p.is_some_and(|p| p <= 0.05),
        "known positive directional effect shuffle_p={:?}",
        first.shuffle_p
    );
    let random = first.random_summary.expect("random summary");
    assert_eq!(random.valid_draws, 120);
    assert_eq!(random.exceedances, 0);
    assert!(random.at_resolution_boundary);
    assert!((random.minimum_attainable_p - 1.0 / 121.0).abs() < 1e-12);
    let shuffle = first.shuffle_summary.expect("shuffle summary");
    assert_eq!(shuffle.valid_draws, 120);
    assert_eq!(shuffle.exceedances, 0);
    assert!(shuffle.at_resolution_boundary);
}
