//! Frozen v2 protocol, cohort, and cohort-manifest validation.
//!
//! The v2 protocol requires an explicit cohort and the approved dependence/null
//! method fields in addition to the frozen cells. Historical v1 protocols are
//! rejected by schema, preventing silent mixing of the two evaluators.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::super::MIN_DRAWS;
use crate::research::stats::inverse_normal_cdf;

/// The v2 protocol schema.
pub const PROTOCOL_SCHEMA: &str = "quantrule.model-characterization/v2";

/// The v2 cohort-manifest schema.
pub const COHORT_MANIFEST_SCHEMA: &str = "quantrule.model-characterization-cohort/v2";

/// One declared analysis stratum.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StratumKey {
    /// Provenance instrument id.
    pub instrument: String,
    /// UTC calendar year.
    pub year: i32,
    /// Timeframe in seconds.
    pub timeframe_secs: i64,
}

/// Declared direction for a magnitude claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Higher-reading groups have greater forward magnitude.
    Positive,
    /// Higher-reading groups have lower forward magnitude.
    Negative,
}

/// Frozen statistical-method declarations for v2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Method {
    /// Pre-registered dependence scale multiples (must be `[1, 2, 3]`).
    pub scale_multiples: Vec<u64>,
    /// Primary dependence scale multiple (must be `2`).
    pub primary_scale_multiple: u64,
    /// HAC kernel (must be `bartlett`).
    pub hac_kernel: String,
    /// Randomization null (must be `block_wild_sign_flip`).
    pub randomization: String,
    /// Non-overlap offset policy (must be `all`).
    pub non_overlap_offsets: String,
    /// Separate chunk-shuffle policy (must be `retired`).
    pub shuffle_control: String,
}

/// Frozen pre-outcome power/variance assumption for one cell.
#[derive(Debug, Clone, PartialEq)]
pub struct PowerAssumption {
    /// Outcome standard deviation for reading contrasts.
    pub sigma: Option<f64>,
    /// Pair-difference standard deviation for matched event-control contrasts.
    pub sigma_difference: Option<f64>,
    /// High-stratum pair-difference standard deviation for C interaction.
    pub sigma_difference_high: Option<f64>,
    /// Low-stratum pair-difference standard deviation for C interaction.
    pub sigma_difference_low: Option<f64>,
    /// Frozen design-effect multiplier.
    pub design_effect: f64,
    /// Recorded source/justification of the variance assumption.
    pub variance_source: String,
}

/// The declared admissible cohort and its rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cohort {
    /// Declared instrument-year-timeframe strata, sorted canonically.
    pub strata: Vec<StratumKey>,
    /// Admissible UTC years by non-excluded instrument.
    pub admissible_years: BTreeMap<String, BTreeSet<i32>>,
    /// Instruments explicitly excluded from the cohort.
    pub excluded_instruments: BTreeSet<String>,
}

impl Cohort {
    /// Whether a stratum is declared in this cohort.
    #[must_use]
    pub fn contains(&self, stratum: &StratumKey) -> bool {
        self.strata.binary_search(stratum).is_ok()
    }
}

/// One frozen instrument-year bundle slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestSlice {
    /// Provenance instrument id.
    pub instrument: String,
    /// UTC calendar year.
    pub year: i32,
    /// Timeframes present in this bundle slice.
    pub timeframes_secs: Vec<i64>,
}

/// A frozen cohort manifest naming the exact bundle slices for a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CohortManifest {
    /// Declared slices, sorted canonically.
    pub slices: Vec<ManifestSlice>,
}

impl CohortManifest {
    /// Parse a v2 cohort manifest.
    pub fn parse(value: &Value) -> Result<Self, Vec<String>> {
        let mut errors = Vec::new();
        if value.get("schema").and_then(Value::as_str) != Some(COHORT_MANIFEST_SCHEMA) {
            errors.push(format!(
                "cohort manifest schema must be {COHORT_MANIFEST_SCHEMA}"
            ));
        }
        let Some(raw_slices) = value.get("slices").and_then(Value::as_array) else {
            errors.push("cohort manifest slices must be an array".to_owned());
            return Err(errors);
        };
        if raw_slices.is_empty() {
            errors.push("cohort manifest slices must be non-empty".to_owned());
        }
        let mut slices = Vec::with_capacity(raw_slices.len());
        let mut seen = BTreeSet::new();
        for (index, raw) in raw_slices.iter().enumerate() {
            let label = format!("slices[{index}]");
            let Some(object) = raw.as_object() else {
                errors.push(format!("{label} must be an object"));
                continue;
            };
            let Some(instrument) = object
                .get("instrument")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
            else {
                errors.push(format!("{label}.instrument must be non-empty"));
                continue;
            };
            let Some(year) = object
                .get("year")
                .and_then(Value::as_i64)
                .and_then(|value| i32::try_from(value).ok())
            else {
                errors.push(format!("{label}.year must be an integer"));
                continue;
            };
            let Some(raw_timeframes) = object.get("timeframes_secs").and_then(Value::as_array)
            else {
                errors.push(format!("{label}.timeframes_secs must be an array"));
                continue;
            };
            let mut timeframes = Vec::new();
            let mut seen_tf = BTreeSet::new();
            for timeframe in raw_timeframes {
                let Some(seconds) = timeframe.as_i64().filter(|value| *value > 0) else {
                    errors.push(format!(
                        "{label}.timeframes_secs must contain positive integers"
                    ));
                    continue;
                };
                if seen_tf.insert(seconds) {
                    timeframes.push(seconds);
                } else {
                    errors.push(format!("{label}.timeframes_secs has duplicate {seconds}"));
                }
            }
            if timeframes.is_empty() {
                errors.push(format!("{label}.timeframes_secs must be non-empty"));
            }
            if !seen.insert((instrument.clone(), year)) {
                errors.push(format!(
                    "cohort manifest has duplicate slice {instrument} {year}"
                ));
                continue;
            }
            timeframes.sort_unstable();
            slices.push(ManifestSlice {
                instrument,
                year,
                timeframes_secs: timeframes,
            });
        }
        slices.sort_by(|left, right| {
            (&left.instrument, left.year).cmp(&(&right.instrument, right.year))
        });
        if errors.is_empty() {
            Ok(Self { slices })
        } else {
            Err(errors)
        }
    }

    /// Validate that the manifest names exactly the protocol's declared strata.
    pub fn validate(&self, protocol: &Protocol) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        let expected = self
            .slices
            .iter()
            .flat_map(|slice| {
                slice.timeframes_secs.iter().map(|timeframe| StratumKey {
                    instrument: slice.instrument.clone(),
                    year: slice.year,
                    timeframe_secs: *timeframe,
                })
            })
            .collect::<BTreeSet<_>>();
        let declared = protocol
            .cohort
            .strata
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>();
        for missing in declared.difference(&expected) {
            errors.push(format!(
                "cohort manifest is missing declared stratum {} {} {}s",
                missing.instrument, missing.year, missing.timeframe_secs
            ));
        }
        for extra in expected.difference(&declared) {
            errors.push(format!(
                "cohort manifest names undeclared stratum {} {} {}s",
                extra.instrument, extra.year, extra.timeframe_secs
            ));
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// One frozen v2 primary cell.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// Claim id.
    pub claim_id: String,
    /// Cell id.
    pub cell_id: String,
    /// Experiment letter `A`, `B`, `C`, `D`, or `E`.
    pub experiment: char,
    /// Metric name.
    pub metric: String,
    /// Timeframe in seconds.
    pub timeframe_secs: i64,
    /// Forward horizon in bars.
    pub horizon_bars: i64,
    /// Minimum effect in ATR.
    pub min_effect: f64,
    /// Declared direction.
    pub direction: Direction,
    /// Exact D intervals.
    pub intervals: Vec<(usize, usize)>,
    /// The cell's exact D interval.
    pub interval: Option<(usize, usize)>,
    /// Frozen value-group cut points (scalar fallback).
    pub cutpoints: Vec<f64>,
    /// Frozen per-instrument cut points.
    pub cutpoints_by_instrument: BTreeMap<String, Vec<f64>>,
    /// Matching tolerance (scalar fallback).
    pub tolerance: Option<f64>,
    /// Per-instrument matching tolerance.
    pub tolerance_by_instrument: BTreeMap<String, f64>,
    /// Reading threshold for a C cell (scalar fallback).
    pub threshold: Option<f64>,
    /// Per-instrument C threshold.
    pub threshold_by_instrument: BTreeMap<String, f64>,
    /// Frozen pre-outcome power/variance assumption.
    pub power: PowerAssumption,
}

impl Cell {
    /// Whether this cell is a reading (value-group) contrast rather than a
    /// matched event-control contrast.
    #[must_use]
    pub fn is_reading_cell(&self) -> bool {
        self.experiment == 'A' || self.cell_id.contains("-A-")
    }

    /// Whether this cell requires a matching tolerance.
    #[must_use]
    pub fn needs_tolerance(&self) -> bool {
        matches!(self.experiment, 'B' | 'C') || self.cell_id.contains("-B-")
    }
}

/// A validated frozen v2 protocol.
#[derive(Debug, Clone, PartialEq)]
pub struct Protocol {
    /// Family-wise alpha.
    pub family_alpha: f64,
    /// Number of primary cells.
    pub primary_cells: usize,
    /// Bonferroni corrected alpha.
    pub corrected_alpha: f64,
    /// Exact two-sided normal critical value.
    pub z_corrected: f64,
    /// Minimum draws for every control.
    pub draws: usize,
    /// Recorded domain seed.
    pub seed: u64,
    /// Per-stratum minimum eligible units/entries.
    pub min_entries: usize,
    /// Per-stratum minimum distinct coverage time blocks.
    pub min_clusters: usize,
    /// Per-stratum minimum non-overlapping windows.
    pub min_non_overlap: usize,
    /// Per-stratum minimum matched pairs for matched cells.
    pub min_matched_pairs: usize,
    /// Approved method declarations.
    pub method: Method,
    /// Declared admissible cohort.
    pub cohort: Cohort,
    /// Frozen primary cells.
    pub cells: Vec<Cell>,
}

impl Protocol {
    /// Parse and validate a v2 protocol document.
    pub fn parse(value: &Value) -> Result<Self, Vec<String>> {
        let mut errors = Vec::new();
        if value.get("schema").and_then(Value::as_str) != Some(PROTOCOL_SCHEMA) {
            errors.push(format!("schema must be {PROTOCOL_SCHEMA}"));
        }
        if value.get("correction").and_then(Value::as_str) != Some("bonferroni") {
            errors.push("correction must be bonferroni".to_owned());
        }
        let family_alpha = value
            .get("family_alpha")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if !(0.0..1.0).contains(&family_alpha) || family_alpha == 0.0 {
            errors.push("family_alpha must be in (0, 1)".to_owned());
        }
        let primary_cells = value
            .get("primary_cells")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(0);
        let draws = value
            .get("draws")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(0);
        if draws < MIN_DRAWS {
            errors.push(format!("draws must be at least {MIN_DRAWS}"));
        }
        let seed = value
            .get("seed")
            .and_then(Value::as_u64)
            .unwrap_or(u64::MAX);
        if seed == u64::MAX {
            errors.push("seed must be a non-negative integer below u64::MAX".to_owned());
        }
        let method = parse_method(value.get("method"), &mut errors);
        let min = |key: &str, errors: &mut Vec<String>| {
            let value = value
                .get(key)
                .and_then(Value::as_u64)
                .and_then(|value| usize::try_from(value).ok())
                .unwrap_or(0);
            if value == 0 {
                errors.push(format!("{key} must be a positive integer"));
            }
            value
        };
        let min_entries = min("min_entries", &mut errors);
        let min_clusters = min("min_clusters", &mut errors);
        let min_non_overlap = min("min_non_overlap", &mut errors);
        let min_matched_pairs = min("min_matched_pairs", &mut errors);
        let cohort = match parse_cohort(value.get("cohort"), &mut errors) {
            Some(cohort) => cohort,
            None => {
                if errors.is_empty() {
                    errors.push("cohort is required".to_owned());
                }
                return Err(errors);
            }
        };
        let Some(raw_cells) = value.get("cells").and_then(Value::as_array) else {
            errors.push("cells must be an array".to_owned());
            return Err(errors);
        };
        if primary_cells != raw_cells.len() || primary_cells == 0 {
            errors.push("primary_cells must equal the number of frozen cells".to_owned());
        }
        let mut cells = Vec::with_capacity(raw_cells.len());
        let mut seen = BTreeSet::new();
        for (index, raw) in raw_cells.iter().enumerate() {
            if let Some(cell) = parse_cell(raw, index, &mut errors) {
                if !seen.insert(cell.cell_id.clone()) {
                    errors.push(format!(
                        "cells[{index}].cell_id duplicate: {}",
                        cell.cell_id
                    ));
                }
                cells.push(cell);
            }
        }
        let cohort_timeframes = cohort
            .strata
            .iter()
            .map(|stratum| stratum.timeframe_secs)
            .collect::<BTreeSet<_>>();
        for cell in &cells {
            if !cohort_timeframes.contains(&cell.timeframe_secs) {
                errors.push(format!(
                    "cell {} timeframe {}s has no declared cohort stratum",
                    cell.cell_id, cell.timeframe_secs
                ));
            }
        }
        let corrected_alpha = if primary_cells > 0 {
            family_alpha / primary_cells as f64
        } else {
            0.0
        };
        let z_corrected = inverse_normal_cdf(1.0 - corrected_alpha / 2.0);
        let protocol = Self {
            family_alpha,
            primary_cells,
            corrected_alpha,
            z_corrected,
            draws,
            seed: if seed == u64::MAX { 0 } else { seed },
            min_entries,
            min_clusters,
            min_non_overlap,
            min_matched_pairs,
            method,
            cohort,
            cells,
        };
        if errors.is_empty() {
            Ok(protocol)
        } else {
            Err(errors)
        }
    }
}

fn parse_method(value: Option<&Value>, errors: &mut Vec<String>) -> Method {
    let Some(object) = value.and_then(Value::as_object) else {
        errors.push("method must be an object".to_owned());
        return Method {
            scale_multiples: Vec::new(),
            primary_scale_multiple: 0,
            hac_kernel: String::new(),
            randomization: String::new(),
            non_overlap_offsets: String::new(),
            shuffle_control: String::new(),
        };
    };
    let scale_multiples = object
        .get("scale_multiples")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_u64)
                .filter(|value| *value > 0)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if scale_multiples != vec![1, 2, 3] {
        errors.push("method.scale_multiples must be [1, 2, 3]".to_owned());
    }
    let primary_scale_multiple = object
        .get("primary_scale_multiple")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if primary_scale_multiple != 2 {
        errors.push("method.primary_scale_multiple must be 2".to_owned());
    }
    let text = |key: &str, expected: &str, errors: &mut Vec<String>| {
        let actual = object
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if actual != expected {
            errors.push(format!("method.{key} must be {expected}"));
        }
        actual
    };
    let hac_kernel = text("hac_kernel", "bartlett", errors);
    let randomization = text("randomization", "block_wild_sign_flip", errors);
    let non_overlap_offsets = text("non_overlap_offsets", "all", errors);
    let shuffle_control = text("shuffle_control", "retired", errors);
    Method {
        scale_multiples,
        primary_scale_multiple,
        hac_kernel,
        randomization,
        non_overlap_offsets,
        shuffle_control,
    }
}

fn parse_cohort(value: Option<&Value>, errors: &mut Vec<String>) -> Option<Cohort> {
    let object = value.and_then(Value::as_object)?;
    let mut strata = Vec::new();
    let mut seen_strata = BTreeSet::new();
    if let Some(raw_strata) = object.get("strata").and_then(Value::as_array) {
        for (index, raw) in raw_strata.iter().enumerate() {
            let label = format!("cohort.strata[{index}]");
            let Some(item) = raw.as_object() else {
                errors.push(format!("{label} must be an object"));
                continue;
            };
            let Some(instrument) = item
                .get("instrument")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
            else {
                errors.push(format!("{label}.instrument must be non-empty"));
                continue;
            };
            let Some(year) = item
                .get("year")
                .and_then(Value::as_i64)
                .and_then(|value| i32::try_from(value).ok())
            else {
                errors.push(format!("{label}.year must be an integer"));
                continue;
            };
            let Some(timeframe_secs) = item
                .get("timeframe_secs")
                .and_then(Value::as_i64)
                .filter(|value| *value > 0)
            else {
                errors.push(format!("{label}.timeframe_secs must be positive"));
                continue;
            };
            let key = StratumKey {
                instrument,
                year,
                timeframe_secs,
            };
            if !seen_strata.insert(key.clone()) {
                errors.push(format!("{label} duplicates a declared stratum"));
            } else {
                strata.push(key);
            }
        }
    } else {
        errors.push("cohort.strata must be an array".to_owned());
    }
    if strata.is_empty() {
        errors.push("cohort.strata must be non-empty".to_owned());
    }
    let mut excluded_instruments = BTreeSet::new();
    if let Some(raw_excluded) = object.get("excluded_instruments").and_then(Value::as_array) {
        for value in raw_excluded {
            let Some(instrument) = value
                .as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
            else {
                errors
                    .push("cohort.excluded_instruments must contain non-empty strings".to_owned());
                continue;
            };
            if !excluded_instruments.insert(instrument.to_owned()) {
                errors.push(format!(
                    "cohort.excluded_instruments duplicates {instrument}"
                ));
            }
        }
    } else {
        errors.push("cohort.excluded_instruments must be an array".to_owned());
    }
    let mut admissible_years: BTreeMap<String, BTreeSet<i32>> = BTreeMap::new();
    if let Some(raw_years) = object.get("admissible_years").and_then(Value::as_object) {
        for (instrument, raw_values) in raw_years {
            let Some(values) = raw_values.as_array() else {
                errors.push(format!(
                    "cohort.admissible_years.{instrument} must be an array"
                ));
                continue;
            };
            let mut years = BTreeSet::new();
            for value in values {
                let Some(year) = value.as_i64().and_then(|value| i32::try_from(value).ok()) else {
                    errors.push(format!(
                        "cohort.admissible_years.{instrument} must contain integers"
                    ));
                    continue;
                };
                if !years.insert(year) {
                    errors.push(format!(
                        "cohort.admissible_years.{instrument} duplicates {year}"
                    ));
                }
            }
            if years.is_empty() {
                errors.push(format!(
                    "cohort.admissible_years.{instrument} must be non-empty"
                ));
            }
            if excluded_instruments.contains(instrument) && !years.is_empty() {
                errors.push(format!(
                    "cohort excludes {instrument} but also lists admissible years"
                ));
            }
            admissible_years.insert(instrument.clone(), years);
        }
    } else {
        errors.push("cohort.admissible_years must be an object".to_owned());
    }
    strata.sort();
    for stratum in &strata {
        if excluded_instruments.contains(&stratum.instrument) {
            errors.push(format!(
                "cohort stratum uses excluded instrument {}",
                stratum.instrument
            ));
        }
        let Some(years) = admissible_years.get(&stratum.instrument) else {
            errors.push(format!(
                "cohort stratum instrument {} has no admissible_years entry",
                stratum.instrument
            ));
            continue;
        };
        if !years.contains(&stratum.year) {
            errors.push(format!(
                "cohort stratum {} {} is not in admissible years",
                stratum.instrument, stratum.year
            ));
        }
    }
    for (instrument, years) in &admissible_years {
        if excluded_instruments.contains(instrument) {
            continue;
        }
        for year in years {
            let declared = strata
                .iter()
                .any(|stratum| stratum.instrument == *instrument && stratum.year == *year);
            if !declared {
                errors.push(format!(
                    "cohort admissible instrument-year {instrument} {year} has no declared stratum"
                ));
            }
        }
    }
    Some(Cohort {
        strata,
        admissible_years,
        excluded_instruments,
    })
}

fn parse_cell(raw: &Value, index: usize, errors: &mut Vec<String>) -> Option<Cell> {
    let Some(object) = raw.as_object() else {
        errors.push(format!("cells[{index}] must be an object"));
        return None;
    };
    let text = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_owned);
    let claim_id = text("claim_id").unwrap_or_default();
    let cell_id = text("cell_id").unwrap_or_default();
    let experiment = text("experiment").and_then(|value| value.chars().next());
    let metric = text("metric").unwrap_or_default();
    let timeframe = text("timeframe").unwrap_or_default();
    let timeframe_secs = match timeframe.as_str() {
        "15m" => 900,
        "1h" => 3600,
        "4h" => {
            errors.push(format!(
                "cells[{index}].timeframe 4h is deferred and rejected"
            ));
            return None;
        }
        _ => {
            errors.push(format!("cells[{index}].timeframe must be 15m or 1h"));
            return None;
        }
    };
    if claim_id.trim().is_empty() {
        errors.push(format!("cells[{index}].claim_id must be non-empty"));
    }
    if cell_id.trim().is_empty() {
        errors.push(format!("cells[{index}].cell_id must be non-empty"));
    }
    let horizon = object
        .get("horizon_hours")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let horizon_bars = match (experiment, timeframe_secs) {
        (Some('A' | 'B' | 'C'), 3600) if horizon == 20.0 => 20,
        (Some('D'), 3600) if horizon == 40.0 => 40,
        (Some('E'), 900) if horizon == 20.0 => 80,
        (Some('E'), 3600) if horizon == 20.0 => 20,
        _ => {
            errors.push(format!(
                "cells[{index}] horizon/timeframe is not supported by the frozen protocol"
            ));
            0
        }
    };
    let min_effect = object
        .get("min_effect")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if !min_effect.is_finite() || min_effect <= 0.0 {
        errors.push(format!("cells[{index}].min_effect must be positive"));
    }
    let direction = match text("direction").as_deref() {
        Some("positive") => Direction::Positive,
        Some("negative") => Direction::Negative,
        _ => {
            errors.push(format!(
                "cells[{index}].direction must be positive or negative"
            ));
            Direction::Positive
        }
    };
    let reading_cell = experiment == Some('A') || cell_id.contains("-A-");
    let power = parse_power_assumption(
        object.get("power_assumption"),
        index,
        reading_cell,
        experiment == Some('C'),
        errors,
    );
    let intervals = match experiment {
        Some('D') => {
            let expected = [(1_usize, 5_usize), (6, 10), (11, 20), (21, 40)];
            if !matches!(metric.as_str(), "segment_return_atr" | "segment_range_atr") {
                errors.push(format!(
                    "cells[{index}] D metric must be an exact segment metric"
                ));
            }
            expected.to_vec()
        }
        Some('A' | 'B' | 'C' | 'E') => {
            if !matches!(metric.as_str(), "abs_return_atr" | "range_atr") {
                errors.push(format!(
                    "cells[{index}] metric must be abs_return_atr or range_atr"
                ));
            }
            Vec::new()
        }
        _ => {
            errors.push(format!(
                "cells[{index}].experiment must be A, B, C, D, or E"
            ));
            Vec::new()
        }
    };
    let interval = if experiment == Some('D') {
        explicit_interval(object, &cell_id).or_else(|| {
            errors.push(format!(
                "cells[{index}] D cell needs an exact interval (1-5, 6-10, 11-20, or 21-40)"
            ));
            None
        })
    } else {
        None
    };
    let cutpoints = object
        .get("cutpoints")
        .and_then(Value::as_array)
        .map(|values| values.iter().filter_map(Value::as_f64).collect::<Vec<_>>())
        .unwrap_or_default();
    let cutpoints_by_instrument =
        parse_cutpoint_map(object.get("cutpoints_by_instrument"), index, errors);
    if reading_cell {
        let has_scalar = cutpoints.len() == 4 && cutpoints.windows(2).all(|pair| pair[0] < pair[1]);
        let has_map = !cutpoints_by_instrument.is_empty()
            && cutpoints_by_instrument
                .values()
                .all(|values| values.len() == 4 && values.windows(2).all(|pair| pair[0] < pair[1]));
        if !has_scalar && !has_map {
            errors.push(format!(
                "cells[{index}] A cell needs four strictly increasing cutpoints"
            ));
        }
    }
    let tolerance = object.get("tolerance").and_then(Value::as_f64);
    let tolerance_by_instrument = parse_number_map(
        object.get("tolerance_by_instrument"),
        index,
        "tolerance",
        errors,
    );
    let needs_tolerance = matches!(experiment, Some('B' | 'C')) || cell_id.contains("-B-");
    if needs_tolerance
        && !tolerance.is_some_and(|value| value.is_finite() && value > 0.0)
        && tolerance_by_instrument.is_empty()
    {
        errors.push(format!(
            "cells[{index}] B/C cell needs a positive tolerance"
        ));
    }
    if tolerance_by_instrument
        .values()
        .any(|value| !value.is_finite() || *value <= 0.0)
    {
        errors.push(format!(
            "cells[{index}].tolerance_by_instrument must be positive"
        ));
    }
    let threshold = object.get("threshold").and_then(Value::as_f64);
    let threshold_by_instrument = parse_number_map(
        object.get("threshold_by_instrument"),
        index,
        "threshold",
        errors,
    );
    if experiment == Some('C')
        && !threshold.is_some_and(|value| value.is_finite() && value > 0.0)
        && threshold_by_instrument.is_empty()
    {
        errors.push(format!("cells[{index}] C cell needs a positive threshold"));
    }
    if threshold_by_instrument
        .values()
        .any(|value| !value.is_finite() || *value <= 0.0)
    {
        errors.push(format!(
            "cells[{index}].threshold_by_instrument must be positive"
        ));
    }
    Some(Cell {
        claim_id,
        cell_id,
        experiment: experiment.unwrap_or('?'),
        metric,
        timeframe_secs,
        horizon_bars,
        min_effect,
        direction,
        intervals,
        interval,
        cutpoints,
        cutpoints_by_instrument,
        tolerance,
        tolerance_by_instrument,
        threshold,
        threshold_by_instrument,
        power,
    })
}

fn parse_power_assumption(
    value: Option<&Value>,
    index: usize,
    reading_cell: bool,
    interaction: bool,
    errors: &mut Vec<String>,
) -> PowerAssumption {
    let Some(object) = value.and_then(Value::as_object) else {
        errors.push(format!("cells[{index}].power_assumption must be an object"));
        return PowerAssumption {
            sigma: None,
            sigma_difference: None,
            sigma_difference_high: None,
            sigma_difference_low: None,
            design_effect: 0.0,
            variance_source: String::new(),
        };
    };
    let positive = |key: &str, errors: &mut Vec<String>| -> Option<f64> {
        let parsed = object
            .get(key)
            .and_then(Value::as_f64)
            .filter(|number| number.is_finite() && *number > 0.0);
        if parsed.is_none() {
            errors.push(format!(
                "cells[{index}].power_assumption.{key} must be positive and finite"
            ));
        }
        parsed
    };
    let mut sigma = None;
    let mut sigma_difference = None;
    let mut sigma_difference_high = None;
    let mut sigma_difference_low = None;
    if reading_cell {
        sigma = positive("sigma", errors);
    } else if interaction {
        sigma_difference_high = positive("sigma_difference_high", errors);
        sigma_difference_low = positive("sigma_difference_low", errors);
    } else {
        sigma_difference = positive("sigma_difference", errors);
    }
    let design_effect = object
        .get("design_effect")
        .and_then(Value::as_f64)
        .filter(|number| number.is_finite() && *number > 0.0)
        .unwrap_or_else(|| {
            errors.push(format!(
                "cells[{index}].power_assumption.design_effect must be positive and finite"
            ));
            0.0
        });
    let variance_source = object
        .get("variance_source")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            errors.push(format!(
                "cells[{index}].power_assumption.variance_source must be non-empty"
            ));
            ""
        })
        .to_owned();
    PowerAssumption {
        sigma,
        sigma_difference,
        sigma_difference_high,
        sigma_difference_low,
        design_effect,
        variance_source,
    }
}

fn parse_cutpoint_map(
    value: Option<&Value>,
    index: usize,
    errors: &mut Vec<String>,
) -> BTreeMap<String, Vec<f64>> {
    let Some(object) = value.and_then(Value::as_object) else {
        return BTreeMap::new();
    };
    let mut map = BTreeMap::new();
    for (instrument, raw) in object {
        let Some(values) = raw.as_array() else {
            errors.push(format!(
                "cells[{index}].cutpoints_by_instrument.{instrument} must be an array"
            ));
            continue;
        };
        let values = values.iter().filter_map(Value::as_f64).collect::<Vec<_>>();
        map.insert(instrument.clone(), values);
    }
    map
}

fn parse_number_map(
    value: Option<&Value>,
    index: usize,
    name: &str,
    errors: &mut Vec<String>,
) -> BTreeMap<String, f64> {
    let Some(object) = value.and_then(Value::as_object) else {
        return BTreeMap::new();
    };
    let mut map = BTreeMap::new();
    for (instrument, raw) in object {
        let Some(number) = raw.as_f64() else {
            errors.push(format!(
                "cells[{index}].{name}_by_instrument.{instrument} must be a number"
            ));
            continue;
        };
        map.insert(instrument.clone(), number);
    }
    map
}

fn explicit_interval(
    object: &serde_json::Map<String, Value>,
    cell_id: &str,
) -> Option<(usize, usize)> {
    if let Some(text) = object.get("interval").and_then(Value::as_str)
        && let Some((a, b)) = text.split_once('-')
        && let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>())
        && matches!((a, b), (1, 5) | (6, 10) | (11, 20) | (21, 40))
    {
        return Some((a, b));
    }
    for suffix in ["1-5", "6-10", "11-20", "21-40"] {
        if cell_id.ends_with(suffix) {
            let (a, b) = suffix.split_once('-')?;
            return Some((a.parse().ok()?, b.parse().ok()?));
        }
    }
    None
}
