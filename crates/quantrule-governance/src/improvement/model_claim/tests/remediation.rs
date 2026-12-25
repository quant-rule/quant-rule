//! Regression tests for the evaluator statistical-validity remediation.

use super::super::interaction::directional_window;
use super::super::outcomes::{SplitOutcome, split_outcome_for};
use super::super::replication;
use super::super::stats;
use super::super::{Claim, Entry, Row, run};
use super::{args_with_claims, fixture, reading_row};
use crate::improvement::store;
use serde_json::json;

fn claim(expected_direction: &str) -> Claim {
    Claim {
        id: "probe".to_owned(),
        subject: "probe".to_owned(),
        kind: "indicator".to_owned(),
        claim_type: "magnitude".to_owned(),
        metric: "range_atr".to_owned(),
        horizon: 20,
        target_atr: None,
        stop_atr: None,
        baseline: Some("unconditional".to_owned()),
        source_column: Some("x".to_owned()),
        target_claim: None,
        state_column: None,
        state_all: None,
        state_values: None,
        state_min: None,
        state_max: None,
        min_effect: Some(0.1),
        calibration: None,
        expected_direction: expected_direction.to_owned(),
    }
}

fn entry(bundle: usize, bar: i64, value: f64, outcome: f64) -> Entry {
    Entry {
        bundle,
        bar,
        value,
        outcome,
    }
}

#[test]
fn split_outcome_purges_cross_split_gap_and_end_of_file_entries() {
    let rows: Vec<Row> = (0..=25)
        .map(|bar| reading_row(bar, bar * 3600, 100.0, 101.0, 99.0, 1.0))
        .collect();
    let split_end = Some(20 * 3600);
    assert!(matches!(
        split_outcome_for(&rows, 19, 2, "range_atr", None, split_end).expect("outcome"),
        SplitOutcome::Purged
    ));
    assert!(matches!(
        split_outcome_for(&rows, 18, 2, "range_atr", None, split_end).expect("outcome"),
        SplitOutcome::Included(_)
    ));
    assert!(matches!(
        split_outcome_for(&rows, 24, 2, "range_atr", None, None).expect("outcome"),
        SplitOutcome::Purged
    ));
    let mut gapped = rows.clone();
    gapped[5].timestamp = Some(6 * 3600);
    assert!(matches!(
        split_outcome_for(&gapped, 3, 2, "range_atr", None, None).expect("outcome"),
        SplitOutcome::Purged
    ));
    assert!(matches!(
        split_outcome_for(&gapped, 6, 2, "range_atr", None, None).expect("outcome"),
        SplitOutcome::Included(_)
    ));
}

#[test]
fn reading_claim_purges_entries_whose_horizon_crosses_split_end() {
    let root = fixture();
    let claims = root.join("split-claims.json");
    std::fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"probe_mag","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":0.1,"expected_direction":"increase"}]}"#,
    )
    .expect("claims");
    let out = root.join("split-out");
    let mut run_args = args_with_claims(&root, "probe_mag", &out, &claims);
    run_args.extend(["--split-end".to_owned(), "2020-09-25".to_owned()]);
    run(&run_args).expect("split run");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["n"], json!(280));
    assert_eq!(claim["purged"], json!(40));
}

#[test]
fn interaction_window_purges_cross_split_gap_and_end_of_file_entries() {
    let rows: Vec<Row> = (0..=25)
        .map(|bar| reading_row(bar, bar * 3600, 100.0, 101.0, 99.0, 1.0))
        .collect();
    let split_end = Some(20 * 3600);
    assert!(directional_window(&rows, 19, 2, None, split_end).is_none());
    assert_eq!(directional_window(&rows, 18, 2, None, split_end), Some(20));
    assert!(directional_window(&rows, 24, 2, None, None).is_none());
    let mut gapped = rows;
    gapped[5].timestamp = Some(6 * 3600);
    assert!(directional_window(&gapped, 3, 2, None, None).is_none());
    assert_eq!(directional_window(&gapped, 6, 2, None, None), Some(8));
}

#[test]
fn cluster_count_uses_overlap_aware_gap_rule() {
    let overlapping = [entry(0, 19, 1.0, 1.0), entry(0, 20, 1.0, 1.0)];
    assert_eq!(stats::cluster_count(&overlapping, 20), 1);
    let separated = [entry(0, 0, 1.0, 1.0), entry(0, 20, 1.0, 1.0)];
    assert_eq!(stats::cluster_count(&separated, 20), 2);
    let mixed = [
        entry(0, 19, 1.0, 1.0),
        entry(0, 20, 1.0, 1.0),
        entry(0, 39, 1.0, 1.0),
        entry(1, 19, 1.0, 1.0),
        entry(1, 20, 1.0, 1.0),
    ];
    assert_eq!(stats::cluster_count(&mixed, 20), 2);
}

#[test]
fn hac_contrast_includes_cross_block_overlap_covariance() {
    // Bars 19 and 20 are in different hard `bar / horizon` blocks, but their
    // 20-bar forward windows overlap. Bartlett HAC at bandwidth 20 must include
    // the lag-1 covariance term; the old fixed-block SE ignored it.
    let first = [entry(0, 18, 1.0, 0.0), entry(0, 19, 1.0, 2.0)];
    let second = [entry(0, 20, 1.0, 0.0), entry(0, 21, 1.0, 2.0)];
    let first_refs: Vec<&Entry> = first.iter().collect();
    let second_refs: Vec<&Entry> = second.iter().collect();
    let se = stats::contrast_se_bandwidth(&first_refs, &second_refs, 20).expect("hac se");
    let expected = (1.0_f64 / 21.0).sqrt();
    assert!(
        (se - expected).abs() < 1e-12,
        "se={se}, expected HAC {expected}"
    );
    assert!(se > 0.15, "fixed-block influence sums would be zero here");
}

#[test]
fn primary_hac_bandwidth_scales_with_the_claim_horizon() {
    assert_eq!(stats::primary_bandwidth(20), 60);
    let entries = [
        entry(0, 0, 1.0, 1.0),
        entry(0, 20, 1.0, 3.0),
        entry(0, 40, 1.0, 0.0),
        entry(0, 60, 1.0, 2.0),
    ];
    let first_refs = [&entries[0], &entries[1]];
    let second_refs = [&entries[2], &entries[3]];
    assert_eq!(
        stats::contrast_se(&first_refs, &second_refs, 20),
        stats::contrast_se_bandwidth(&first_refs, &second_refs, 60)
    );
}

#[test]
fn replication_gate_counts_only_instruments_with_declared_direction() {
    let positive_values = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
    let negative_values = [7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0];
    let outcomes = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let mut entries = Vec::new();
    for (bar, (value, outcome)) in positive_values.iter().zip(outcomes).enumerate() {
        entries.push(entry(0, bar as i64, *value, outcome));
    }
    for (bar, (value, outcome)) in negative_values.iter().zip(outcomes).enumerate() {
        entries.push(entry(1, bar as i64, *value, outcome));
    }
    let instruments = vec!["BTCUSDT".to_owned(), "EURUSD".to_owned()];
    let replication = replication::evaluate(&claim("increase"), &entries, &entries, &instruments);
    assert_eq!(replication.positive_instruments, 1);
    let effects = replication.instruments;
    assert!(effects[0]["positive"] == json!(true));
    assert!(effects[1]["positive"] == json!(false));
}

#[test]
fn reading_claim_replication_failure_overrides_a_passing_verdict() {
    let root = fixture();
    let claims = root.join("replication-claims.json");
    std::fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"probe_mag","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":0.1,"expected_direction":"increase"}]}"#,
    )
    .expect("claims");
    // Two labels for the same canonical instrument count once.
    let out = root.join("same-instrument");
    let mut args = args_with_claims(&root, "probe_mag", &out, &claims);
    args.extend([
        "--bundle".to_owned(),
        format!("BTCUSDT-2019={}", root.display()),
        "--min-instruments".to_owned(),
        "2".to_owned(),
    ]);
    run(&args).expect("run");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert!(
        claim["replication"]
            .as_u64()
            .is_some_and(|count| count <= 1)
    );
    assert_eq!(claim["verdict"], json!("fail"));
    assert_eq!(claim["campaign_verdict"], json!("fail"));
}

#[test]
fn resolution_and_dependence_metadata_are_present_on_reading_claims() {
    let root = fixture();
    let out = root.join("metadata");
    run(&args_with_claims(
        &root,
        "probe_mag",
        &out,
        &{
            let claims = root.join("metadata-claims.json");
            std::fs::write(
                &claims,
                r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"probe_mag","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":0.1,"expected_direction":"increase"}]}"#,
            )
            .expect("claims");
            claims
        },
    ))
    .expect("run");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["lcb_method"], "hac_bartlett");
    assert_eq!(claim["dependence"]["method"], "hac_bartlett");
    assert_eq!(
        claim["dependence"]["scales"]
            .as_array()
            .expect("scales")
            .len(),
        3
    );
    assert!(claim["random_valid_draws"].as_u64().is_some());
    assert!(claim["random_min_attainable_p"].is_number());
    assert!(claim["random_exceedances"].is_number());
    assert!(claim["random_at_resolution_boundary"].is_boolean());
}

#[test]
fn shuffle_draws_is_rejected_for_reading_claims() {
    let root = fixture();
    let claims = root.join("shuffle-claims.json");
    std::fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"probe_mag","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":0.1,"expected_direction":"increase"}]}"#,
    )
    .expect("claims");
    let out = root.join("shuffle-rejected");
    let mut args = args_with_claims(&root, "probe_mag", &out, &claims);
    args.extend(["--shuffle-draws".to_owned(), "100".to_owned()]);
    let error = run(&args).expect_err("reading claim must reject shuffle-draws");
    assert!(
        error.contains("--shuffle-draws is only supported"),
        "{error}"
    );
}
#[test]
fn canonical_instrument_identity_prefers_provenance_and_normalizes_year_labels() {
    use super::super::readers::bundle_instrument;
    let root = fixture();
    assert_eq!(
        bundle_instrument("EURUSD-2019", &root),
        "BTCUSDT",
        "provenance instrument wins over the label"
    );
    assert_eq!(
        bundle_instrument("BTCUSDT-2019", std::path::Path::new("/no-such-bundle")),
        "BTCUSDT"
    );
    assert_eq!(
        bundle_instrument("ETHUSDT_2020", std::path::Path::new("/no-such-bundle")),
        "ETHUSDT"
    );
}

#[test]
fn same_instrument_year_bundles_count_once_for_replication() {
    let outcomes = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let values = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
    let mut entries = Vec::new();
    for (bar, (value, outcome)) in values.iter().zip(outcomes).enumerate() {
        entries.push(entry(0, bar as i64, *value, outcome));
        entries.push(entry(1, bar as i64, *value, outcome));
    }
    let instruments = vec!["BTCUSDT".to_owned(), "BTCUSDT".to_owned()];
    let replication = replication::evaluate(&claim("increase"), &entries, &entries, &instruments);
    assert_eq!(
        replication.positive_instruments, 1,
        "two year bundles of one instrument must count once"
    );
    assert_eq!(replication.instruments.len(), 1);
    assert_eq!(replication.instruments[0]["instrument"], "BTCUSDT");
}

#[test]
fn replication_counts_two_positive_distinct_instruments() {
    let outcomes = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let mut entries = Vec::new();
    for (bar, outcome) in outcomes.iter().enumerate() {
        entries.push(entry(0, bar as i64, bar as f64, *outcome));
        entries.push(entry(1, bar as i64, bar as f64, *outcome));
    }
    let instruments = vec!["BTCUSDT".to_owned(), "EURUSD".to_owned()];
    let replication = replication::evaluate(&claim("increase"), &entries, &entries, &instruments);
    assert_eq!(replication.positive_instruments, 2);
    assert!(
        replication
            .instruments
            .iter()
            .all(|effect| effect["positive"] == json!(true))
    );
}

#[test]
fn replication_requires_the_declared_effect_threshold_not_just_a_positive_sign() {
    let outcomes = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let small_positive = [0.0, 0.0, 0.0, 0.0, 0.05, 0.05, 0.05, 0.05];
    let mut entries = Vec::new();
    for (bar, outcome) in outcomes.iter().enumerate() {
        entries.push(entry(0, bar as i64, bar as f64, *outcome));
        entries.push(entry(1, bar as i64, bar as f64, small_positive[bar]));
    }
    let instruments = vec!["BTCUSDT".to_owned(), "EURUSD".to_owned()];
    let replication = replication::evaluate(&claim("increase"), &entries, &entries, &instruments);
    assert_eq!(replication.positive_instruments, 1);
    assert_eq!(replication.instruments[0]["positive"], json!(true));
    assert_eq!(replication.instruments[1]["positive"], json!(false));
}

#[test]
fn interaction_replication_counts_only_instruments_with_declared_effect() {
    let interaction = Claim {
        claim_type: "context".to_owned(),
        metric: "interaction_delta".to_owned(),
        ..claim("increase")
    };
    let in_state = vec![
        entry(0, 0, 0.0, 2.0),
        entry(0, 1, 1.0, 2.0),
        entry(1, 0, 0.0, 0.0),
        entry(1, 1, 1.0, 0.0),
    ];
    let out_state = vec![
        entry(0, 2, 0.0, 1.0),
        entry(0, 3, 1.0, 1.0),
        entry(1, 2, 0.0, 1.0),
        entry(1, 3, 1.0, 1.0),
    ];
    let instruments = vec!["BTCUSDT".to_owned(), "EURUSD".to_owned()];
    let replication =
        replication::evaluate_interaction(&interaction, &in_state, &out_state, &instruments);
    assert_eq!(replication.positive_instruments, 1);
    assert_eq!(replication.instruments[0]["instrument"], "BTCUSDT");
    assert_eq!(replication.instruments[0]["positive"], json!(true));
    assert_eq!(replication.instruments[1]["instrument"], "EURUSD");
    assert_eq!(replication.instruments[1]["positive"], json!(false));
}

#[test]
fn model_claim_args_reject_invalid_statistical_parameters() {
    let parse = |extra: &[&str]| {
        let mut args = vec![
            "--bundle".to_owned(),
            "BTC=/tmp/bundle".to_owned(),
            "--claim-id".to_owned(),
            "probe".to_owned(),
            "--out".to_owned(),
            "/tmp/out".to_owned(),
        ];
        args.extend(extra.iter().map(|value| (*value).to_owned()));
        super::super::parse_args(&args)
    };
    assert!(parse(&[]).is_ok());
    for extra in [
        vec!["--cost-bps", "-1"],
        vec!["--cost-bps", "NaN"],
        vec!["--cost-bps", "inf"],
        vec!["--cost-bps", "-inf"],
        vec!["--random-draws", "-1"],
        vec!["--random-draws", "10000001"],
        vec!["--shuffle-draws", "-1"],
        vec!["--shuffle-draws", "10000001"],
        vec!["--primary-cells", "0"],
    ] {
        assert!(parse(&extra).is_err(), "{extra:?} should be rejected");
    }
}

#[test]
fn claim_loader_rejects_invalid_horizon_barriers_and_effect() {
    let root = fixture();
    let cases = [
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":0,"baseline":"unconditional","source_column":"momentum_atr"}"#,
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":-1,"baseline":"unconditional","source_column":"momentum_atr"}"#,
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20.5,"baseline":"unconditional","source_column":"momentum_atr"}"#,
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":"NaN","baseline":"unconditional","source_column":"momentum_atr"}"#,
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","target_atr":0}"#,
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","target_atr":-1}"#,
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","stop_atr":0}"#,
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","stop_atr":-1}"#,
        r#"{"id":"probe","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":-1}"#,
    ];
    for (index, claim) in cases.iter().enumerate() {
        let claims = root.join(format!("invalid-claim-{index}.json"));
        std::fs::write(
            &claims,
            format!(
                r#"{{"schema":"quantrule.validation/v2","version":"test","claims":[{claim}]}}"#
            ),
        )
        .expect("claims");
        let out = root.join(format!("invalid-out-{index}"));
        let error = run(&args_with_claims(&root, "probe", &out, &claims))
            .expect_err("invalid claim must be rejected");
        assert!(!error.is_empty(), "case {index}");
    }
}

#[test]
fn zero_draws_report_null_resolution_fields_without_fabricating_a_control() {
    let root = fixture();
    let claims = root.join("zero-draw-claims.json");
    std::fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"probe_mag","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":0.1,"expected_direction":"increase"}]}"#,
    )
    .expect("claims");
    let out = root.join("zero-draws");
    let mut args = args_with_claims(&root, "probe_mag", &out, &claims);
    let position = args
        .iter()
        .position(|arg| arg == "--out")
        .expect("out position");
    // Insert before --out so a later default override cannot mask the test.
    args.splice(
        position..position,
        ["--random-draws".to_owned(), "0".to_owned()],
    );
    run(&args).expect("run");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert!(claim["random_p"].is_null());
    assert!(claim["random_valid_draws"].is_null());
    assert!(claim["random_exceedances"].is_null());
    assert!(claim["random_min_attainable_p"].is_null());
    assert!(claim["random_at_resolution_boundary"].is_null());
}
