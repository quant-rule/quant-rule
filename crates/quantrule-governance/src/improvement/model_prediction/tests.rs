//! Primitive tests for the prediction evaluator.

use super::eval::read_readings;
use super::eval::{barrier_outcome, forward_outcome, state_clause_matches};
use super::eval_metrics::{instrument_metrics, positive_instruments, regime_folds};
use super::load_state_gate;
use super::*;

fn row_at(bar: i64, close: f64, high: f64, low: f64, atr: f64) -> Row {
    Row {
        timeframe: 300,
        bar,
        timestamp: Some(1_700_000_000 + bar * 300),
        close,
        high,
        low,
        atr: Some(atr),
        states: BTreeMap::new(),
    }
}

fn row(close: f64, high: f64, low: f64, atr: f64) -> Row {
    row_at(0, close, high, low, atr)
}

fn args(outcome: &str) -> Args {
    Args {
        bundles: Vec::new(),
        instrument: "unknown".to_owned(),
        spec_id: None,
        family: None,
        partition: "model_dev".to_owned(),
        timeframe: None,
        split_start: None,
        split_end: None,
        horizon: 2,
        outcome: outcome.to_owned(),
        target_atr: 1.0,
        stop_atr: 1.0,
        cost_bps: 0.0,
        random_draws: 0,
        shuffle_draws: 0,
        back_lag: None,
        seed: 0,
        primary_cells: 1,
        alpha: 0.05,
        min_events: 0,
        min_clusters: 0,
        min_lift: 0.0,
        min_instrument_events: 0,
        min_instruments: 1,
        state_file: None,
        min_state_increment: 0.0,
        prediction_column: None,
        prediction_event_code: None,
    }
}

#[test]
fn stop_wins_the_same_bar_tie() {
    let rows = vec![
        row_at(0, 100.0, 100.5, 99.5, 1.0),
        row_at(1, 99.0, 101.5, 98.5, 1.0),
        row_at(2, 100.0, 100.5, 99.5, 1.0),
    ];
    let outcome = barrier_outcome(&rows, 0, 1, 2, 1.0, 1.0, 0.0).expect("outcome");
    assert!(!outcome.hit);
}

#[test]
fn a_target_before_the_stop_is_a_hit() {
    let rows = vec![
        row_at(0, 100.0, 100.5, 99.5, 1.0),
        row_at(1, 101.0, 101.5, 99.9, 1.0),
        row_at(2, 100.0, 100.5, 99.5, 1.0),
    ];
    let outcome = barrier_outcome(&rows, 0, 1, 2, 1.0, 1.0, 0.0).expect("outcome");
    assert!(outcome.hit);
}

#[test]
fn a_forward_cost_can_turn_a_gain_negative() {
    let rows = vec![
        row_at(0, 100.0, 100.5, 99.5, 1.0),
        row_at(1, 100.0, 100.5, 99.5, 1.0),
        row_at(2, 100.5, 101.0, 100.0, 1.0),
    ];
    let outcome = forward_outcome(&rows, 0, 1, 2, 100.0).expect("outcome");
    assert!(!outcome.hit);
}

#[test]
fn a_state_clause_requires_a_published_value() {
    let gate = StateGate {
        clauses: vec![StateClause {
            column: "adx_regime".to_owned(),
            values: Some(vec![1.0]),
            min_value: None,
            max_value: None,
            min_exclusive: false,
            max_exclusive: false,
            match_prediction: false,
            oppose_prediction: false,
            match_column: None,
            oppose_column: None,
        }],
        raw: serde_json::json!({}),
    };
    let mut value = row(100.0, 100.5, 99.5, 1.0);
    value.states.insert("adx_regime".to_owned(), "1".to_owned());
    assert!(state_matches_for(&value, &gate, 0));
    value.states.remove("adx_regime");
    assert!(!state_matches_for(&value, &gate, 0));
}

#[test]
fn the_args_helper_is_usable() {
    assert_eq!(args("barrier").horizon, 2);
}

#[test]
fn control_draws_are_raised_for_the_corrected_alpha() {
    let mut control = args("barrier");
    control.primary_cells = 887;
    control.random_draws = 2_000;
    control.shuffle_draws = 2_000;
    let corrected = 0.05 / 887.0;
    let (random_draws, shuffle_draws) = resolved_control_draws(&control, corrected);
    assert!(random_draws >= 17_739, "random_draws={random_draws}");
    assert!(shuffle_draws >= 17_739, "shuffle_draws={shuffle_draws}");
    assert!(1.0 / (random_draws as f64 + 1.0) <= corrected);
    control.random_draws = 0;
    assert_eq!(resolved_control_draws(&control, corrected).0, 0);
}

#[test]
fn a_float_state_bound_matches_a_reading() {
    let gate = StateGate {
        clauses: vec![StateClause {
            column: "poc_distance_atr".to_owned(),
            values: None,
            min_value: Some(1.0),
            max_value: None,
            min_exclusive: false,
            max_exclusive: false,
            match_prediction: false,
            oppose_prediction: false,
            match_column: None,
            oppose_column: None,
        }],
        raw: serde_json::json!({}),
    };
    let mut value = row(100.0, 100.5, 99.5, 1.0);
    value
        .states
        .insert("poc_distance_atr".to_owned(), "1.5".to_owned());
    assert!(state_matches_for(&value, &gate, 0));
    value
        .states
        .insert("poc_distance_atr".to_owned(), "0.5".to_owned());
    assert!(!state_matches_for(&value, &gate, 0));
}

#[test]
fn a_match_prediction_clause_requires_the_same_nonzero_sign() {
    let gate = StateGate {
        clauses: vec![StateClause {
            column: "macd_state".to_owned(),
            values: None,
            min_value: None,
            max_value: None,
            min_exclusive: false,
            max_exclusive: false,
            match_prediction: true,
            oppose_prediction: false,
            match_column: None,
            oppose_column: None,
        }],
        raw: serde_json::json!({}),
    };
    let mut value = row(100.0, 100.5, 99.5, 1.0);
    value.states.insert("macd_state".to_owned(), "1".to_owned());
    assert!(state_matches_for(&value, &gate, 1));
    assert!(!state_matches_for(&value, &gate, -1));
    value.states.insert("macd_state".to_owned(), "0".to_owned());
    assert!(!state_matches_for(&value, &gate, 1));
    value
        .states
        .insert("macd_state".to_owned(), "-1".to_owned());
    assert!(state_matches_for(&value, &gate, -1));
}

#[test]
fn an_exclusive_state_bound_rejects_the_boundary() {
    let gate = StateGate {
        clauses: vec![StateClause {
            column: "adx_slope".to_owned(),
            values: None,
            min_value: Some(0.0),
            max_value: None,
            min_exclusive: true,
            max_exclusive: false,
            match_prediction: false,
            oppose_prediction: false,
            match_column: None,
            oppose_column: None,
        }],
        raw: serde_json::json!({}),
    };
    let mut value = row(100.0, 100.5, 99.5, 1.0);
    value.states.insert("adx_slope".to_owned(), "0".to_owned());
    assert!(!state_matches_for(&value, &gate, 0));
    value
        .states
        .insert("adx_slope".to_owned(), "0.5".to_owned());
    assert!(state_matches_for(&value, &gate, 0));
}

#[test]
fn a_gap_inside_the_horizon_excludes_the_outcome() {
    let mut rows = vec![
        row_at(0, 100.0, 100.5, 99.5, 1.0),
        row_at(1, 100.0, 100.5, 99.5, 1.0),
        row_at(2, 100.0, 100.5, 99.5, 1.0),
    ];
    rows[2].timestamp = Some(1_700_000_000 + 1200);
    assert!(barrier_outcome(&rows, 0, 1, 2, 1.0, 1.0, 0.0).is_none());
    assert!(forward_outcome(&rows, 0, 1, 2, 0.0).is_none());
}

#[test]
fn missing_timestamps_are_refused_at_load() {
    let root = std::env::temp_dir().join(format!(
        "qr-model-prediction-missing-timestamp-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("root");
    fs::write(
        root.join("readings.csv"),
        "timeframe_secs,bar,close,high,low,atr\n300,0,100,101,99,1\n",
    )
    .expect("readings");
    let error = match read_readings(&root.join("readings.csv")) {
        Ok(_) => panic!("missing timestamp accepted"),
        Err(error) => error,
    };
    assert!(error.contains("timestamp"), "{error}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn instrument_identity_prefers_metadata_and_strips_year_suffixes() {
    assert_eq!(
        resolve_instrument(
            "BTCUSDT-2018",
            &serde_json::json!({"spec": {"instrument": "BTCUSDT"}})
        ),
        "BTCUSDT"
    );
    assert_eq!(
        resolve_instrument("BTCUSDT-2019", &serde_json::json!({})),
        "BTCUSDT"
    );
    assert_eq!(
        resolve_instrument("XAU", &serde_json::json!({"instrument": "XAUUSD"})),
        "XAUUSD"
    );
    assert_eq!(
        resolve_regime(&serde_json::json!({"regime": "high_volatility"})),
        Some("high_volatility".to_owned())
    );
}

fn prediction_entry(bundle: usize, hit: bool) -> Entry {
    Entry {
        bundle,
        bar: 0,
        timestamp: Some(1_700_000_000),
        direction: 1,
        outcome: Outcome { hit, exit_index: 1 },
        base_rate: Some(0.25),
        fold_base_rate: Some(0.25),
        hit_by_direction: BTreeMap::new(),
        state_ok: true,
        state_base_rate: Some(0.25),
        state_fold_base_rate: Some(0.25),
    }
}

fn prediction_bundle(instrument: &str, regime: Option<&str>, entries: Vec<Entry>) -> BundleData {
    BundleData {
        instrument: instrument.to_owned(),
        regime: regime.map(str::to_owned),
        gaps: 0,
        rows: Vec::new(),
        index_by_bar: BTreeMap::new(),
        entries,
        base: BTreeMap::new(),
        raw_predictions: 0,
        purged: 0,
        state_base: None,
        state_gate: None,
    }
}

#[test]
fn replication_counts_distinct_instruments_not_bundles() {
    let args = args("barrier");
    let bundles = vec![
        prediction_bundle("BTCUSDT", Some("high"), vec![prediction_entry(0, true)]),
        prediction_bundle("BTCUSDT", Some("low"), vec![prediction_entry(1, true)]),
        prediction_bundle("EURUSD", Some("high"), vec![prediction_entry(2, true)]),
    ];
    assert_eq!(positive_instruments(&bundles, &args, false), 2);
    let metrics = instrument_metrics(&bundles, &args, false);
    assert_eq!(metrics.len(), 2);
    assert_eq!(metrics["BTCUSDT"]["n"], 2);
    let regimes = regime_folds(
        &bundles,
        &bundles
            .iter()
            .flat_map(|bundle| bundle.entries.iter())
            .collect::<Vec<_>>(),
        &args,
        false,
    );
    assert_eq!(regimes.len(), 2);
    assert_eq!(regimes["high"]["n"], 2);
}

#[test]
fn an_opposed_prediction_clause_requires_the_opposite_sign() {
    let gate = StateGate {
        clauses: vec![StateClause {
            column: "macd_state".to_owned(),
            values: None,
            min_value: None,
            max_value: None,
            min_exclusive: false,
            max_exclusive: false,
            match_prediction: false,
            oppose_prediction: true,
            match_column: None,
            oppose_column: None,
        }],
        raw: serde_json::json!({}),
    };
    let mut value = row(100.0, 100.5, 99.5, 1.0);
    value.states.insert("macd_state".to_owned(), "1".to_owned());
    assert!(state_matches_for(&value, &gate, -1));
    assert!(!state_matches_for(&value, &gate, 1));
}

#[test]
fn load_state_gate_rejects_malformed_clauses() {
    let root = std::env::temp_dir().join(format!(
        "qr-model-prediction-state-gate-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("state gate root");
    let valid = root.join("valid.json");
    fs::write(
        &valid,
        r#"{"schema":"quantrule.model-state-gate/v1","all":[{"column":"adx_regime","values":[1]}]}"#,
    )
    .expect("valid gate");
    assert!(load_state_gate(valid.to_str().expect("path")).is_ok());
    for (index, (body, expected)) in [
        (
            r#"{"schema":"quantrule.model-state-gate/v1","all":[{"column":"adx_regime","values":[1],"min":"1"}]}"#,
            "min must be a number",
        ),
        (
            r#"{"schema":"quantrule.model-state-gate/v1","all":[{"column":"adx_regime"}]}"#,
            "choose exactly one",
        ),
        (
            r#"{"schema":"quantrule.model-state-gate/v1","all":[{"column":"adx_regime","values":[]}]}"#,
            "non-empty numeric list",
        ),
        (
            r#"{"schema":"quantrule.model-state-gate/v1","all":[{"column":"adx_regime","values":["x"]}]}"#,
            "non-empty numeric list",
        ),
        (
            r#"{"schema":"quantrule.model-state-gate/v1","all":[{"column":"adx_regime","min":1,"min_exclusive":"yes"}]}"#,
            "must be a boolean",
        ),
        (
            r#"{"schema":"quantrule.model-state-gate/v1","all":[{"column":"adx_regime","values":[1],"min_exclusive":false}]}"#,
            "requires min",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let path = root.join(format!("gate-{index}.json"));
        fs::write(&path, body).expect("gate fixture");
        let error = match load_state_gate(path.to_str().expect("path")) {
            Ok(_) => panic!("malformed state gate accepted: {body}"),
            Err(error) => error,
        };
        assert!(error.contains(expected), "{error}");
    }
    let empty = StateClause {
        column: "adx_regime".to_owned(),
        values: None,
        min_value: None,
        max_value: None,
        min_exclusive: false,
        max_exclusive: false,
        match_prediction: false,
        oppose_prediction: false,
        match_column: None,
        oppose_column: None,
    };
    let mut fields = BTreeMap::new();
    fields.insert("adx_regime".to_owned(), "1".to_owned());
    assert!(!state_clause_matches(&empty, &fields, 0));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cross_column_clauses_compare_reading_signs() {
    let gate = StateGate {
        clauses: vec![StateClause {
            column: "ema_stack".to_owned(),
            values: None,
            min_value: None,
            max_value: None,
            min_exclusive: false,
            max_exclusive: false,
            match_prediction: false,
            oppose_prediction: false,
            match_column: Some("di_state".to_owned()),
            oppose_column: None,
        }],
        raw: serde_json::json!({}),
    };
    let mut value = row(100.0, 100.5, 99.5, 1.0);
    value.states.insert("ema_stack".to_owned(), "1".to_owned());
    value.states.insert("di_state".to_owned(), "1".to_owned());
    assert!(state_matches_for(&value, &gate, 0));
    value.states.insert("di_state".to_owned(), "-1".to_owned());
    assert!(!state_matches_for(&value, &gate, 0));
    let opposed = StateGate {
        clauses: vec![StateClause {
            column: "ema_stack".to_owned(),
            values: None,
            min_value: None,
            max_value: None,
            min_exclusive: false,
            max_exclusive: false,
            match_prediction: false,
            oppose_prediction: false,
            match_column: None,
            oppose_column: Some("di_state".to_owned()),
        }],
        raw: serde_json::json!({}),
    };
    assert!(state_matches_for(&value, &opposed, 0));
    value.states.remove("di_state");
    assert!(!state_matches_for(&value, &opposed, 0));
}

#[test]
fn singleton_cluster_from_any_bundle_fails_closed() {
    let stats = crate::research::eval::cluster_stats(
        &[(0, 0, true), (0, 10, false), (1, 0, true), (1, 1, false)],
        2,
    );
    assert_eq!(stats.singleton_bundles, 1);
    assert_eq!(stats.clusters, 3);
    assert!(
        stats.se.is_none(),
        "a contributing singleton bundle must fail closed, se={:?}",
        stats.se
    );
}

#[test]
fn control_summary_discloses_exceedances_and_resolution_boundary() {
    let draws = vec![Some(0.1), Some(0.4), Some(0.2), None];
    let summary = crate::research::eval::control_summary(0.4, &draws).expect("summary");
    assert_eq!(summary.valid_draws, 3);
    assert_eq!(summary.exceedances, 1);
    assert!((summary.p - 2.0 / 4.0).abs() < 1e-12);
    assert!((summary.minimum_attainable_p - 1.0 / 4.0).abs() < 1e-12);
    assert!(!summary.at_resolution_boundary);
    let floor = crate::research::eval::control_summary(2.0, &draws).expect("floor");
    assert_eq!(floor.exceedances, 0);
    assert!(floor.at_resolution_boundary);
}

#[test]
fn metrics_output_includes_control_resolution_fields() {
    let args = args("barrier");
    let bundles = vec![
        prediction_bundle("BTCUSDT", None, vec![prediction_entry(0, true)]),
        prediction_bundle("EURUSD", None, vec![prediction_entry(1, false)]),
    ];
    let entries = bundles
        .iter()
        .flat_map(|bundle| bundle.entries.iter().cloned())
        .collect::<Vec<_>>();
    let metrics = super::eval_metrics::evaluate_metrics(&bundles, &entries, &args, 1.96, false);
    let document = super::metrics_json(&metrics);
    for field in [
        "random_valid_draws",
        "random_exceedances",
        "random_min_attainable_p",
        "random_at_resolution_boundary",
        "shuffle_valid_draws",
        "shuffle_exceedances",
        "shuffle_min_attainable_p",
        "shuffle_at_resolution_boundary",
    ] {
        assert!(document.get(field).is_some(), "missing {field}");
    }
}

#[test]
fn block_controls_are_deterministic_and_nonempty() {
    let mut args = args("forward");
    args.horizon = 5;
    args.random_draws = 40;
    args.shuffle_draws = 40;
    args.min_instruments = 1;
    let rows: Vec<Row> = (0..120)
        .map(|index| {
            let close = 100.0 + ((index * 7) % 11) as f64;
            row_at(index, close, close + 0.5, close - 0.5, 1.0)
        })
        .collect();
    let index_by_bar: BTreeMap<i64, usize> = rows
        .iter()
        .enumerate()
        .map(|(index, row)| (row.bar, index))
        .collect();
    let mut valid = Vec::new();
    let mut base = BTreeMap::new();
    for direction in [-1_i64, 1_i64] {
        valid.clear();
        let mut hits = 0_usize;
        for index in 0..rows.len() {
            if let Some(outcome) = super::eval::outcome_for(&rows, index, direction, &args) {
                valid.push(index);
                hits += usize::from(outcome.hit);
            }
        }
        base.insert(
            direction,
            BaseStats {
                rate: (!valid.is_empty()).then(|| hits as f64 / valid.len() as f64),
                valid_indices: valid.clone(),
                by_year: BTreeMap::new(),
            },
        );
    }
    let mut entries = Vec::new();
    for (offset, bar) in (0..110).step_by(3).enumerate() {
        let index = *index_by_bar.get(&(bar as i64)).expect("bar");
        let direction = if offset % 2 == 0 { 1 } else { -1 };
        let mut hit_by_direction = BTreeMap::new();
        for side in [-1_i64, 1_i64] {
            hit_by_direction.insert(
                side,
                super::eval::outcome_for(&rows, index, side, &args)
                    .expect("outcome")
                    .hit,
            );
        }
        entries.push(Entry {
            bundle: 0,
            bar: bar as i64,
            timestamp: rows[index].timestamp,
            direction,
            outcome: super::eval::outcome_for(&rows, index, direction, &args).expect("outcome"),
            base_rate: base.get(&direction).and_then(|stats| stats.rate),
            fold_base_rate: None,
            hit_by_direction,
            state_ok: true,
            state_base_rate: base.get(&direction).and_then(|stats| stats.rate),
            state_fold_base_rate: None,
        });
    }
    let bundles = vec![BundleData {
        instrument: "BTCUSDT".to_owned(),
        regime: None,
        gaps: 0,
        rows,
        index_by_bar,
        entries,
        base,
        raw_predictions: 37,
        purged: 0,
        state_base: None,
        state_gate: None,
    }];
    let scoped: Vec<&Entry> = bundles[0].entries.iter().collect();
    let first_random = super::eval_metrics::random_control(&bundles, &args, false);
    let second_random = super::eval_metrics::random_control(&bundles, &args, false);
    assert_eq!(first_random, second_random);
    assert_eq!(first_random.len(), 40);
    assert!(first_random.iter().all(Option::is_some));
    let first_shuffle = super::eval_metrics::shuffle_control(&scoped, &args);
    let second_shuffle = super::eval_metrics::shuffle_control(&scoped, &args);
    assert_eq!(first_shuffle, second_shuffle);
    assert_eq!(first_shuffle.len(), 40);
    assert!(first_shuffle.iter().all(Option::is_some));
}

#[test]
fn parse_args_rejects_invalid_statistical_parameters() {
    let parse = |args: &[&str]| {
        let owned = args
            .iter()
            .map(|value| (*value).to_owned())
            .collect::<Vec<_>>();
        parse_args(&owned)
    };
    assert!(parse(&[]).is_ok());
    for args in [
        vec!["--cost-bps", "-1"],
        vec!["--cost-bps", "NaN"],
        vec!["--cost-bps", "inf"],
        vec!["--cost-bps", "-inf"],
        vec!["--target-atr", "0"],
        vec!["--target-atr", "-1"],
        vec!["--target-atr", "NaN"],
        vec!["--target-atr", "inf"],
        vec!["--stop-atr", "0"],
        vec!["--stop-atr", "-1"],
        vec!["--stop-atr", "NaN"],
        vec!["--stop-atr", "inf"],
        vec!["--horizon", "0"],
        vec!["--horizon", "-1"],
        vec!["--horizon", "NaN"],
        vec!["--horizon", "inf"],
        vec!["--random-draws", "-1"],
        vec!["--random-draws", "NaN"],
        vec!["--random-draws", "inf"],
        vec!["--random-draws", "10000001"],
        vec!["--shuffle-draws", "-1"],
        vec!["--shuffle-draws", "10000001"],
        vec!["--alpha", "NaN"],
        vec!["--alpha", "0"],
        vec!["--alpha", "1"],
    ] {
        assert!(parse(&args).is_err(), "{args:?} should be rejected");
    }
}

mod calibration;
