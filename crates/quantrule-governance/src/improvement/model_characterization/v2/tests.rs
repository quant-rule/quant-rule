use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

use super::*;
use crate::improvement::model_characterization::SCHEMA as V1_SCHEMA;

const START: i64 = 1_672_531_200;

fn method_json() -> Value {
    json!({
        "scale_multiples": [1, 2, 3],
        "primary_scale_multiple": 2,
        "hac_kernel": "bartlett",
        "randomization": "block_wild_sign_flip",
        "non_overlap_offsets": "all",
        "shuffle_control": "retired"
    })
}

fn cohort(timeframe_secs: i64) -> Value {
    json!({
        "strata": [{
            "instrument": "EURUSD",
            "year": 2023,
            "timeframe_secs": timeframe_secs
        }],
        "admissible_years": {"EURUSD": [2023]},
        "excluded_instruments": ["GOOGLUSUSD"]
    })
}

fn protocol_json(cells: Vec<Value>, cohort: Value) -> Value {
    let primary_cells = cells.len();
    json!({
        "schema": PROTOCOL_SCHEMA,
        "correction": "bonferroni",
        "family_alpha": 0.05,
        "primary_cells": primary_cells,
        "draws": 100_000,
        "seed": 7,
        "method": method_json(),
        "cohort": cohort,
        "cells": cells
    })
}

fn a_cell(timeframe: &str) -> Value {
    let experiment = if timeframe == "15m" { "E" } else { "A" };
    let cell_id = if timeframe == "15m" {
        "T-E-A-ABS"
    } else {
        "T-A-ABS"
    };
    json!({
        "claim_id": "CLM-T",
        "cell_id": cell_id,
        "experiment": experiment,
        "metric": "abs_return_atr",
        "timeframe": timeframe,
        "horizon_hours": 20,
        "min_effect": 0.05,
        "direction": "positive",
        "cutpoints": [0.9, 1.1, 1.4, 1.7]
    })
}

fn b_cell() -> Value {
    json!({
        "claim_id": "CLM-T",
        "cell_id": "T-B-ABS",
        "experiment": "B",
        "metric": "abs_return_atr",
        "timeframe": "1h",
        "horizon_hours": 20,
        "min_effect": 0.05,
        "direction": "positive",
        "tolerance": 0.1
    })
}

fn temporary_bundle(timeframe_secs: i64, timestamps: &[i64], rvol: &[f64]) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-v2-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("temp dir");
    let mut csv = String::from("timeframe_secs,bar,timestamp,open,high,low,close,atr,rvol_fast\n");
    for (index, timestamp) in timestamps.iter().enumerate() {
        let close = 100.0 + 0.5 * index as f64;
        let value = rvol.get(index).copied().unwrap_or(1.0);
        csv.push_str(&format!(
            "{timeframe_secs},{index},{timestamp},{close},{},{},{close},2.0,{value}\n",
            close + 1.0,
            close - 1.0
        ));
    }
    fs::write(root.join("readings.csv"), csv).expect("readings");
    root
}

fn consecutive(count: usize, timeframe_secs: i64) -> Vec<i64> {
    (0..count)
        .map(|index| START + index as i64 * timeframe_secs)
        .collect()
}

fn parsed(value: Value) -> Protocol {
    Protocol::parse(&value).expect("valid protocol")
}

#[test]
fn protocol_v2_rejects_v1_schema_and_enforces_cohort_fields() {
    let value = protocol_json(vec![a_cell("1h")], cohort(3600));
    let protocol = parsed(value.clone());
    assert_eq!(protocol.cells.len(), 1);
    assert!(protocol.cohort.contains(&StratumKey {
        instrument: "EURUSD".to_owned(),
        year: 2023,
        timeframe_secs: 3600,
    }));

    let mut v1 = value.clone();
    v1["schema"] = json!(V1_SCHEMA);
    let errors = Protocol::parse(&v1).expect_err("v1 schema must be rejected by v2");
    assert!(errors.iter().any(|error| error.contains("schema")));

    let mut excluded = value;
    excluded["cohort"]["excluded_instruments"] = json!(["EURUSD"]);
    let errors = Protocol::parse(&excluded).expect_err("excluded instrument stratum must fail");
    assert!(errors.iter().any(|error| error.contains("excluded")));
}

#[test]
fn cohort_manifest_must_match_declared_strata_exactly() {
    let protocol = parsed(protocol_json(vec![a_cell("1h")], cohort(3600)));
    let valid = json!({
        "schema": COHORT_MANIFEST_SCHEMA,
        "slices": [{
            "instrument": "EURUSD",
            "year": 2023,
            "timeframes_secs": [3600]
        }]
    });
    let manifest = CohortManifest::parse(&valid).expect("manifest");
    manifest.validate(&protocol).expect("exact manifest");

    let extra = json!({
        "schema": COHORT_MANIFEST_SCHEMA,
        "slices": [
            {"instrument": "EURUSD", "year": 2023, "timeframes_secs": [3600]},
            {"instrument": "GOOGLUSUSD", "year": 2023, "timeframes_secs": [3600]}
        ]
    });
    let manifest = CohortManifest::parse(&extra).expect("parse extra");
    let errors = manifest.validate(&protocol).expect_err("extra must fail");
    assert!(errors.iter().any(|error| error.contains("undeclared")));

    let missing = json!({
        "schema": COHORT_MANIFEST_SCHEMA,
        "slices": []
    });
    assert!(CohortManifest::parse(&missing).is_err());
}

#[test]
fn extract_a_retains_all_five_value_groups() {
    let protocol = parsed(protocol_json(vec![a_cell("1h")], cohort(3600)));
    let cell = &protocol.cells[0];
    let timestamps = consecutive(30, 3600);
    let mut rvol = vec![1.0; 30];
    for (index, value) in [0.8, 0.95, 1.0, 1.2, 1.3, 1.5, 1.6, 1.8, 1.9, 2.0]
        .into_iter()
        .enumerate()
    {
        rvol[index] = value;
    }
    let root = temporary_bundle(3600, &timestamps, &rvol);
    let loaded = load_bundle_bars(&root).expect("load");
    let extracted = extract_cell(cell, &protocol, "EURUSD", 2023, &loaded).expect("extract A");
    let ExtractedData::Reading(observations) = extracted.data else {
        panic!("expected reading observations");
    };
    assert_eq!(observations.len(), 10);
    let mut counts = BTreeMap::<u8, usize>::new();
    for observation in &observations {
        *counts.entry(observation.group).or_insert(0) += 1;
        assert!((observation.outcome.value - 5.0).abs() < 1e-12);
        assert_eq!(
            observation.outcome.time.window_end_timestamp,
            observation.outcome.time.timestamp + 20 * 3600
        );
    }
    for group in 0..=4 {
        assert!(
            counts.get(&group).copied().unwrap_or(0) > 0,
            "group {group}"
        );
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn matched_pairs_keep_event_and_control_times() {
    let protocol = parsed(protocol_json(vec![b_cell()], cohort(3600)));
    let cell = &protocol.cells[0];
    let timestamps = consecutive(30, 3600);
    let mut rvol = vec![2.0; 30];
    for (index, value) in [1.0, 1.6, 1.65, 1.7, 1.72, 1.75, 1.8, 1.85, 1.9, 1.95]
        .into_iter()
        .enumerate()
    {
        rvol[index] = value;
    }
    let root = temporary_bundle(3600, &timestamps, &rvol);
    let loaded = load_bundle_bars(&root).expect("load");
    let extracted = extract_cell(cell, &protocol, "EURUSD", 2023, &loaded).expect("extract B");
    let ExtractedData::Matched(pairs) = extracted.data else {
        panic!("expected matched pairs");
    };
    assert_eq!(pairs.len(), 1);
    let pair = &pairs[0];
    assert!(!pair.pair_id.is_empty());
    assert_eq!(pair.event.time.bar_index, 1);
    assert_eq!(pair.control.time.bar_index, 2);
    assert_eq!(pair.event.time.timestamp, START + 3600);
    assert_eq!(pair.control.time.timestamp, START + 2 * 3600);
    assert_ne!(pair.event.time.timestamp, pair.control.time.timestamp);
    assert_eq!(
        pair.event.time.window_end_timestamp,
        pair.event.time.timestamp + 20 * 3600
    );
    assert_eq!(
        pair.control.time.window_end_timestamp,
        pair.control.time.timestamp + 20 * 3600
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn timestamp_gap_purges_crossing_15m_windows() {
    let protocol = parsed(protocol_json(vec![a_cell("15m")], cohort(900)));
    let cell = &protocol.cells[0];
    let mut timestamps = Vec::with_capacity(200);
    for index in 0..200_i64 {
        let shift = if index >= 40 { 86_400 } else { 0 };
        timestamps.push(START + index * 900 + shift);
    }
    let rvol = (0..200)
        .map(|index| match index % 5 {
            0 => 0.8,
            1 => 1.0,
            2 => 1.2,
            3 => 1.5,
            _ => 1.8,
        })
        .collect::<Vec<_>>();
    let root = temporary_bundle(900, &timestamps, &rvol);
    let loaded = load_bundle_bars(&root).expect("load");
    let extracted = extract_cell(cell, &protocol, "EURUSD", 2023, &loaded).expect("extract E-A");
    let ExtractedData::Reading(observations) = extracted.data else {
        panic!("expected reading observations");
    };
    assert_eq!(observations.len(), 80);
    assert!(
        observations
            .iter()
            .all(|observation| observation.outcome.time.bar_index >= 40)
    );
    assert_eq!(extracted.purge.gap_or_missing_window, 120);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn loader_rejects_non_monotonic_and_off_phase_timestamps() {
    let root = temporary_bundle(3600, &[START, START + 7200, START + 3600], &[1.0, 1.0, 1.0]);
    assert!(load_bundle_bars(&root).is_err());
    let _ = fs::remove_dir_all(root);
    let root = temporary_bundle(3600, &[START, START + 3600, START + 5400], &[1.0, 1.0, 1.0]);
    assert!(load_bundle_bars(&root).is_err());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn bundle_cohort_rejects_undeclared_year_and_instrument() {
    let protocol = parsed(protocol_json(vec![a_cell("1h")], cohort(3600)));
    let timestamps = consecutive(25, 3600);
    let root = temporary_bundle(3600, &timestamps, &[1.0; 25]);
    let loaded = load_bundle_bars(&root).expect("load");
    let errors = extract_cell(&protocol.cells[0], &protocol, "GOOGLUSUSD", 2023, &loaded)
        .expect_err("excluded instrument must fail");
    assert!(errors.contains("outside the declared cohort"));

    let next_year = 1_704_067_200_i64;
    let next_timestamps = (0..25)
        .map(|index| next_year + index * 3600)
        .collect::<Vec<_>>();
    let other = temporary_bundle(3600, &next_timestamps, &[1.0; 25]);
    let loaded_other = load_bundle_bars(&other).expect("load other");
    let errors = validate_bundle_cohort(&protocol, "EURUSD", 2023, &loaded_other)
        .expect_err("undeclared year must fail");
    assert!(errors.contains("outside declared year"));
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(other);
}

#[test]
fn non_overlap_counts_one_window_per_matched_pair() {
    let stratum = StratumKey {
        instrument: "EURUSD".to_owned(),
        year: 2023,
        timeframe_secs: 3600,
    };
    let pair = |bar_index: u64| MatchedPairObservation {
        pair_id: format!("pair-{bar_index}"),
        stratum: stratum.clone(),
        group: 1,
        event: ObservedValue {
            time: ObservationTime {
                bar_index,
                timestamp: START + bar_index as i64 * 3600,
                window_end_timestamp: START + (bar_index as i64 + 20) * 3600,
            },
            value: 1.0,
        },
        control: ObservedValue {
            time: ObservationTime {
                bar_index: bar_index + 100,
                timestamp: START + (bar_index as i64 + 100) * 3600,
                window_end_timestamp: START + (bar_index as i64 + 120) * 3600,
            },
            value: 0.5,
        },
    };
    let pairs = vec![pair(0), pair(5), pair(20), pair(25)];
    let selected = non_overlapping_pair_indices(&pairs, 20);
    assert_eq!(selected, vec![0, 2]);
    assert_eq!(non_overlapping_pair_count(&pairs, 20), 2);
    assert_eq!(selected.len() * 2, 4, "two pairs, not four rows");
}

fn observation_time(bar_index: u64, timestamp: i64) -> ObservationTime {
    ObservationTime {
        bar_index,
        timestamp,
        window_end_timestamp: timestamp + 20 * 3600,
    }
}

#[test]
fn inference_fails_closed_on_singleton_stratum() {
    let protocol = parsed(protocol_json(vec![a_cell("1h")], cohort(3600)));
    let cell = &protocol.cells[0];
    let eur = StratumKey {
        instrument: "EURUSD".to_owned(),
        year: 2023,
        timeframe_secs: 3600,
    };
    let xau = StratumKey {
        instrument: "XAUUSD".to_owned(),
        year: 2023,
        timeframe_secs: 3600,
    };
    let data = ExtractedData::Reading(vec![
        ReadingObservation {
            stratum: eur.clone(),
            group: 0,
            outcome: ObservedValue {
                time: observation_time(0, START),
                value: 1.0,
            },
        },
        ReadingObservation {
            stratum: eur,
            group: 4,
            outcome: ObservedValue {
                time: observation_time(1, START + 3600),
                value: 2.0,
            },
        },
        ReadingObservation {
            stratum: xau,
            group: 4,
            outcome: ObservedValue {
                time: observation_time(0, START),
                value: 3.0,
            },
        },
    ]);
    let error = SeriesSet::from_extracted(cell, &data).expect_err("singleton must fail closed");
    assert!(error.contains("fewer than two observation times"));
}

#[test]
fn inference_uses_both_event_and_control_calendar_times() {
    let protocol = parsed(protocol_json(vec![b_cell()], cohort(3600)));
    let cell = &protocol.cells[0];
    let stratum = StratumKey {
        instrument: "EURUSD".to_owned(),
        year: 2023,
        timeframe_secs: 3600,
    };
    let pair = |event_bar: u64,
                event_timestamp: i64,
                event_value: f64,
                control_bar: u64,
                control_timestamp: i64,
                control_value: f64| MatchedPairObservation {
        pair_id: format!("pair-{event_bar}-{control_bar}"),
        stratum: stratum.clone(),
        group: 1,
        event: ObservedValue {
            time: observation_time(event_bar, event_timestamp),
            value: event_value,
        },
        control: ObservedValue {
            time: observation_time(control_bar, control_timestamp),
            value: control_value,
        },
    };
    let pairs = vec![
        pair(0, START, 2.0, 10, START + 10 * 3600, 1.0),
        pair(1, START + 3600, 4.0, 11, START + 11 * 3600, 3.0),
    ];
    let set = SeriesSet::from_extracted(cell, &ExtractedData::Matched(pairs)).expect("series");
    assert!((set.effect - 1.0).abs() < 1e-12);
    assert_eq!(set.series.len(), 1);
    let values = &set.series[0].values;
    assert_eq!(values.len(), 12);
    assert!(values[0] != 0.0 && values[1] != 0.0);
    assert!(values[10] != 0.0 && values[11] != 0.0);
    assert!(values[2..10].iter().all(|value| *value == 0.0));
}

#[test]
fn hac_variance_matches_bartlett_formula() {
    let series = SeriesSet {
        effect: 1.0,
        series: vec![StratumSeries {
            stratum: StratumKey {
                instrument: "EURUSD".to_owned(),
                year: 2023,
                timeframe_secs: 3600,
            },
            timeframe_secs: 3600,
            origin_timestamp: START,
            values: vec![1.0, -1.0, 1.0, -1.0],
            observation_times: 4,
        }],
    };
    let variance = series.hac_variance(1).expect("variance");
    assert!((variance - 1.0).abs() < 1e-12);
    let lcb = series.hac_lcb(1, 1.0).expect("lcb");
    assert!(lcb.abs() < 1e-12);
}

#[test]
fn moving_block_and_sign_flip_controls_are_deterministic() {
    let values = (0..60)
        .map(|index| if index % 2 == 0 { 1.0 } else { -1.0 })
        .collect::<Vec<_>>();
    let series = SeriesSet {
        effect: 0.2,
        series: vec![StratumSeries {
            stratum: StratumKey {
                instrument: "EURUSD".to_owned(),
                year: 2023,
                timeframe_secs: 3600,
            },
            timeframe_secs: 3600,
            origin_timestamp: START,
            values,
            observation_times: 60,
        }],
    };
    let first_lcb = series
        .moving_block_lcb(10, 2_000, 99, 0.05)
        .expect("bootstrap lcb");
    let second_lcb = series
        .moving_block_lcb(10, 2_000, 99, 0.05)
        .expect("bootstrap lcb repeat");
    assert_eq!(first_lcb, second_lcb);
    assert!(first_lcb.is_finite());
    let first_p = series.randomization_p(10, 2_000, 77).expect("p");
    let second_p = series.randomization_p(10, 2_000, 77).expect("p repeat");
    assert_eq!(first_p, second_p);
    assert!((1.0 / 2_001.0..=1.0).contains(&first_p));
}

#[test]
fn sign_flip_null_does_not_reproduce_constant_positive_effect() {
    let protocol = parsed(protocol_json(vec![a_cell("1h")], cohort(3600)));
    let cell = &protocol.cells[0];
    let stratum = StratumKey {
        instrument: "EURUSD".to_owned(),
        year: 2023,
        timeframe_secs: 3600,
    };
    let noise = [0.0, 0.4, -0.3, 0.2, -0.5, 0.1];
    let observations = (0..240_usize)
        .map(|index| {
            let group = if index % 2 == 0 { 0 } else { 4 };
            let value = noise[index % noise.len()] + if group == 4 { 10.0 } else { 0.0 };
            ReadingObservation {
                stratum: stratum.clone(),
                group,
                outcome: ObservedValue {
                    time: observation_time(index as u64, START + index as i64 * 3600),
                    value,
                },
            }
        })
        .collect::<Vec<_>>();
    let set = SeriesSet::from_extracted(cell, &ExtractedData::Reading(observations)).expect("set");
    assert!(set.effect > 9.0);
    let p = set.randomization_p(10, 20_000, 42).expect("p");
    assert!(p < 0.05, "constant positive effect produced p={p}");
    assert!(p >= 1.0 / 20_001.0);
    assert_eq!(dependence_horizon_bars(cell), 20);
    assert_eq!(scale_set(20).expect("scales"), [20, 40, 60]);
}
