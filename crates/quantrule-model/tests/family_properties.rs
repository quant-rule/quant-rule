//! Deterministic property checks for the price-core reading families.
//!
//! The checks are explicit loops, not a randomized property framework: the
//! model is deterministic, so a fixed sequence of input lengths and shapes
//! exercises the same invariants without a new dependency.

use quantrule_data::Candle;
use quantrule_model::readings::{ExtendedConfig, ExtendedReadings, Readings, ReadingsConfig};

const MOMENTUM_WINDOW: usize = 20;
const MOMENTUM_SLOPE_BARS: usize = 3;
const ASYMMETRY_WINDOW: usize = 20;
const RISK_WINDOW: usize = 20;

fn candles(closes: &[f64]) -> Vec<Candle> {
    closes
        .iter()
        .enumerate()
        .map(|(index, close)| {
            Candle::new(
                index as u64,
                index as i64,
                *close,
                close + 0.5,
                close - 0.5,
                *close,
                Some(10.0),
            )
            .expect("valid property candle")
        })
        .collect()
}

fn closes(length: usize) -> Vec<f64> {
    (0..length)
        .map(|index| {
            let wave = if index % 7 == 0 { -0.4 } else { 0.35 };
            100.0 + index as f64 * 0.05 + wave
        })
        .collect()
}

fn compute(candles: &[Candle]) -> ExtendedReadings {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    ExtendedReadings::compute(candles, &readings, &ExtendedConfig::DEFAULT)
}

fn finite_or_none(value: Option<f64>, label: &str, bar: usize) {
    if let Some(value) = value {
        assert!(value.is_finite(), "{label} bar {bar} is {value}");
    }
}

#[test]
fn every_reading_series_matches_the_input_length() {
    for length in 0..=80 {
        let input = candles(&closes(length));
        let extended = compute(&input);
        for (label, series) in [
            ("roc", &extended.roc),
            ("momentum_atr", &extended.momentum_atr),
            ("momentum_atr_slope", &extended.momentum_atr_slope),
            ("upside_share", &extended.upside_share),
            ("volatility_asymmetry", &extended.volatility_asymmetry),
            ("downside_risk", &extended.downside_risk),
            ("risk_regime", &extended.risk_regime),
        ] {
            assert_eq!(series.len(), length, "{label} length at {length}");
        }
    }
}

#[test]
fn published_values_are_finite_and_unavailable_before_history() {
    let input = candles(&closes(120));
    let extended = compute(&input);
    for bar in 0..input.len() {
        for (label, series) in [
            ("roc", &extended.roc),
            ("momentum_atr", &extended.momentum_atr),
            ("momentum_atr_slope", &extended.momentum_atr_slope),
            ("upside_share", &extended.upside_share),
            ("volatility_asymmetry", &extended.volatility_asymmetry),
            ("downside_risk", &extended.downside_risk),
            ("risk_regime", &extended.risk_regime),
        ] {
            finite_or_none(series.get(bar), label, bar);
        }
        if bar < MOMENTUM_WINDOW {
            assert!(extended.roc.get(bar).is_none(), "roc bar {bar}");
        }
        if bar < MOMENTUM_WINDOW + MOMENTUM_SLOPE_BARS {
            assert!(
                extended.momentum_atr_slope.get(bar).is_none(),
                "slope bar {bar}"
            );
        }
        if bar < ASYMMETRY_WINDOW {
            assert!(
                extended.upside_share.get(bar).is_none(),
                "upside share bar {bar}"
            );
        }
        if bar < RISK_WINDOW {
            assert!(
                extended.downside_risk.get(bar).is_none(),
                "downside risk bar {bar}"
            );
        }
        if let Some(share) = extended.upside_share.get(bar) {
            assert!((0.0..=1.0).contains(&share), "share bar {bar}: {share}");
        }
        if let Some(value) = extended.downside_risk.get(bar) {
            assert!(value >= 0.0, "downside risk bar {bar}: {value}");
        }
        if let Some(regime) = extended.risk_regime.get(bar) {
            assert!(
                (1.0..=3.0).contains(&regime),
                "risk regime bar {bar}: {regime}"
            );
        }
    }
}

#[test]
fn appending_bars_does_not_change_a_past_value() {
    let base = candles(&closes(90));
    let full = compute(&base);
    for cutoff in [0, 1, 5, 20, 40, 70, 90] {
        let prefix = compute(&base[..cutoff]);
        for bar in 0..cutoff {
            assert_eq!(
                prefix.roc.get(bar),
                full.roc.get(bar),
                "roc changed at {bar}/{cutoff}"
            );
            assert_eq!(
                prefix.momentum_atr.get(bar),
                full.momentum_atr.get(bar),
                "momentum changed at {bar}/{cutoff}"
            );
            assert_eq!(
                prefix.momentum_atr_slope.get(bar),
                full.momentum_atr_slope.get(bar),
                "slope changed at {bar}/{cutoff}"
            );
            assert_eq!(
                prefix.upside_share.get(bar),
                full.upside_share.get(bar),
                "share changed at {bar}/{cutoff}"
            );
            assert_eq!(
                prefix.downside_risk.get(bar),
                full.downside_risk.get(bar),
                "risk changed at {bar}/{cutoff}"
            );
            assert_eq!(
                prefix.risk_regime.get(bar),
                full.risk_regime.get(bar),
                "regime changed at {bar}/{cutoff}"
            );
        }
    }
}

#[test]
fn repeated_computation_is_identical() {
    let input = candles(&closes(100));
    assert_eq!(compute(&input), compute(&input));
}
