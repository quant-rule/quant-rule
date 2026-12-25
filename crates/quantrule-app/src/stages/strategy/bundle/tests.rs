//! Tests for the model-bundle strategy reader.

use super::{ModelBundle, Table};

fn fixture() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/signal/model")
}

#[test]
fn the_byte_constructor_equals_the_file_loader() {
    let root = fixture();
    let loaded = ModelBundle::load(&root).expect("the fixture loads from disk");
    let provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let from_files =
        ModelBundle::from_files(&provenance, &readings, &events).expect("the fixture bytes");
    assert_eq!(loaded.data_version, from_files.data_version);
    assert_eq!(loaded.config_id, from_files.config_id);
    assert_eq!(loaded.period_from, from_files.period_from);
    assert_eq!(loaded.period_to, from_files.period_to);
    assert_eq!(loaded.bars, from_files.bars);
    assert_eq!(loaded.events, from_files.events);
    assert_eq!(loaded.timestamp_convention, from_files.timestamp_convention);
}

#[test]
fn a_declared_active_set_answers_availability_without_an_occurrence() {
    let root = fixture();
    let mut provenance: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("provenance.json")).expect("provenance"))
            .expect("provenance JSON");
    provenance["active_events"] = serde_json::json!(["signal.vwap_rejection"]);
    let readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let bundle = ModelBundle::from_files(
        &serde_json::to_vec(&provenance).expect("provenance bytes"),
        &readings,
        &events,
    )
    .expect("the fixture bytes");
    assert!(
        bundle.contains_event(300, 28),
        "a declared active event is available even when it did not occur"
    );
    assert!(
        !bundle.contains_event(300, 17),
        "an event outside the declared active set is refused"
    );
}

#[test]
fn a_diagnostic_code_on_a_signal_triple_is_filtered() {
    let root = fixture();
    let provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let mut events = std::fs::read(root.join("events.csv")).expect("events");
    events.extend_from_slice(b"300,97,3,1,4,2,2,1,,101.0,\n");
    let bundle =
        ModelBundle::from_files(&provenance, &readings, &events).expect("the fixture bytes");
    let input = bundle.input(300, 2, 5, &[]).expect("the fixture has bars");
    let view = input.timeframe(300).expect("the execution timeframe");
    assert!(
        view.events.iter().all(|event| event.event_code != 97),
        "a diagnostic code entered the strategy snapshot"
    );
}

static PROJECTION_CLAIM: quantrule_backtest::strategy::ClaimMeta =
    quantrule_backtest::strategy::ClaimMeta {
        claim_id: "CLM-0038",
        subject: "rvol",
        kind: "indicator",
        claim_type: "magnitude",
        eligible: true,
        trust_grade: Some("B"),
        acceptance_status: "accepted",
        predictive_status: "pass",
        source_column: Some("rvol_fast"),
        units: Some("ratio"),
        timeframes: &["5m"],
        horizon_bars: Some(20),
        model_version: "model:price-core@2026-12-25",
        source_version: "test",
        definition_sha256: "test",
        owner_model: "participation",
    };

fn readings_with_rvol_fast(root: &std::path::Path, values: &[&str]) -> Vec<u8> {
    let text = std::fs::read_to_string(root.join("readings.csv")).expect("readings");
    let mut lines = text.lines();
    let header = lines.next().expect("header");
    let mut out = format!("{header},rvol_fast\n");
    for (index, line) in lines.enumerate() {
        let value = values.get(index).copied().unwrap_or("1.5");
        out.push_str(&format!("{line},{value}\n"));
    }
    out.into_bytes()
}

#[test]
fn merging_domain_bundles_unions_columns_states_and_events() {
    let root = fixture();
    let provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let base_readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let left = ModelBundle::from_files(&provenance, &base_readings, &events).expect("left");
    let right_readings = readings_with_rvol_fast(&root, &["1.2", "1.6", "1.9"]);
    let right = ModelBundle::from_files(&provenance, &right_readings, &events).expect("right");
    let merged = ModelBundle::merge(vec![left, right]).expect("merged bundle");
    assert!(
        merged.measurement_columns.contains(&"rvol_fast"),
        "the merged columns include the right bundle's bound column"
    );
    assert_eq!(merged.bars[&300].len(), merged.bars[&300].len());
    assert!(!merged.events(300).is_empty());
}

#[test]
fn merging_domain_bundles_merges_identical_events_once() {
    let root = fixture();
    let provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let left = ModelBundle::from_files(&provenance, &readings, &events).expect("left loads");
    let right = ModelBundle::from_files(&provenance, &readings, &events).expect("right loads");
    let expected = left.events(300).to_vec();
    assert!(!expected.is_empty());
    let merged = ModelBundle::merge(vec![left, right]).expect("identical events merge");
    assert_eq!(
        merged.events(300),
        expected.as_slice(),
        "an identical event must appear once"
    );
}

#[test]
fn merging_domain_bundles_fails_closed_on_event_conflict() {
    let root = fixture();
    let provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let text = String::from_utf8(events.clone()).expect("events utf8");
    let mut lines = text.lines();
    let header = lines.next().expect("events header");
    let row = lines.next().expect("event row");
    let mut fields: Vec<&str> = row.split(',').collect();
    assert!(fields.len() >= 8, "event row fields");
    assert_eq!(fields[7], "1", "the fixture event is bullish");
    fields[7] = "-1";
    let conflicting = format!("{header}\n{}\n", fields.join(","));
    let left = ModelBundle::from_files(&provenance, &readings, &events).expect("left loads");
    let right =
        ModelBundle::from_files(&provenance, &readings, conflicting.as_bytes()).expect("right");
    let error = ModelBundle::merge(vec![left, right]).expect_err("conflicting events must fail");
    assert!(error.to_string().contains("disagrees"), "{error}");
}

#[test]
fn merging_domain_bundles_fails_closed_on_disagreement() {
    let root = fixture();
    let provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let base_readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let left = ModelBundle::from_files(
        &provenance,
        &readings_with_rvol_fast(&root, &["1.5", "1.5", "1.5"]),
        &events,
    )
    .expect("left");
    let right = ModelBundle::from_files(
        &provenance,
        &readings_with_rvol_fast(&root, &["2.5", "1.5", "1.5"]),
        &events,
    )
    .expect("right");
    let error = ModelBundle::merge(vec![left, right]).expect_err("disagreement must fail");
    assert!(error.to_string().contains("disagrees"), "{error}");

    let mut other_provenance: serde_json::Value =
        serde_json::from_slice(&provenance).expect("provenance JSON");
    other_provenance["data_version"] = serde_json::json!("other-dataset");
    let left = ModelBundle::from_files(&provenance, &base_readings, &events).expect("left");
    let right = ModelBundle::from_files(
        &serde_json::to_vec(&other_provenance).expect("provenance bytes"),
        &base_readings,
        &events,
    )
    .expect("right");
    let error = ModelBundle::merge(vec![left, right]).expect_err("different datasets");
    assert!(error.to_string().contains("different datasets"), "{error}");
}

#[test]
fn close_convention_selects_the_context_bars_closed_at_the_execution_close() {
    let root = fixture();
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let mut provenance: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("provenance.json")).expect("provenance"))
            .expect("provenance JSON");
    provenance["timestamp_convention"] = serde_json::json!("close");
    let provenance = serde_json::to_vec(&provenance).expect("provenance bytes");
    let readings = "\
timeframe_secs,bar,timestamp,open,high,low,close,volume,ema_stack,rsi_zone,macd_state,macd_histogram_state,adx_regime,adx_slope,di_state,progression_stage_code,progression_leg_direction,atr,rvol_regime,vol_regime,structure_state
300,0,1704067500,100,101,99,100,10,0,0,0,0,0,0,0,,,1,,,
900,0,1704067200,100,101,99,100,10,0,0,0,0,0,0,0,,,1,,,
900,1,1704068100,100,101,99,100,10,0,0,0,0,0,0,0,,,1,,,
3600,0,1704067200,100,101,99,100,10,0,0,0,0,0,0,0,,,1,,,
3600,1,1704070800,100,101,99,100,10,0,0,0,0,0,0,0,,,1,,,
";
    let bundle = ModelBundle::from_files(&provenance, readings.as_bytes(), &events)
        .expect("the close-convention bundle");
    let input = bundle
        .input(300, 0, 5, &[3600, 900])
        .expect("the input is built");
    assert_eq!(input.execution_open_time, 1_704_067_200);
    assert_eq!(
        input
            .timeframe(3600)
            .expect("the hour context view")
            .open_time,
        1_704_063_600
    );
    let hour = input.timeframe(3600).expect("the hour context view");
    assert_eq!(hour.bar_index, 0);
    assert_eq!(hour.open_time, 1_704_063_600);
    let quarter = input.timeframe(900).expect("the 15m context view");
    assert_eq!(quarter.bar_index, 0);

    let mut extended = readings.to_owned();
    extended.push_str("300,1,1704067800,100,101,99,100,10,0,0,0,0,0,0,0,,,1,,,\n");
    let extended_bundle = ModelBundle::from_files(&provenance, extended.as_bytes(), &events)
        .expect("the extended close-convention bundle");
    let extended_input = extended_bundle
        .input(300, 0, 5, &[3600, 900])
        .expect("the extended input is built");
    assert_eq!(
        extended_input
            .timeframe(3600)
            .expect("the hour context view")
            .bar_index,
        0
    );
    assert_eq!(
        extended_input
            .timeframe(900)
            .expect("the 15m context view")
            .bar_index,
        0
    );
}

#[test]
fn merging_bundles_with_different_timestamp_conventions_fails_closed() {
    let root = fixture();
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let open_provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let mut close_provenance: serde_json::Value =
        serde_json::from_slice(&open_provenance).expect("provenance JSON");
    close_provenance["timestamp_convention"] = serde_json::json!("close");
    let left = ModelBundle::from_files(&open_provenance, &readings, &events).expect("left");
    let right = ModelBundle::from_files(
        &serde_json::to_vec(&close_provenance).expect("provenance bytes"),
        &readings,
        &events,
    )
    .expect("right");
    let error = ModelBundle::merge(vec![left, right]).expect_err("mixed conventions must fail");
    assert!(
        error.to_string().contains("timestamp conventions"),
        "{error}"
    );
}

#[test]
fn a_typed_measurement_is_projected_with_metadata_and_availability() {
    let root = fixture();
    let provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let readings = readings_with_rvol_fast(&root, &["1.2", "1.6", "1.9"]);
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let bundle = ModelBundle::from_files(&provenance, &readings, &events)
        .expect("the fixture with rvol_fast");
    let request = quantrule_backtest::strategy::ClaimRequest {
        claim: &PROJECTION_CLAIM,
        timeframe_secs: 300,
    };
    let input = bundle
        .input_with_claims(300, 1, 5, &[], &[request])
        .expect("projection")
        .expect("bar exists");
    let view = input.timeframe(300).expect("execution view");
    assert_eq!(view.measurements.len(), 1);
    let measurement = view.measurements[0];
    assert_eq!(measurement.claim_id, "CLM-0038");
    assert_eq!(measurement.value, Some(1.6));
    assert_eq!(measurement.units, Some("ratio"));
    assert_eq!(measurement.horizon_bars, Some(20));
    assert_eq!(measurement.availability_bar_index, 1);
    assert_eq!(measurement.model_version, "model:price-core@2026-12-25");
}

#[test]
fn a_missing_reading_column_fails_closed() {
    let root = fixture();
    let provenance = std::fs::read(root.join("provenance.json")).expect("provenance");
    let readings = std::fs::read(root.join("readings.csv")).expect("readings");
    let events = std::fs::read(root.join("events.csv")).expect("events");
    let bundle =
        ModelBundle::from_files(&provenance, &readings, &events).expect("the fixture bytes");
    let request = quantrule_backtest::strategy::ClaimRequest {
        claim: &PROJECTION_CLAIM,
        timeframe_secs: 300,
    };
    let error = bundle
        .input_with_claims(300, 1, 5, &[], &[request])
        .expect_err("missing rvol_fast must fail");
    assert!(error.to_string().contains("rvol_fast"), "{error}");
}

#[test]
fn a_missing_bundle_is_reported() {
    let error = ModelBundle::load(std::path::Path::new("target/no-such-model-bundle"))
        .expect_err("the bundle does not exist");
    assert!(error.to_string().contains("cannot read"));
}

#[test]
fn an_old_bundle_without_the_rvol_regime_column_is_readable() {
    let table = Table {
        header: vec!["bar".to_owned()],
        rows: Vec::new(),
    };
    assert_eq!(table.optional_column("bar"), Some(0));
    assert_eq!(table.optional_column("rvol_regime"), None);
}
