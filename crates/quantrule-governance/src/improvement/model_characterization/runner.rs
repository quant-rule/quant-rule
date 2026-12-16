//! CLI runner for a prepared RVOL characterization observation file.
//!
//! The runner validates a frozen protocol, runs the count-only preflight and
//! power gate first, and only then computes outcome statistics for passing
//! cells. It never reads a model bundle, a raw candle file, or the clock.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{
    Cell, Observation, Preflight, Protocol, StratumKey, block_bootstrap_lcb, contrast, mde,
    non_overlapping, p_resolution_floor, power_gate, randomization_p, shuffle_p,
};

const OBSERVATIONS_SCHEMA: &str = "quantrule.model-characterization-observations/v1";

struct Args {
    protocol: String,
    observations: String,
    out: String,
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut protocol = None;
    let mut observations = None;
    let mut out = None;
    let mut index = 0;
    while index < raw.len() {
        match raw[index].as_str() {
            "--protocol" => {
                protocol = raw.get(index + 1).cloned();
                index += 2;
            }
            "--observations" => {
                observations = raw.get(index + 1).cloned();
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
        observations: observations.ok_or_else(|| "--observations is required".to_owned())?,
        out: out.ok_or_else(|| "--out is required".to_owned())?,
    })
}

fn read_json(path: &str) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot parse {path}: {error}"))
}

#[derive(Clone)]
struct CellObservations {
    matched: bool,
    observations: Vec<Observation>,
}

fn read_observations(path: &str) -> Result<BTreeMap<String, CellObservations>, String> {
    let document = read_json(path)?;
    if document.get("schema").and_then(Value::as_str) != Some(OBSERVATIONS_SCHEMA) {
        return Err(format!("observations schema must be {OBSERVATIONS_SCHEMA}"));
    }
    let cells = document
        .get("cells")
        .and_then(Value::as_array)
        .ok_or_else(|| "observations.cells must be an array".to_owned())?;
    let mut map = BTreeMap::new();
    for (index, raw) in cells.iter().enumerate() {
        let label = format!("cells[{index}]");
        let cell_id = raw
            .get("cell_id")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{label}.cell_id is required"))?
            .to_owned();
        let matched = raw.get("matched").and_then(Value::as_bool).unwrap_or(false);
        let raw_observations = raw
            .get("observations")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("{label}.observations must be an array"))?;
        let mut observations = Vec::with_capacity(raw_observations.len());
        for (item_index, item) in raw_observations.iter().enumerate() {
            let item_label = format!("{label}.observations[{item_index}]");
            let instrument = item
                .get("instrument")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("{item_label}.instrument is required"))?;
            let year = item
                .get("year")
                .and_then(Value::as_i64)
                .and_then(|value| i32::try_from(value).ok())
                .ok_or_else(|| format!("{item_label}.year is required"))?;
            let timeframe = item
                .get("timeframe_secs")
                .and_then(Value::as_i64)
                .ok_or_else(|| format!("{item_label}.timeframe_secs is required"))?;
            let block_id = item
                .get("block_id")
                .and_then(Value::as_i64)
                .ok_or_else(|| format!("{item_label}.block_id is required"))?;
            let bar_index = item
                .get("bar_index")
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("{item_label}.bar_index is required"))?;
            let positive = item
                .get("positive")
                .and_then(Value::as_bool)
                .ok_or_else(|| format!("{item_label}.positive is required"))?;
            let value = item
                .get("value")
                .and_then(Value::as_f64)
                .filter(|value| value.is_finite())
                .ok_or_else(|| format!("{item_label}.value must be finite"))?;
            observations.push(Observation {
                stratum: StratumKey {
                    instrument: instrument.to_owned(),
                    year,
                    timeframe,
                },
                block_id,
                bar_index,
                positive,
                value,
            });
        }
        if map
            .insert(
                cell_id.clone(),
                CellObservations {
                    matched,
                    observations,
                },
            )
            .is_some()
        {
            return Err(format!("duplicate observation cell {cell_id}"));
        }
    }
    Ok(map)
}

fn stride(cell: &Cell) -> u64 {
    if cell.experiment == 'D' {
        40
    } else {
        u64::try_from(cell.horizon_bars).unwrap_or(1)
    }
}

fn evaluate_cell(cell: &Cell, protocol: &Protocol, observations: &CellObservations) -> Value {
    let preflight = Preflight::count(
        &observations.observations,
        stride(cell),
        observations.matched,
    );
    let preflight_pass = preflight.passes(protocol, observations.matched);
    let mde_value = mde(
        protocol.variance_sigma,
        preflight.entries,
        protocol.design_effect,
        protocol.corrected_alpha,
        0.80,
    );
    let power_pass = power_gate(
        cell.min_effect,
        protocol.variance_sigma,
        preflight.entries,
        protocol.design_effect,
        protocol.corrected_alpha,
    );
    let base = json!({
        "cell_id": cell.cell_id,
        "claim_id": cell.claim_id,
        "experiment": cell.experiment.to_string(),
        "metric": cell.metric,
        "timeframe_secs": cell.timeframe_secs,
        "horizon_bars": cell.horizon_bars,
        "min_effect": cell.min_effect,
        "preflight": {
            "entries": preflight.entries,
            "clusters": preflight.clusters,
            "non_overlapping_windows": preflight.non_overlapping_windows,
            "matched_pairs": preflight.matched_pairs,
            "passes": preflight_pass
        },
        "power": {
            "mde": mde_value,
            "passes": power_pass,
            "variance_sigma": protocol.variance_sigma,
            "design_effect": protocol.design_effect
        }
    });
    if !preflight_pass || !power_pass {
        let mut document = base;
        document["status"] = json!("underpowered");
        return document;
    }
    let Some(stats) = contrast(&observations.observations, protocol.z_corrected) else {
        let mut document = base;
        document["status"] = json!("inconclusive");
        return document;
    };
    let bootstrap = block_bootstrap_lcb(
        &observations.observations,
        protocol.seed,
        protocol.draws,
        protocol.corrected_alpha,
    );
    let random_p = randomization_p(&observations.observations, protocol.seed, protocol.draws);
    let shuffle = shuffle_p(&observations.observations, protocol.seed, protocol.draws);
    let non_overlap_observations = non_overlapping(&observations.observations, stride(cell));
    let non_overlap = contrast(&non_overlap_observations, protocol.z_corrected);
    let controls_pass = random_p.is_some_and(|p| p <= protocol.corrected_alpha)
        && shuffle.is_some_and(|p| p <= protocol.corrected_alpha);
    let sensitivity_pass = bootstrap.is_some_and(|value| value > 0.0)
        && non_overlap.is_some_and(|value| value.lcb > 0.0 && value.effect > 0.0);
    let verdict =
        stats.lcb > 0.0 && stats.effect >= cell.min_effect && controls_pass && sensitivity_pass;
    let mut document = base;
    document["status"] = json!(if verdict { "pass" } else { "fail" });
    document["effect"] = json!(stats.effect);
    document["se"] = json!(stats.se);
    document["lcb"] = json!(stats.lcb);
    document["bootstrap_lcb"] = json!(bootstrap);
    document["randomization_p"] = json!(random_p);
    document["shuffle_p"] = json!(shuffle);
    document["non_overlapping"] = json!(non_overlap.map(|value| json!({
        "effect": value.effect,
        "se": value.se,
        "lcb": value.lcb
    })));
    document["passes_minimum_effect"] = json!(stats.effect >= cell.min_effect);
    document["passes_controls"] = json!(controls_pass);
    document["passes_sensitivity"] = json!(sensitivity_pass);
    document
}

/// Run `qr-governance improvement model-characterization`.
pub fn run_cli(raw: &[String]) -> Result<(), String> {
    let args = parse_args(raw)?;
    let protocol_value = read_json(&args.protocol)?;
    let protocol = Protocol::parse(&protocol_value).map_err(|errors| errors.join("; "))?;
    let observation_map = read_observations(&args.observations)?;
    let mut cells = Vec::with_capacity(protocol.cells.len());
    for cell in &protocol.cells {
        let observations =
            observation_map
                .get(&cell.cell_id)
                .cloned()
                .unwrap_or(CellObservations {
                    matched: matches!(cell.experiment, 'B' | 'C')
                        || (cell.experiment == 'D' && cell.cell_id.contains("-B")),
                    observations: Vec::new(),
                });
        cells.push(evaluate_cell(cell, &protocol, &observations));
    }
    let document = json!({
        "schema": "quantrule.model-characterization-result/v1",
        "protocol": {
            "family_alpha": protocol.family_alpha,
            "primary_cells": protocol.primary_cells,
            "corrected_alpha": protocol.corrected_alpha,
            "z_corrected": protocol.z_corrected,
            "draws": protocol.draws,
            "seed": protocol.seed,
            "randomization_seed": protocol.seed,
            "shuffle_seed": protocol.seed.wrapping_add(1),
            "bootstrap_seed": protocol.seed.wrapping_add(2),
            "p_resolution_floor": p_resolution_floor(protocol.draws),
            "variance_sigma": protocol.variance_sigma,
            "design_effect": protocol.design_effect,
            "methods": {
                "correction": "bonferroni",
                "p_value": "(1 + extreme) / (1 + draws)",
                "cluster_se": "sum over strata of J/(J-1) * sum_cluster(influence)^2",
                "bootstrap": "within-stratum block resampling; empirical alpha_corr/2 lower bound",
                "randomization": "within-stratum block resampling with replacement",
                "shuffle": "within-stratum contiguous block chunks; Fisher-Yates shuffle"
            }
        },
        "cells": cells
    });
    let out = Path::new(&args.out);
    fs::create_dir_all(out).map_err(|error| format!("cannot create {}: {error}", out.display()))?;
    let target = out.join("characterization.json");
    let text = serde_json::to_string_pretty(&document)
        .map_err(|error| format!("cannot encode result: {error}"))?;
    fs::write(&target, format!("{text}\n"))
        .map_err(|error| format!("cannot write {}: {error}", target.display()))?;
    println!("wrote {}", target.display());
    Ok(())
}
