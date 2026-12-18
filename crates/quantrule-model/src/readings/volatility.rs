//! Realized-movement asymmetry.
//!
//! The reading is the share of the absolute close-to-close movement over the
//! window that was upward: `sum(max(0, Δclose)) / sum(|Δclose|)`. It is a
//! descriptive volatility-shape measurement, not a direction. A flat window
//! publishes `None` rather than a fabricated 0.5.
//!
//! The module is pure and causal: the window ends at the current closed bar and
//! no later candle is read.

use quantrule_data::Candle;

use super::ReadingSeries;

/// The default asymmetry window in bars.
pub const WINDOW: usize = 20;
/// The default high upside-share threshold.
pub const UPPER: f64 = 0.65;
/// The default low upside-share threshold.
pub const LOWER: f64 = 0.35;

/// The realized-movement asymmetry readings for one series.
#[derive(Debug, Clone, PartialEq)]
pub struct VolatilityAsymmetrySeries {
    /// `sum(up movement) / sum(absolute movement)` over the window.
    pub upside_share: ReadingSeries,
    /// `upside_share - 0.5`.
    pub volatility_asymmetry: ReadingSeries,
}

impl VolatilityAsymmetrySeries {
    /// An all-null asymmetry batch of the given length.
    #[must_use]
    pub fn empty(len: usize) -> Self {
        let series = || ReadingSeries::new(vec![None; len]);
        Self {
            upside_share: series(),
            volatility_asymmetry: series(),
        }
    }
}

/// Computes the asymmetry readings over the candles.
///
/// The output length always equals the candle count. The reading is available
/// after `WINDOW` close-to-close changes, so the first available bar is
/// `WINDOW`.
#[must_use]
pub fn volatility_asymmetry(candles: &[Candle]) -> VolatilityAsymmetrySeries {
    let len = candles.len();
    let mut upside_share = vec![None; len];
    let mut asymmetry = vec![None; len];
    for bar in WINDOW..len {
        let mut upside = 0.0;
        let mut absolute = 0.0;
        for index in (bar + 1 - WINDOW)..=bar {
            let change = candles[index].close() - candles[index - 1].close();
            if change > 0.0 {
                upside += change;
            }
            absolute += change.abs();
        }
        if absolute > 0.0 {
            let share = upside / absolute;
            upside_share[bar] = Some(share);
            asymmetry[bar] = Some(share - 0.5);
        }
    }
    VolatilityAsymmetrySeries {
        upside_share: ReadingSeries::new(upside_share),
        volatility_asymmetry: ReadingSeries::new(asymmetry),
    }
}

#[cfg(test)]
mod tests {
    use super::{UPPER, WINDOW, volatility_asymmetry};
    use crate::readings::test_support::candles_from_closes;

    fn closes(values: &[f64]) -> Vec<quantrule_data::Candle> {
        candles_from_closes(values)
    }

    #[test]
    fn a_rising_series_has_a_full_upside_share() {
        let candles = closes(&(1..=80).map(|value| value as f64).collect::<Vec<_>>());
        let series = volatility_asymmetry(&candles);
        let share = series.upside_share.get(40).expect("share");
        assert!((share - 1.0).abs() < 1e-12);
        assert!((series.volatility_asymmetry.get(40).expect("asymmetry") - 0.5).abs() < 1e-12);
    }

    #[test]
    fn a_falling_series_has_no_upside_share() {
        let candles = closes(&(1..=80).rev().map(|value| value as f64).collect::<Vec<_>>());
        let series = volatility_asymmetry(&candles);
        let share = series.upside_share.get(40).expect("share");
        assert!(share.abs() < 1e-12);
        assert!((series.volatility_asymmetry.get(40).expect("asymmetry") + 0.5).abs() < 1e-12);
    }

    #[test]
    fn a_flat_window_publishes_none() {
        let candles = closes(&[10.0; 80]);
        let series = volatility_asymmetry(&candles);
        assert!(series.upside_share.get(40).is_none());
        assert!(series.volatility_asymmetry.get(40).is_none());
    }

    #[test]
    fn the_reading_is_unavailable_before_the_window() {
        let candles = closes(&(1..=80).map(|value| value as f64).collect::<Vec<_>>());
        let series = volatility_asymmetry(&candles);
        for bar in 0..WINDOW {
            assert!(series.upside_share.get(bar).is_none(), "bar {bar}");
        }
        assert!(series.upside_share.get(WINDOW).is_some());
    }

    #[test]
    fn the_thresholds_are_ordered() {
        const { assert!(super::LOWER < 0.5) };
        const { assert!(UPPER > 0.5) };
    }

    #[test]
    fn the_reading_is_causal_and_deterministic() {
        let base = closes(&(1..=80).map(|value| value as f64).collect::<Vec<_>>());
        let first = volatility_asymmetry(&base);
        let second = volatility_asymmetry(&base);
        assert_eq!(first, second);

        let mut extended = base.clone();
        extended.push(base[base.len() - 1]);
        let with_future = volatility_asymmetry(&extended);
        for bar in 0..base.len() {
            assert_eq!(
                first.upside_share.get(bar),
                with_future.upside_share.get(bar),
                "bar {bar}"
            );
        }
    }

    #[test]
    fn edge_cases_are_safe() {
        let empty = volatility_asymmetry(&[]);
        assert!(empty.upside_share.is_empty());
        let one = volatility_asymmetry(&closes(&[1.0]));
        assert_eq!(one.upside_share.len(), 1);
        assert!(one.upside_share.get(0).is_none());
        let short = volatility_asymmetry(&closes(&[1.0, 2.0, 3.0]));
        assert!(short.upside_share.values().iter().all(Option::is_none));
    }
}
