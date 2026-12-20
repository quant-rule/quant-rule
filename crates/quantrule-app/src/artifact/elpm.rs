//! Deterministic ELPM development artifact serialization.
//!
//! This module formats the fixed per-bar mass-output table and the separate
//! sparse distribution output. It does not register a production model line or
//! expose a client surface; it is the artifact boundary used by development
//! research runs.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use quantrule_api::Digest;
use quantrule_data::Timeframe;
use quantrule_model::activity::ActivityInput;
use quantrule_model::elpm::{
    BAND_COUNT, ElpmBar, ElpmSeriesConfig, ElpmUnavailableReason, SCENARIO_COUNT, Side,
};
use quantrule_model::elpm_artifact::{
    ElpmArtifactRow, ElpmDistributionRow, out_of_range_field_names, pressure_field_names,
};
use quantrule_model::input::ElpmSettings;
use quantrule_model::run::ModelRun;
use serde_json::{Value, json};

/// Schema token for the development-only ELPM artifact files.
pub const ELPM_DEVELOPMENT_SCHEMA: &str = "quantrule.elpm-development/v1";
/// Schema token for the production ELPM fixed reading CSV.
pub const ELPM_ARTIFACT_SCHEMA: &str = "quantrule.elpm-artifact/v1";
/// Schema token for the production sparse distribution stream.
pub const ELPM_DISTRIBUTION_SCHEMA: &str = "quantrule.elpm-distribution/v1";
/// Schema token for the ELPM configuration provenance block.
pub const ELPM_CONFIG_SCHEMA: &str = "quantrule.elpm-config/v1";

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

/// The fixed production ELPM readings header.
///
/// It carries the base OHLCV identity, the ELPM availability/coverage metadata,
/// the 70 fixed pressure readings, the 10 out-of-range accounting fields, and
/// the canonical availability timestamp. The separate sparse distribution is
/// never inlined.
#[must_use]
pub fn production_readings_header() -> String {
    let mut header = vec![
        "timeframe_secs",
        "bar",
        "timestamp",
        "open",
        "high",
        "low",
        "close",
        "volume",
        "availability",
        "unavailable_reason",
        "distribution_coverage",
        "reference_close",
        "window_start_bar_index",
        "window_end_bar_index",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    header.extend(pressure_field_names());
    header.extend(out_of_range_field_names());
    header.push("available_at".to_owned());
    header.join(",")
}

/// Renders the production ELPM fixed per-bar readings CSV.
///
/// # Errors
///
/// Returns a message when a ladder timeframe is absent from the run, the ELPM
/// series was not computed, or a distribution row is invalid.
pub fn production_readings_csv(
    run: &ModelRun,
    ladder: &[u64],
    timestamp_convention: &str,
) -> Result<String, String> {
    let mut csv = production_readings_header();
    csv.push('\n');
    let mut ordered = ladder.to_vec();
    ordered.sort_unstable();
    ordered.dedup();
    for timeframe_secs in ordered {
        let timeframe = run
            .timeframe(timeframe_secs)
            .ok_or_else(|| format!("the model run has no {timeframe_secs}s timeframe"))?;
        let outputs = timeframe
            .elpm_outputs()
            .ok_or_else(|| "the model line liquidation-pressure did not compute ELPM".to_owned())?;
        if outputs.len() != timeframe.len() {
            return Err("the ELPM output length does not match the timeframe bars".to_owned());
        }
        for bar in 0..timeframe.len() {
            let candle = timeframe
                .candle(bar)
                .ok_or_else(|| format!("the {timeframe_secs}s timeframe has no bar {bar}"))?;
            let output = outputs
                .get(bar)
                .ok_or_else(|| format!("the {timeframe_secs}s timeframe has no ELPM bar {bar}"))?;
            let row = ElpmArtifactRow::from_output(bar, candle.timestamp(), output);
            let mut cells = vec![
                timeframe_secs.to_string(),
                bar.to_string(),
                candle.timestamp().to_string(),
                candle.open().to_string(),
                candle.high().to_string(),
                candle.low().to_string(),
                candle.close().to_string(),
                optional_number(candle.volume()),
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
            let available_at = if timestamp_convention == "close" {
                candle.timestamp()
            } else {
                candle
                    .timestamp()
                    .saturating_add(i64::try_from(timeframe_secs).unwrap_or(i64::MAX))
            };
            cells.push(available_at.to_string());
            csv.push_str(&cells.join(","));
            csv.push('\n');
        }
    }
    Ok(csv)
}

/// One production sparse distribution record before serialization.
struct ProductionDistributionRow {
    timeframe_secs: u64,
    bar_index: usize,
    side: Side,
    scenario_index: usize,
    price_bin_index: i32,
    pressure_mass_units: u128,
}

/// Renders the production ELPM sparse in-grid distribution NDJSON.
///
/// Records are ordered by timeframe, bar, side (long then short), leverage
/// scenario, and signed bin index. Keys are unique and zero-mass records are
/// rejected rather than written. `pressure_mass_units` is a decimal string so
/// exact `u128` mass units survive JSON transport.
///
/// # Errors
///
/// Returns a message when the ELPM series is absent, a scenario index is
/// invalid, or a duplicate key or zero mass is found.
pub fn production_distribution_ndjson(run: &ModelRun, ladder: &[u64]) -> Result<String, String> {
    let mut ordered = ladder.to_vec();
    ordered.sort_unstable();
    ordered.dedup();
    let mut rows = Vec::new();
    for timeframe_secs in ordered {
        let timeframe = run
            .timeframe(timeframe_secs)
            .ok_or_else(|| format!("the model run has no {timeframe_secs}s timeframe"))?;
        let outputs = timeframe
            .elpm_outputs()
            .ok_or_else(|| "the model line liquidation-pressure did not compute ELPM".to_owned())?;
        if outputs.len() != timeframe.len() {
            return Err("the ELPM output length does not match the timeframe bars".to_owned());
        }
        for (bar_index, output) in outputs.iter().enumerate() {
            for record in quantrule_model::elpm_artifact::distribution_rows(bar_index, output) {
                if record.scenario_index >= SCENARIO_COUNT {
                    return Err(format!(
                        "invalid leverage scenario index {}",
                        record.scenario_index
                    ));
                }
                if record.pressure_mass_units == 0 {
                    return Err("a sparse distribution record has zero mass".to_owned());
                }
                rows.push(ProductionDistributionRow {
                    timeframe_secs,
                    bar_index,
                    side: record.side,
                    scenario_index: record.scenario_index,
                    price_bin_index: record.price_bin_index,
                    pressure_mass_units: record.pressure_mass_units,
                });
            }
        }
    }
    rows.sort_by_key(|row| {
        (
            row.timeframe_secs,
            row.bar_index,
            row.side.index(),
            row.scenario_index,
            row.price_bin_index,
        )
    });
    let mut previous: Option<(u64, usize, Side, usize, i32)> = None;
    let mut output = String::new();
    for row in rows {
        let key = (
            row.timeframe_secs,
            row.bar_index,
            row.side,
            row.scenario_index,
            row.price_bin_index,
        );
        if previous == Some(key) {
            return Err("the sparse distribution repeats a bar/side/scenario/bin key".to_owned());
        }
        previous = Some(key);
        let leverage = scenario_label(row.scenario_index)
            .map_err(|_| "invalid leverage scenario index".to_owned())?;
        let side = match row.side {
            Side::Long => "long",
            Side::Short => "short",
        };
        writeln!(
            output,
            "{{\"timeframe_secs\":{},\"bar_index\":{},\"side\":\"{}\",\"leverage_scenario_id\":\"{}\",\"price_bin_index\":{},\"pressure_mass_units\":\"{}\"}}",
            row.timeframe_secs,
            row.bar_index,
            side,
            leverage,
            row.price_bin_index,
            row.pressure_mass_units
        )
        .map_err(|_| "cannot render the sparse distribution".to_owned())?;
    }
    Ok(output)
}

/// The canonical grid identity hash and its provenance metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct ElpmGridIdentity {
    /// Stable SHA-256 over the quantized boundaries, representatives, and
    /// parameters.
    pub hash: Digest,
    /// Provenance metadata for the ELPM configuration block.
    pub metadata: Value,
}

/// Builds the canonical grid identity and the configuration provenance block.
///
/// # Errors
///
/// Returns a message when the grid cannot be built or serialized.
pub fn grid_identity(settings: ElpmSettings) -> Result<ElpmGridIdentity, String> {
    let grid = settings
        .grid()
        .map_err(|error| format!("cannot build the ELPM grid: {error}"))?;
    let boundaries = (settings.k_min()..=settings.k_max())
        .map(|k| {
            grid.boundary(k)
                .map(|value| json!(value))
                .ok_or_else(|| format!("the ELPM grid has no boundary at {k}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let representatives = (settings.k_min()..settings.k_max())
        .map(|k| {
            grid.representative(k)
                .map(|value| json!(value))
                .ok_or_else(|| format!("the ELPM grid has no representative at {k}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let canonical = json!({
        "schema": ELPM_CONFIG_SCHEMA,
        "grid": {
            "k_min": settings.k_min(),
            "k_max": settings.k_max(),
            "anchor": settings.anchor(),
            "multiplier": settings.multiplier(),
            "price_scale": settings.price_scale(),
            "boundaries": boundaries,
            "representatives": representatives
        }
    });
    let bytes = serde_json::to_vec(&canonical)
        .map_err(|error| format!("cannot encode the ELPM grid identity: {error}"))?;
    let hash = Digest::sha256(&bytes);
    let lookback: serde_json::Map<String, Value> = Timeframe::ALL
        .iter()
        .zip(settings.lookbacks())
        .map(|(timeframe, count)| (timeframe.code().to_owned(), json!(count)))
        .collect();
    let metadata = json!({
        "schema": ELPM_CONFIG_SCHEMA,
        "artifact_schema": ELPM_ARTIFACT_SCHEMA,
        "distribution_schema": ELPM_DISTRIBUTION_SCHEMA,
        "grid": {
            "k_min": settings.k_min(),
            "k_max": settings.k_max(),
            "anchor": settings.anchor(),
            "multiplier": settings.multiplier(),
            "price_scale": settings.price_scale(),
            "boundary_count": grid.boundary_count(),
            "bin_count": grid.bin_count(),
            "hash": hash.to_string()
        },
        "price_scale": settings.price_scale(),
        "mass_scale": settings.mass_scale(),
        "lookback": lookback
    });
    Ok(ElpmGridIdentity { hash, metadata })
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
/// `pressure_mass_units` is a decimal string preserving exact `u128` mass units.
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
            "{{\"bar_index\":{},\"side\":\"{}\",\"leverage_scenario_id\":\"{}\",\"price_bin_index\":{},\"pressure_mass_units\":\"{}\"}}",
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
            "{\"bar_index\":7,\"side\":\"long\",\"leverage_scenario_id\":\"5x\",\"price_bin_index\":-3,\"pressure_mass_units\":\"5\"}"
        );
        assert_eq!(
            lines[1],
            "{\"bar_index\":7,\"side\":\"short\",\"leverage_scenario_id\":\"100x\",\"price_bin_index\":2,\"pressure_mass_units\":\"9\"}"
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
    fn distribution_ndjson_preserves_large_u128_mass_as_a_decimal_string() {
        let row = ElpmDistributionRow {
            bar_index: 1,
            side: Side::Long,
            scenario_index: 0,
            price_bin_index: 0,
            pressure_mass_units: u128::MAX,
        };
        let text = distribution_ndjson(&[row]).expect("json");
        let value: serde_json::Value = serde_json::from_str(text.trim()).expect("record JSON");
        assert_eq!(
            value["pressure_mass_units"],
            serde_json::Value::String(u128::MAX.to_string())
        );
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
