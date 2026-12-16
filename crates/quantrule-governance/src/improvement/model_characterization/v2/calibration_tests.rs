use crate::research::random::Random;

use super::inference::{SeriesSet, StratumSeries};
use super::protocol::StratumKey;

fn normal(rng: &mut Random) -> f64 {
    let mut sum = 0.0;
    for _ in 0..12 {
        sum += rng.random();
    }
    sum - 6.0
}

fn ar1(rng: &mut Random, count: usize, phi: f64) -> Vec<f64> {
    let mut value = 0.0;
    for _ in 0..50 {
        value = phi * value + normal(rng);
    }
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        value = phi * value + normal(rng);
        values.push(value);
    }
    values
}

fn reading_series(outcomes: &[f64], labels: &[u8]) -> SeriesSet {
    let n0 = labels.iter().filter(|label| **label == 0).count() as f64;
    let n4 = labels.iter().filter(|label| **label == 4).count() as f64;
    let mean0 = outcomes
        .iter()
        .zip(labels)
        .filter(|(_, label)| **label == 0)
        .map(|(value, _)| *value)
        .sum::<f64>()
        / n0;
    let mean4 = outcomes
        .iter()
        .zip(labels)
        .filter(|(_, label)| **label == 4)
        .map(|(value, _)| *value)
        .sum::<f64>()
        / n4;
    let values = outcomes
        .iter()
        .zip(labels)
        .map(|(value, label)| {
            if *label == 0 {
                -(value - mean0) / n0
            } else {
                (value - mean4) / n4
            }
        })
        .collect::<Vec<_>>();
    SeriesSet {
        effect: mean4 - mean0,
        series: vec![StratumSeries {
            stratum: StratumKey {
                instrument: "SIM".to_owned(),
                year: 2023,
                timeframe_secs: 3600,
            },
            timeframe_secs: 3600,
            origin_timestamp: 0,
            values,
            observation_times: outcomes.len(),
        }],
    }
}

fn iid_labels(rng: &mut Random, count: usize) -> Vec<u8> {
    (0..count)
        .map(|_| if rng.randbelow(2) == 0 { 0 } else { 4 })
        .collect()
}

fn block_labels(count: usize, block_len: usize) -> Vec<u8> {
    (0..count)
        .map(|index| {
            if (index / block_len).is_multiple_of(2) {
                0
            } else {
                4
            }
        })
        .collect()
}

#[test]
fn calibration_null_rejection_is_controlled() {
    let reps = 300;
    let draws = 2_000;
    let alpha = 0.05;
    let mut rejections_iid = 0;
    let mut rejections_block = 0;
    for rep in 0..reps {
        let mut rng = Random::new(10_000 + rep as u64);
        let outcomes = ar1(&mut rng, 2000, 0.6);
        let labels = iid_labels(&mut rng, 2000);
        let series = reading_series(&outcomes, &labels);
        if series
            .randomization_p(40, draws, 20_000 + rep as u64)
            .is_some_and(|p| p <= alpha)
        {
            rejections_iid += 1;
        }
        let labels = block_labels(2000, 20);
        let series = reading_series(&outcomes, &labels);
        if series
            .randomization_p(40, draws, 20_000 + rep as u64)
            .is_some_and(|p| p <= alpha)
        {
            rejections_block += 1;
        }
    }
    eprintln!("null rejections: iid={rejections_iid}/{reps}, block={rejections_block}/{reps}");
    let expected = (alpha * reps as f64).round() as usize;
    let tolerance = 10;
    assert!(rejections_iid <= expected + tolerance);
    assert!(rejections_iid + tolerance >= expected);
    assert!(rejections_block <= expected + tolerance);
    assert!(rejections_block + tolerance >= expected);
}

#[test]
fn calibration_hac_and_bootstrap_cover_true_effect() {
    let reps = 300;
    let draws = 1_000;
    let mut hac_cover = 0;
    let mut boot_cover = 0;
    for rep in 0..reps {
        let mut rng = Random::new(30_000 + rep as u64);
        let noise = ar1(&mut rng, 2000, 0.5);
        let labels = block_labels(2000, 20);
        let outcomes = noise
            .iter()
            .zip(&labels)
            .map(|(value, label)| *value + if *label == 4 { 0.5 } else { 0.0 })
            .collect::<Vec<_>>();
        let series = reading_series(&outcomes, &labels);
        let hac = series.hac_lcb(40, 1.645).expect("hac");
        if hac <= 0.5 {
            hac_cover += 1;
        }
        let boot = series
            .moving_block_lcb(40, draws, 40_000 + rep as u64, 0.10)
            .expect("boot");
        if boot <= 0.5 {
            boot_cover += 1;
        }
    }
    let hac_rate = hac_cover as f64 / reps as f64;
    let boot_rate = boot_cover as f64 / reps as f64;
    eprintln!("coverage: hac={hac_rate:.3}, bootstrap={boot_rate:.3}");
    assert!((0.92..=0.98).contains(&hac_rate), "hac {hac_rate}");
    assert!((0.92..=0.98).contains(&boot_rate), "boot {boot_rate}");
}
