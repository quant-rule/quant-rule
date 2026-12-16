use super::*;

fn stratum(instrument: &str, year: i32, timeframe: i64) -> StratumKey {
    StratumKey {
        instrument: instrument.to_owned(),
        year,
        timeframe,
    }
}

fn observation(block: i64, bar: u64, positive: bool, value: f64) -> Observation {
    Observation {
        stratum: stratum("EURUSD", 2023, 3600),
        block_id: block,
        bar_index: bar,
        positive,
        value,
    }
}

fn protocol_with_cells(count: usize) -> serde_json::Value {
    let mut cells = Vec::new();
    let a_ids = ["RVOL-CHAR-A-ABS", "RVOL-CHAR-A-RANGE"];
    let b_ids = ["RVOL-CHAR-B-ABS", "RVOL-CHAR-B-RANGE"];
    let c_ids = ["RVOL-CHAR-C-ABS", "RVOL-CHAR-C-RANGE"];
    let intervals = ["1-5", "6-10", "11-20", "21-40"];
    let mut metrics = Vec::new();
    let mut index = 0_usize;
    while index < 26 {
        let (cell_id, experiment, metric, timeframe, horizon) = if index < 2 {
            (
                a_ids[index].to_owned(),
                "A",
                if index == 0 {
                    "abs_return_atr"
                } else {
                    "range_atr"
                },
                "1h",
                20,
            )
        } else if index < 4 {
            let offset = index - 2;
            (
                b_ids[offset].to_owned(),
                "B",
                if offset == 0 {
                    "abs_return_atr"
                } else {
                    "range_atr"
                },
                "1h",
                20,
            )
        } else if index < 6 {
            let offset = index - 4;
            (
                c_ids[offset].to_owned(),
                "C",
                if offset == 0 {
                    "abs_return_atr"
                } else {
                    "range_atr"
                },
                "1h",
                20,
            )
        } else if index < 22 {
            let offset = index - 6;
            let ab = if offset < 8 { "A" } else { "B" };
            let within = offset % 8;
            let metric = if within.is_multiple_of(2) {
                "abs_return_atr"
            } else {
                "range_atr"
            };
            let metric_name = if metric == "abs_return_atr" {
                "ABS"
            } else {
                "RANGE"
            };
            let interval = intervals[within / 2];
            (
                format!("RVOL-CHAR-D-{ab}-{metric_name}-{interval}"),
                "D",
                if metric == "abs_return_atr" {
                    "segment_return_atr"
                } else {
                    "segment_range_atr"
                },
                "1h",
                40,
            )
        } else {
            let offset = index - 22;
            let ab = if offset < 2 { "A" } else { "B" };
            let within = offset % 2;
            let metric = if within == 0 {
                "abs_return_atr"
            } else {
                "range_atr"
            };
            let metric_name = if metric == "abs_return_atr" {
                "ABS"
            } else {
                "RANGE"
            };
            (
                format!("RVOL-CHAR-E-{ab}-{metric_name}"),
                "E",
                metric,
                "15m",
                20,
            )
        };
        metrics.push((cell_id, experiment, metric, timeframe, horizon));
        index += 1;
    }
    for (index, (cell_id, experiment, metric, timeframe, horizon)) in
        metrics.into_iter().enumerate()
    {
        if index >= count {
            break;
        }
        let mut cell = serde_json::json!({
            "claim_id": format!("CLM-{:04}", 9000 + index),
            "cell_id": cell_id,
            "experiment": experiment,
            "metric": metric,
            "timeframe": timeframe,
            "horizon_hours": horizon,
            "min_effect": 0.05
        });
        if cell_id.contains("-A-") || experiment == "A" {
            cell["cutpoints"] = serde_json::json!([1.1, 1.2, 1.3, 1.4]);
        }
        if cell_id.contains("-B-") || experiment == "B" || experiment == "C" {
            cell["tolerance"] = serde_json::json!(0.05);
        }
        if experiment == "C" {
            cell["threshold"] = serde_json::json!(1.5);
        }
        if experiment == "D" {
            let interval = intervals[index % intervals.len()];
            cell["interval"] = serde_json::json!(interval);
        }
        cells.push(cell);
    }
    serde_json::json!({
        "schema": SCHEMA,
        "correction": "bonferroni",
        "family_alpha": 0.05,
        "primary_cells": count,
        "draws": MIN_DRAWS,
        "seed": 7,
        "min_entries": 200,
        "min_clusters": 20,
        "min_non_overlap": 50,
        "min_matched_pairs": 200,
        "variance_sigma": 1.0,
        "design_effect": 1.5,
        "cells": cells
    })
}

#[test]
fn a_frozen_26_cell_protocol_validates_with_exact_correction() {
    let protocol = Protocol::parse(&protocol_with_cells(26)).expect("protocol");
    assert_eq!(protocol.primary_cells, 26);
    assert!((protocol.corrected_alpha - 0.05 / 26.0).abs() < 1e-15);
    assert!(protocol.z_corrected > 3.0);
    assert!((p_resolution_floor(protocol.draws) - 1.0 / 100_001.0).abs() < 1e-15);
}

#[test]
fn a_protocol_with_fewer_draws_or_mismatched_cells_is_rejected() {
    let mut value = protocol_with_cells(26);
    value["draws"] = serde_json::json!(99_999);
    assert!(Protocol::parse(&value).is_err());
    value["draws"] = serde_json::json!(100_000);
    value["primary_cells"] = serde_json::json!(25);
    let errors = Protocol::parse(&value).expect_err("mismatch");
    assert!(errors.iter().any(|error| error.contains("primary_cells")));
}

#[test]
fn a_4h_protocol_cell_is_rejected() {
    let mut value = protocol_with_cells(4);
    value["cells"][0]["timeframe"] = serde_json::json!("4h");
    let errors = Protocol::parse(&value).expect_err("4h");
    assert!(errors.iter().any(|error| error.contains("4h")));
}

#[test]
fn exact_segment_metrics_match_the_definition() {
    let closes = [10.0, 11.0, 9.0, 12.0, 15.0, 14.0, 13.0];
    let highs = [10.5, 11.5, 9.5, 12.5, 15.5, 14.5, 13.5];
    let lows = [9.5, 10.5, 8.5, 11.5, 14.5, 13.5, 12.5];
    let value = segment_return_atr(&closes, 2.0, 0, 1, 5).expect("segment return");
    assert!((value - 2.0).abs() < 1e-12, "{value}");
    let range = segment_range_atr(&highs, &lows, 2.0, 0, 1, 5).expect("segment range");
    assert!((range - 3.5).abs() < 1e-12, "{range}");
    assert!(segment_return_atr(&closes, 0.0, 0, 1, 5).is_none());
    assert!(segment_range_atr(&highs, &lows, 2.0, 5, 1, 5).is_none());
}

#[test]
fn whole_horizon_metrics_use_entry_atr() {
    let closes = [100.0, 105.0, 101.0, 103.0];
    let highs = [100.0, 106.0, 102.0, 104.0];
    let lows = [99.0, 100.0, 99.5, 101.0];
    assert!((forward_return_atr(&closes, 2.0, 0, 2).unwrap() - 0.5).abs() < 1e-12);
    assert!((forward_range_atr(&highs, &lows, 2.0, 0, 2).unwrap() - 3.25).abs() < 1e-12);
}

#[test]
fn block_id_uses_the_claim_block_length() {
    assert_eq!(block_id(0, 20), 0);
    assert_eq!(block_id(19, 20), 0);
    assert_eq!(block_id(20, 20), 1);
    assert_eq!(block_id(39, 40), 0);
    assert_eq!(block_len('D', 3600), 40);
    assert_eq!(block_len('E', 900), 80);
    assert_eq!(block_len('E', 3600), 20);
}

#[test]
fn cluster_contrast_uses_j_over_j_minus_one_and_influence_sums() {
    let mut data = Vec::new();
    for block in 0..4 {
        let effect = 1.0 + block as f64 * 0.1;
        data.push(observation(block, block as u64 * 20, true, effect));
        data.push(observation(block, block as u64 * 20, false, 0.0));
    }
    let result = contrast(&data, 0.0).expect("contrast");
    assert!((result.effect - 1.15).abs() < 1e-12);
    assert!(result.se > 0.0);
    let z = 2.0;
    let with_z = contrast(&data, z).expect("contrast");
    assert!((with_z.lcb - (with_z.effect - z * with_z.se)).abs() < 1e-12);
}

#[test]
fn a_single_cluster_stratum_is_not_defined() {
    let data = vec![observation(0, 0, true, 1.0), observation(0, 0, false, 0.0)];
    assert!(contrast(&data, 0.0).is_none());
}

#[test]
fn block_bootstrap_and_randomization_are_deterministic() {
    let mut data = Vec::new();
    for block in 0..12 {
        let offset = block as f64 * 0.01;
        data.push(observation(block, block as u64 * 20, true, 1.0 + offset));
        data.push(observation(block, block as u64 * 20, false, 0.5));
    }
    let first = randomization_p(&data, 7, 100_000).expect("p");
    let second = randomization_p(&data, 7, 100_000).expect("p");
    assert_eq!(first, second);
    assert!(first <= 1.0);
    assert!(first >= p_resolution_floor(100_000));
    let bootstrap = block_bootstrap_lcb(&data, 7, 100_000, 0.05 / 26.0).expect("lcb");
    assert!(bootstrap.is_finite());
    let shuffle_first = shuffle_p(&data, 7, 100_000).expect("shuffle");
    let shuffle_second = shuffle_p(&data, 7, 100_000).expect("shuffle");
    assert_eq!(shuffle_first, shuffle_second);
}

#[test]
fn a_paired_block_contrast_is_invariant_under_block_resampling() {
    let mut data = Vec::new();
    for block in 0..8 {
        data.push(observation(block, block as u64 * 20, true, 10.0));
        data.push(observation(block, block as u64 * 20, false, 0.0));
    }
    let p = randomization_p(&data, 3, 100_000).expect("p");
    assert_eq!(p, 1.0);
    let floor = p_resolution_floor(100_000);
    assert!(floor > 0.0 && floor < 0.000_02);
}

#[test]
fn non_overlapping_selection_uses_the_minimum_stride() {
    let data = vec![
        observation(0, 0, true, 1.0),
        observation(0, 0, false, 0.0),
        observation(0, 20, true, 1.0),
        observation(1, 40, true, 1.0),
    ];
    let selected = non_overlapping(&data, 40);
    let bars = selected.iter().map(|o| o.bar_index).collect::<Vec<_>>();
    assert_eq!(bars, vec![0, 0, 40]);
}

#[test]
fn purging_excludes_partition_year_and_gap_crossings() {
    assert!(is_purged(10, 20, Some(30), &[]));
    assert!(!is_purged(10, 20, Some(31), &[]));
    assert!(is_purged(10, 20, None, &[(15, 16)]));
    assert!(!is_purged(10, 20, None, &[(31, 32)]));
}

#[test]
fn matching_is_one_to_one_with_earliest_tie_break() {
    let events = vec![
        observation(0, 0, true, 1.50),
        observation(0, 20, true, 1.50),
    ];
    let controls = vec![
        observation(0, 30, false, 1.45),
        observation(0, 5, false, 1.45),
        observation(0, 10, false, 1.55),
    ];
    let (pairs, unmatched) = match_controls(&events, &controls, 0.06);
    assert_eq!(unmatched, 0);
    assert_eq!(pairs.len(), 2);
    assert_eq!(pairs[0].control.bar_index, 5);
    assert_eq!(pairs[1].control.bar_index, 10);
    assert!(
        pairs
            .iter()
            .all(|pair| pair.event.value != pair.control.value)
    );
    let (_, unmatched) = match_controls(&events, &controls[..1], 0.06);
    assert_eq!(unmatched, 1);
}

#[test]
fn preflight_counts_without_computing_an_effect() {
    let mut data = Vec::new();
    for block in 0..60 {
        for offset in 0..4 {
            let bar = block as u64 * 20 + offset;
            data.push(observation(block as i64, bar, true, 1.0));
            data.push(observation(block as i64, bar, false, 0.0));
        }
    }
    let preflight = Preflight::count(&data, 20, true);
    assert_eq!(preflight.entries, 480);
    assert_eq!(preflight.clusters, 60);
    assert_eq!(preflight.matched_pairs, 240);
    assert!(preflight.non_overlapping_windows >= 60);
    let protocol = Protocol::parse(&protocol_with_cells(26)).expect("protocol");
    assert!(preflight.passes(&protocol, true));
}

#[test]
fn power_gate_computes_the_mde() {
    let mde_value = mde(1.0, 200, 1.5, 0.05 / 26.0, 0.80).expect("mde");
    assert!(mde_value > 0.0);
    assert!(mde_value.is_finite());
    assert!(power_gate(mde_value + 0.01, 1.0, 200, 1.5, 0.05 / 26.0));
    assert!(!power_gate(mde_value * 0.5, 1.0, 200, 1.5, 0.05 / 26.0));
    assert!(mde(0.0, 200, 1.5, 0.05 / 26.0, 0.80).is_none());
}

#[test]
fn the_cli_writes_a_deterministic_result_and_stops_underpowered_cells() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-characterization-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp dir");
    let protocol = serde_json::json!({
        "schema": SCHEMA,
        "correction": "bonferroni",
        "family_alpha": 0.05,
        "primary_cells": 2,
        "draws": MIN_DRAWS,
        "seed": 7,
        "min_entries": 4,
        "min_clusters": 2,
        "min_non_overlap": 1,
        "min_matched_pairs": 1,
        "variance_sigma": 0.01,
        "design_effect": 1.5,
        "cells": [
            {
                "claim_id": "CLM-9000",
                "cell_id": "CELL-A",
                "experiment": "A",
                "metric": "abs_return_atr",
                "timeframe": "1h",
                "horizon_hours": 20,
                "min_effect": 0.05,
                "cutpoints": [1.1, 1.2, 1.3, 1.4]
            },
            {
                "claim_id": "CLM-9001",
                "cell_id": "CELL-B",
                "experiment": "B",
                "metric": "range_atr",
                "timeframe": "1h",
                "horizon_hours": 20,
                "min_effect": 0.1,
                "tolerance": 0.05
            }
        ]
    });
    let mut observations = Vec::new();
    for block in 0..4 {
        observations.push(serde_json::json!({
            "instrument": "EURUSD", "year": 2023, "timeframe_secs": 3600,
            "block_id": block, "bar_index": block * 20, "positive": true,
            "value": 1.0 + block as f64 * 0.1
        }));
        observations.push(serde_json::json!({
            "instrument": "EURUSD", "year": 2023, "timeframe_secs": 3600,
            "block_id": block, "bar_index": block * 20, "positive": false,
            "value": 0.0
        }));
    }
    let observations_doc = serde_json::json!({
        "schema": "quantrule.model-characterization-observations/v1",
        "cells": [
            {"cell_id": "CELL-A", "matched": false, "observations": observations}
        ]
    });
    let protocol_path = root.join("protocol.json");
    let observations_path = root.join("observations.json");
    let out_one = root.join("out-one");
    let out_two = root.join("out-two");
    std::fs::write(&protocol_path, protocol.to_string()).expect("protocol");
    std::fs::write(&observations_path, observations_doc.to_string()).expect("observations");
    let args = |out: &std::path::Path| {
        vec![
            "--protocol".to_owned(),
            protocol_path.display().to_string(),
            "--observations".to_owned(),
            observations_path.display().to_string(),
            "--out".to_owned(),
            out.display().to_string(),
        ]
    };
    crate::improvement::model_characterization::run_cli(&args(&out_one)).expect("first run");
    crate::improvement::model_characterization::run_cli(&args(&out_two)).expect("second run");
    let first = std::fs::read(out_one.join("characterization.json")).expect("result");
    let second = std::fs::read(out_two.join("characterization.json")).expect("result");
    assert_eq!(first, second, "the evidence output must be deterministic");
    let result: serde_json::Value = serde_json::from_slice(&first).expect("json");
    assert_eq!(result["protocol"]["p_resolution_floor"], 1.0 / 100_001.0);
    assert_eq!(result["cells"][0]["status"], "fail");
    assert_eq!(result["cells"][1]["status"], "underpowered");
    assert!(result["cells"][0].get("effect").is_some());
    assert!(result["cells"][1].get("effect").is_none());
    let _ = std::fs::remove_dir_all(&root);
}

fn extract_bundle() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-extract-bundle-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("bundle dir");
    let mut csv = String::from("timeframe_secs,bar,timestamp,open,high,low,close,atr,rvol_fast\n");
    let rvol = [
        1.0, 1.2, 1.5, 1.55, 1.56, 1.58, 1.6, 1.7, 1.8, 1.9, 2.0, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6,
        2.7, 2.8, 2.9, 3.0, 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9, 4.0,
    ];
    for (index, value) in rvol.iter().enumerate() {
        let close = 100.0 + 0.5 * index as f64;
        let timestamp = 1_672_531_200_i64 + index as i64 * 3600;
        csv.push_str(&format!(
            "3600,{index},{timestamp},{close},{},{},{close},2.0,{value}\n",
            close + 1.0,
            close - 1.0
        ));
    }
    std::fs::write(root.join("readings.csv"), csv).expect("readings");
    root
}

fn extraction_protocol() -> Protocol {
    let value = serde_json::json!({
        "schema": SCHEMA,
        "correction": "bonferroni",
        "family_alpha": 0.05,
        "primary_cells": 3,
        "draws": MIN_DRAWS,
        "seed": 7,
        "min_entries": 1,
        "min_clusters": 1,
        "min_non_overlap": 1,
        "min_matched_pairs": 1,
        "variance_sigma": 1.0,
        "design_effect": 1.5,
        "cells": [
            {
                "claim_id": "CLM-9000",
                "cell_id": "RVOL-CHAR-A-ABS",
                "experiment": "A",
                "metric": "abs_return_atr",
                "timeframe": "1h",
                "horizon_hours": 20,
                "min_effect": 0.05,
                "cutpoints": [1.1, 1.25, 1.4, 1.45]
            },
            {
                "claim_id": "CLM-9001",
                "cell_id": "RVOL-CHAR-B-ABS",
                "experiment": "B",
                "metric": "abs_return_atr",
                "timeframe": "1h",
                "horizon_hours": 20,
                "min_effect": 0.05,
                "tolerance": 0.05
            },
            {
                "claim_id": "CLM-9002",
                "cell_id": "RVOL-CHAR-D-A-ABS-1-5",
                "experiment": "D",
                "metric": "segment_return_atr",
                "timeframe": "1h",
                "horizon_hours": 40,
                "min_effect": 0.02,
                "cutpoints": [1.1, 1.25, 1.4, 1.45],
                "interval": "1-5"
            }
        ]
    });
    Protocol::parse(&value).expect("protocol")
}

#[test]
fn the_extractor_builds_a_group_observations_from_published_readings() {
    let root = extract_bundle();
    let protocol = extraction_protocol();
    let cell = &protocol.cells[0];
    let extracted = extract_cell(cell, &root, "EURUSD").expect("extract A");
    assert!(!extracted.matched);
    assert!(extracted.observations.len() >= 2);
    let high = extracted
        .observations
        .iter()
        .find(|observation| observation.positive && observation.bar_index == 2)
        .expect("high group bar 2");
    assert!((high.value - 5.0).abs() < 1e-12, "{}", high.value);
    let low = extracted
        .observations
        .iter()
        .find(|observation| !observation.positive && observation.bar_index == 0)
        .expect("low group bar 0");
    assert!((low.value - 5.0).abs() < 1e-12, "{}", low.value);
    assert_eq!(high.stratum.instrument, "EURUSD");
    assert_eq!(high.block_id, 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_extractor_matches_event_and_control_readings_within_tolerance() {
    let root = extract_bundle();
    let protocol = extraction_protocol();
    let cell = &protocol.cells[1];
    let extracted = extract_cell(cell, &root, "EURUSD").expect("extract B");
    assert!(extracted.matched);
    assert!(!extracted.observations.is_empty());
    let event = extracted
        .observations
        .iter()
        .find(|observation| observation.positive)
        .expect("event observation");
    let control = extracted
        .observations
        .iter()
        .find(|observation| !observation.positive)
        .expect("control observation");
    assert_eq!(event.bar_index, control.bar_index);
    assert_eq!(event.block_id, control.block_id);
    assert_eq!(event.stratum, control.stratum);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_extractor_uses_exact_segment_outcomes() {
    let root = extract_bundle();
    let protocol = extraction_protocol();
    let cell = &protocol.cells[2];
    let extracted = extract_cell(cell, &root, "EURUSD").expect("extract D");
    let high = extracted
        .observations
        .iter()
        .find(|observation| observation.positive && observation.bar_index == 2)
        .expect("high group D bar 2");
    // Segment (1,5) from bar 2: |C7 - C2| / ATR2 = |3.5 - 1.0| / 2 = 1.25.
    assert!((high.value - 1.25).abs() < 1e-12, "{}", high.value);
    assert_eq!(high.block_id, 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_extractor_purges_a_forward_window_crossing_the_year_boundary() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-extract-year-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("bundle");
    let mut csv = String::from("timeframe_secs,bar,timestamp,open,high,low,close,atr,rvol_fast\n");
    // 2023-12-31 20:00 UTC; a 20-bar window crosses into 2024.
    let start = 1_703_995_200_i64;
    for index in 0..25 {
        csv.push_str(&format!(
            "3600,{index},{},{},{},{},{},2.0,{}\n",
            start + index as i64 * 3600,
            100.0 + index as f64,
            101.0 + index as f64,
            99.0 + index as f64,
            100.0 + index as f64,
            if index == 0 { 1.0 } else { 1.6 }
        ));
    }
    std::fs::write(root.join("readings.csv"), csv).expect("readings");
    let protocol = extraction_protocol();
    let extracted = extract_cell(&protocol.cells[0], &root, "EURUSD").expect("extract");
    assert!(
        extracted.observations.is_empty(),
        "cross-year windows must be purged"
    );
    assert!(extracted.purged > 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_extractor_builds_c_interaction_observations_and_conditional_means() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-extract-c-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("bundle");
    let rvol = [
        1.0, 1.5, 1.55, 1.56, 1.4, 1.52, 1.45, 1.7, 1.72, 1.75, 1.8, 1.9, 2.0, 2.1, 2.2, 2.3, 2.4,
        2.5, 2.6, 2.7, 2.8, 2.9, 3.0, 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9, 4.0, 4.1, 4.2,
    ];
    let mut csv = String::from("timeframe_secs,bar,timestamp,open,high,low,close,atr,rvol_fast\n");
    for (index, value) in rvol.iter().enumerate() {
        let close = 100.0 + 0.5 * index as f64;
        let timestamp = 1_672_531_200_i64 + index as i64 * 3600;
        csv.push_str(&format!(
            "3600,{index},{timestamp},{close},{},{},{close},2.0,{value}\n",
            close + 1.0,
            close - 1.0
        ));
    }
    std::fs::write(root.join("readings.csv"), csv).expect("readings");
    let value = serde_json::json!({
        "schema": SCHEMA,
        "correction": "bonferroni",
        "family_alpha": 0.05,
        "primary_cells": 1,
        "draws": MIN_DRAWS,
        "seed": 7,
        "min_entries": 1,
        "min_clusters": 1,
        "min_non_overlap": 1,
        "min_matched_pairs": 1,
        "variance_sigma": 1.0,
        "design_effect": 1.5,
        "cells": [{
            "claim_id": "CLM-9003",
            "cell_id": "RVOL-CHAR-C-ABS",
            "experiment": "C",
            "metric": "abs_return_atr",
            "timeframe": "1h",
            "horizon_hours": 20,
            "min_effect": 0.05,
            "tolerance": 0.05,
            "threshold": 1.6
        }]
    });
    let protocol = Protocol::parse(&value).expect("protocol");
    let extracted = extract_cell(&protocol.cells[0], &root, "EURUSD").expect("extract C");
    assert!(extracted.matched);
    let high = extracted
        .observations
        .iter()
        .find(|observation| observation.positive)
        .expect("high interaction observation");
    let low = extracted
        .observations
        .iter()
        .find(|observation| !observation.positive)
        .expect("low interaction observation");
    assert_eq!(high.bar_index, 7);
    assert!(low.bar_index == 2 || low.bar_index == 5);
    assert!(high.value.is_finite() && low.value.is_finite());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_cli_can_extract_observations_from_a_published_bundle() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-cli-bundle-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("dir");
    let bundle = extract_bundle();
    let protocol = serde_json::json!({
        "schema": SCHEMA,
        "correction": "bonferroni",
        "family_alpha": 0.05,
        "primary_cells": 1,
        "draws": MIN_DRAWS,
        "seed": 7,
        "min_entries": 1000,
        "min_clusters": 1,
        "min_non_overlap": 1,
        "min_matched_pairs": 1,
        "variance_sigma": 1.0,
        "design_effect": 1.5,
        "cells": [{
            "claim_id": "CLM-9000",
            "cell_id": "RVOL-CHAR-A-ABS",
            "experiment": "A",
            "metric": "abs_return_atr",
            "timeframe": "1h",
            "horizon_hours": 20,
            "min_effect": 0.05,
            "cutpoints": [1.1, 1.25, 1.4, 1.45]
        }]
    });
    let protocol_path = root.join("protocol.json");
    std::fs::write(&protocol_path, protocol.to_string()).expect("protocol");
    let out = root.join("out");
    let args = vec![
        "--protocol".to_owned(),
        protocol_path.display().to_string(),
        "--bundle".to_owned(),
        format!("EURUSD={}", bundle.display()),
        "--out".to_owned(),
        out.display().to_string(),
    ];
    crate::improvement::model_characterization::run_cli(&args).expect("bundle extraction");
    let result: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(out.join("characterization.json")).expect("result"),
    )
    .expect("json");
    assert_eq!(result["cells"][0]["status"], "underpowered");
    assert!(result["cells"][0]["preflight"]["entries"].as_u64().unwrap() > 0);
    assert!(result["cells"][0]["purged"].as_u64().unwrap() > 0);
    let _ = std::fs::remove_dir_all(&bundle);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_extractor_builds_e_native_timeframe_observations() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-extract-e-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("bundle");
    let mut csv = String::from("timeframe_secs,bar,timestamp,open,high,low,close,atr,rvol_fast\n");
    for index in 0..120 {
        let close = 100.0 + 0.25 * index as f64;
        let timestamp = 1_672_531_200_i64 + index as i64 * 900;
        let rvol = if index % 2 == 0 { 1.0 } else { 1.5 };
        csv.push_str(&format!(
            "900,{index},{timestamp},{close},{},{},{close},2.0,{rvol}\n",
            close + 1.0,
            close - 1.0
        ));
    }
    std::fs::write(root.join("readings.csv"), csv).expect("readings");
    let value = serde_json::json!({
        "schema": SCHEMA,
        "correction": "bonferroni",
        "family_alpha": 0.05,
        "primary_cells": 1,
        "draws": MIN_DRAWS,
        "seed": 7,
        "min_entries": 1,
        "min_clusters": 1,
        "min_non_overlap": 1,
        "min_matched_pairs": 1,
        "variance_sigma": 1.0,
        "design_effect": 1.5,
        "cells": [{
            "claim_id": "CLM-9004",
            "cell_id": "RVOL-CHAR-E-A-ABS",
            "experiment": "E",
            "metric": "abs_return_atr",
            "timeframe": "15m",
            "horizon_hours": 20,
            "min_effect": 0.05,
            "cutpoints": [1.1, 1.25, 1.4, 1.45]
        }]
    });
    let protocol = Protocol::parse(&value).expect("protocol");
    let extracted = extract_cell(&protocol.cells[0], &root, "EURUSD").expect("extract E");
    assert_eq!(protocol.cells[0].horizon_bars, 80);
    assert!(!extracted.observations.is_empty());
    let first = &extracted.observations[0];
    assert_eq!(first.stratum.timeframe, 900);
    assert_eq!(first.block_id, 0);
    // 80-bar horizon bit: only entry bars up to index 39 have a complete window.
    assert!(
        extracted
            .observations
            .iter()
            .all(|observation| observation.bar_index < 40)
    );
    let _ = std::fs::remove_dir_all(&root);
}
