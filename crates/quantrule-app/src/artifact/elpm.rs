//! Deterministic ELPM development artifact serialization.
//!
//! This module formats the fixed per-bar mass-output table and the separate
//! sparse distribution output. It does not register a production model line or
//! expose a client surface; it is the artifact boundary used by development
//! research runs.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use quantrule_model::activity::ActivityInput;
use quantrule_model::elpm::{
    BAND_COUNT, ElpmBar, ElpmSeriesConfig, ElpmUnavailableReason, SCENARIO_COUNT, Side,
};
use quantrule_model::elpm_artifact::{
    ElpmArtifactRow, ElpmDistributionRow, out_of_range_field_names, pressure_field_names,
};

/// Schema token for the development-only ELPM artifact files.
pub const ELPM_DEVELOPMENT_SCHEMA: &str = "quantrule.elpm-development/v1";

/// A serialization failure from an invalid typed record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElpmArtifactError {
    /// A distribution record carries a scenario index outside the registered set.
    InvalidScenarioIndex(usize),
}

impl std::fmt::Display for ElpmArtifactError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidScenarioIndex(index) => {
                write!(formatter, "invalid leverage scenario index {index}")
            }
        }
    }
}

impl std::error::Error for ElpmArtifactError {}

/// A development-run rendering failure.
#[derive(Debug)]
pub enum ElpmDevelopmentError {
    /// Every activity input needs exactly one canonical timestamp.
    TimestampCountMismatch {
        /// Number of activity input bars.
        bars: usize,
        /// Number of supplied canonical timestamps.
        timestamps: usize,
    },
    /// The distribution record cannot be serialized.
    Artifact(ElpmArtifactError),
}

impl std::fmt::Display for ElpmDevelopmentError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TimestampCountMismatch { bars, timestamps } => write!(
                formatter,
                "activity input count {bars} does not match timestamp count {timestamps}"
            ),
            Self::Artifact(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for ElpmDevelopmentError {}

impl From<ElpmArtifactError> for ElpmDevelopmentError {
    fn from(error: ElpmArtifactError) -> Self {
        Self::Artifact(error)
    }
}

/// Runs the complete pure development path and renders both artifact files.
///
/// # Errors
///
/// Returns [`ElpmDevelopmentError`] when the timestamp count differs from the
/// activity input count or distribution serialization fails.
pub fn render_development_series(
    config: &ElpmSeriesConfig,
    bars: &[ActivityInput],
    timestamps: &[i64],
) -> Result<RenderedElpmArtifact, ElpmDevelopmentError> {
    if bars.len() != timestamps.len() {
        return Err(ElpmDevelopmentError::TimestampCountMismatch {
            bars: bars.len(),
            timestamps: timestamps.len(),
        });
    }
    let outputs = config.compute_series(bars);
    let rows: Vec<ElpmArtifactRow> = outputs
        .iter()
        .zip(timestamps)
        .enumerate()
        .map(|(index, (output, timestamp))| ElpmArtifactRow::from_output(index, *timestamp, output))
        .collect();
    let distribution: Vec<ElpmDistributionRow> = outputs
        .iter()
        .enumerate()
        .flat_map(|(index, output)| {
            quantrule_model::elpm_artifact::distribution_rows(index, output)
        })
        .collect();
    RenderedElpmArtifact::render(&rows, &distribution).map_err(Into::into)
}

/// Deterministically rendered development artifact files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedElpmArtifact {
    /// Fixed per-bar mass-output CSV.
    pub readings_csv: String,
    /// Canonical sparse in-grid distribution NDJSON.
    pub distribution_ndjson: String,
}

impl RenderedElpmArtifact {
    /// Renders both development artifact files from typed rows.
    ///
    /// # Errors
    ///
    /// Returns [`ElpmArtifactError`] when a distribution row has an invalid
    /// leverage scenario.
    pub fn render(
        rows: &[ElpmArtifactRow],
        distribution: &[ElpmDistributionRow],
    ) -> Result<Self, ElpmArtifactError> {
        Ok(Self {
            readings_csv: readings_csv(rows),
            distribution_ndjson: distribution_ndjson(distribution)?,
        })
    }

    /// Writes the two artifact files into `directory`.
    ///
    /// Existing files at the two names are replaced; sibling files are left
    /// untouched.
    ///
    /// # Errors
    ///
    /// Returns an I/O error when the directory or either file cannot be written.
    pub fn write(&self, directory: &Path) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(directory)?;
        std::fs::write(directory.join("readings.csv"), self.readings_csv.as_bytes())?;
        std::fs::write(
            directory.join("distribution.ndjson"),
            self.distribution_ndjson.as_bytes(),
        )?;
        Ok(directory.to_path_buf())
    }
}

/// Development-derived cutoff evidence for one evaluation unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PressureCutoffEvidence {
    /// Number of eligible available observations with positive total mass.
    pub sample_count: usize,
    /// Nearest-rank 75th-percentile pressure share.
    pub cutoff: f64,
}

/// Computes the development-only Q75 pressure cutoff for one unit.
///
/// Only available rows with positive source mass for the side/scenario are
/// eligible. The pressure share is the selected band reading divided by the sum
/// of all seven readings for that side/scenario. The nearest-rank estimator
/// takes one-based rank `ceil(0.75 * n)`.
#[must_use]
pub fn development_pressure_cutoff(
    rows: &[ElpmArtifactRow],
    side: Side,
    scenario_index: usize,
    band_index: usize,
) -> Option<PressureCutoffEvidence> {
    if scenario_index >= SCENARIO_COUNT || band_index >= BAND_COUNT {
        return None;
    }
    let mut shares = Vec::new();
    for row in rows.iter().filter(|row| row.available) {
        let mut total = 0_u128;
        let mut complete = true;
        for band in 0..BAND_COUNT {
            let index = ElpmBar::reading_index(side, scenario_index, band);
            let Some(value) = row.readings[index] else {
                complete = false;
                break;
            };
            let Some(sum) = total.checked_add(value) else {
                complete = false;
                break;
            };
            total = sum;
        }
        if !complete || total == 0 {
            continue;
        }
        let index = ElpmBar::reading_index(side, scenario_index, band_index);
        let Some(selected) = row.readings[index] else {
            continue;
        };
        shares.push(selected as f64 / total as f64);
    }
    let sample_count = shares.len();
    if sample_count == 0 {
        return None;
    }
    shares.sort_by(f64::total_cmp);
    let rank = (3 * sample_count).div_ceil(4);
    Some(PressureCutoffEvidence {
        sample_count,
        cutoff: shares[rank - 1],
    })
}

/// Serializes fixed per-bar rows as deterministic CSV.
///
/// The header has the eight fixed identity/availability fields followed by the
/// 70 pressure field names and 10 accounting field names. Null values are empty
/// cells; an available zero is written as `0`.
#[must_use]
pub fn readings_csv(rows: &[ElpmArtifactRow]) -> String {
    let readings = pressure_field_names();
    let accounting = out_of_range_field_names();
    let mut header = vec![
        "bar_index".to_owned(),
        "bar_timestamp".to_owned(),
        "availability".to_owned(),
        "unavailable_reason".to_owned(),
        "distribution_coverage".to_owned(),
        "reference_close".to_owned(),
        "window_start_bar_index".to_owned(),
        "window_end_bar_index".to_owned(),
    ];
    header.extend(readings);
    header.extend(accounting);

    let mut output = header.join(",");
    output.push('\n');
    for row in rows {
        let mut cells = vec![
            row.bar_index.to_string(),
            row.bar_timestamp.to_string(),
            if row.available {
                "available".to_owned()
            } else {
                "unavailable".to_owned()
            },
            row.unavailable_reason
                .map(reason_code)
                .unwrap_or_default()
                .to_owned(),
            row.distribution_coverage
                .map(|coverage| match coverage {
                    quantrule_model::elpm::DistributionCoverage::Complete => "complete",
                    quantrule_model::elpm::DistributionCoverage::Partial => "partial",
                })
                .unwrap_or_default()
                .to_owned(),
            optional_number(row.reference_close),
            optional_number(row.window_start_bar_index),
            optional_number(row.window_end_bar_index),
        ];
        cells.extend(row.readings.iter().map(|value| optional_number(*value)));
        cells.extend(row.out_of_range.iter().map(|value| optional_number(*value)));
        output.push_str(&cells.join(","));
        output.push('\n');
    }
    output
}

/// Serializes sparse in-grid distribution records as canonical NDJSON.
///
/// The caller must pass rows in canonical order. One JSON object is written per
/// record and every line, including the final one, ends with a newline.
///
/// # Errors
///
/// Returns [`ElpmArtifactError::InvalidScenarioIndex`] when a record does not
/// identify one of the five registered leverage scenarios.
pub fn distribution_ndjson(rows: &[ElpmDistributionRow]) -> Result<String, ElpmArtifactError> {
    let mut output = String::new();
    for row in rows {
        let leverage = scenario_label(row.scenario_index)?;
        let side = match row.side {
            quantrule_model::elpm::Side::Long => "long",
            quantrule_model::elpm::Side::Short => "short",
        };
        writeln!(
            output,
            "{{\"bar_index\":{},\"side\":\"{}\",\"leverage_scenario_id\":\"{}\",\"price_bin_index\":{},\"pressure_mass_units\":{}}}",
            row.bar_index,
            side,
            leverage,
            row.price_bin_index,
            row.pressure_mass_units
        )
        .map_err(|_| ElpmArtifactError::InvalidScenarioIndex(row.scenario_index))?;
    }
    Ok(output)
}

fn optional_number<T: ToString>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

fn reason_code(reason: ElpmUnavailableReason) -> &'static str {
    match reason {
        ElpmUnavailableReason::WindowIncomplete => "window_incomplete",
        ElpmUnavailableReason::VolumeUnavailable => "volume_unavailable",
        ElpmUnavailableReason::VolumeNotConvertible => "volume_not_convertible",
        ElpmUnavailableReason::SourcePriceOutOfRange => "source_price_out_of_range",
        ElpmUnavailableReason::MassOverflow => "mass_overflow",
        ElpmUnavailableReason::InvalidPressure => "invalid_pressure",
        ElpmUnavailableReason::ConservationMismatch => "conservation_mismatch",
    }
}

fn scenario_label(index: usize) -> Result<&'static str, ElpmArtifactError> {
    const LABELS: [&str; SCENARIO_COUNT] = ["5x", "10x", "20x", "50x", "100x"];
    LABELS
        .get(index)
        .copied()
        .ok_or(ElpmArtifactError::InvalidScenarioIndex(index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_model::activity::{ActivityConfig, ActivityInput};
    use quantrule_model::elpm::{
        DistributionCoverage, ElpmBarOutput, ElpmConfig, ElpmSeriesConfig, ElpmUnavailableReason,
        Side,
    };
    use quantrule_model::grid::PriceGrid;
    use quantrule_model::mass::MassScale;
    use quantrule_model::price::PriceQuantizer;

    fn available_row() -> ElpmArtifactRow {
        let mut readings = [None; 70];
        readings[0] = Some(0);
        readings[1] = Some(12);
        let mut out = [None; 10];
        out[9] = Some(4);
        ElpmArtifactRow {
            bar_index: 7,
            bar_timestamp: 1_700_000_000,
            available: true,
            unavailable_reason: None,
            distribution_coverage: Some(DistributionCoverage::Partial),
            reference_close: Some(100.5),
            window_start_bar_index: Some(3),
            window_end_bar_index: Some(7),
            readings,
            out_of_range: out,
        }
    }

    #[test]
    fn csv_has_base_fields_and_exactly_eighty_mass_columns() {
        let csv = readings_csv(&[available_row()]);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 2);
        let header: Vec<&str> = lines[0].split(',').collect();
        assert_eq!(header.len(), 8 + 80);
        assert_eq!(header[0], "bar_index");
        assert_eq!(header[8], "long_5x_band_a_mass");
        assert_eq!(header[87], "short_100x_out_of_range_mass");
        let values: Vec<&str> = lines[1].split(',').collect();
        assert_eq!(values.len(), header.len());
        assert_eq!(values[2], "available");
        assert_eq!(values[4], "partial");
        assert_eq!(values[8], "0");
        assert_eq!(values[9], "12");
    }

    #[test]
    fn unavailable_row_uses_empty_cells_for_null_mass() {
        let row = ElpmArtifactRow::from_output(
            7,
            1_700_000_000,
            &ElpmBarOutput::Unavailable(ElpmUnavailableReason::WindowIncomplete),
        );
        let csv = readings_csv(&[row]);
        let values: Vec<&str> = csv.lines().nth(1).expect("row").split(',').collect();
        assert_eq!(values[2], "unavailable");
        assert_eq!(values[3], "window_incomplete");
        assert!(values[4..].iter().all(|cell| cell.is_empty()));
    }

    #[test]
    fn cutoff_uses_nearest_rank_share_and_skips_zero_mass() {
        let mut rows = Vec::new();
        for (index, value) in [1_u128, 2, 3, 4].into_iter().enumerate() {
            let mut readings = [Some(0_u128); 70];
            readings[0] = Some(value);
            readings[6] = Some(3);
            rows.push(ElpmArtifactRow {
                bar_index: index,
                bar_timestamp: index as i64,
                available: true,
                unavailable_reason: None,
                distribution_coverage: Some(DistributionCoverage::Complete),
                reference_close: Some(100.0),
                window_start_bar_index: Some(index),
                window_end_bar_index: Some(index),
                readings,
                out_of_range: [Some(0); 10],
            });
        }
        let mut zero = rows[0].clone();
        zero.readings = [Some(0); 70];
        rows.push(zero);
        let evidence = development_pressure_cutoff(&rows, Side::Long, 0, 0).expect("cutoff");
        assert_eq!(evidence.sample_count, 4);
        assert_eq!(evidence.cutoff, 0.5);
        assert_eq!(development_pressure_cutoff(&rows, Side::Long, 5, 0), None);
    }

    #[test]
    fn distribution_rows_are_canonical_ndjson() {
        let rows = [
            ElpmDistributionRow {
                bar_index: 7,
                side: Side::Long,
                scenario_index: 0,
                price_bin_index: -3,
                pressure_mass_units: 5,
            },
            ElpmDistributionRow {
                bar_index: 7,
                side: Side::Short,
                scenario_index: 4,
                price_bin_index: 2,
                pressure_mass_units: 9,
            },
        ];
        let text = distribution_ndjson(&rows).expect("json");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines[0],
            "{\"bar_index\":7,\"side\":\"long\",\"leverage_scenario_id\":\"5x\",\"price_bin_index\":-3,\"pressure_mass_units\":5}"
        );
        assert_eq!(
            lines[1],
            "{\"bar_index\":7,\"side\":\"short\",\"leverage_scenario_id\":\"100x\",\"price_bin_index\":2,\"pressure_mass_units\":9}"
        );
        assert_eq!(distribution_ndjson(&rows), Ok(text));
    }

    #[test]
    fn pure_pipeline_emits_artifact_and_distribution() {
        let quantizer = PriceQuantizer::new(10_000).expect("price scale");
        let grid = PriceGrid::build_anchored(-10, 10, 100.0, 1.0025, quantizer).expect("grid");
        let activity = ActivityConfig::new(1, grid.clone(), MassScale::new(100).expect("mass"))
            .expect("activity");
        let pressure = ElpmConfig::build(grid, |price| {
            quantizer
                .quantize(price)
                .map_err(|_| quantrule_model::elpm::ElpmError::InvalidDestinationPrice)
        })
        .expect("pressure");
        let series = ElpmSeriesConfig::new(activity, pressure).expect("series");
        let bars = [ActivityInput {
            high: 101.0,
            low: 99.0,
            close: 100.0,
            volume: Some(5.5),
            complete: true,
        }];
        let output = series.compute_series(&bars);
        let rows: Vec<ElpmArtifactRow> = output
            .iter()
            .enumerate()
            .map(|(index, output)| {
                ElpmArtifactRow::from_output(index, 1_700_000_000 + index as i64, output)
            })
            .collect();
        let csv = readings_csv(&rows);
        assert_eq!(csv.lines().count(), 2);
        assert_eq!(csv.lines().next().expect("header").split(',').count(), 88);
        let distribution: Vec<ElpmDistributionRow> = output
            .iter()
            .enumerate()
            .flat_map(|(index, output)| {
                quantrule_model::elpm_artifact::distribution_rows(index, output)
            })
            .collect();
        let json = distribution_ndjson(&distribution).expect("distribution");
        assert_eq!(json.lines().count(), distribution.len());
        assert!(distribution.iter().all(|row| row.bar_index == 0));
    }

    #[test]
    fn invalid_distribution_scenario_is_rejected() {
        let row = ElpmDistributionRow {
            bar_index: 1,
            side: Side::Long,
            scenario_index: 5,
            price_bin_index: 0,
            pressure_mass_units: 1,
        };
        assert_eq!(
            distribution_ndjson(&[row]),
            Err(ElpmArtifactError::InvalidScenarioIndex(5))
        );
    }
}
