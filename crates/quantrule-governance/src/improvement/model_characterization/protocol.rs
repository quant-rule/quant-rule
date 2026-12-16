//! Frozen RVOL characterization protocol and cell validation.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{MIN_DRAWS, SCHEMA};
use crate::research::stats::inverse_normal_cdf;

/// One frozen primary claim cell.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// Claim id.
    pub claim_id: String,
    /// Claim cell id, for example `RVOL-CHAR-A-ABS`.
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
    /// Exact D intervals, when applicable.
    pub intervals: Vec<(usize, usize)>,
    /// The cell's exact D interval, when applicable.
    pub interval: Option<(usize, usize)>,
    /// Frozen four value-group cut points for an A cell (scalar fallback).
    pub cutpoints: Vec<f64>,
    /// Frozen per-instrument cut points for an A cell.
    pub cutpoints_by_instrument: BTreeMap<String, Vec<f64>>,
    /// Frozen matching tolerance for a B or C cell (scalar fallback).
    pub tolerance: Option<f64>,
    /// Frozen per-instrument matching tolerance.
    pub tolerance_by_instrument: BTreeMap<String, f64>,
    /// Frozen high/low reading threshold for a C cell (scalar fallback).
    pub threshold: Option<f64>,
    /// Frozen per-instrument high/low reading threshold.
    pub threshold_by_instrument: BTreeMap<String, f64>,
}

/// A validated frozen family protocol.
#[derive(Debug, Clone, PartialEq)]
pub struct Protocol {
    /// Family-wise alpha.
    pub family_alpha: f64,
    /// Number of primary cells.
    pub primary_cells: usize,
    /// Bonferroni corrected alpha.
    pub corrected_alpha: f64,
    /// Exact two-sided normal critical value `z_(1 - alpha_corr/2)`.
    pub z_corrected: f64,
    /// Randomization/shuffle/bootstrap draws per control.
    pub draws: usize,
    /// Recorded domain seed.
    pub seed: u64,
    /// Count-only preflight minima.
    pub min_entries: usize,
    /// Minimum clusters.
    pub min_clusters: usize,
    /// Minimum non-overlapping windows.
    pub min_non_overlap: usize,
    /// Minimum matched pairs.
    pub min_matched_pairs: usize,
    /// Frozen pre-outcome variance assumption.
    pub variance_sigma: f64,
    /// Frozen design-effect convention.
    pub design_effect: f64,
    /// Frozen primary cells.
    pub cells: Vec<Cell>,
}

impl Protocol {
    /// Parse and validate a frozen protocol document.
    pub fn parse(value: &Value) -> Result<Self, Vec<String>> {
        let mut errors = Vec::new();
        if value.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
            errors.push(format!("schema must be {SCHEMA}"));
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
            .unwrap_or(0) as usize;
        let draws = value.get("draws").and_then(Value::as_u64).unwrap_or(0) as usize;
        if draws < MIN_DRAWS {
            errors.push(format!("draws must be at least {MIN_DRAWS}"));
        }
        let seed = value
            .get("seed")
            .and_then(Value::as_u64)
            .unwrap_or(u64::MAX);
        if seed == u64::MAX {
            errors.push("seed must be a non-negative integer".to_owned());
        }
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
            let cell = match parse_cell(raw, index, &mut errors) {
                Some(cell) => cell,
                None => continue,
            };
            if !seen.insert(cell.cell_id.clone()) {
                errors.push(format!(
                    "cells[{index}].cell_id duplicate: {}",
                    cell.cell_id
                ));
            }
            cells.push(cell);
        }
        let min = |key: &str, errors: &mut Vec<String>| {
            let value = value
                .get(key)
                .and_then(Value::as_u64)
                .map(|value| value as usize)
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
        let variance_sigma = value
            .get("variance_sigma")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if !variance_sigma.is_finite() || variance_sigma <= 0.0 {
            errors.push("variance_sigma must be a positive finite number".to_owned());
        }
        let design_effect = value
            .get("design_effect")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if !design_effect.is_finite() || design_effect <= 0.0 {
            errors.push("design_effect must be a positive finite number".to_owned());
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
            variance_sigma,
            design_effect,
            cells,
        };
        if errors.is_empty() {
            Ok(protocol)
        } else {
            Err(errors)
        }
    }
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
    let intervals = match experiment {
        Some('D') => {
            let expected = [(1_usize, 5_usize), (6, 10), (11, 20), (21, 40)];
            let metric_ok = matches!(metric.as_str(), "segment_return_atr" | "segment_range_atr");
            if !metric_ok {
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
    let is_a_cell = experiment == Some('A') || cell_id.contains("-A-");
    if is_a_cell {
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
            "cells[{index}] tolerance_by_instrument must be positive"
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
            "cells[{index}] threshold_by_instrument must be positive"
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
        intervals,
        interval,
        cutpoints,
        cutpoints_by_instrument,
        tolerance,
        tolerance_by_instrument,
        threshold,
        threshold_by_instrument,
    })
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
