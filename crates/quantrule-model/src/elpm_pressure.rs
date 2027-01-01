//! Derived scalar readings from the estimated liquidation-pressure distribution.
//!
//! The raw ELPM output is a sparse histogram plus fixed distance-band mass
//! readings. This module is a pure, comparison-and-arithmetic transformation of
//! an already-computed output: it never reads candles, I/O, a clock, or
//! randomness. Every derived value is null when the pressure window is
//! unavailable or when the source window has zero mass.

use crate::elpm::{BAND_COUNT, ElpmBar, ElpmBarOutput, SCENARIO_COUNT, Side};

/// Fixed leverage-scenario index used by the scalar pressure readings.
///
/// Scenario index 1 is the registered 10x hypothetical leverage mapping.
pub const PRESSURE_SCENARIO_INDEX: usize = 1;
/// Number of nearest distance bands included in the near-pressure shares.
///
/// Bands A and B cover destinations strictly inside 2% of the reference close.
pub const PRESSURE_NEAR_BAND_COUNT: usize = 2;
/// Fixed absolute imbalance threshold for the threshold-crossing signal.
pub const PRESSURE_EVENT_THRESHOLD: f64 = 0.10;

/// Scalar pressure shares and imbalance derived from one ELPM bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiquidationPressureReadings {
    /// Long-liquidation near-pressure mass divided by total source mass.
    pub long_share: Option<f64>,
    /// Short-liquidation near-pressure mass divided by total source mass.
    pub short_share: Option<f64>,
    /// `short_share - long_share`; positive is short-pressure dominance.
    pub imbalance: Option<f64>,
    /// Absolute imbalance in `[0, 1]`.
    pub abs_imbalance: Option<f64>,
}

impl LiquidationPressureReadings {
    /// The null reading set, used when a bar is unavailable or zero-mass.
    #[must_use]
    pub const fn unavailable() -> Self {
        Self {
            long_share: None,
            short_share: None,
            imbalance: None,
            abs_imbalance: None,
        }
    }

    /// Derives the scalar readings from one optional ELPM bar output.
    ///
    /// The denominator is the exact `u128` sum of one side and scenario's seven
    /// band readings. Because every available side/scenario conserves the same
    /// source mass, this is the registered total source mass. A zero-mass
    /// available window returns null readings rather than fabricating zeros.
    #[must_use]
    pub fn from_output(output: Option<&ElpmBarOutput>) -> Self {
        let Some(ElpmBarOutput::Available(result)) = output else {
            return Self::unavailable();
        };
        let pressure = &result.pressure;
        let Some(long_total) = side_total(pressure, Side::Long) else {
            return Self::unavailable();
        };
        let Some(short_total) = side_total(pressure, Side::Short) else {
            return Self::unavailable();
        };
        if long_total == 0 || short_total == 0 {
            return Self::unavailable();
        }
        let Some(long_near) = near_mass(pressure, Side::Long) else {
            return Self::unavailable();
        };
        let Some(short_near) = near_mass(pressure, Side::Short) else {
            return Self::unavailable();
        };
        let long_share = long_near as f64 / long_total as f64;
        let short_share = short_near as f64 / short_total as f64;
        let imbalance = short_share - long_share;
        Self {
            long_share: Some(long_share),
            short_share: Some(short_share),
            imbalance: Some(imbalance),
            abs_imbalance: Some(imbalance.abs()),
        }
    }
}

fn side_total(pressure: &ElpmBar, side: Side) -> Option<u128> {
    let mut total = 0_u128;
    for band in 0..BAND_COUNT {
        total = total.checked_add(
            pressure.readings[ElpmBar::reading_index(side, PRESSURE_SCENARIO_INDEX, band)],
        )?;
    }
    Some(total)
}

fn near_mass(pressure: &ElpmBar, side: Side) -> Option<u128> {
    let mut total = 0_u128;
    for band in 0..PRESSURE_NEAR_BAND_COUNT {
        total = total.checked_add(
            pressure.readings[ElpmBar::reading_index(side, PRESSURE_SCENARIO_INDEX, band)],
        )?;
    }
    Some(total)
}

/// Ensures the fixed reading parameters remain inside the ELPM shape.
#[must_use]
pub const fn pressure_parameters_are_in_range() -> bool {
    PRESSURE_SCENARIO_INDEX < SCENARIO_COUNT
        && PRESSURE_NEAR_BAND_COUNT > 0
        && PRESSURE_NEAR_BAND_COUNT <= BAND_COUNT
        && PRESSURE_EVENT_THRESHOLD > 0.0
        && PRESSURE_EVENT_THRESHOLD <= 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elpm::{DistributionCoverage, ElpmBar, ElpmBarResult, ElpmUnavailableReason};

    fn available(long_bands: [u128; BAND_COUNT], short_bands: [u128; BAND_COUNT]) -> ElpmBarOutput {
        let mut readings = [0_u128; crate::elpm::READING_COUNT];
        for band in 0..BAND_COUNT {
            readings[ElpmBar::reading_index(Side::Long, PRESSURE_SCENARIO_INDEX, band)] =
                long_bands[band];
            readings[ElpmBar::reading_index(Side::Short, PRESSURE_SCENARIO_INDEX, band)] =
                short_bands[band];
        }
        ElpmBarOutput::Available(Box::new(ElpmBarResult {
            window_start_bar_index: 0,
            window_end_bar_index: 1,
            reference_close: 100.0,
            pressure: ElpmBar {
                readings,
                out_of_range: [0; crate::elpm::OUT_OF_RANGE_COUNT],
                distribution: Vec::new(),
                coverage: DistributionCoverage::Complete,
            },
        }))
    }

    #[test]
    fn derived_readings_use_exact_near_bands_and_zero_mass_is_null() {
        let output = available([30, 10, 60, 0, 0, 0, 0], [5, 15, 80, 0, 0, 0, 0]);
        let readings = LiquidationPressureReadings::from_output(Some(&output));
        assert_eq!(readings.long_share, Some(0.4));
        assert_eq!(readings.short_share, Some(0.2));
        assert_eq!(readings.imbalance, Some(-0.2));
        assert_eq!(readings.abs_imbalance, Some(0.2));

        let zero = available([0; BAND_COUNT], [0; BAND_COUNT]);
        assert_eq!(
            LiquidationPressureReadings::from_output(Some(&zero)),
            LiquidationPressureReadings::unavailable()
        );
        let unavailable = ElpmBarOutput::Unavailable(ElpmUnavailableReason::WindowIncomplete);
        assert_eq!(
            LiquidationPressureReadings::from_output(Some(&unavailable)),
            LiquidationPressureReadings::unavailable()
        );
        assert_eq!(
            LiquidationPressureReadings::from_output(None),
            LiquidationPressureReadings::unavailable()
        );
    }

    #[test]
    fn derived_readings_use_side_specific_totals_and_zero_side_is_null() {
        let unequal = available([50, 50, 0, 0, 0, 0, 0], [10, 10, 0, 0, 0, 0, 0]);
        let readings = LiquidationPressureReadings::from_output(Some(&unequal));
        assert_eq!(readings.long_share, Some(1.0));
        assert_eq!(readings.short_share, Some(1.0));
        assert_eq!(readings.imbalance, Some(0.0));
        assert_eq!(readings.abs_imbalance, Some(0.0));

        let zero_short = available([50, 50, 0, 0, 0, 0, 0], [0; BAND_COUNT]);
        assert_eq!(
            LiquidationPressureReadings::from_output(Some(&zero_short)),
            LiquidationPressureReadings::unavailable()
        );
    }

    #[test]
    fn derived_readings_are_bounded_and_parameters_are_in_range() {
        assert!(pressure_parameters_are_in_range());
        let cases = [
            ([100, 0, 0, 0, 0, 0, 0], [0, 0, 100, 0, 0, 0, 0]),
            ([0, 0, 0, 0, 0, 0, 100], [0, 100, 0, 0, 0, 0, 0]),
            ([50, 50, 0, 0, 0, 0, 0], [50, 50, 0, 0, 0, 0, 0]),
        ];
        for (long, short) in cases {
            let output = available(long, short);
            let readings = LiquidationPressureReadings::from_output(Some(&output));
            let long_share = readings.long_share.expect("long share");
            let short_share = readings.short_share.expect("short share");
            let imbalance = readings.imbalance.expect("imbalance");
            let abs_imbalance = readings.abs_imbalance.expect("abs imbalance");
            assert!((0.0..=1.0).contains(&long_share));
            assert!((0.0..=1.0).contains(&short_share));
            assert!((-1.0..=1.0).contains(&imbalance));
            assert!((0.0..=1.0).contains(&abs_imbalance));
            assert_eq!(abs_imbalance, imbalance.abs());
        }
    }
}
