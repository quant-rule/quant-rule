use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::outcomes::outcome_for;
use super::*;

fn fixture() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-model-claim-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("fixture dir");
    let mut readings = String::from(
        "timeframe_secs,bar,timestamp,open,high,low,close,volume,atr,momentum_atr,downside_risk,drawdown_atr,volatility_asymmetry,range_expansion,extended_atr_ratio,context_code,adx_regime,rvol_regime,poc_distance_atr,macd_state,ema_stack,di_state,adx_slope\n",
    );
    for index in 0..320 {
        let close = 100.0 + index as f64 * 0.1;
        let open = close - 0.05;
        let high = close + 0.5;
        let low = close - 0.5;
        let atr = 1.0 + 0.5 * (index % 20) as f64 / 20.0;
        let momentum = ((index % 40) as f64 - 20.0) / 10.0;
        let _ = writeln!(
            readings,
            "3600,{index},{},{open:.4},{high:.4},{low:.4},{close:.4},10,{atr:.4},{momentum:.4},0.2,0.1,0.05,1.1,1.0,1,1,2,{:.4},1,1,1,0.5",
            1_600_000_000 + index as i64 * 3_600,
            momentum / 5.0
        );
    }
    fs::write(root.join("readings.csv"), readings).expect("readings");
    let mut events = String::from(
        "timeframe_secs,event_code,event_type_code,event_subtype_code,source_code,occurred_bar_index,available_bar_index,direction_code,reference_code,primary_value,reference_value,data_completeness\n",
    );
    for index in (30..300).step_by(10) {
        let _ = writeln!(
            events,
            "3600,9,3,7,3,{index},{index},1,,{:.4},{:.4},1.0",
            100.0 + index as f64 * 0.1,
            100.0 + index as f64 * 0.1
        );
        let _ = writeln!(
            events,
            "3600,17,3,7,3,{index},{index},1,,{:.4},{:.4},1.0",
            100.0 + index as f64 * 0.1,
            100.0 + index as f64 * 0.1
        );
    }
    fs::write(root.join("events.csv"), events).expect("events");
    fs::write(
        root.join("provenance.json"),
        r#"{"spec":{"id":"fixture","family":"fixture","instrument":"BTCUSDT"}}"#,
    )
    .expect("provenance");
    root
}

fn args(root: &Path, claim: &str, out: &Path) -> Vec<String> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    args_with_claims(
        root,
        claim,
        out,
        &repo.join("docs/registry/validation.json"),
    )
}

fn args_with_claims(root: &Path, claim: &str, out: &Path, claims: &Path) -> Vec<String> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    vec![
        "--bundle".to_owned(),
        format!("BTC={}", root.display()),
        "--claim-id".to_owned(),
        claim.to_owned(),
        "--registry".to_owned(),
        repo.join("docs/registry/indicators.json")
            .display()
            .to_string(),
        "--claims".to_owned(),
        claims.display().to_string(),
        "--partition".to_owned(),
        "model_dev".to_owned(),
        "--out".to_owned(),
        out.display().to_string(),
    ]
}

#[test]
fn direction_dispatch_reuses_model_prediction() {
    let root = fixture();
    let out = root.join("out");
    run(&args(&root, "signal.ema_pair_cross", &out)).expect("direction claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    let prediction =
        store::read_json(&out.join("direction/model_prediction.json")).expect("prediction");
    assert_eq!(claim["effect"], prediction["metrics"]["lift"]);
    assert_eq!(claim["verdict"], prediction["verdict"]);
    assert_eq!(claim["claim_type"], "direction");
    assert_eq!(claim["prediction_source"], "event:signal.ema_pair_cross");
    for field in [
        "random_valid_draws",
        "random_exceedances",
        "random_min_attainable_p",
        "random_at_resolution_boundary",
        "shuffle_valid_draws",
        "shuffle_exceedances",
        "shuffle_min_attainable_p",
        "shuffle_at_resolution_boundary",
        "random_draws",
        "random_draws_requested",
        "shuffle_draws",
        "shuffle_draws_requested",
    ] {
        assert!(
            claim["controls"].get(field).is_some(),
            "missing control field {field}"
        );
    }
}

#[test]
fn an_indicator_state_direction_claim_uses_the_reading_sign() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"state_direction","kind":"indicator","claim_type":"direction","metric":"barrier_net","horizon_bars":20,"baseline":"matched_barrier","target_atr":1.0,"stop_atr":1.0,"source_column":"context_code","notes":"reading sign predicts barrier direction"}]}"#,
    )
    .expect("claims");
    let out = root.join("out");
    run(&args_with_claims(&root, "state_direction", &out, &claims)).expect("direction claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["claim_type"], "direction");
    assert_eq!(claim["prediction_source"], "reading:context_code");
    let prediction =
        store::read_json(&out.join("direction/model_prediction.json")).expect("prediction");
    assert_eq!(claim["effect"], prediction["metrics"]["lift"]);
    assert_eq!(claim["effect_lcb"], prediction["metrics"]["lift_lcb"]);
    assert_eq!(claim["verdict"], prediction["verdict"]);
    assert!(claim["n"].as_u64().is_some_and(|n| n > 0));
}

#[test]
fn a_registered_trend_claim_resolves_its_subject_and_source() {
    let root = fixture();
    let out = root.join("out");
    run(&args(&root, "CLM-0289", &out)).expect("registered trend claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["claim_type"], "direction");
    assert_eq!(claim["prediction_source"], "reading:ema_stack");
    let prediction =
        store::read_json(&out.join("direction/model_prediction.json")).expect("prediction");
    assert_eq!(claim["effect"], prediction["metrics"]["lift"]);
    assert_eq!(claim["effect_lcb"], prediction["metrics"]["lift_lcb"]);
    assert_eq!(claim["verdict"], prediction["verdict"]);
    assert!(claim["n"].as_u64().is_some_and(|n| n > 0));
}

#[test]
fn a_context_claim_uses_composite_alignment_state() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"signal.ema_pair_cross","kind":"event","claim_type":"direction","metric":"barrier_net","horizon_bars":20,"baseline":"matched_barrier","target_atr":1.0,"stop_atr":1.0},{"id":"context_state_all","kind":"indicator","claim_type":"context","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"signal.ema_pair_cross","min_effect":0.01,"state_all":[{"column":"macd_state","match_prediction":true},{"column":"adx_regime","values":[1]}]}]}"#,
    )
    .expect("claims");
    let out = root.join("out");
    run(&args_with_claims(&root, "context_state_all", &out, &claims)).expect("context claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(
        claim["prediction_source"],
        "target_claim:signal.ema_pair_cross:event:signal.ema_pair_cross"
    );
    assert!(claim["n"].as_u64().is_some_and(|n| n > 0));
    assert!(claim["state_increment"].is_number());
}

#[test]
fn expected_direction_decrease_requires_a_negative_upper_bound() {
    let make = |direction: &str| Claim {
        id: "magnitude".to_owned(),
        subject: "range_expansion".to_owned(),
        kind: "indicator".to_owned(),
        claim_type: "magnitude".to_owned(),
        metric: "range_atr".to_owned(),
        horizon: 20,
        target_atr: None,
        stop_atr: None,
        baseline: Some("unconditional".to_owned()),
        source_column: Some("range_expansion".to_owned()),
        target_claim: None,
        state_column: None,
        state_all: None,
        state_values: None,
        state_min: None,
        state_max: None,
        min_effect: Some(0.1),
        calibration: None,
        expected_direction: direction.to_owned(),
    };
    let effect = stats::Effect {
        value: Some(-0.2),
        lcb: Some(-0.3),
        ucb: Some(-0.1),
        ratio: None,
        rank_ic: None,
        rank_ic_lcb: None,
        top_bottom_ratio: None,
        top_bottom_ratio_lcb: None,
        monotonicity: None,
        coverage: Some(0.5),
        random_p: None,
        random_summary: None,
        lcb_method: Some("cluster_contrast"),
    };
    let entries: Vec<Entry> = (0..200)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: 1.0,
            outcome: 1.0,
        })
        .collect();
    assert_eq!(
        verdict_for(&make("decrease"), &entries, &effect),
        json!("pass")
    );
    assert_eq!(
        verdict_for(&make("increase"), &entries, &effect),
        json!("fail")
    );
    let touching = stats::Effect {
        ucb: Some(0.0),
        ..effect
    };
    assert_eq!(
        verdict_for(&make("decrease"), &entries, &touching),
        json!("fail")
    );
}

#[test]
fn risk_claim_writes_a_typed_document() {
    let root = fixture();
    let out = root.join("out");
    run(&args(&root, "atr", &out)).expect("risk claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["schema"], SCHEMA);
    assert_eq!(claim["claim_type"], "risk");
    assert!(claim["n"].as_u64().is_some_and(|n| n > 0));
    assert!(claim["rank_ic"].is_number() || claim["rank_ic"].is_null());
    assert!(claim["coverage"].is_number());
    assert!(claim["rank_ic_lcb"].is_number() || claim["rank_ic_lcb"].is_null());
    assert!(claim["top_bottom_ratio_lcb"].is_number() || claim["top_bottom_ratio_lcb"].is_null());
    assert!(claim["monotonicity"].is_number() || claim["monotonicity"].is_null());
    assert!(claim["stability"].is_object());
    assert_eq!(claim["lcb_method"], "moving_block_bootstrap");
}

#[test]
fn magnitude_claim_writes_an_effect() {
    let root = fixture();
    let out = root.join("out");
    run(&args(&root, "momentum", &out)).expect("magnitude claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["claim_type"], "magnitude");
    assert!(claim["effect"].is_number());
}

#[test]
fn legacy_claim_is_refused() {
    let root = fixture();
    let out = root.join("out");
    let error = run(&args(&root, "ad_line", &out)).expect_err("legacy claim");
    assert!(error.contains("legacy"));
}

#[test]
fn a_missing_claim_is_refused() {
    let root = fixture();
    let out = root.join("out");
    let error = run(&args(&root, "not.a.claim", &out)).expect_err("missing claim");
    assert!(error.contains("not registered"));
}

#[test]
fn spearman_is_one_for_a_rank_preserving_pair() {
    let value = spearman(&[1.0, 2.0, 3.0, 4.0], &[10.0, 20.0, 30.0, 40.0]);
    assert_eq!(value, Some(1.0));
}

#[test]
fn range_outcome_is_positive_and_finite() {
    let rows = vec![
        Row {
            bar: 0,
            timestamp: Some(0),
            timeframe_secs: 3600,
            close: 100.0,
            high: 100.0,
            low: 100.0,
            atr: Some(1.0),
            values: BTreeMap::new(),
        },
        Row {
            bar: 1,
            timestamp: Some(3600),
            timeframe_secs: 3600,
            close: 101.0,
            high: 102.0,
            low: 99.0,
            atr: Some(1.0),
            values: BTreeMap::new(),
        },
    ];
    let value = outcome_for(&rows, 0, 1, "range_atr")
        .expect("outcome")
        .expect("value");
    assert!((value - 3.0).abs() < 1e-12);
}

#[test]
fn event_entries_use_the_availability_bar() {
    let root = fixture();
    let rows = read_readings(&root, Some(3600)).expect("rows");
    let index_by_bar: BTreeMap<i64, usize> = rows
        .iter()
        .enumerate()
        .map(|(index, row)| (row.bar, index))
        .collect();
    let events = root.join("events.csv");
    fs::write(
        &events,
        "timeframe_secs,event_code,event_type_code,event_subtype_code,source_code,occurred_bar_index,available_bar_index,direction_code,reference_code,primary_value,reference_value,data_completeness\n3600,17,3,7,3,10,15,1,,101.0,101.0,1.0\n",
    )
    .expect("events");
    let (entries, purged) = event_entries(
        0,
        &EventQuery {
            path: &root,
            rows: &rows,
            index_by_bar: &index_by_bar,
            code: 17,
            timeframe: Some(3600),
            horizon: 20,
            metric: "range_atr",
            split_start: None,
            split_end: None,
            state: None,
        },
    )
    .expect("entries");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].bar, 15);
    assert_eq!(purged, 0);
}

#[test]
fn an_empty_bundle_is_refused() {
    let root = fixture();
    let out = root.join("out");
    fs::write(root.join("readings.csv"), "").expect("empty readings");
    let error = run(&args(&root, "atr", &out)).expect_err("empty bundle");
    assert!(error.contains("readings header") || error.contains("no evaluable entries"));
}

#[test]
fn repeated_runs_are_byte_identical() {
    let root = fixture();
    let first = root.join("first");
    let second = root.join("second");
    run(&args(&root, "momentum", &first)).expect("first run");
    run(&args(&root, "momentum", &second)).expect("second run");
    let first = fs::read_to_string(first.join("claim.json")).expect("first claim");
    let second = fs::read_to_string(second.join("claim.json")).expect("second claim");
    assert_eq!(first, second);
}

#[test]
fn a_zero_atr_bundle_has_no_entries() {
    let root = fixture();
    let out = root.join("out");
    let mut readings = String::from(
        "timeframe_secs,bar,timestamp,open,high,low,close,volume,atr,momentum_atr,downside_risk,drawdown_atr,volatility_asymmetry,range_expansion,extended_atr_ratio,context_code,adx_regime,rvol_regime,poc_distance_atr\n",
    );
    for index in 0..5 {
        let _ = writeln!(
            readings,
            "3600,{index},{},100.0,101.0,99.0,100.0,10,0.0,0.0,0.0,0.0,0.0,1.0,1.0,1,1,2,0.0",
            1_600_000_000 + index as i64 * 3_600
        );
    }
    fs::write(root.join("readings.csv"), readings).expect("readings");
    let error = run(&args(&root, "atr", &out)).expect_err("zero ATR");
    assert!(error.contains("no evaluable entries"));
}

#[test]
fn a_context_claim_reports_the_state_increment() {
    let root = fixture();
    let out = root.join("out");
    run(&args(&root, "context", &out)).expect("context claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["claim_type"], "context");
    assert_eq!(claim["effect"], claim["state_increment"]);
    assert!(claim["state_lift"].is_number());
    assert!(claim["unconditional_lift"].is_number());
}

#[test]
fn direction_target_interaction_delta_evaluates_barrier_outcomes() {
    let root = fixture();
    let readings = fs::read_to_string(root.join("readings.csv")).expect("readings");
    let mut alternating = String::new();
    for (line_index, line) in readings.lines().enumerate() {
        if line_index == 0 {
            alternating.push_str(line);
            alternating.push('\n');
            continue;
        }
        let mut fields: Vec<String> = line.split(',').map(str::to_owned).collect();
        let bar = fields[1].parse::<usize>().unwrap_or(0);
        fields[16] = if (bar / 10) % 2 == 0 { "1" } else { "0" }.to_owned();
        alternating.push_str(&fields.join(","));
        alternating.push('\n');
    }
    fs::write(root.join("readings.csv"), alternating).expect("alternating readings");

    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let validation_text =
        fs::read_to_string(repo.join("docs/registry/validation.json")).expect("validation");
    let mut document: Value = serde_json::from_str(&validation_text).expect("validation json");
    let claims = document["claims"].as_array_mut().expect("claims");
    claims.push(serde_json::json!({
        "claim_id": "CLM-TEST-TARGET",
        "subject": "signal.compression_breakout",
        "kind": "event",
        "definition": {
            "claim_type": "direction",
            "metric": "barrier_net",
            "horizon_bars": 20,
            "target_atr": 1.0,
            "stop_atr": 1.0,
            "baseline": "matched_barrier",
            "timeframes": ["1h"],
            "model_version": "model:price-core@2026-12-13",
            "source_version": "test",
            "construct_status": "covered",
            "construct_tests": ["fixture"],
            "data_partitions": ["model_dev"],
            "validation_results": []
        },
        "definition_sha256": "test",
        "history": [{"seq": 1, "event": "registered", "predictive_status": "pending", "acceptance_status": "not_accepted"}]
    }));
    claims.push(serde_json::json!({
        "claim_id": "CLM-TEST-INTERACTION",
        "subject": "adx",
        "kind": "indicator",
        "definition": {
            "claim_type": "context",
            "metric": "interaction_delta",
            "horizon_bars": 20,
            "min_effect": 0.0,
            "baseline": "target_claim",
            "state_column": "adx_regime",
            "state_values": [1],
            "target_claim": "CLM-TEST-TARGET",
            "timeframes": ["1h"],
            "model_version": "model:trend@2026-12-17",
            "source_version": "test",
            "construct_status": "covered",
            "construct_tests": ["fixture"],
            "data_partitions": ["model_dev"],
            "validation_results": []
        },
        "definition_sha256": "test",
        "history": [{"seq": 1, "event": "registered", "predictive_status": "pending", "acceptance_status": "not_accepted"}]
    }));
    let claims_path = root.join("claims.json");
    fs::write(
        &claims_path,
        serde_json::to_vec(&document).expect("claims json"),
    )
    .expect("claims file");
    let out = root.join("out");
    let mut run_args = args(&root, "CLM-TEST-INTERACTION", &out);
    let position = run_args
        .iter()
        .position(|arg| arg == "--claims")
        .expect("claims arg");
    run_args[position + 1] = claims_path.display().to_string();
    run(&run_args).expect("direction-target interaction");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["target_metric"], "barrier_net");
    assert_eq!(claim["claim_type"], "context");
    assert!(claim["n"].as_u64().is_some_and(|n| n > 0));
    assert!(claim["effect"].is_number() || claim["effect"].is_null());
    assert_eq!(claim["replication"], 0);
    assert_eq!(claim["min_instruments"], 1);
    let effects = claim["instrument_effects"]
        .as_array()
        .expect("instrument effects");
    assert_eq!(effects.len(), 1);
    assert_eq!(effects[0]["instrument"], "BTCUSDT");
    assert_eq!(effects[0]["positive"], false);
    assert_eq!(claim["dependence"]["method"], "hac_bartlett");
    assert_eq!(claim["dependence"]["bandwidth_bars"], 60);
    let limitations = claim["limitations"].as_array().expect("limitations");
    assert!(limitations.iter().any(|value| {
        value
            .as_str()
            .is_some_and(|text| text.contains("direction"))
    }));
}

fn reading_row(bar: i64, timestamp: i64, close: f64, high: f64, low: f64, atr: f64) -> Row {
    Row {
        bar,
        timestamp: Some(timestamp),
        timeframe_secs: 3600,
        close,
        high,
        low,
        atr: Some(atr),
        values: BTreeMap::new(),
    }
}

#[test]
fn mfe_and_mae_are_directionally_distinct() {
    let rows = vec![
        reading_row(0, 0, 100.0, 100.0, 100.0, 1.0),
        reading_row(1, 3600, 101.0, 110.0, 99.0, 1.0),
    ];
    let mfe = outcome_for(&rows, 0, 1, "mfe_atr")
        .expect("mfe")
        .expect("value");
    let mae = outcome_for(&rows, 0, 1, "mae_atr")
        .expect("mae")
        .expect("value");
    assert!((mfe - 10.0).abs() < 1e-12, "mfe was {mfe}");
    assert!((mae - 1.0).abs() < 1e-12, "mae was {mae}");
    assert_ne!(mfe, mae);
}

#[test]
fn drawdown_is_peak_to_trough_and_tail_loss_is_entry_to_min_close() {
    let rows = vec![
        reading_row(0, 0, 100.0, 100.0, 100.0, 1.0),
        reading_row(1, 3600, 105.0, 106.0, 101.0, 1.0),
        reading_row(2, 7200, 90.0, 91.0, 89.0, 1.0),
    ];
    let drawdown = outcome_for(&rows, 0, 2, "drawdown_atr")
        .expect("drawdown")
        .expect("value");
    let tail = outcome_for(&rows, 0, 2, "tail_loss_atr")
        .expect("tail")
        .expect("value");
    assert!((drawdown - 15.0).abs() < 1e-12, "drawdown was {drawdown}");
    assert!((tail - 10.0).abs() < 1e-12, "tail was {tail}");
    assert_ne!(drawdown, tail);
}

#[test]
fn unknown_metric_is_refused_instead_of_falling_back() {
    let rows = vec![
        reading_row(0, 0, 100.0, 100.0, 100.0, 1.0),
        reading_row(1, 3600, 101.0, 102.0, 99.0, 1.0),
    ];
    let error = outcome_for(&rows, 0, 1, "abs_retrun_atr").expect_err("unknown metric");
    assert!(error.contains("unsupported reading metric"), "{error}");
}

#[test]
fn missing_timestamp_never_satisfies_a_split() {
    assert!(!within_split(None, Some(0), None));
    assert!(!within_split(None, None, Some(10)));
    assert!(within_split(Some(5), Some(0), Some(10)));
    assert!(!within_split(Some(11), Some(0), Some(10)));
}

#[test]
fn a_gap_spanning_outcome_is_excluded() {
    let rows = vec![
        reading_row(0, 0, 100.0, 100.0, 100.0, 1.0),
        reading_row(1, 3600, 101.0, 102.0, 99.0, 1.0),
        reading_row(2, 10_800, 102.0, 103.0, 98.0, 1.0),
    ];
    assert_eq!(outcome_for(&rows, 0, 2, "range_atr"), Ok(None));
}

#[test]
fn contrast_se_uses_the_difference_influence() {
    let entry = |bundle: usize, bar: i64, outcome: f64| Entry {
        bundle,
        bar,
        value: outcome,
        outcome,
    };
    let first = [entry(0, 0, 1.0), entry(0, 20, 3.0)];
    let second = [entry(0, 40, 0.0), entry(0, 60, 2.0)];
    let first_refs: Vec<&Entry> = first.iter().collect();
    let second_refs: Vec<&Entry> = second.iter().collect();
    let se = stats::contrast_se(&first_refs, &second_refs, 20).expect("contrast se");
    // Four influence points at bars 0,20,40,60 with weights. The primary
    // Bartlett HAC bandwidth is three horizons (60), so lags 20, 40, and 60
    // contribute with weights 41/61, 21/61, and 1/61.
    let bandwidth = stats::primary_bandwidth(20) as f64;
    let weight = |lag: f64| 1.0 - lag / (bandwidth + 1.0);
    let expected =
        (1.0 + 2.0 * (-0.25 * weight(20.0) - 0.5 * weight(40.0) + 0.25 * weight(60.0))).sqrt();
    assert!(
        (se - expected).abs() < 1e-12,
        "se was {se}, expected {expected}"
    );
}

fn risk_effect(coverage: f64, rank_ic_lcb: f64, ratio_lcb: f64) -> stats::Effect {
    stats::Effect {
        value: Some(0.2),
        lcb: Some(rank_ic_lcb),
        ucb: None,
        ratio: None,
        rank_ic: Some(0.2),
        rank_ic_lcb: Some(rank_ic_lcb),
        top_bottom_ratio: Some(1.5),
        top_bottom_ratio_lcb: Some(ratio_lcb),
        monotonicity: Some(0.8),
        coverage: Some(coverage),
        random_p: None,
        random_summary: None,
        lcb_method: Some("cluster_bootstrap"),
    }
}

#[test]
fn risk_verdict_enforces_coverage_and_cluster_lower_bounds() {
    let claim = Claim {
        id: "risk".to_owned(),
        subject: "atr".to_owned(),
        kind: "indicator".to_owned(),
        claim_type: "risk".to_owned(),
        metric: "realized_range_atr".to_owned(),
        horizon: 20,
        target_atr: None,
        stop_atr: None,
        baseline: None,
        source_column: Some("atr".to_owned()),
        target_claim: None,
        state_column: None,
        state_all: None,
        state_values: None,
        state_min: None,
        state_max: None,
        min_effect: None,
        expected_direction: "increase".to_owned(),
        calibration: Some(serde_json::json!({
            "target_coverage": 0.9,
            "min_rank_ic": 0.05,
            "min_ratio": 1.1
        })),
    };
    let entries = vec![
        Entry {
            bundle: 0,
            bar: 0,
            value: 1.0,
            outcome: 1.0,
        };
        200
    ];
    assert_eq!(
        verdict_for(&claim, &entries, &risk_effect(0.89, 0.1, 1.2)),
        serde_json::json!("fail")
    );
    assert_eq!(
        verdict_for(&claim, &entries, &risk_effect(0.95, 0.0, 1.2)),
        serde_json::json!("fail")
    );
    assert_eq!(
        verdict_for(&claim, &entries, &risk_effect(0.95, 0.1, 0.99)),
        serde_json::json!("fail")
    );
    assert_eq!(
        verdict_for(&claim, &entries, &risk_effect(0.95, 0.1, 1.2)),
        serde_json::json!("pass")
    );
}

#[test]
fn read_readings_requires_timestamps_and_continuous_bars() {
    let root = temp_root_for("continuity");
    let missing = root.join("missing");
    fs::create_dir_all(&missing).expect("missing dir");
    fs::write(
        missing.join("readings.csv"),
        "timeframe_secs,bar,close,high,low,atr\n3600,0,100,101,99,1\n",
    )
    .expect("missing header");
    let error = match read_readings(&missing, Some(3600)) {
        Ok(_) => panic!("missing timestamp column accepted"),
        Err(error) => error,
    };
    assert!(error.contains("timestamp"), "{error}");
    let gapped = root.join("gapped");
    fs::create_dir_all(&gapped).expect("gapped dir");
    fs::write(
        gapped.join("readings.csv"),
        "timeframe_secs,bar,timestamp,close,high,low,atr\n3600,0,1600000000,100,101,99,1\n3600,2,1600007200,100,101,99,1\n",
    )
    .expect("gapped bars");
    let error = match read_readings(&gapped, Some(3600)) {
        Ok(_) => panic!("non-continuous bars accepted"),
        Err(error) => error,
    };
    assert!(error.contains("non-continuous bar sequence"), "{error}");
    let _ = fs::remove_dir_all(root);
}

fn temp_root_for(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-model-claim-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("root");
    root
}

#[test]
fn campaign_verdict_uses_the_corrected_lower_bound_and_event_control() {
    let claim = Claim {
        id: "magnitude".to_owned(),
        subject: "ema".to_owned(),
        kind: "indicator".to_owned(),
        claim_type: "magnitude".to_owned(),
        metric: "range_atr".to_owned(),
        horizon: 20,
        target_atr: None,
        stop_atr: None,
        baseline: Some("unconditional".to_owned()),
        source_column: Some("range_expansion".to_owned()),
        target_claim: None,
        state_column: None,
        state_all: None,
        state_values: None,
        state_min: None,
        state_max: None,
        min_effect: Some(0.1),
        calibration: None,
        expected_direction: "increase".to_owned(),
    };
    let entries: Vec<Entry> = (0..200)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: 1.0,
            outcome: 1.0,
        })
        .collect();
    let effect = stats::Effect {
        value: Some(0.15),
        lcb: Some(0.02),
        ucb: Some(0.28),
        ratio: None,
        rank_ic: None,
        rank_ic_lcb: None,
        top_bottom_ratio: None,
        top_bottom_ratio_lcb: None,
        monotonicity: None,
        coverage: Some(0.5),
        random_p: None,
        random_summary: None,
        lcb_method: Some("cluster_contrast"),
    };
    let (lcb, ucb) = corrected_contrast_bounds(&effect, 3.587_914_672_287_961_3);
    assert!(
        lcb.is_some_and(|value| value < 0.0),
        "corrected LCB {lcb:?}"
    );
    assert!(
        ucb.is_some_and(|value| value > 0.28),
        "corrected UCB {ucb:?}"
    );
    assert_eq!(verdict_for(&claim, &entries, &effect), json!("pass"));
    assert_eq!(
        verdict_for_campaign(&claim, &entries, &effect, lcb, ucb, None, None, 0.000_333),
        json!("fail")
    );
    let event_claim = Claim {
        kind: "event".to_owned(),
        ..claim.clone()
    };
    let event_effect = stats::Effect {
        value: effect.value,
        lcb: effect.lcb,
        ucb: effect.ucb,
        ratio: None,
        rank_ic: None,
        rank_ic_lcb: None,
        top_bottom_ratio: None,
        top_bottom_ratio_lcb: None,
        monotonicity: None,
        coverage: effect.coverage,
        random_p: Some(0.005),
        random_summary: None,
        lcb_method: effect.lcb_method,
    };
    let (event_lcb, event_ucb) = corrected_contrast_bounds(&event_effect, 3.587_914_672_287_961_3);
    assert_eq!(
        verdict_for_campaign(
            &event_claim,
            &entries,
            &event_effect,
            event_lcb,
            event_ucb,
            None,
            None,
            0.003_333
        ),
        json!("fail")
    );
}

#[test]
fn random_control_uses_the_expected_direction_tail() {
    let entries: Vec<Entry> = (0..40)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: 1.0,
            outcome: -2.0,
        })
        .collect();
    let all: Vec<Entry> = (0..200)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: 1.0,
            outcome: if index < 40 { -2.0 } else { 0.0 },
        })
        .collect();
    let lower = stats::random_summary(&entries, &all, 20, 0, 200, true)
        .map(|summary| summary.p)
        .expect("lower tail p");
    let upper = stats::random_summary(&entries, &all, 20, 0, 200, false)
        .map(|summary| summary.p)
        .expect("upper tail p");
    assert!(lower < upper, "lower={lower} upper={upper}");
}

mod calibration;
mod gates;
mod remediation;
