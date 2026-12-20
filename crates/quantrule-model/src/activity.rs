//! Anchored historical price activity.
//!
//! This module owns the pure calculation that allocates each completed candle's
//! converted mass to the bin containing its typical price and accumulates that
//! mass over a fixed causal lookback. The price grid does not move with the
//! window. It does not modify the existing rolling `volume_profile` indicator.

use std::collections::BTreeMap;
use std::fmt;

use crate::grid::PriceGrid;
use crate::mass::{MassConversionError, MassScale, convert_optional_volume};

/// One canonical input bar for activity calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActivityInput {
    /// Candle high.
    pub high: f64,
    /// Candle low.
    pub low: f64,
    /// Candle close.
    pub close: f64,
    /// Canonical volume, or `None` when unavailable.
    pub volume: Option<f64>,
    /// Whether the data engine declares the bar complete.
    pub complete: bool,
}

impl ActivityInput {
    /// Adapts a validated canonical candle.
    ///
    /// Canonical candles are complete by the data contract. Their volume may be
    /// absent and is preserved as `None`.
    #[must_use]
    pub fn from_candle(candle: &quantrule_data::Candle) -> Self {
        Self {
            high: candle.high(),
            low: candle.low(),
            close: candle.close(),
            volume: candle.volume(),
            complete: true,
        }
    }
}

/// Why an anchored activity output is unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityUnavailableReason {
    /// The registered lookback is not yet available or a bar is incomplete.
    WindowIncomplete,
    /// One required volume value is missing.
    VolumeUnavailable,
    /// A required volume cannot be represented as positive integer mass.
    VolumeNotConvertible(MassConversionError),
    /// A required typical price is not finite or outside the grid.
    SourcePriceOutOfRange,
    /// Source mass accumulation overflowed.
    MassOverflow,
}

/// One positive source-bin mass record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityRecord {
    /// Signed source grid-bin index.
    pub price_bin_index: i32,
    /// Accumulated integer mass.
    pub mass_units: u128,
}

/// A complete available activity distribution for one bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityDistribution {
    /// First included canonical bar index.
    pub window_start_bar_index: usize,
    /// Last included canonical bar index.
    pub window_end_bar_index: usize,
    /// Total eligible integer activity mass.
    pub total_mass_units: u128,
    /// Sparse source-bin mass, ordered by signed bin index.
    pub records: Vec<ActivityRecord>,
}

/// The activity result for one bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityOutput {
    /// The complete window was evaluated.
    Available(ActivityDistribution),
    /// The complete window could not be evaluated.
    Unavailable(ActivityUnavailableReason),
}

/// A validated anchored activity configuration.
#[derive(Debug, Clone, PartialEq)]
pub struct ActivityConfig {
    lookback: usize,
    grid: PriceGrid,
    mass_scale: MassScale,
}

impl ActivityConfig {
    /// Creates a configuration with a positive lookback.
    ///
    /// # Errors
    ///
    /// Returns [`ActivityConfigError::ZeroLookback`] when `lookback` is zero.
    pub fn new(
        lookback: usize,
        grid: PriceGrid,
        mass_scale: MassScale,
    ) -> Result<Self, ActivityConfigError> {
        if lookback == 0 {
            return Err(ActivityConfigError::ZeroLookback);
        }
        Ok(Self {
            lookback,
            grid,
            mass_scale,
        })
    }

    /// Returns the registered lookback length.
    #[must_use]
    pub fn lookback(&self) -> usize {
        self.lookback
    }

    /// Returns the immutable grid.
    #[must_use]
    pub fn grid(&self) -> &PriceGrid {
        &self.grid
    }

    /// Returns the registered mass scale.
    #[must_use]
    pub fn mass_scale(&self) -> MassScale {
        self.mass_scale
    }

    /// Evaluates one output for every input bar in chronological order.
    ///
    /// A later input bar never changes an earlier result because each window
    /// ends at the output bar.
    #[must_use]
    pub fn compute_series(&self, bars: &[ActivityInput]) -> Vec<ActivityOutput> {
        (0..bars.len())
            .map(|bar| self.compute_bar(bars, bar))
            .collect()
    }

    fn compute_bar(&self, bars: &[ActivityInput], bar: usize) -> ActivityOutput {
        let Some(start) = bar
            .checked_add(1)
            .and_then(|end| end.checked_sub(self.lookback))
        else {
            return ActivityOutput::Unavailable(ActivityUnavailableReason::WindowIncomplete);
        };
        let window = &bars[start..=bar];
        if window.iter().any(|candle| !candle.complete) {
            return ActivityOutput::Unavailable(ActivityUnavailableReason::WindowIncomplete);
        }

        let mut converted = Vec::with_capacity(window.len());
        for candle in window {
            let Some(volume) = candle.volume else {
                return ActivityOutput::Unavailable(ActivityUnavailableReason::VolumeUnavailable);
            };
            let mass = match convert_optional_volume(Some(volume), self.mass_scale) {
                Ok(mass) => mass,
                Err(error) => {
                    return ActivityOutput::Unavailable(
                        ActivityUnavailableReason::VolumeNotConvertible(error),
                    );
                }
            };
            converted.push((candle, mass));
        }

        let mut bins = BTreeMap::<i32, u128>::new();
        let mut total = 0_u128;
        for (candle, mass) in converted {
            let typical = (candle.high + candle.low + candle.close) / 3.0;
            let Ok(bin) = self.grid.bin_index(typical) else {
                return ActivityOutput::Unavailable(
                    ActivityUnavailableReason::SourcePriceOutOfRange,
                );
            };
            total = match total.checked_add(mass) {
                Some(total) => total,
                None => {
                    return ActivityOutput::Unavailable(ActivityUnavailableReason::MassOverflow);
                }
            };
            if mass == 0 {
                continue;
            }
            let entry = bins.entry(bin).or_insert(0);
            *entry = match entry.checked_add(mass) {
                Some(value) => value,
                None => {
                    return ActivityOutput::Unavailable(ActivityUnavailableReason::MassOverflow);
                }
            };
        }

        let records = bins
            .into_iter()
            .map(|(price_bin_index, mass_units)| ActivityRecord {
                price_bin_index,
                mass_units,
            })
            .collect();
        ActivityOutput::Available(ActivityDistribution {
            window_start_bar_index: start,
            window_end_bar_index: bar,
            total_mass_units: total,
            records,
        })
    }
}

/// An anchored activity configuration failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityConfigError {
    /// Lookback must include at least one bar.
    ZeroLookback,
}

impl fmt::Display for ActivityConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("anchored activity lookback must be positive")
    }
}

impl std::error::Error for ActivityConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> PriceGrid {
        PriceGrid::from_quantized(
            0,
            4,
            vec![80.0, 100.0, 120.0, 140.0, 160.0],
            vec![90.0, 110.0, 130.0, 150.0],
        )
        .expect("valid grid")
    }

    fn config(lookback: usize) -> ActivityConfig {
        ActivityConfig::new(lookback, grid(), MassScale::new(1).expect("scale")).expect("config")
    }

    fn candle(h: f64, l: f64, c: f64, v: f64) -> ActivityInput {
        ActivityInput {
            high: h,
            low: l,
            close: c,
            volume: Some(v),
            complete: true,
        }
    }

    fn available(output: &ActivityOutput) -> &ActivityDistribution {
        match output {
            ActivityOutput::Available(value) => value,
            ActivityOutput::Unavailable(reason) => panic!("unexpected unavailable: {reason:?}"),
        }
    }

    #[test]
    fn elpm_activity_construct() {
        let bars = [candle(115.0, 95.0, 110.0, 5.0)];
        let output = config(1).compute_series(&bars);
        let dist = available(&output[0]);
        assert_eq!(dist.total_mass_units, 5);
        assert_eq!(
            dist.records,
            vec![ActivityRecord {
                price_bin_index: 1,
                mass_units: 5
            }]
        );
    }

    #[test]
    fn lookback_accumulates_within_fixed_grid() {
        let bars = [
            candle(115.0, 95.0, 110.0, 2.0),
            candle(125.0, 105.0, 110.0, 3.0),
        ];
        let output = config(2).compute_series(&bars);
        assert!(matches!(
            output[0],
            ActivityOutput::Unavailable(ActivityUnavailableReason::WindowIncomplete)
        ));
        let dist = available(&output[1]);
        assert_eq!(dist.total_mass_units, 5);
        assert_eq!(dist.records.len(), 1);
        assert_eq!(dist.records[0].mass_units, 5);
    }

    #[test]
    fn zero_volume_is_an_available_empty_distribution() {
        let bars = [candle(115.0, 95.0, 110.0, 0.0)];
        let output = config(1).compute_series(&bars);
        let dist = available(&output[0]);
        assert_eq!(dist.total_mass_units, 0);
        assert!(dist.records.is_empty());
    }

    #[test]
    fn missing_volume_is_unavailable_not_zero() {
        let mut bar = candle(115.0, 95.0, 110.0, 1.0);
        bar.volume = None;
        let output = config(1).compute_series(&[bar]);
        assert_eq!(
            output[0],
            ActivityOutput::Unavailable(ActivityUnavailableReason::VolumeUnavailable)
        );
    }

    #[test]
    fn incomplete_window_and_out_of_range_source_are_unavailable() {
        let mut bar = candle(115.0, 95.0, 110.0, 1.0);
        bar.complete = false;
        assert_eq!(
            config(1).compute_series(&[bar])[0],
            ActivityOutput::Unavailable(ActivityUnavailableReason::WindowIncomplete)
        );
        let high = candle(200.0, 190.0, 195.0, 1.0);
        assert_eq!(
            config(1).compute_series(&[high])[0],
            ActivityOutput::Unavailable(ActivityUnavailableReason::SourcePriceOutOfRange)
        );
    }

    #[test]
    fn later_bars_do_not_change_earlier_outputs() {
        let prefix = [
            candle(115.0, 95.0, 110.0, 2.0),
            candle(125.0, 105.0, 110.0, 3.0),
        ];
        let mut extended = prefix.to_vec();
        extended.push(candle(135.0, 115.0, 130.0, 100.0));
        let config = config(2);
        let short = config.compute_series(&prefix);
        let long = config.compute_series(&extended);
        assert_eq!(short[0], long[0]);
        assert_eq!(short[1], long[1]);
    }

    #[test]
    fn output_is_deterministic_and_sorted() {
        let bars = [
            candle(155.0, 125.0, 130.0, 2.0),
            candle(115.0, 95.0, 110.0, 4.0),
        ];
        let config = config(2);
        let first = config.compute_series(&bars);
        let second = config.compute_series(&bars);
        assert_eq!(first, second);
        let dist = available(&first[1]);
        assert!(
            dist.records
                .windows(2)
                .all(|pair| pair[0].price_bin_index < pair[1].price_bin_index)
        );
    }

    #[test]
    fn zero_lookback_is_rejected() {
        assert_eq!(
            ActivityConfig::new(0, grid(), MassScale::new(1).expect("scale")),
            Err(ActivityConfigError::ZeroLookback)
        );
    }
}
