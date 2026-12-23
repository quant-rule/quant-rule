//! Deterministic synthetic calibration tests for typed model-claim inference.

use super::super::Entry;
use super::super::stats;
use crate::research::random::Random;

fn normal(rng: &mut Random) -> f64 {
    (0..12).map(|_| rng.random()).sum::<f64>() - 6.0
}

fn ar1(rng: &mut Random, count: usize, phi: f64) -> Vec<f64> {
    let mut value = 0.0;
    for _ in 0..50 {
        value = phi * value + normal(rng);
    }
    (0..count)
        .map(|_| {
            value = phi * value + normal(rng);
            value
        })
        .collect()
}

fn volatility_cluster(rng: &mut Random, count: usize) -> Vec<f64> {
    let mut scale = 1.0;
    (0..count)
        .map(|_| {
            let shock = normal(rng);
            let value = scale * shock;
            scale = (0.35 + 0.55 * value.abs()).clamp(0.2, 4.0);
            value
        })
        .collect()
}

fn regime_changing(rng: &mut Random, count: usize) -> Vec<f64> {
    (0..count)
        .map(|index| {
            let scale = if index < count / 2 { 0.5 } else { 2.0 };
            scale * normal(rng)
        })
        .collect()
}

fn overlapping_returns(rng: &mut Random, count: usize, phi: f64, horizon: usize) -> Vec<f64> {
    let returns = ar1(rng, count + horizon, phi);
    (0..count)
        .map(|index| returns[index + 1..index + 1 + horizon].iter().sum::<f64>() / horizon as f64)
        .collect()
}

fn entries(values: &[f64], outcomes: &[f64]) -> Vec<Entry> {
    values
        .iter()
        .zip(outcomes)
        .enumerate()
        .map(|(index, (value, outcome))| Entry {
            bundle: 0,
            bar: index as i64,
            value: *value,
            outcome: *outcome,
        })
        .collect()
}

fn independent_values(rng: &mut Random, count: usize) -> Vec<f64> {
    (0..count).map(|_| normal(rng)).collect()
}

type Generator = fn(&mut Random, usize) -> Vec<f64>;

#[test]
fn calibration_block_control_null_rejection_is_controlled_across_dgps() {
    let scenarios: [(&str, Generator); 7] = [
        ("iid", |rng, n| (0..n).map(|_| normal(rng)).collect()),
        ("ar1-phi-0.5", |rng, n| ar1(rng, n, 0.5)),
        ("ar1-phi-0.8", |rng, n| ar1(rng, n, 0.8)),
        ("ar1-phi-0.95", |rng, n| ar1(rng, n, 0.95)),
        ("volatility-cluster", |rng, n| volatility_cluster(rng, n)),
        ("regime-changing", |rng, n| regime_changing(rng, n)),
        ("overlapping-horizon", |rng, n| {
            overlapping_returns(rng, n, 0.5, 20)
        }),
    ];
    let reps = 120_usize;
    let draws = 300_usize;
    let alpha = 0.05;
    for (name, generate) in scenarios {
        let mut rejections = 0_usize;
        for rep in 0..reps {
            let mut rng = Random::new(70_000 + rep as u64);
            let outcomes = generate(&mut rng, 600);
            let values = independent_values(&mut rng, outcomes.len());
            let entries = entries(&values, &outcomes);
            let p = stats::non_event_random_summary(
                &entries,
                20,
                100_000 + rep as u64,
                draws,
                false,
                false,
            )
            .expect("block control summary")
            .p;
            if p <= alpha {
                rejections += 1;
            }
        }
        let rate = rejections as f64 / reps as f64;
        assert!(
            rate <= 0.13,
            "{name}: false positive rate {rate} ({rejections}/{reps}) at alpha {alpha}"
        );
    }
}

#[test]
fn calibration_block_control_detects_known_positive_effect_deterministically() {
    let values: Vec<f64> = (0..400).map(|index| index as f64).collect();
    let outcomes: Vec<f64> = (0..400)
        .map(|index| if index >= 200 { 1.0 } else { 0.0 })
        .collect();
    let entries = entries(&values, &outcomes);
    let first = stats::non_event_random_summary(&entries, 20, 42, 300, false, false)
        .expect("p")
        .p;
    let second = stats::non_event_random_summary(&entries, 20, 42, 300, false, false)
        .expect("p")
        .p;
    assert_eq!(first, second, "block control must be deterministic");
    assert!(first <= 0.05, "known constant effect p={first}");
}

#[test]
fn calibration_hac_covers_overlapping_autocorrelated_series() {
    let reps = 120_usize;
    let horizon = 20_usize;
    let n = 1200_usize;
    for phi in [0.0_f64, 0.5, 0.8, 0.95] {
        let mut covered = 0_usize;
        for rep in 0..reps {
            let mut rng = Random::new(130_000 + rep as u64);
            let outcomes = overlapping_returns(&mut rng, n, phi, horizon);
            let values = independent_values(&mut rng, outcomes.len());
            let entries = entries(&values, &outcomes);
            let mut sorted = entries.clone();
            sorted.sort_by(|left, right| left.value.total_cmp(&right.value));
            let half = (sorted.len() / 2).max(1);
            let low: Vec<&Entry> = sorted[..half].iter().collect();
            let high: Vec<&Entry> = sorted[sorted.len() - half..].iter().collect();
            let low_mean = stats::mean(&low.iter().map(|entry| entry.outcome).collect::<Vec<_>>())
                .expect("low");
            let high_mean =
                stats::mean(&high.iter().map(|entry| entry.outcome).collect::<Vec<_>>())
                    .expect("high");
            let effect = high_mean - low_mean;
            let se = stats::contrast_se(&high, &low, horizon as i64).expect("hac se");
            if effect.abs() <= 1.96 * se {
                covered += 1;
            }
        }
        let coverage = covered as f64 / reps as f64;
        assert!(
            (0.88..=0.99).contains(&coverage),
            "phi {phi}: HAC 95% coverage {coverage} ({covered}/{reps})"
        );
    }
}

#[test]
fn calibration_risk_moving_block_bounds_are_deterministic() {
    let mut rng = Random::new(44);
    let outcomes = ar1(&mut rng, 400, 0.5);
    let values = independent_values(&mut rng, 400);
    let entries = entries(&values, &outcomes);
    let first = stats::risk_lcbs(&entries, 20, 7, 150, 0.025);
    let second = stats::risk_lcbs(&entries, 20, 7, 150, 0.025);
    assert_eq!(first, second);
    assert!(first.0.is_some(), "rank-IC moving-block LCB present");
    assert!(first.1.is_some(), "ratio moving-block LCB present");
}

#[test]
fn calibration_risk_moving_block_bound_null_false_positive_is_controlled() {
    let reps = 60_usize;
    let horizon = 20_usize;
    let draws = 120_usize;
    let mut rejections = 0_usize;
    for rep in 0..reps {
        let mut rng = Random::new(170_000 + rep as u64);
        let outcomes = ar1(&mut rng, 420, 0.8);
        let values = independent_values(&mut rng, outcomes.len());
        let entries = entries(&values, &outcomes);
        if stats::risk_lcbs(&entries, horizon as i64, 90_000 + rep as u64, draws, 0.025)
            .0
            .is_some_and(|lcb| lcb > 0.0)
        {
            rejections += 1;
        }
    }
    let rate = rejections as f64 / reps as f64;
    assert!(
        rate <= 0.15,
        "risk rank-IC null LCB false-positive rate {rate} ({rejections}/{reps})"
    );
}

#[test]
fn calibration_control_summary_marks_resolution_boundaries() {
    let summary =
        stats::block_sign_flip_summary(10.0, &[1.0], 7, 50, false).expect("control summary");
    assert_eq!(summary.valid_draws, 50);
    assert_eq!(summary.exceedances, 0);
    assert!((summary.minimum_attainable_p - 1.0 / 51.0).abs() < 1e-12);
    assert!(summary.at_resolution_boundary);
    assert_eq!(summary.p, summary.minimum_attainable_p);
}
