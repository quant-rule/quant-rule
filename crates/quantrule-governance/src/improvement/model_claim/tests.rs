use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};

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
        "timeframe_secs,bar,timestamp,open,high,low,close,volume,atr,momentum_atr,downside_risk,drawdown_atr,volatility_asymmetry,range_expansion,extended_atr_ratio,context_code,adx_regime,rvol_regime,poc_distance_atr\n",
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
            "3600,{index},{},{open:.4},{high:.4},{low:.4},{close:.4},10,{atr:.4},{momentum:.4},0.2,0.1,0.05,1.1,1.0,1,1,2,{:.4}",
            1_600_000_000 + index as i64 * 3_600,
            momentum / 5.0
        );
    }
    fs::write(root.join("readings.csv"), readings).expect("readings");
    let mut predictions =
        String::from("timeframe_secs,bar,timestamp,prediction,long_votes,short_votes\n");
    for index in (20..300).step_by(10) {
        let _ = writeln!(
            predictions,
            "3600,{index},{},1,1,0",
            1_600_000_000 + index as i64 * 3_600
        );
    }
    fs::write(root.join("prediction.csv"), predictions).expect("prediction");
    let mut events = String::from(
        "timeframe_secs,event_code,event_type_code,event_subtype_code,source_code,occurred_bar_index,available_bar_index,direction_code,reference_code,primary_value,reference_value,data_completeness\n",
    );
    for index in (30..300).step_by(10) {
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
        repo.join("docs/registry/validation.json")
            .display()
            .to_string(),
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
            close: 100.0,
            high: 100.0,
            low: 100.0,
            atr: Some(1.0),
            values: BTreeMap::new(),
        },
        Row {
            bar: 1,
            timestamp: Some(3600),
            close: 101.0,
            high: 102.0,
            low: 99.0,
            atr: Some(1.0),
            values: BTreeMap::new(),
        },
    ];
    let value = outcome_for(&rows, 0, 1, "range_atr").expect("outcome");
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
    let entries = event_entries(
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
        },
    )
    .expect("entries");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].bar, 15);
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
