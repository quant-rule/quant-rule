//! CLI runner for the v2 RVOL characterization evaluator.
//!
//! Bundles are validated against the frozen protocol cohort and manifest
//! before extraction. The runner writes a separate
//! `characterization-v2.json` and never touches v1 outputs.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::RESULT_SCHEMA;
use super::evaluate::evaluate_cell;
use super::extract::{
    BundleBars, ExtractedCellV2, ExtractedData, MatchedPairObservation, PurgeCounts,
    ReadingObservation, extract_cell, load_bundle_bars, validate_bundle_cohort,
};
use super::protocol::{CohortManifest, ManifestSlice, Protocol};

struct Args {
    protocol: String,
    manifest: String,
    bundles: Vec<(String, i32, String)>,
    out: String,
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut protocol = None;
    let mut manifest = None;
    let mut bundles = Vec::new();
    let mut out = None;
    let mut index = 0;
    while index < raw.len() {
        match raw[index].as_str() {
            "--protocol" => {
                protocol = raw.get(index + 1).cloned();
                index += 2;
            }
            "--manifest" => {
                manifest = raw.get(index + 1).cloned();
                index += 2;
            }
            "--bundle" => {
                let raw_bundle = raw
                    .get(index + 1)
                    .cloned()
                    .ok_or_else(|| "--bundle needs INSTRUMENT=YEAR:DIR".to_owned())?;
                let (instrument, rest) = raw_bundle
                    .split_once('=')
                    .ok_or_else(|| "--bundle must be INSTRUMENT=YEAR:DIR".to_owned())?;
                let (year, dir) = rest
                    .split_once(':')
                    .ok_or_else(|| "--bundle must be INSTRUMENT=YEAR:DIR".to_owned())?;
                let instrument = instrument.trim();
                let year = year
                    .trim()
                    .parse::<i32>()
                    .map_err(|_| "--bundle year must be an integer".to_owned())?;
                let dir = dir.trim();
                if instrument.is_empty() || dir.is_empty() {
                    return Err("--bundle must be INSTRUMENT=YEAR:DIR".to_owned());
                }
                bundles.push((instrument.to_owned(), year, dir.to_owned()));
                index += 2;
            }
            "--out" => {
                out = raw.get(index + 1).cloned();
                index += 2;
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(Args {
        protocol: protocol.ok_or_else(|| "--protocol is required".to_owned())?,
        manifest: manifest.ok_or_else(|| "--manifest is required".to_owned())?,
        bundles,
        out: out.ok_or_else(|| "--out is required".to_owned())?,
    })
}

fn read_json(path: &str) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot parse {path}: {error}"))
}

enum CombinedData {
    Reading(Vec<ReadingObservation>),
    Matched(Vec<MatchedPairObservation>),
}

struct CombinedCell {
    data: CombinedData,
    purge: PurgeCounts,
    missing_reading: usize,
    unmatched_events: usize,
}

impl CombinedCell {
    fn new(reading: bool) -> Self {
        Self {
            data: if reading {
                CombinedData::Reading(Vec::new())
            } else {
                CombinedData::Matched(Vec::new())
            },
            purge: PurgeCounts::default(),
            missing_reading: 0,
            unmatched_events: 0,
        }
    }

    fn add(&mut self, extracted: ExtractedCellV2) -> Result<(), String> {
        match (&mut self.data, extracted.data) {
            (CombinedData::Reading(target), ExtractedData::Reading(source)) => {
                target.extend(source);
            }
            (CombinedData::Matched(target), ExtractedData::Matched(source)) => {
                target.extend(source);
            }
            _ => return Err("extracted data kind does not match cell design".to_owned()),
        }
        self.purge.gap_or_missing_window += extracted.purge.gap_or_missing_window;
        self.purge.year_or_partition_boundary += extracted.purge.year_or_partition_boundary;
        self.purge.unavailable_outcome += extracted.purge.unavailable_outcome;
        self.missing_reading += extracted.missing_reading;
        self.unmatched_events += extracted.unmatched_events;
        Ok(())
    }

    fn finish(self) -> ExtractedCellV2 {
        let data = match self.data {
            CombinedData::Reading(observations) => ExtractedData::Reading(observations),
            CombinedData::Matched(pairs) => ExtractedData::Matched(pairs),
        };
        ExtractedCellV2 {
            data,
            purge: self.purge,
            missing_reading: self.missing_reading,
            unmatched_events: self.unmatched_events,
        }
    }
}

fn cohort_json(protocol: &Protocol, manifest: &CohortManifest) -> Value {
    let strata = protocol
        .cohort
        .strata
        .iter()
        .map(|stratum| {
            json!({
                "instrument": stratum.instrument,
                "year": stratum.year,
                "timeframe_secs": stratum.timeframe_secs
            })
        })
        .collect::<Vec<_>>();
    let slices = manifest
        .slices
        .iter()
        .map(|slice| {
            json!({
                "instrument": slice.instrument,
                "year": slice.year,
                "timeframes_secs": slice.timeframes_secs
            })
        })
        .collect::<Vec<_>>();
    json!({
        "declared_strata": strata,
        "excluded_instruments": protocol.cohort.excluded_instruments,
        "admissible_years": protocol.cohort.admissible_years,
        "manifest_slices": slices
    })
}

fn validate_bundle_set(
    args: &Args,
    protocol: &Protocol,
    manifest: &CohortManifest,
) -> Result<BTreeMap<(String, i32), BundleBars>, String> {
    let expected = manifest
        .slices
        .iter()
        .map(|slice| ((slice.instrument.clone(), slice.year), slice))
        .collect::<BTreeMap<_, _>>();
    let mut dirs = BTreeMap::<(String, i32), String>::new();
    for (instrument, year, dir) in &args.bundles {
        let key = (instrument.clone(), *year);
        if dirs.insert(key.clone(), dir.clone()).is_some() {
            return Err(format!("duplicate bundle for {} {year}", key.0));
        }
    }
    for key in expected.keys() {
        if !dirs.contains_key(key) {
            return Err(format!("missing bundle for {} {}", key.0, key.1));
        }
    }
    for key in dirs.keys() {
        if !expected.contains_key(key) {
            return Err(format!("undeclared bundle for {} {}", key.0, key.1));
        }
    }
    let mut loaded = BTreeMap::new();
    for (key, dir) in dirs {
        let bars = load_bundle_bars(Path::new(&dir)).map_err(|error| format!("{dir}: {error}"))?;
        validate_bundle_cohort(protocol, &key.0, key.1, &bars)
            .map_err(|error| format!("{dir}: {error}"))?;
        let slice: &ManifestSlice = expected
            .get(&key)
            .ok_or_else(|| format!("missing manifest slice for {} {}", key.0, key.1))?;
        let mut manifest_timeframes = slice.timeframes_secs.clone();
        manifest_timeframes.sort_unstable();
        if bars.available_timeframes() != manifest_timeframes {
            return Err(format!(
                "bundle {dir} timeframes {:?} do not match manifest {:?}",
                bars.available_timeframes(),
                manifest_timeframes
            ));
        }
        loaded.insert(key, bars);
    }
    Ok(loaded)
}

/// Run `qr-governance improvement model-characterization-v2`.
pub fn run_cli(raw: &[String]) -> Result<(), String> {
    let args = parse_args(raw)?;
    let protocol_value = read_json(&args.protocol)?;
    let protocol = Protocol::parse(&protocol_value).map_err(|errors| errors.join("; "))?;
    let manifest_value = read_json(&args.manifest)?;
    let manifest = CohortManifest::parse(&manifest_value).map_err(|errors| errors.join("; "))?;
    manifest
        .validate(&protocol)
        .map_err(|errors| errors.join("; "))?;
    let loaded = validate_bundle_set(&args, &protocol, &manifest)?;
    let mut cells = Vec::with_capacity(protocol.cells.len());
    for cell in &protocol.cells {
        let mut combined = CombinedCell::new(cell.is_reading_cell());
        for slice in &manifest.slices {
            if !slice.timeframes_secs.contains(&cell.timeframe_secs) {
                continue;
            }
            let key = (slice.instrument.clone(), slice.year);
            let bars = loaded
                .get(&key)
                .ok_or_else(|| format!("missing loaded bundle for {} {}", key.0, key.1))?;
            let extracted = extract_cell(cell, &protocol, &slice.instrument, slice.year, bars)
                .map_err(|error| format!("{}: {error}", cell.cell_id))?;
            combined.add(extracted)?;
        }
        cells.push(evaluate_cell(cell, &protocol, &combined.finish()));
    }
    let document = json!({
        "schema": RESULT_SCHEMA,
        "evaluator": {
            "version": "v2",
            "hac_kernel": protocol.method.hac_kernel,
            "scale_multiples": protocol.method.scale_multiples,
            "primary_scale_multiple": protocol.method.primary_scale_multiple,
            "randomization": protocol.method.randomization,
            "non_overlap_offsets": protocol.method.non_overlap_offsets,
            "shuffle_control": protocol.method.shuffle_control
        },
        "protocol": {
            "schema": super::PROTOCOL_SCHEMA,
            "family_alpha": protocol.family_alpha,
            "primary_cells": protocol.primary_cells,
            "corrected_alpha": protocol.corrected_alpha,
            "z_corrected": protocol.z_corrected,
            "draws": protocol.draws,
            "seed": protocol.seed,
            "randomization_seed": protocol.seed,
            "bootstrap_seed": protocol.seed.wrapping_add(2),
            "p_resolution_floor": 1.0 / (protocol.draws as f64 + 1.0),
            "min_entries": protocol.min_entries,
            "min_clusters": protocol.min_clusters,
            "min_non_overlap": protocol.min_non_overlap,
            "min_matched_pairs": protocol.min_matched_pairs
        },
        "cohort": cohort_json(&protocol, &manifest),
        "cells": cells
    });
    let out = Path::new(&args.out);
    fs::create_dir_all(out).map_err(|error| format!("cannot create {}: {error}", out.display()))?;
    let target = out.join("characterization-v2.json");
    let text = serde_json::to_string_pretty(&document)
        .map_err(|error| format!("cannot encode result: {error}"))?;
    fs::write(&target, format!("{text}\n"))
        .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    println!("wrote {}", target.display());
    Ok(())
}
