//! Fixed ELPM per-bar artifact records and separate distribution rows.
//!
//! The main artifact has 70 fixed distance-band pressure readings and 10
//! out-of-range accounting fields. The full in-grid distribution is a separate
//! typed stream. This module holds the serialization-independent shape so the
//! bundle writer and research consumers use the same field order and null
//! semantics.

use crate::elpm::{
    BAND_COUNT, ElpmBarOutput, OUT_OF_RANGE_COUNT, READING_COUNT, SCENARIO_COUNT, SIDE_COUNT, Side,
};

/// Number of fixed mass-output fields in the main per-bar artifact.
pub const MASS_OUTPUT_COUNT: usize = READING_COUNT + OUT_OF_RANGE_COUNT;

/// One main-artifact row for a canonical bar.
#[derive(Debug, Clone, PartialEq)]
pub struct ElpmArtifactRow {
    /// Canonical bar index.
    pub bar_index: usize,
    /// Canonical bar timestamp.
    pub bar_timestamp: i64,
    /// Whether the complete source window was evaluated.
    pub available: bool,
    /// Registered reason when unavailable.
    pub unavailable_reason: Option<crate::elpm::ElpmUnavailableReason>,
    /// Destination coverage when available.
    pub distribution_coverage: Option<crate::elpm::DistributionCoverage>,
    /// Completed-bar reference close when available.
    pub reference_close: Option<f64>,
    /// First source-window bar when available.
    pub window_start_bar_index: Option<usize>,
    /// Last source-window bar when available.
    pub window_end_bar_index: Option<usize>,
    /// 70 fixed readings in side, scenario, band order.
    pub readings: [Option<u128>; READING_COUNT],
    /// 10 fixed accounting fields in side, scenario order.
    pub out_of_range: [Option<u128>; OUT_OF_RANGE_COUNT],
}

impl ElpmArtifactRow {
    /// Builds the fixed artifact row from one model output.
    #[must_use]
    pub fn from_output(bar_index: usize, bar_timestamp: i64, output: &ElpmBarOutput) -> Self {
        match output {
            ElpmBarOutput::Unavailable(reason) => Self {
                bar_index,
                bar_timestamp,
                available: false,
                unavailable_reason: Some(*reason),
                distribution_coverage: None,
                reference_close: None,
                window_start_bar_index: None,
                window_end_bar_index: None,
                readings: [None; READING_COUNT],
                out_of_range: [None; OUT_OF_RANGE_COUNT],
            },
            ElpmBarOutput::Available(result) => Self {
                bar_index,
                bar_timestamp,
                available: true,
                unavailable_reason: None,
                distribution_coverage: Some(result.pressure.coverage),
                reference_close: Some(result.reference_close),
                window_start_bar_index: Some(result.window_start_bar_index),
                window_end_bar_index: Some(result.window_end_bar_index),
                readings: std::array::from_fn(|index| Some(result.pressure.readings[index])),
                out_of_range: std::array::from_fn(|index| {
                    Some(result.pressure.out_of_range[index])
                }),
            },
        }
    }
}

/// One sparse in-grid distribution record with its canonical bar identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElpmDistributionRow {
    /// Canonical bar index.
    pub bar_index: usize,
    /// Modeled side.
    pub side: Side,
    /// Zero-based leverage scenario index.
    pub scenario_index: usize,
    /// Signed destination price-bin index.
    pub price_bin_index: i32,
    /// Integer in-grid pressure mass.
    pub pressure_mass_units: u128,
}

/// Returns distribution records for one output in canonical order.
#[must_use]
pub fn distribution_rows(bar_index: usize, output: &ElpmBarOutput) -> Vec<ElpmDistributionRow> {
    let ElpmBarOutput::Available(result) = output else {
        return Vec::new();
    };
    result
        .pressure
        .distribution
        .iter()
        .map(|record| ElpmDistributionRow {
            bar_index,
            side: record.side,
            scenario_index: record.scenario_index,
            price_bin_index: record.price_bin_index,
            pressure_mass_units: record.mass_units,
        })
        .collect()
}

/// Returns the 70 fixed pressure field names in canonical artifact order.
#[must_use]
pub fn pressure_field_names() -> [String; READING_COUNT] {
    let sides = ["long", "short"];
    let leverages = ["5x", "10x", "20x", "50x", "100x"];
    let bands = ["a", "b", "c", "d", "e", "f", "g"];
    std::array::from_fn(|index| {
        let side = index / (SCENARIO_COUNT * BAND_COUNT);
        let remainder = index % (SCENARIO_COUNT * BAND_COUNT);
        let scenario = remainder / BAND_COUNT;
        let band = remainder % BAND_COUNT;
        format!(
            "{}_{}_band_{}_mass",
            sides[side], leverages[scenario], bands[band]
        )
    })
}

/// Returns the 10 fixed out-of-range field names in canonical artifact order.
#[must_use]
pub fn out_of_range_field_names() -> [String; OUT_OF_RANGE_COUNT] {
    let sides = ["long", "short"];
    let leverages = ["5x", "10x", "20x", "50x", "100x"];
    std::array::from_fn(|index| {
        let side = index / SCENARIO_COUNT;
        let scenario = index % SCENARIO_COUNT;
        format!("{}_{}_out_of_range_mass", sides[side], leverages[scenario])
    })
}

/// Returns the number of fixed mass-output fields.
#[must_use]
pub const fn mass_output_count() -> usize {
    SIDE_COUNT * SCENARIO_COUNT * (BAND_COUNT + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elpm::{
        DistributionCoverage, ElpmBar, ElpmBarResult, ElpmUnavailableReason, PressureRecord,
    };

    #[test]
    fn fixed_field_names_are_complete_and_ordered() {
        let readings = pressure_field_names();
        let accounting = out_of_range_field_names();
        assert_eq!(readings.len(), 70);
        assert_eq!(accounting.len(), 10);
        assert_eq!(readings[0], "long_5x_band_a_mass");
        assert_eq!(readings[6], "long_5x_band_g_mass");
        assert_eq!(readings[35], "short_5x_band_a_mass");
        assert_eq!(readings[69], "short_100x_band_g_mass");
        assert_eq!(accounting[0], "long_5x_out_of_range_mass");
        assert_eq!(accounting[9], "short_100x_out_of_range_mass");
        assert_eq!(mass_output_count(), MASS_OUTPUT_COUNT);
        assert_eq!(MASS_OUTPUT_COUNT, 80);
    }

    #[test]
    fn available_row_carries_values_and_distribution_rows() {
        let pressure = ElpmBar {
            readings: [3; READING_COUNT],
            out_of_range: [1; OUT_OF_RANGE_COUNT],
            distribution: vec![PressureRecord {
                side: Side::Short,
                scenario_index: 4,
                price_bin_index: -2,
                mass_units: 7,
            }],
            coverage: DistributionCoverage::Partial,
        };
        let output = ElpmBarOutput::Available(Box::new(ElpmBarResult {
            window_start_bar_index: 2,
            window_end_bar_index: 5,
            reference_close: 100.0,
            pressure,
        }));
        let row = ElpmArtifactRow::from_output(5, 1_700_000_000, &output);
        assert!(row.available);
        assert_eq!(row.readings[0], Some(3));
        assert_eq!(row.out_of_range[9], Some(1));
        assert_eq!(row.reference_close, Some(100.0));
        let distribution = distribution_rows(5, &output);
        assert_eq!(distribution.len(), 1);
        assert_eq!(distribution[0].bar_index, 5);
        assert_eq!(distribution[0].scenario_index, 4);
    }

    #[test]
    fn unavailable_row_has_no_numeric_mass_or_distribution() {
        let output = ElpmBarOutput::Unavailable(ElpmUnavailableReason::WindowIncomplete);
        let row = ElpmArtifactRow::from_output(5, 1_700_000_000, &output);
        assert!(!row.available);
        assert_eq!(
            row.unavailable_reason,
            Some(ElpmUnavailableReason::WindowIncomplete)
        );
        assert!(row.readings.iter().all(Option::is_none));
        assert!(row.out_of_range.iter().all(Option::is_none));
        assert_eq!(row.distribution_coverage, None);
        assert!(distribution_rows(5, &output).is_empty());
    }
}
