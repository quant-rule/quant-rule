//! Estimated Liquidation Pressure Model core transformation.
//!
//! This module maps a causal source-activity histogram through registered
//! hypothetical leverage scenarios. Destination prices and bins are prepared
//! once from the immutable price grid; a per-bar calculation only aggregates
//! already-converted integer mass. It has no I/O, clock, strategy, or reporting
//! dependency.

use std::fmt;

use crate::activity::{ActivityConfig, ActivityInput, ActivityOutput, ActivityUnavailableReason};
use crate::grid::PriceGrid;

/// The registered hypothetical leverage scenarios.
pub const LEVERAGE_SCENARIOS: [u32; 5] = [5, 10, 20, 50, 100];
/// Number of modeled directions.
pub const SIDE_COUNT: usize = 2;
/// Number of registered leverage scenarios.
pub const SCENARIO_COUNT: usize = 5;
/// Number of mutually exclusive distance bands.
pub const BAND_COUNT: usize = 7;
/// Number of fixed distance-band readings per bar.
pub const READING_COUNT: usize = SIDE_COUNT * SCENARIO_COUNT * BAND_COUNT;
/// Number of out-of-range accounting fields per bar.
pub const OUT_OF_RANGE_COUNT: usize = SIDE_COUNT * SCENARIO_COUNT;

/// Direction of a hypothetical liquidation transformation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// Downside long-liquidation scenario.
    Long,
    /// Upside short-liquidation scenario.
    Short,
}

impl Side {
    /// Returns the zero-based array index.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Long => 0,
            Self::Short => 1,
        }
    }
}

/// A transformed destination price and its optional in-grid bin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScenarioDestination {
    /// Quantized transformed destination price used for distance and range.
    pub destination_price: f64,
    /// In-grid bin index, or `None` when the destination is outside the grid.
    pub destination_bin: Option<i32>,
}

/// Precomputed destination mapping for one leverage across both sides.
#[derive(Debug, Clone, PartialEq)]
pub struct LeverageScenario {
    /// The leverage multiplier.
    pub leverage: u32,
    /// Destination for each source bin storage position, for longs.
    pub long: Vec<ScenarioDestination>,
    /// Destination for each source bin storage position, for shorts.
    pub short: Vec<ScenarioDestination>,
}

/// One source-bin mass contribution to a bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceMass {
    /// Signed source grid-bin index.
    pub price_bin_index: i32,
    /// Converted integer activity mass.
    pub mass_units: u128,
}

/// Whether every transformed destination was represented in the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistributionCoverage {
    /// All transformed mass is in-grid.
    Complete,
    /// Some transformed mass is outside the finite destination grid.
    Partial,
}

impl DistributionCoverage {
    /// Returns the stable numeric code: 1 complete, 2 partial.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Complete => 1,
            Self::Partial => 2,
        }
    }
}

/// One in-grid destination pressure record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PressureRecord {
    /// Modeled side.
    pub side: Side,
    /// Zero-based leverage scenario index.
    pub scenario_index: usize,
    /// Signed destination bin index.
    pub price_bin_index: i32,
    /// In-grid integer pressure mass.
    pub mass_units: u128,
}

/// The pressure result for one available bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElpmBar {
    /// Fixed distance-band readings in side, scenario, band order.
    pub readings: [u128; READING_COUNT],
    /// Out-of-range accounting in side, scenario order.
    pub out_of_range: [u128; OUT_OF_RANGE_COUNT],
    /// Sparse in-grid distribution in canonical order.
    pub distribution: Vec<PressureRecord>,
    /// In-grid destination coverage.
    pub coverage: DistributionCoverage,
}

impl ElpmBar {
    /// Returns the reading index for one side, scenario, and band.
    #[must_use]
    pub const fn reading_index(side: Side, scenario_index: usize, band_index: usize) -> usize {
        (side.index() * SCENARIO_COUNT + scenario_index) * BAND_COUNT + band_index
    }

    /// Returns the accounting index for one side and scenario.
    #[must_use]
    pub const fn accounting_index(side: Side, scenario_index: usize) -> usize {
        side.index() * SCENARIO_COUNT + scenario_index
    }
}

/// A model-core construction or calculation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElpmError {
    /// The scenario list does not contain the five registered scenarios in order.
    InvalidScenarioSet,
    /// A source bin does not belong to the grid or the source list is unordered.
    InvalidSource,
    /// A transformed destination price is not finite or positive.
    InvalidDestinationPrice,
    /// A close used as the distance denominator is not finite and positive.
    InvalidReferenceClose,
    /// Integer mass accumulation overflowed.
    MassOverflow,
    /// A final conservation check failed.
    ConservationMismatch,
}

impl fmt::Display for ElpmError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidScenarioSet => "leverage scenario set is invalid",
            Self::InvalidSource => "source activity is invalid",
            Self::InvalidDestinationPrice => "transformed destination price is invalid",
            Self::InvalidReferenceClose => "reference close is invalid",
            Self::MassOverflow => "pressure mass accumulation overflowed",
            Self::ConservationMismatch => "pressure mass conservation failed",
        })
    }
}

impl std::error::Error for ElpmError {}

/// A validated ELPM configuration with precomputed leverage destinations.
#[derive(Debug, Clone, PartialEq)]
pub struct ElpmConfig {
    grid: PriceGrid,
    scenarios: Vec<LeverageScenario>,
}

impl ElpmConfig {
    /// Builds the five destination mappings from a grid and price quantizer.
    ///
    /// The quantizer is invoked only while preparing this configuration; the
    /// per-bar calculation compares and aggregates the stored results.
    ///
    /// # Errors
    ///
    /// Returns [`ElpmError::InvalidDestinationPrice`] when a quantized
    /// destination price is not finite and positive.
    pub fn build<F>(grid: PriceGrid, quantize: F) -> Result<Self, ElpmError>
    where
        F: Fn(f64) -> Result<f64, ElpmError>,
    {
        let mut scenarios = Vec::with_capacity(SCENARIO_COUNT);
        for leverage in LEVERAGE_SCENARIOS {
            let factor = 1.0 / f64::from(leverage);
            let mut long = Vec::with_capacity(grid.bin_count());
            let mut short = Vec::with_capacity(grid.bin_count());
            for position in 0..grid.bin_count() {
                let k = grid
                    .bin_index_at(position)
                    .ok_or(ElpmError::InvalidSource)?;
                let representative = grid.representative(k).ok_or(ElpmError::InvalidSource)?;
                long.push(destination(
                    &grid,
                    quantize(representative * (1.0 - factor))?,
                )?);
                short.push(destination(
                    &grid,
                    quantize(representative * (1.0 + factor))?,
                )?);
            }
            scenarios.push(LeverageScenario {
                leverage,
                long,
                short,
            });
        }
        Ok(Self { grid, scenarios })
    }

    /// Returns the registered price grid.
    #[must_use]
    pub fn grid(&self) -> &PriceGrid {
        &self.grid
    }

    /// Returns the five scenario mappings in registered leverage order.
    #[must_use]
    pub fn scenarios(&self) -> &[LeverageScenario] {
        &self.scenarios
    }

    /// Applies all five scenarios to one causal source histogram.
    ///
    /// `source` must be ordered by ascending signed bin index and must contain
    /// only bins from this configuration's grid.
    ///
    /// # Errors
    ///
    /// Returns an [`ElpmError`] for invalid source order or bins, invalid
    /// close, overflow, or a failed conservation check.
    pub fn pressure_bar(
        &self,
        reference_close: f64,
        source: &[SourceMass],
    ) -> Result<ElpmBar, ElpmError> {
        if !reference_close.is_finite() || reference_close <= 0.0 {
            return Err(ElpmError::InvalidReferenceClose);
        }
        validate_source(&self.grid, source)?;

        let total = source.iter().try_fold(0_u128, |sum, item| {
            sum.checked_add(item.mass_units)
                .ok_or(ElpmError::MassOverflow)
        })?;
        let mut bar = ElpmBar {
            readings: [0; READING_COUNT],
            out_of_range: [0; OUT_OF_RANGE_COUNT],
            distribution: Vec::new(),
            coverage: DistributionCoverage::Complete,
        };

        for side in [Side::Long, Side::Short] {
            for (scenario_index, scenario) in self.scenarios.iter().enumerate() {
                let mappings = match side {
                    Side::Long => &scenario.long,
                    Side::Short => &scenario.short,
                };
                let accounting_index = ElpmBar::accounting_index(side, scenario_index);
                let mut bins = std::collections::BTreeMap::<i32, u128>::new();
                for item in source {
                    if item.mass_units == 0 {
                        continue;
                    }
                    let position = self
                        .grid
                        .storage_position(item.price_bin_index)
                        .ok_or(ElpmError::InvalidSource)?;
                    let destination = mappings.get(position).ok_or(ElpmError::InvalidSource)?;
                    let distance = match side {
                        Side::Long => {
                            (reference_close - destination.destination_price) / reference_close
                        }
                        Side::Short => {
                            (destination.destination_price - reference_close) / reference_close
                        }
                    };
                    let band = distance_band(distance).ok_or(ElpmError::InvalidDestinationPrice)?;
                    let index = ElpmBar::reading_index(side, scenario_index, band);
                    bar.readings[index] = bar.readings[index]
                        .checked_add(item.mass_units)
                        .ok_or(ElpmError::MassOverflow)?;
                    if let Some(bin) = destination.destination_bin {
                        let mass = bins.entry(bin).or_insert(0);
                        *mass = mass
                            .checked_add(item.mass_units)
                            .ok_or(ElpmError::MassOverflow)?;
                    } else {
                        bar.out_of_range[accounting_index] = bar.out_of_range[accounting_index]
                            .checked_add(item.mass_units)
                            .ok_or(ElpmError::MassOverflow)?;
                    }
                }

                let in_grid = bins.values().try_fold(0_u128, |sum, mass| {
                    sum.checked_add(*mass).ok_or(ElpmError::MassOverflow)
                })?;
                let accounted = in_grid
                    .checked_add(bar.out_of_range[accounting_index])
                    .ok_or(ElpmError::MassOverflow)?;
                let read = (0..BAND_COUNT).try_fold(0_u128, |sum, band| {
                    sum.checked_add(
                        bar.readings[ElpmBar::reading_index(side, scenario_index, band)],
                    )
                    .ok_or(ElpmError::MassOverflow)
                })?;
                if accounted != total || read != total {
                    return Err(ElpmError::ConservationMismatch);
                }
                if bar.out_of_range[accounting_index] > 0 {
                    bar.coverage = DistributionCoverage::Partial;
                }
                for (price_bin_index, mass_units) in bins {
                    bar.distribution.push(PressureRecord {
                        side,
                        scenario_index,
                        price_bin_index,
                        mass_units,
                    });
                }
            }
        }
        Ok(bar)
    }
}

/// Why a per-bar ELPM result could not be evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElpmUnavailableReason {
    /// The registered source window is incomplete.
    WindowIncomplete,
    /// A required volume is missing.
    VolumeUnavailable,
    /// A required volume cannot be converted to positive integer mass.
    VolumeNotConvertible,
    /// A required source typical price is outside the finite grid.
    SourcePriceOutOfRange,
    /// Source or transformed mass accumulation overflowed.
    MassOverflow,
    /// The reference close or transformed destination price is invalid.
    InvalidPressure,
    /// A conservation check failed.
    ConservationMismatch,
}

impl ElpmUnavailableReason {
    /// Returns the stable numeric unavailable-reason code.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::WindowIncomplete => 1,
            Self::VolumeUnavailable => 2,
            Self::VolumeNotConvertible => 3,
            Self::SourcePriceOutOfRange => 4,
            Self::MassOverflow => 5,
            Self::InvalidPressure => 6,
            Self::ConservationMismatch => 7,
        }
    }
}

/// One available per-bar ELPM result.
#[derive(Debug, Clone, PartialEq)]
pub struct ElpmBarResult {
    /// First canonical bar in the source window.
    pub window_start_bar_index: usize,
    /// Last canonical bar in the source window.
    pub window_end_bar_index: usize,
    /// Completed reference close used for distance bands.
    pub reference_close: f64,
    /// Fixed readings, accounting, coverage, and sparse distribution.
    pub pressure: ElpmBar,
}

/// One per-bar ELPM output with explicit availability.
#[derive(Debug, Clone, PartialEq)]
pub enum ElpmBarOutput {
    /// The complete source window was evaluated.
    Available(Box<ElpmBarResult>),
    /// The bar has null readings and no distribution.
    Unavailable(ElpmUnavailableReason),
}

/// A validated source-activity and pressure configuration over one grid.
#[derive(Debug, Clone, PartialEq)]
pub struct ElpmSeriesConfig {
    activity: ActivityConfig,
    pressure: ElpmConfig,
}

impl ElpmSeriesConfig {
    /// Creates a series configuration when both stages share one price grid.
    ///
    /// # Errors
    ///
    /// Returns [`ElpmSeriesConfigError::GridMismatch`] when the activity and
    /// pressure configurations refer to different grids.
    pub fn new(
        activity: ActivityConfig,
        pressure: ElpmConfig,
    ) -> Result<Self, ElpmSeriesConfigError> {
        if activity.grid() != pressure.grid() {
            return Err(ElpmSeriesConfigError::GridMismatch);
        }
        Ok(Self { activity, pressure })
    }

    /// Returns the anchored activity configuration.
    #[must_use]
    pub fn activity(&self) -> &ActivityConfig {
        &self.activity
    }

    /// Returns the pressure configuration.
    #[must_use]
    pub fn pressure(&self) -> &ElpmConfig {
        &self.pressure
    }

    /// Computes the complete model output series.
    ///
    /// An unavailable source window is never shortened and produces no partial
    /// pressure result. A later bar cannot change an earlier output because both
    /// the source window and reference close end at that bar.
    #[must_use]
    pub fn compute_series(&self, bars: &[ActivityInput]) -> Vec<ElpmBarOutput> {
        let activity = self.activity.compute_series(bars);
        self.compute_with_activity(bars, &activity)
    }

    /// Computes the complete model output series from a precomputed activity
    /// series, so the published activity indicator and pressure reading share
    /// one accumulation.
    ///
    /// A length mismatch fails closed as unavailable rather than indexing
    /// outside either slice.
    #[must_use]
    pub fn compute_with_activity(
        &self,
        bars: &[ActivityInput],
        activity: &[ActivityOutput],
    ) -> Vec<ElpmBarOutput> {
        if bars.len() != activity.len() {
            return (0..bars.len())
                .map(|_| ElpmBarOutput::Unavailable(ElpmUnavailableReason::InvalidPressure))
                .collect();
        }
        bars.iter()
            .zip(activity)
            .map(|(bar, source)| match source {
                ActivityOutput::Unavailable(reason) => {
                    ElpmBarOutput::Unavailable(map_activity_reason(*reason))
                }
                ActivityOutput::Available(distribution) => {
                    let close = bar.close;
                    let source: Vec<SourceMass> = distribution
                        .records
                        .iter()
                        .map(|record| SourceMass {
                            price_bin_index: record.price_bin_index,
                            mass_units: record.mass_units,
                        })
                        .collect();
                    match self.pressure.pressure_bar(close, &source) {
                        Ok(pressure) => ElpmBarOutput::Available(Box::new(ElpmBarResult {
                            window_start_bar_index: distribution.window_start_bar_index,
                            window_end_bar_index: distribution.window_end_bar_index,
                            reference_close: close,
                            pressure,
                        })),
                        Err(error) => ElpmBarOutput::Unavailable(map_pressure_error(error)),
                    }
                }
            })
            .collect()
    }
}

/// A series configuration failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElpmSeriesConfigError {
    /// Activity and pressure must share the exact immutable grid.
    GridMismatch,
}

impl fmt::Display for ElpmSeriesConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("activity and pressure configurations use different grids")
    }
}

impl std::error::Error for ElpmSeriesConfigError {}

fn map_activity_reason(reason: ActivityUnavailableReason) -> ElpmUnavailableReason {
    match reason {
        ActivityUnavailableReason::WindowIncomplete => ElpmUnavailableReason::WindowIncomplete,
        ActivityUnavailableReason::VolumeUnavailable => ElpmUnavailableReason::VolumeUnavailable,
        ActivityUnavailableReason::VolumeNotConvertible(_) => {
            ElpmUnavailableReason::VolumeNotConvertible
        }
        ActivityUnavailableReason::SourcePriceOutOfRange => {
            ElpmUnavailableReason::SourcePriceOutOfRange
        }
        ActivityUnavailableReason::MassOverflow => ElpmUnavailableReason::MassOverflow,
    }
}

fn map_pressure_error(error: ElpmError) -> ElpmUnavailableReason {
    match error {
        ElpmError::InvalidDestinationPrice
        | ElpmError::InvalidReferenceClose
        | ElpmError::InvalidScenarioSet
        | ElpmError::InvalidSource => ElpmUnavailableReason::InvalidPressure,
        ElpmError::MassOverflow => ElpmUnavailableReason::MassOverflow,
        ElpmError::ConservationMismatch => ElpmUnavailableReason::ConservationMismatch,
    }
}

fn destination(grid: &PriceGrid, destination_price: f64) -> Result<ScenarioDestination, ElpmError> {
    if !destination_price.is_finite() || destination_price <= 0.0 {
        return Err(ElpmError::InvalidDestinationPrice);
    }
    let destination_bin = grid.bin_index(destination_price).ok();
    Ok(ScenarioDestination {
        destination_price,
        destination_bin,
    })
}

fn validate_source(grid: &PriceGrid, source: &[SourceMass]) -> Result<(), ElpmError> {
    let mut previous = None;
    for item in source {
        if item.price_bin_index < grid.k_min()
            || item.price_bin_index >= grid.k_max()
            || previous.is_some_and(|value| item.price_bin_index <= value)
        {
            return Err(ElpmError::InvalidSource);
        }
        previous = Some(item.price_bin_index);
    }
    Ok(())
}

/// Classifies a signed distance into the seven lower-inclusive bands.
///
/// Band A excludes zero; band G includes zero and negative distances.
fn distance_band(distance: f64) -> Option<usize> {
    if distance.is_nan() {
        return None;
    }
    if distance <= 0.0 {
        Some(6)
    } else if distance < 0.01 {
        Some(0)
    } else if distance < 0.02 {
        Some(1)
    } else if distance < 0.05 {
        Some(2)
    } else if distance < 0.10 {
        Some(3)
    } else if distance < 0.20 {
        Some(4)
    } else {
        Some(5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> PriceGrid {
        PriceGrid::from_quantized(
            -1,
            3,
            vec![60.0, 80.0, 100.0, 120.0, 150.0],
            vec![70.0, 90.0, 110.0, 135.0],
        )
        .expect("valid test grid")
    }

    fn config() -> ElpmConfig {
        ElpmConfig::build(grid(), Ok).expect("valid scenarios")
    }

    fn total(bar: &ElpmBar) -> u128 {
        bar.readings.iter().sum()
    }

    #[test]
    fn scenarios_are_the_registered_five_and_remain_separate() {
        let config = config();
        let leverages: Vec<u32> = config
            .scenarios()
            .iter()
            .map(|item| item.leverage)
            .collect();
        assert_eq!(leverages, LEVERAGE_SCENARIOS);
        let bar = config
            .pressure_bar(
                100.0,
                &[SourceMass {
                    price_bin_index: 1,
                    mass_units: 7,
                }],
            )
            .expect("bar");
        for scenario in 0..SCENARIO_COUNT {
            let long: u128 = (0..BAND_COUNT)
                .map(|band| bar.readings[ElpmBar::reading_index(Side::Long, scenario, band)])
                .sum();
            let short: u128 = (0..BAND_COUNT)
                .map(|band| bar.readings[ElpmBar::reading_index(Side::Short, scenario, band)])
                .sum();
            assert_eq!(long, 7);
            assert_eq!(short, 7);
        }
    }

    #[test]
    fn bands_use_zero_in_g_and_are_lower_inclusive_elsewhere() {
        assert_eq!(distance_band(-0.01), Some(6));
        assert_eq!(distance_band(0.0), Some(6));
        assert_eq!(distance_band(0.000_001), Some(0));
        assert_eq!(distance_band(0.01), Some(1));
        assert_eq!(distance_band(0.02), Some(2));
        assert_eq!(distance_band(0.05), Some(3));
        assert_eq!(distance_band(0.10), Some(4));
        assert_eq!(distance_band(0.20), Some(5));
    }

    #[test]
    fn out_of_range_mass_is_accounted_and_not_in_the_distribution() {
        let config = config();
        let bar = config
            .pressure_bar(
                100.0,
                &[SourceMass {
                    price_bin_index: -1,
                    mass_units: 5,
                }],
            )
            .expect("bar");
        assert_eq!(bar.coverage, DistributionCoverage::Partial);
        let index = ElpmBar::accounting_index(Side::Long, 0);
        assert_eq!(bar.out_of_range[index], 5);
        let in_grid: u128 = bar
            .distribution
            .iter()
            .map(|record| record.mass_units)
            .sum();
        assert_eq!(in_grid + bar.out_of_range.iter().sum::<u128>(), 5 * 10);
    }

    #[test]
    fn distribution_is_sorted_sparse_and_unique() {
        let config = config();
        let bar = config
            .pressure_bar(
                100.0,
                &[
                    SourceMass {
                        price_bin_index: 1,
                        mass_units: 2,
                    },
                    SourceMass {
                        price_bin_index: 2,
                        mass_units: 3,
                    },
                ],
            )
            .expect("bar");
        let mut keys: Vec<_> = bar
            .distribution
            .iter()
            .map(|record| {
                (
                    record.side.index(),
                    record.scenario_index,
                    record.price_bin_index,
                )
            })
            .collect();
        let original = keys.clone();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys, original);
        assert_eq!(keys.len(), bar.distribution.len());
        assert!(bar.distribution.iter().all(|record| record.mass_units > 0));
        assert_eq!(total(&bar), 50);
    }

    #[test]
    fn invalid_source_is_rejected() {
        let config = config();
        let unsorted = [
            SourceMass {
                price_bin_index: 2,
                mass_units: 1,
            },
            SourceMass {
                price_bin_index: 1,
                mass_units: 1,
            },
        ];
        assert_eq!(
            config.pressure_bar(100.0, &unsorted),
            Err(ElpmError::InvalidSource)
        );
        let outside = [SourceMass {
            price_bin_index: 3,
            mass_units: 1,
        }];
        assert_eq!(
            config.pressure_bar(100.0, &outside),
            Err(ElpmError::InvalidSource)
        );
    }

    #[test]
    fn empty_source_produces_zero_mass_and_complete_coverage() {
        let bar = config().pressure_bar(100.0, &[]).expect("bar");
        assert_eq!(total(&bar), 0);
        assert_eq!(bar.coverage, DistributionCoverage::Complete);
        assert!(bar.distribution.is_empty());
    }

    fn series_config(lookback: usize) -> ElpmSeriesConfig {
        use crate::mass::MassScale;
        let activity = crate::activity::ActivityConfig::new(
            lookback,
            grid(),
            MassScale::new(1).expect("scale"),
        )
        .expect("activity");
        ElpmSeriesConfig::new(activity, config()).expect("series config")
    }

    fn candle(high: f64, low: f64, close: f64, volume: Option<f64>) -> ActivityInput {
        ActivityInput {
            high,
            low,
            close,
            volume,
            complete: true,
        }
    }

    #[test]
    fn series_propagates_availability_and_computes_available_bars() {
        let bars = [
            candle(110.0, 90.0, 100.0, Some(5.0)),
            candle(110.0, 90.0, 100.0, None),
        ];
        let output = series_config(1).compute_series(&bars);
        let ElpmBarOutput::Available(first) = &output[0] else {
            panic!("first bar must be available");
        };
        assert_eq!(first.reference_close, 100.0);
        assert_eq!(first.window_start_bar_index, 0);
        assert_eq!(first.pressure.readings.iter().sum::<u128>(), 50);
        assert_eq!(
            output[1],
            ElpmBarOutput::Unavailable(ElpmUnavailableReason::VolumeUnavailable)
        );
    }

    #[test]
    fn series_does_not_shorten_an_incomplete_window() {
        let bars = [candle(110.0, 90.0, 100.0, Some(5.0))];
        let output = series_config(2).compute_series(&bars);
        assert_eq!(
            output[0],
            ElpmBarOutput::Unavailable(ElpmUnavailableReason::WindowIncomplete)
        );
    }

    #[test]
    fn later_bars_do_not_change_earlier_series_outputs() {
        let prefix = [
            candle(110.0, 90.0, 100.0, Some(5.0)),
            candle(130.0, 110.0, 120.0, Some(3.0)),
        ];
        let mut extended = prefix.to_vec();
        extended.push(candle(150.0, 130.0, 140.0, Some(7.0)));
        let config = series_config(2);
        let short = config.compute_series(&prefix);
        let long = config.compute_series(&extended);
        assert_eq!(short[0], long[0]);
        assert_eq!(short[1], long[1]);
    }

    #[test]
    fn activity_length_mismatch_fails_closed_aligned_to_bars() {
        let bars = [
            candle(110.0, 90.0, 100.0, Some(5.0)),
            candle(110.0, 90.0, 100.0, Some(3.0)),
        ];
        let config = series_config(1);
        let full = config.activity().compute_series(&bars);

        let shorter = config.compute_with_activity(&bars, &full[..1]);
        assert_eq!(shorter.len(), bars.len());
        assert!(
            shorter
                .iter()
                .all(|output| matches!(output, ElpmBarOutput::Unavailable(_))),
            "a short activity slice must not publish a partial series"
        );

        let mut longer = full.clone();
        longer.push(full[0].clone());
        let output = config.compute_with_activity(&bars, &longer);
        assert_eq!(output.len(), bars.len());
        assert!(
            output
                .iter()
                .all(|output| matches!(output, ElpmBarOutput::Unavailable(_))),
            "a long activity slice must not extend the bars-aligned series"
        );

        assert_eq!(config.compute_with_activity(&bars, &full).len(), bars.len());
    }

    #[test]
    fn series_config_rejects_different_grids() {
        let activity = crate::activity::ActivityConfig::new(
            1,
            grid(),
            crate::mass::MassScale::new(1).expect("scale"),
        )
        .expect("activity");
        let other_grid =
            PriceGrid::from_quantized(0, 1, vec![10.0, 20.0], vec![15.0]).expect("grid");
        let pressure = ElpmConfig::build(other_grid, Ok).expect("pressure");
        assert_eq!(
            ElpmSeriesConfig::new(activity, pressure),
            Err(ElpmSeriesConfigError::GridMismatch)
        );
    }
}
