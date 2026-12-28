use super::*;

#[test]
fn a_context_claim_evaluates_cross_column_and_opposed_state_clauses() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[
            {"id":"signal.ema_pair_cross","kind":"event","claim_type":"direction","metric":"barrier_net","horizon_bars":20,"baseline":"matched_barrier","target_atr":1.0,"stop_atr":1.0},
            {"id":"cross_match","kind":"indicator","claim_type":"context","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"signal.ema_pair_cross","min_effect":0.01,"state_all":[{"column":"poc_distance_atr","match_column":"adx_regime"}]},
            {"id":"opposed_prediction","kind":"indicator","claim_type":"context","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"signal.ema_pair_cross","min_effect":0.01,"state_all":[{"column":"poc_distance_atr","oppose_prediction":true}]},
            {"id":"opposed_column","kind":"indicator","claim_type":"context","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"signal.ema_pair_cross","min_effect":0.01,"state_all":[{"column":"poc_distance_atr","oppose_column":"adx_regime"}]},
            {"id":"context_event_state_all","kind":"event","claim_type":"context","metric":"lift_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"signal.ema_pair_cross","min_effect":0.01,"state_all":[{"column":"adx_regime","values":[1]}]}
        ]}"#,
    )
    .expect("claims");
    for id in [
        "cross_match",
        "opposed_prediction",
        "opposed_column",
        "context_event_state_all",
    ] {
        let out = root.join(id);
        run(&args_with_claims(&root, id, &out, &claims)).expect("context claim");
        let claim = store::read_json(&out.join("claim.json")).expect("claim");
        assert_eq!(
            claim["prediction_source"],
            "target_claim:signal.ema_pair_cross:event:signal.ema_pair_cross"
        );
        assert!(claim["n"].as_u64().is_some_and(|n| n > 0), "{id}: {claim}");
        assert!(claim["state_increment"].is_number() || claim["state_increment"].is_null());
    }
}

#[test]
fn interaction_delta_honors_state_all_decrease_and_campaign_bounds() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[
            {"id":"signal.compression_breakout","kind":"event","claim_type":"direction","metric":"barrier_net","horizon_bars":20,"baseline":"matched_barrier","target_atr":1.0,"stop_atr":1.0},
            {"id":"interaction_state_all","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"min_effect":0.0,"baseline":"target_claim","target_claim":"signal.compression_breakout","expected_direction":"decrease","state_all":[{"column":"poc_distance_atr","match_column":"adx_regime"}]}
        ]}"#,
    )
    .expect("claims");
    let out = root.join("out");
    let mut run_args = args_with_claims(&root, "interaction_state_all", &out, &claims);
    run_args.push("--primary-cells".to_owned());
    run_args.push("150".to_owned());
    run(&run_args).expect("interaction claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["claim_type"], "context");
    assert_eq!(claim["metric"], "interaction_delta");
    assert_eq!(claim["expected_direction"], "decrease");
    assert_eq!(claim["primary_cells"], 150);
    assert!(claim["n"].as_u64().is_some_and(|n| n > 0));
    assert!(claim["effect_lcb_corrected"].is_number() || claim["effect_lcb_corrected"].is_null());
    assert!(claim["effect_ucb_corrected"].is_number() || claim["effect_ucb_corrected"].is_null());
    assert!(claim["campaign_verdict"].is_string());
    assert!(claim["verdict"].is_string());
    assert!(
        claim["corrected_alpha"]
            .as_f64()
            .is_some_and(|alpha| (alpha - 0.05 / 150.0).abs() < 1e-12)
    );
}

#[test]
fn event_magnitude_claim_filters_entries_by_reading_state() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"signal.ema_pair_cross","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1}]}"#,
    )
    .expect("claims");
    let all_out = root.join("all");
    run(&args_with_claims(
        &root,
        "signal.ema_pair_cross",
        &all_out,
        &claims,
    ))
    .expect("unfiltered");
    let all = store::read_json(&all_out.join("claim.json")).expect("claim");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"signal.ema_pair_cross","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_column":"poc_distance_atr","state_min":0.1}]}"#,
    )
    .expect("filtered claims");
    let filtered_out = root.join("filtered");
    run(&args_with_claims(
        &root,
        "signal.ema_pair_cross",
        &filtered_out,
        &claims,
    ))
    .expect("filtered");
    let filtered = store::read_json(&filtered_out.join("claim.json")).expect("claim");
    assert_eq!(all["n"], 27);
    assert_eq!(filtered["n"], 7);
    assert!(filtered["effect"].is_number() || filtered["effect"].is_null());
}

#[test]
fn event_risk_verdict_uses_coverage_bound_and_random_control() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[{"id":"signal.ema_pair_cross","kind":"event","claim_type":"risk","metric":"downside_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.01,"expected_direction":"increase","calibration":{"target_coverage":0.05}}]}"#,
    )
    .expect("claims");
    let out = root.join("out");
    run(&args_with_claims(
        &root,
        "signal.ema_pair_cross",
        &out,
        &claims,
    ))
    .expect("risk event");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["claim_type"], "risk");
    assert!(claim["coverage"].as_f64().is_some_and(|value| value > 0.05));
    assert!(claim["random_p"].is_number());
    assert!(claim["effect_lcb_corrected"].is_number() || claim["effect_lcb_corrected"].is_null());
    assert_eq!(claim["verdict"], json!("insufficient"));
    assert_eq!(claim["campaign_verdict"], json!("insufficient"));
}

#[test]
fn risk_event_verdict_enforces_coverage_bound_and_control() {
    let base = Claim {
        id: "risk_event".to_owned(),
        subject: "signal.ema_pair_cross".to_owned(),
        kind: "event".to_owned(),
        claim_type: "risk".to_owned(),
        metric: "downside_atr".to_owned(),
        horizon: 20,
        target_atr: None,
        stop_atr: None,
        baseline: Some("matched_non_event".to_owned()),
        source_column: None,
        target_claim: None,
        state_column: None,
        state_all: None,
        state_values: None,
        state_min: None,
        state_max: None,
        min_effect: Some(0.1),
        calibration: Some(json!({"target_coverage": 0.5})),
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
        value: Some(0.2),
        lcb: Some(0.05),
        ucb: Some(0.35),
        ratio: None,
        rank_ic: None,
        rank_ic_lcb: None,
        top_bottom_ratio: None,
        top_bottom_ratio_lcb: None,
        monotonicity: None,
        coverage: Some(0.6),
        random_p: Some(0.0005),
        random_summary: None,
        lcb_method: Some("cluster_contrast"),
    };
    assert_eq!(verdict_for(&base, &entries, &effect), json!("pass"));
    assert_eq!(
        verdict_for_campaign(
            &base,
            &entries,
            &effect,
            Some(0.02),
            Some(0.4),
            None,
            None,
            0.001
        ),
        json!("pass")
    );
    let low_coverage = stats::Effect {
        coverage: Some(0.4),
        ..effect.clone()
    };
    assert_eq!(verdict_for(&base, &entries, &low_coverage), json!("fail"));
    let bad_control = stats::Effect {
        random_p: Some(0.2),
        random_summary: None,
        ..effect.clone()
    };
    assert_eq!(verdict_for(&base, &entries, &bad_control), json!("fail"));
    let weak_bound = stats::Effect {
        lcb: Some(-0.01),
        ucb: Some(0.35),
        ..effect.clone()
    };
    assert_eq!(verdict_for(&base, &entries, &weak_bound), json!("fail"));
    assert_eq!(
        verdict_for_campaign(
            &base,
            &entries,
            &effect,
            Some(-0.01),
            Some(0.4),
            None,
            None,
            0.001
        ),
        json!("fail")
    );
    let decrease = Claim {
        expected_direction: "decrease".to_owned(),
        ..base.clone()
    };
    let negative = stats::Effect {
        value: Some(-0.2),
        lcb: Some(-0.35),
        ucb: Some(-0.05),
        ..effect.clone()
    };
    assert_eq!(verdict_for(&decrease, &entries, &negative), json!("pass"));
    assert_eq!(verdict_for(&base, &entries, &negative), json!("fail"));
    let touching = stats::Effect {
        ucb: Some(0.0),
        ..negative
    };
    assert_eq!(verdict_for(&decrease, &entries, &touching), json!("fail"));
}

#[test]
fn interaction_magnitude_event_target_matches_event_direction() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[
            {"id":"signal.compression_breakout","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1},
            {"id":"interaction_event_direction","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"min_effect":0.0,"baseline":"target_claim","target_claim":"signal.compression_breakout","expected_direction":"increase","state_all":[{"column":"poc_distance_atr","match_prediction":true}]}
        ]}"#,
    )
    .expect("claims");
    let out = root.join("out");
    run(&args_with_claims(
        &root,
        "interaction_event_direction",
        &out,
        &claims,
    ))
    .expect("interaction event direction");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert!(claim["n"].as_u64().is_some_and(|n| n > 0), "{claim}");
    assert!(claim["effect_lcb_corrected"].is_number() || claim["effect_lcb_corrected"].is_null());
}

#[test]
fn interaction_structure_event_target_uses_path_reaction() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[
            {"id":"signal.compression_breakout","kind":"event","claim_type":"structure","metric":"path_reaction","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"expected_direction":"increase"},
            {"id":"interaction_structure","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"min_effect":0.0,"baseline":"target_claim","target_claim":"signal.compression_breakout","expected_direction":"increase","state_column":"poc_distance_atr","state_min":0.0}
        ]}"#,
    )
    .expect("claims");
    let out = root.join("out");
    run(&args_with_claims(
        &root,
        "interaction_structure",
        &out,
        &claims,
    ))
    .expect("structure target interaction");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["target_claim"], "signal.compression_breakout");
    assert_eq!(claim["target_metric"], "path_reaction");
    assert!(claim["n"].as_u64().is_some_and(|n| n > 0), "{claim}");
    assert!(claim["effect_lcb_corrected"].is_number() || claim["effect_lcb_corrected"].is_null());
}

#[test]
fn malformed_legacy_and_state_all_gates_are_rejected() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[
            {"id":"signal.compression_breakout","kind":"event","claim_type":"direction","metric":"barrier_net","horizon_bars":20,"baseline":"matched_barrier","target_atr":1.0,"stop_atr":1.0},
            {"id":"legacy_no_condition","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"min_effect":0.0,"baseline":"target_claim","target_claim":"signal.compression_breakout","state_column":"adx_regime"},
            {"id":"state_all_no_mode","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"min_effect":0.0,"baseline":"target_claim","target_claim":"signal.compression_breakout","state_all":[{"column":"adx_regime"}]},
            {"id":"state_all_bad_bound","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"min_effect":0.0,"baseline":"target_claim","target_claim":"signal.compression_breakout","state_all":[{"column":"adx_regime","values":[1],"min":"1"}]},
            {"id":"state_all_bad_values","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"min_effect":0.0,"baseline":"target_claim","target_claim":"signal.compression_breakout","state_all":[{"column":"adx_regime","values":[]}]}
        ]}"#,
    )
    .expect("claims");
    for (id, expected) in [
        ("legacy_no_condition", "needs state_values or a state bound"),
        ("state_all_no_mode", "choose exactly one"),
        ("state_all_bad_bound", "min must be a number"),
        ("state_all_bad_values", "non-empty numeric list"),
    ] {
        let out = root.join(id);
        let error = run(&args_with_claims(&root, id, &out, &claims))
            .expect_err("malformed gate must be rejected");
        assert!(error.contains(expected), "{id}: {error}");
    }
}

#[test]
fn missing_confidence_bounds_and_controls_fail_closed() {
    let entries: Vec<Entry> = (0..200)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: 1.0,
            outcome: 1.0,
        })
        .collect();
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
    let missing_bounds = stats::Effect {
        value: Some(0.2),
        lcb: None,
        ucb: None,
        ratio: None,
        rank_ic: None,
        rank_ic_lcb: None,
        top_bottom_ratio: None,
        top_bottom_ratio_lcb: None,
        monotonicity: None,
        coverage: Some(0.5),
        random_p: Some(0.0001),
        random_summary: None,
        lcb_method: Some("cluster_contrast"),
    };
    assert_eq!(
        verdict_for(&claim, &entries, &missing_bounds),
        json!("fail")
    );
    let bounded = stats::Effect {
        lcb: Some(0.05),
        ucb: Some(0.35),
        random_p: None,
        random_summary: None,
        ..missing_bounds
    };
    assert_eq!(verdict_for(&claim, &entries, &bounded), json!("pass"));
    assert_eq!(
        verdict_for_campaign(
            &claim,
            &entries,
            &bounded,
            Some(0.02),
            Some(0.4),
            None,
            None,
            0.001
        ),
        json!("fail")
    );
    let controlled = stats::Effect {
        random_p: Some(0.0005),
        random_summary: None,
        ..bounded
    };
    assert_eq!(
        verdict_for_campaign(
            &claim,
            &entries,
            &controlled,
            Some(0.02),
            Some(0.4),
            None,
            None,
            0.001
        ),
        json!("pass")
    );
    let decrease = Claim {
        expected_direction: "decrease".to_owned(),
        ..claim
    };
    let missing_upper = stats::Effect {
        value: Some(-0.2),
        lcb: Some(-0.35),
        ucb: None,
        ..controlled
    };
    assert_eq!(
        verdict_for(&decrease, &entries, &missing_upper),
        json!("fail")
    );
}

#[test]
fn event_verdicts_require_a_present_random_control() {
    let entries: Vec<Entry> = (0..200)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: 1.0,
            outcome: 1.0,
        })
        .collect();
    let effect = stats::Effect {
        value: Some(0.2),
        lcb: Some(0.05),
        ucb: Some(0.35),
        ratio: None,
        rank_ic: None,
        rank_ic_lcb: None,
        top_bottom_ratio: None,
        top_bottom_ratio_lcb: None,
        monotonicity: None,
        coverage: Some(0.6),
        random_p: None,
        random_summary: None,
        lcb_method: Some("cluster_contrast"),
    };
    let risk_event = Claim {
        id: "risk_event".to_owned(),
        subject: "signal.ema_pair_cross".to_owned(),
        kind: "event".to_owned(),
        claim_type: "risk".to_owned(),
        metric: "downside_atr".to_owned(),
        horizon: 20,
        target_atr: None,
        stop_atr: None,
        baseline: Some("matched_non_event".to_owned()),
        source_column: None,
        target_claim: None,
        state_column: None,
        state_all: None,
        state_values: None,
        state_min: None,
        state_max: None,
        min_effect: Some(0.05),
        calibration: Some(json!({"target_coverage": 0.5})),
        expected_direction: "increase".to_owned(),
    };
    assert_eq!(verdict_for(&risk_event, &entries, &effect), json!("fail"));
    let magnitude_event = Claim {
        claim_type: "magnitude".to_owned(),
        calibration: None,
        ..risk_event
    };
    assert_eq!(
        verdict_for_campaign(
            &magnitude_event,
            &entries,
            &effect,
            Some(0.02),
            Some(0.4),
            None,
            None,
            0.001
        ),
        json!("fail")
    );
}

#[test]
fn direct_evaluator_state_filters_fail_closed_and_preserve_valid_filters() {
    let root = fixture();
    let claims = root.join("claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[
            {"id":"signal.ema_pair_cross","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_column":"poc_distance_atr"},
            {"id":"mixed_state","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_column":"poc_distance_atr","state_values":[0.2],"state_min":0.0},
            {"id":"inverted_bounds","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_column":"poc_distance_atr","state_min":1.0,"state_max":0.0},
            {"id":"empty_values","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_column":"poc_distance_atr","state_values":[]},
            {"id":"string_values","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_column":"poc_distance_atr","state_values":["x"]},
            {"id":"values_without_column","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_values":[0.2]},
            {"id":"event_state_all","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_all":[{"column":"adx_regime","values":[1]}]},
            {"id":"mixed_column_and_state_all","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"signal.ema_pair_cross","state_column":"adx_regime","state_all":[{"column":"adx_regime","values":[1]}]},
            {"id":"indicator_magnitude_state_all","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":0.1,"state_all":[{"column":"adx_regime","values":[1]}]},
            {"id":"indicator_risk_state_column","kind":"indicator","claim_type":"risk","metric":"realized_range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","state_column":"adx_regime","state_values":[1]},
            {"id":"structure_state_column","kind":"event","claim_type":"structure","metric":"path_reaction","horizon_bars":20,"baseline":"matched_non_event","state_column":"adx_regime","state_values":[1]},
            {"id":"direction_state_values","kind":"event","claim_type":"direction","metric":"barrier_net","horizon_bars":20,"baseline":"matched_barrier","target_atr":1.0,"stop_atr":1.0,"state_column":"adx_regime","state_values":[1]},
            {"id":"context_missing_state","kind":"indicator","claim_type":"context","metric":"interaction_delta","horizon_bars":20,"baseline":"target_claim","target_claim":"signal.ema_pair_cross"},
            {"id":"null_state_all","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":0.1,"state_all":null}
        ]}"#,
    )
    .expect("claims");
    for (id, expected) in [
        (
            "signal.ema_pair_cross",
            "needs state_values or a state bound",
        ),
        (
            "mixed_state",
            "must not mix state_values with state_min/state_max",
        ),
        ("inverted_bounds", "state_min must not exceed state_max"),
        ("empty_values", "non-empty numeric list"),
        ("string_values", "non-empty numeric list"),
        ("values_without_column", "require state_column"),
        (
            "event_state_all",
            "state_all is not supported on an event claim",
        ),
        (
            "mixed_column_and_state_all",
            "must not mix state_column with state_all",
        ),
        (
            "indicator_magnitude_state_all",
            "state fields are not supported on this claim type",
        ),
        (
            "indicator_risk_state_column",
            "state fields are not supported on this claim type",
        ),
        (
            "structure_state_column",
            "state fields are not supported on this claim type",
        ),
        (
            "direction_state_values",
            "state fields are not supported on this claim type",
        ),
        ("context_missing_state", "needs state_column or state_all"),
        (
            "null_state_all",
            "state fields are not supported on this claim type",
        ),
    ] {
        let out = root.join(id);
        let error = run(&args_with_claims(&root, id, &out, &claims))
            .expect_err("malformed state filter must be rejected");
        assert!(error.contains(expected), "{id}: {error}");
    }
    let valid_claims = root.join("valid-claims.json");
    fs::write(
        &valid_claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[
            {"id":"signal.ema_pair_cross","kind":"event","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"matched_non_event","min_effect":0.1,"state_column":"poc_distance_atr","state_values":[0.2]}
        ]}"#,
    )
    .expect("valid claims");
    let out = root.join("valid_float_values_out");
    run(&args_with_claims(
        &root,
        "signal.ema_pair_cross",
        &out,
        &valid_claims,
    ))
    .expect("valid numeric state filter must evaluate");
}

#[test]
fn non_event_campaign_control_is_deterministic_and_available_for_magnitude_and_risk() {
    let entries: Vec<Entry> = (0..200)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: index as f64,
            outcome: index as f64 * 0.1,
        })
        .collect();
    let magnitude = Claim {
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
    let first = effect_for(&magnitude, &entries, &entries, 0, 100);
    let second = effect_for(&magnitude, &entries, &entries, 0, 100);
    assert_eq!(first.random_p, second.random_p);
    let p_value = first.random_p.expect("non-event magnitude control p-value");
    assert!(p_value <= 0.05, "perfect monotone control p={p_value}");
    assert_eq!(
        verdict_for_campaign(
            &magnitude, &entries, &first, first.lcb, first.ucb, None, None, 0.05
        ),
        json!("pass")
    );

    let risk = Claim {
        claim_type: "risk".to_owned(),
        metric: "realized_range_atr".to_owned(),
        calibration: Some(json!({"target_coverage": 0.5})),
        ..magnitude.clone()
    };
    let risk_effect = effect_for(&risk, &entries, &entries, 0, 100);
    let risk_p = risk_effect
        .random_p
        .expect("non-event risk control p-value");
    assert!(risk_p <= 0.05, "perfect monotone risk control p={risk_p}");
    assert_eq!(
        risk_effect.random_p,
        effect_for(&risk, &entries, &entries, 0, 100).random_p
    );
}

#[test]
fn cli_reports_effective_and_requested_draws_for_corrected_alpha() {
    let root = fixture();
    let claims = root.join("g2-cli-claims.json");
    fs::write(
        &claims,
        r#"{"schema":"quantrule.validation/v2","version":"test","claims":[
            {"id":"g2_cli","kind":"indicator","claim_type":"magnitude","metric":"range_atr","horizon_bars":20,"baseline":"unconditional","source_column":"momentum_atr","min_effect":0.1,"expected_direction":"increase"}
        ]}"#,
    )
    .expect("claims");
    let out = root.join("g2_cli_out");
    let mut run_args = args_with_claims(&root, "g2_cli", &out, &claims);
    run_args.extend([
        "--primary-cells".to_owned(),
        "887".to_owned(),
        "--random-draws".to_owned(),
        "2000".to_owned(),
    ]);
    run(&run_args).expect("full-search magnitude claim");
    let claim = store::read_json(&out.join("claim.json")).expect("claim");
    assert_eq!(claim["random_draws_requested"], 2000);
    assert!(
        claim["random_draws"]
            .as_u64()
            .is_some_and(|draws| draws >= 17_739)
    );
    assert!(
        claim["corrected_alpha"]
            .as_f64()
            .is_some_and(|alpha| (alpha - 0.05 / 887.0).abs() < 1e-15)
    );
    assert!(claim["random_p"].is_number());
    assert!(claim["campaign_verdict"].is_string());
}

#[test]
fn non_event_campaign_control_reaches_the_full_search_alpha() {
    let entries: Vec<Entry> = (0..200)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: index as f64,
            outcome: index as f64 * 0.1,
        })
        .collect();
    let magnitude = Claim {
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
    let alpha = 0.05 / 887.0;
    let draws = crate::research::eval::control_draws(2_000, alpha);
    assert!(draws >= 17_739, "draws={draws}");
    assert!(1.0 / (draws as f64 + 1.0) <= alpha);
    let z = crate::research::stats::inverse_normal_cdf(1.0 - alpha / 2.0);

    let pass_effect = effect_for(&magnitude, &entries, &entries, 0, draws);
    let pass_p = pass_effect.random_p.expect("full-search magnitude p-value");
    assert!(pass_p <= alpha, "p={pass_p} alpha={alpha}");
    let (pass_lcb, pass_ucb) = corrected_contrast_bounds(&pass_effect, z);
    assert_eq!(
        verdict_for_campaign(
            &magnitude,
            &entries,
            &pass_effect,
            pass_lcb,
            pass_ucb,
            None,
            None,
            alpha
        ),
        json!("pass")
    );

    let reversed: Vec<Entry> = (0..200)
        .map(|index| Entry {
            bundle: 0,
            bar: index,
            value: index as f64,
            outcome: (199 - index) as f64 * 0.1,
        })
        .collect();
    let fail_effect = effect_for(&magnitude, &reversed, &reversed, 0, draws);
    let fail_p = fail_effect.random_p.expect("full-search magnitude p-value");
    assert!(fail_p > alpha, "p={fail_p} alpha={alpha}");
    let (fail_lcb, fail_ucb) = corrected_contrast_bounds(&fail_effect, z);
    assert_eq!(
        verdict_for_campaign(
            &magnitude,
            &reversed,
            &fail_effect,
            fail_lcb,
            fail_ucb,
            None,
            None,
            alpha
        ),
        json!("fail")
    );

    let risk = Claim {
        claim_type: "risk".to_owned(),
        metric: "realized_range_atr".to_owned(),
        calibration: Some(json!({"target_coverage": 0.5})),
        ..magnitude
    };
    let risk_effect = effect_for(&risk, &entries, &entries, 0, draws);
    let risk_p = risk_effect.random_p.expect("full-search risk p-value");
    assert!(risk_p <= alpha, "risk p={risk_p} alpha={alpha}");
}
