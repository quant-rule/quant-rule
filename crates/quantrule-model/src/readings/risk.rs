//! Downside risk in ATR units.
//!
//! The reading is the mean of the adverse close-to-close moves over the window,
//! divided by the current ATR:
//!
//! ```text
//! downside_risk = mean(max(0, close[t-1] - close[t])) / atr[t]
//! ```
//!
//! It describes price-path risk, not account risk. A missing ATR publishes
//! `None`; a flat window measures zero and publishes `Some(0.0)`. The reading
//! is causal: the window ends at the current closed bar.
//!
//! This module computes no event. The risk event detectors live in
//! `events::extended::families` and read the series published here.

use quantrule_data::Candle;

use super::{ReadingSeries, Readings};

/// The default downside-risk window in bars.
pub const WINDOW: usize = 20;
/// The default expansion threshold in ATR units.
pub const EXPANSION_ATR: f64 = 1.0;
/// The default contraction threshold in ATR units.
pub const CONTRACTION_ATR: f64 = 0.5;

/// Code 1: low downside risk.
pub const LOW_REGIME: u8 = 1;
/// Code 2: normal downside risk.
pub const NORMAL_REGIME: u8 = 2;
/// Code 3: high downside risk.
pub const HIGH_REGIME: u8 = 3;

/// The downside-risk readings for one series.
#[derive(Debug, Clone, PartialEq)]
pub struct RiskSeries {
    /// `mean(max(0, -Δclose)) / atr`.
    pub downside_risk: ReadingSeries,
    /// 1 low, 2 normal, 3 high.
    pub risk_regime: ReadingSeries,
}

impl RiskSeries {
    /// An all-null risk batch of the given length.
    #[must_use]
    pub fn empty(len: usize) -> Self {
        let series = || ReadingSeries::new(vec![None; len]);
        Self {
            downside_risk: series(),
            risk_regime: series(),
        }
    }
}

/// Computes the downside-risk readings over the candles.
///
/// The output length always equals the candle count. The reading is available
/// after `WINDOW` close-to-close changes and an available, positive ATR.
#[must_use]
pub fn downside_risk(candles: &[Candle], readings: &Readings) -> RiskSeries {
    let len = candles.len();
    let mut risk = vec![None; len];
    let mut regime = vec![None; len];
    for bar in WINDOW..len {
        let Some(atr) = readings.atr14.get(bar).filter(|atr| *atr > 0.0) else {
            continue;
        };
        let mut downside = 0.0;
        for index in (bar + 1 - WINDOW)..=bar {
            let change = candles[index - 1].close() - candles[index].close();
            if change > 0.0 {
                downside += change;
            }
        }
        let value = (downside / WINDOW as f64) / atr;
        risk[bar] = Some(value);
        regime[bar] = Some(if value <= CONTRACTION_ATR {
            f64::from(LOW_REGIME)
        } else if value >= EXPANSION_ATR {
            f64::from(HIGH_REGIME)
        } else {
            f64::from(NORMAL_REGIME)
        });
    }
    RiskSeries {
        downside_risk: ReadingSeries::new(risk),
        risk_regime: ReadingSeries::new(regime),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CONTRACTION_ATR, EXPANSION_ATR, HIGH_REGIME, LOW_REGIME, NORMAL_REGIME, WINDOW,
        downside_risk,
    };
    use crate::readings::{Readings, test_support::candles_from_closes};

    fn rising() -> Vec<quantrule_data::Candle> {
        candles_from_closes(&(1..=80).map(|value| value as f64).collect::<Vec<_>>())
    }

    fn falling() -> Vec<quantrule_data::Candle> {
        candles_from_closes(&(1..=80).rev().map(|value| value as f64).collect::<Vec<_>>())
    }

    #[test]
    fn a_rising_series_has_zero_downside_risk() {
        let candles = rising();
        let readings = Readings::compute(&candles);
        let series = downside_risk(&candles, &readings);
        assert_eq!(series.downside_risk.get(40), Some(0.0));
        assert_eq!(series.risk_regime.get(40), Some(f64::from(LOW_REGIME)));
    }

    #[test]
    fn a_falling_series_has_positive_downside_risk() {
        let candles = falling();
        let readings = Readings::compute(&candles);
        let series = downside_risk(&candles, &readings);
        assert!(series.downside_risk.get(40).expect("risk") > 0.0);
        assert!(series.risk_regime.get(40).is_some());
    }

    #[test]
    fn a_flat_series_measures_zero() {
        let candles = candles_from_closes(&[10.0; 80]);
        let mut readings = Readings::compute(&candles);
        readings.atr14 = crate::readings::ReadingSeries::new(vec![Some(1.0); candles.len()]);
        let series = downside_risk(&candles, &readings);
        assert_eq!(series.downside_risk.get(40), Some(0.0));
        assert_eq!(series.risk_regime.get(40), Some(f64::from(LOW_REGIME)));
    }

    #[test]
    fn a_missing_or_zero_atr_publishes_none() {
        let candles = falling();
        let mut readings = Readings::compute(&candles);
        readings.atr14 = crate::readings::ReadingSeries::new(vec![Some(0.0); candles.len()]);
        let series = downside_risk(&candles, &readings);
        assert!(series.downside_risk.get(40).is_none());
        assert!(series.risk_regime.get(40).is_none());
    }

    #[test]
    fn the_regime_boundaries_are_exact() {
        assert_eq!(CONTRACTION_ATR, 0.5);
        assert_eq!(EXPANSION_ATR, 1.0);
        const { assert!(CONTRACTION_ATR < EXPANSION_ATR) };
        assert_eq!((LOW_REGIME, NORMAL_REGIME, HIGH_REGIME), (1, 2, 3));
    }

    #[test]
    fn the_reading_is_unavailable_before_the_window() {
        let candles = rising();
        let readings = Readings::compute(&candles);
        let series = downside_risk(&candles, &readings);
        for bar in 0..WINDOW {
            assert!(series.downside_risk.get(bar).is_none(), "bar {bar}");
        }
        assert!(series.downside_risk.get(WINDOW).is_some());
    }

    #[test]
    fn the_reading_is_causal_and_deterministic() {
        let base = falling();
        let readings = Readings::compute(&base);
        let first = downside_risk(&base, &readings);
        let second = downside_risk(&base, &readings);
        assert_eq!(first, second);

        let mut extended = base.clone();
        extended.push(base[base.len() - 1]);
        let extended_readings = Readings::compute(&extended);
        let with_future = downside_risk(&extended, &extended_readings);
        for bar in 0..base.len() {
            assert_eq!(
                first.downside_risk.get(bar),
                with_future.downside_risk.get(bar),
                "bar {bar}"
            );
            assert_eq!(
                first.risk_regime.get(bar),
                with_future.risk_regime.get(bar),
                "regime {bar}"
            );
        }
    }

    #[test]
    fn edge_cases_are_safe() {
        let empty = downside_risk(&[], &Readings::compute(&[]));
        assert!(empty.downside_risk.is_empty());
        let one = downside_risk(
            &candles_from_closes(&[1.0]),
            &Readings::compute(&candles_from_closes(&[1.0])),
        );
        assert_eq!(one.downside_risk.len(), 1);
        assert!(one.downside_risk.get(0).is_none());
    }
}
