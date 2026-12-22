use super::{Condition, SCHEMA, StrategyEngine, parse};
use quantrule_backtest::strategy::StateField;
use serde_json::json;

fn valid() -> serde_json::Value {
    json!({
        "schema": SCHEMA,
        "id": "strategy:compression-fade@2026-12-12",
        "engine": "event_composite",
        "execution_timeframe": "5m",
        "context_timeframes": ["15m", "1h"],
        "event_window_bars": 3,
        "time_stop_bars": 0,
        "require_contiguous": true,
        "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
        "entry": [
            { "kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 1, "source": 4, "direction": 1 }
        ],
        "exit": [
            { "kind": "state", "timeframe": "5m", "field": "macd_state", "value": -1 }
        ]
    })
}

#[test]
fn a_valid_event_composite_config_parses() {
    let config = parse(&valid(), "strategy.json").expect("the config is valid");
    assert_eq!(config.engine_name(), "event_composite");
    assert_eq!(config.execution_timeframe.code(), "5m");
    assert_eq!(config.context_timeframes.len(), 2);
    assert_eq!(config.entry_conditions().len(), 1);
    assert_eq!(config.exit_conditions().len(), 1);
}

#[test]
fn a_giveback_exit_config_parses() {
    let mut value = valid();
    value["giveback_atr"] = json!(1.0);
    value["giveback_arm_atr"] = json!(0.5);
    let config = parse(&value, "strategy.json").expect("the giveback config parses");
    let StrategyEngine::EventComposite(event) = config.engine else {
        panic!("the event-composite engine");
    };
    assert_eq!(event.giveback_atr(), Some(1.0));
    assert_eq!(event.giveback_arm_atr(), 0.5);
}

#[test]
fn the_breakout_retest_hold_event_parses() {
    let mut value = valid();
    value["entry"] = json!([
        { "kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 24, "source": 5, "direction": 1 }
    ]);
    let config = parse(&value, "strategy.json").expect("the registered retest event parses");
    assert!(matches!(
        config.entry_conditions()[0],
        Condition::Event {
            event_type: 3,
            subtype: 24,
            source: 5,
            direction: 1,
            ..
        }
    ));
}

#[test]
fn a_registered_source_alias_parses_with_the_event_code() {
    let mut value = valid();
    value["entry"] = json!([
        { "kind": "event", "timeframe": "5m", "event_type": 1, "subtype": 1, "source": 7, "event_code": 1, "direction": 1 }
    ]);
    let config = parse(&value, "strategy.json").expect("the source alias parses");
    assert!(matches!(
        config.entry_conditions()[0],
        Condition::Event {
            event_code: Some(1),
            source: 7,
            ..
        }
    ));

    value["entry"] = json!([
        { "kind": "event", "timeframe": "5m", "event_type": 1, "subtype": 1, "source": 7, "direction": 1 }
    ]);
    parse(&value, "strategy.json").expect("the source alias is unambiguous without a code");
}

#[test]
fn an_event_code_disambiguates_a_registered_triple() {
    let mut value = valid();
    value["entry"] = json!([
        { "kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 11, "source": 6, "event_code": 43, "direction": 0 }
    ]);
    let config = parse(&value, "strategy.json").expect("the coded event parses");
    assert!(matches!(
        config.entry_conditions()[0],
        Condition::Event {
            event_code: Some(43),
            ..
        }
    ));

    value["entry"] = json!([
        { "kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 11, "source": 6, "direction": 0 }
    ]);
    let error = parse(&value, "strategy.json").expect_err("the ambiguous triple is rejected");
    assert!(
        error.to_string().contains("several registered events"),
        "{error}"
    );
}

#[test]
fn a_contrarian_event_condition_parses() {
    let config = parse(
        &json!({
            "schema": SCHEMA,
            "engine": "event_composite",
            "execution_timeframe": "1m",
            "event_window_bars": 1,
            "time_stop_bars": 20,
            "require_contiguous": true,
            "risk": { "stop_atr_multiple": 4.0, "reward_to_risk": 0.25 },
            "entry": [
                {
                    "kind": "event",
                    "timeframe": "1m",
                    "event_type": 3,
                    "subtype": 7,
                    "source": 5,
                    "direction": 0,
                    "contrarian": true
                }
            ],
            "exit": []
        }),
        "strategy.json",
    )
    .expect("the contrarian config parses");
    assert!(matches!(
        config.entry_conditions()[0],
        Condition::Event {
            contrarian: true,
            ..
        }
    ));
}

#[test]
fn a_contrarian_state_condition_is_rejected() {
    let mut value = valid();
    value["entry"] = json!([
        { "kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 1, "source": 4, "direction": 1 },
        { "kind": "state", "timeframe": "5m", "field": "ema_stack", "value": 1, "contrarian": true }
    ]);
    let error = parse(&value, "strategy.json").expect_err("a state cannot be contrarian");
    assert!(error.to_string().contains("contrarian"));
}

#[test]
fn a_contrarian_bracket_event_is_rejected() {
    let error = parse(
        &json!({
            "schema": SCHEMA,
            "engine": "compression_bracket",
            "execution_timeframe": "5m",
            "time_stop_bars": 12,
            "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
            "event": {
                "timeframe": "5m",
                "event_type": 3,
                "subtype": 8,
                "source": 5,
                "contrarian": true
            },
            "entry_valid_bars": 1
        }),
        "strategy.json",
    )
    .expect_err("the bracket engine has no contrarian side");
    assert!(error.to_string().contains("contrarian"));
}

#[test]
fn an_rvol_regime_state_condition_parses() {
    let mut value = valid();
    value["exit"] = json!([
        { "kind": "state", "timeframe": "5m", "field": "rvol_regime", "value": -1 }
    ]);
    let config = parse(&value, "strategy.json").expect("the rvol regime state parses");
    assert!(matches!(
        config.exit_conditions()[0],
        Condition::State {
            field: StateField::RvolRegime,
            value: -1,
            ..
        }
    ));
}

#[test]
fn vol_and_structure_state_conditions_parse() {
    let mut value = valid();
    value["exit"] = json!([
        { "kind": "state", "timeframe": "5m", "field": "vol_regime", "value": 1 },
        { "kind": "state", "timeframe": "5m", "field": "structure_state", "value": -1 }
    ]);
    let config = parse(&value, "strategy.json").expect("the context states parse");
    assert!(matches!(
        config.exit_conditions()[0],
        Condition::State {
            field: StateField::VolRegime,
            value: 1,
            ..
        }
    ));
    assert!(matches!(
        config.exit_conditions()[1],
        Condition::State {
            field: StateField::StructureState,
            value: -1,
            ..
        }
    ));
}

#[test]
fn a_vol_regime_value_outside_its_bounds_is_rejected() {
    let mut value = valid();
    value["exit"] = json!([
        { "kind": "state", "timeframe": "5m", "field": "vol_regime", "value": 3 }
    ]);
    let error = parse(&value, "strategy.json").expect_err("the value is outside 0..=2");
    assert!(error.to_string().contains("outside its field's range"));
}

#[test]
fn a_valid_compression_bracket_config_parses() {
    let config = parse(
        &json!({
            "schema": SCHEMA,
            "engine": "compression_bracket",
            "execution_timeframe": "5m",
            "time_stop_bars": 12,
            "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
            "event": { "timeframe": "5m", "event_type": 3, "subtype": 8, "source": 5 },
            "entry_valid_bars": 1
        }),
        "strategy.json",
    )
    .expect("the config is valid");
    assert_eq!(config.engine_name(), "compression_bracket");
    assert_eq!(config.compression_event(), Some((300, 3, 8, 5)));
}

#[test]
fn an_unknown_engine_is_rejected() {
    let mut value = valid();
    value["engine"] = json!("weighted_score");
    let error = parse(&value, "strategy.json").expect_err("the engine is invalid");
    assert!(error.to_string().contains("event_composite"));
}

#[test]
fn a_context_timeframe_equal_to_execution_is_rejected() {
    let mut value = valid();
    value["context_timeframes"] = json!(["5m"]);
    let error = parse(&value, "strategy.json").expect_err("the context repeats execution");
    assert!(error.to_string().contains("context timeframe"));
}

#[test]
fn an_unknown_field_is_rejected() {
    let mut value = valid();
    value["entry"][0]["confidence"] = json!(0.9);
    let error = parse(&value, "strategy.json").expect_err("the field is unknown");
    assert!(error.to_string().contains("confidence"));
}

#[test]
fn a_bracket_event_timeframe_must_equal_execution() {
    let error = parse(
        &json!({
            "schema": SCHEMA,
            "engine": "compression_bracket",
            "execution_timeframe": "5m",
            "time_stop_bars": 12,
            "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
            "event": { "timeframe": "15m", "event_type": 3, "subtype": 8, "source": 5 },
            "entry_valid_bars": 1
        }),
        "strategy.json",
    )
    .expect_err("the event timeframe differs from execution");
    assert!(error.to_string().contains("execution timeframe"));
}

#[test]
fn a_compression_event_window_is_rejected() {
    let mut value = valid();
    value["engine"] = json!("compression_bracket");
    value["time_stop_bars"] = json!(12);
    value["event"] = json!({ "timeframe": "5m", "event_type": 3, "subtype": 8, "source": 5 });
    value["entry_valid_bars"] = json!(1);
    value.as_object_mut().expect("an object").remove("entry");
    value.as_object_mut().expect("an object").remove("exit");
    value["event_window_bars"] = json!(3);
    let error = parse(&value, "strategy.json").expect_err("the window is not a bracket field");
    assert!(error.to_string().contains("event_window_bars"));
}

mod typed_v2 {
    use super::super::{SCHEMA_TYPED, SCHEMA_TYPED_MODELS, parse_with_lookup};
    use super::*;
    use quantrule_backtest::strategy::ClaimMeta;

    static TEST_DIRECTION: ClaimMeta = ClaimMeta {
        claim_id: "CLM-0132",
        subject: "signal.ema_pair_cross",
        kind: "event",
        claim_type: "direction",
        eligible: true,
        trust_grade: Some("B"),
        acceptance_status: "accepted",
        predictive_status: "pass",
        source_column: None,
        units: None,
        timeframes: &[],
        horizon_bars: Some(20),
        model_version: "model:price-core@2026-12-13",
        source_version: "docs/registry/indicators.json@2026-12-13.1",
        definition_sha256: "test",
        owner_model: "trend",
    };

    static LIQUIDITY_PRESSURE: ClaimMeta = ClaimMeta {
        claim_id: "CLM-0252",
        subject: "close_location_volume_pressure",
        kind: "indicator",
        claim_type: "magnitude",
        eligible: true,
        trust_grade: Some("B"),
        acceptance_status: "accepted",
        predictive_status: "pass",
        source_column: Some("close_location_volume_pressure"),
        units: Some("ratio"),
        timeframes: &["1h"],
        horizon_bars: Some(20),
        model_version: "model:liquidity@2026-12-17",
        source_version: "test",
        definition_sha256: "test",
        owner_model: "liquidity",
    };

    static PRICE_IMPACT: ClaimMeta = ClaimMeta {
        claim_id: "CLM-0253",
        subject: "price_impact_proxy",
        kind: "indicator",
        claim_type: "magnitude",
        eligible: true,
        trust_grade: Some("B"),
        acceptance_status: "accepted",
        predictive_status: "pass",
        source_column: Some("price_impact_proxy"),
        units: Some("ratio"),
        timeframes: &["1h"],
        horizon_bars: Some(20),
        model_version: "model:liquidity@2026-12-17",
        source_version: "test",
        definition_sha256: "test",
        owner_model: "liquidity",
    };

    static TEST_TREND_DIRECTION: ClaimMeta = ClaimMeta {
        claim_id: "CLM-9100",
        subject: "signal.ema_pair_cross",
        kind: "event",
        claim_type: "direction",
        eligible: true,
        trust_grade: Some("B"),
        acceptance_status: "accepted",
        predictive_status: "pass",
        source_column: None,
        units: None,
        timeframes: &[],
        horizon_bars: Some(20),
        model_version: "model:trend@2026-12-17",
        source_version: "test",
        definition_sha256: "test",
        owner_model: "trend",
    };

    fn lookup(claim_id: &str) -> Option<&'static ClaimMeta> {
        if claim_id == "CLM-0132" {
            Some(&TEST_DIRECTION)
        } else if claim_id == "CLM-9100" {
            Some(&TEST_TREND_DIRECTION)
        } else {
            quantrule_backtest::strategy::registry::claim(claim_id)
        }
    }

    fn v12_valid() -> serde_json::Value {
        json!({
            "schema": SCHEMA_TYPED_MODELS,
            "id": "strategy:trend-filter@2026-12-17",
            "models": ["model:trend@2026-12-17"],
            "engine": "event_composite",
            "execution_timeframe": "1h",
            "context_timeframes": [],
            "event_window_bars": 1,
            "time_stop_bars": 20,
            "require_contiguous": true,
            "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
            "model_baselines": {"model:trend@2026-12-17": "MODEL-TREND-TEST-01"},
            "entry": [
                {
                    "kind": "event",
                    "claim_id": "CLM-9100",
                    "timeframe": "1h",
                    "event_type": 3,
                    "subtype": 2,
                    "source": 1,
                    "event_code": 9,
                    "direction": 1
                }
            ],
            "exit": []
        })
    }

    #[test]
    fn a_v12_strategy_requires_an_exact_baseline_for_each_selected_model() {
        let mut value = v12_valid();
        let _ = value
            .as_object_mut()
            .expect("object")
            .remove("model_baselines");
        let error = parse_typed(&value).expect_err("baseline is required");
        assert!(error.contains("model-baseline-missing"), "{error}");
    }

    #[test]
    fn a_v12_strategy_rejects_a_research_probe_reference() {
        let mut value = v12_valid();
        value["research_probe"] = json!("PROBE-2026-12-17-01");
        let error = parse_typed(&value).expect_err("probe is not a strategy");
        assert!(error.contains("research-probe-not-strategy"), "{error}");
    }

    #[test]
    fn a_v12_claim_timeframe_must_be_declared_by_the_claim() {
        static TIMEFRAME_CLAIM: ClaimMeta = ClaimMeta {
            claim_id: "CLM-9101",
            subject: "signal.ema_pair_cross",
            kind: "event",
            claim_type: "direction",
            eligible: true,
            trust_grade: Some("B"),
            acceptance_status: "accepted",
            predictive_status: "pass",
            source_column: None,
            units: None,
            timeframes: &["5m"],
            horizon_bars: Some(20),
            model_version: "model:trend@2026-12-17",
            source_version: "test",
            definition_sha256: "test",
            owner_model: "trend",
        };
        fn lookup2(claim_id: &str) -> Option<&'static ClaimMeta> {
            if claim_id == "CLM-9101" {
                Some(&TIMEFRAME_CLAIM)
            } else if claim_id == "CLM-9100" {
                Some(&TEST_TREND_DIRECTION)
            } else {
                quantrule_backtest::strategy::registry::claim(claim_id)
            }
        }
        let mut value = v12_valid();
        value["entry"][0]["claim_id"] = json!("CLM-9101");
        let error = parse_with_lookup(&value, "strategy.json", &lookup2)
            .expect_err("claim timeframe mismatch");
        assert!(
            error.to_string().contains("claim-timeframe-mismatch"),
            "{error}"
        );
    }

    #[test]
    fn a_related_claim_composition_requires_an_explicit_pair() {
        fn lookup_pair(claim_id: &str) -> Option<&'static ClaimMeta> {
            if claim_id == "CLM-0252" {
                Some(&LIQUIDITY_PRESSURE)
            } else if claim_id == "CLM-0253" {
                Some(&PRICE_IMPACT)
            } else if claim_id == "CLM-9100" {
                Some(&TEST_TREND_DIRECTION)
            } else {
                None
            }
        }
        let mut value = v12_valid();
        value["models"] = json!(["model:liquidity@2026-12-17", "model:trend@2026-12-17"]);
        value["model_baselines"] = json!({
            "model:liquidity@2026-12-17": "MODEL-LIQUIDITY-TEST-01",
            "model:trend@2026-12-17": "MODEL-TREND-TEST-01"
        });
        value["entry"] = json!([
            {"kind": "event", "claim_id": "CLM-9100", "timeframe": "1h", "event_type": 3, "subtype": 2, "source": 1, "event_code": 9, "direction": 1},
            {"kind": "measurement", "claim_id": "CLM-0252", "timeframe": "1h", "operator": "gte", "value": 1.0},
            {"kind": "measurement", "claim_id": "CLM-0253", "timeframe": "1h", "operator": "gte", "value": 1.0}
        ]);
        let error = parse_with_lookup(&value, "strategy.json", &lookup_pair)
            .expect_err("related claims require a composition pair");
        assert!(
            error.to_string().contains("claim-composition-policy"),
            "{error}"
        );
        value["claim_compositions"] = json!([["CLM-0252", "CLM-0253"]]);
        parse_with_lookup(&value, "strategy.json", &lookup_pair)
            .expect("the declared composition pair parses");
    }

    fn typed_valid() -> serde_json::Value {
        json!({
            "schema": SCHEMA_TYPED,
            "id": "strategy:rvol-filter@2026-12-16",
            "engine": "event_composite",
            "execution_timeframe": "1h",
            "context_timeframes": [],
            "event_window_bars": 1,
            "time_stop_bars": 20,
            "require_contiguous": true,
            "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
            "entry": [
                {
                    "kind": "event",
                    "claim_id": "CLM-0132",
                    "timeframe": "1h",
                    "event_type": 3,
                    "subtype": 2,
                    "source": 1,
                    "event_code": 9,
                    "direction": 1
                },
                {
                    "kind": "measurement",
                    "claim_id": "CLM-0038",
                    "timeframe": "1h",
                    "operator": "gte",
                    "value": 1.5
                }
            ],
            "exit": [
                { "kind": "state", "timeframe": "1h", "field": "macd_state", "value": -1 }
            ]
        })
    }

    fn parse_typed(value: &serde_json::Value) -> Result<super::super::StrategyConfig, String> {
        parse_with_lookup(value, "strategy.json", &lookup).map_err(|error| error.to_string())
    }

    #[test]
    fn a_v12_strategy_selects_its_owned_model_identity() {
        let config = parse_typed(&v12_valid()).expect("v12 strategy parses");
        assert!(config.is_typed());
        assert_eq!(config.model_selection(), ["model:trend@2026-12-17"]);
    }

    #[test]
    fn a_v12_claim_outside_the_selected_model_is_rejected() {
        let mut value = v12_valid();
        value["models"] = json!(["model:volatility@2026-12-17"]);
        value["model_baselines"] = json!({"model:volatility@2026-12-17": "MODEL-VOL-TEST-01"});
        let error = parse_typed(&value).expect_err("claim owner is not selected");
        assert!(error.contains("claim-model-not-selected"), "{error}");
    }

    #[test]
    fn a_v12_claim_identity_must_match_the_selected_edition() {
        let mut value = v12_valid();
        value["models"] = json!(["model:trend@2026-12-16"]);
        value["model_baselines"] = json!({"model:trend@2026-12-16": "MODEL-TREND-TEST-01"});
        let error = parse_typed(&value).expect_err("claim edition differs");
        assert!(error.contains("claim-model-not-selected"), "{error}");
    }

    #[test]
    fn a_v12_strategy_requires_a_non_empty_executable_model_selection() {
        let mut value = v12_valid();
        let _ = value.as_object_mut().expect("object").remove("models");
        let error = parse_typed(&value).expect_err("models is required");
        assert!(error.contains("models"), "{error}");
        let mut value = v12_valid();
        value["models"] = json!(["model:not-a-domain@2026-12-17"]);
        value["model_baselines"] = json!({"model:not-a-domain@2026-12-17": "MODEL-TEST-01"});
        let error = parse_typed(&value).expect_err("unknown model line is rejected");
        assert!(error.contains("candidate domain-model line"), "{error}");
    }

    #[test]
    fn a_v11_strategy_rejects_the_v12_model_selection_field() {
        let mut value = typed_valid();
        value["models"] = json!(["model:trend@2026-12-17"]);
        let error = parse_typed(&value).expect_err("v11 rejects models");
        assert!(error.contains("models"), "{error}");
    }

    #[test]
    fn a_direction_claim_and_measurement_parse() {
        let config = parse_typed(&typed_valid()).expect("typed v2 parses");
        assert!(config.is_typed());
        assert_eq!(config.claim_entry_conditions().len(), 2);
        assert_eq!(config.claim_exit_conditions().len(), 1);
        assert_eq!(config.measurement_requests().len(), 1);
        assert_eq!(config.referenced_claims().len(), 2);
    }

    #[test]
    fn an_unregistered_claim_is_named() {
        let mut value = typed_valid();
        value["entry"][1]["claim_id"] = json!("CLM-9999");
        let error = parse_typed(&value).expect_err("unregistered");
        assert!(error.contains("unregistered-claim"), "{error}");
    }

    #[test]
    fn an_ineligible_claim_is_named() {
        let mut value = typed_valid();
        value["entry"][1]["claim_id"] = json!("CLM-0000");
        let error = parse_typed(&value).expect_err("legacy ineligible");
        assert!(error.contains("ineligible-claim"), "{error}");
        value["entry"][1]["claim_id"] = json!("CLM-0207");
        let error = parse_typed(&value).expect_err("superseded ineligible");
        assert!(error.contains("ineligible-claim"), "{error}");
    }

    #[test]
    fn a_magnitude_event_cannot_select_a_side() {
        let mut value = typed_valid();
        value["entry"][0] = json!({
            "kind": "event",
            "claim_id": "CLM-0172",
            "timeframe": "1h",
            "event_type": 3,
            "subtype": 11,
            "source": 6,
            "event_code": 43,
            "direction": 1
        });
        let error = parse_typed(&value).expect_err("magnitude side selector");
        assert!(error.contains("non-direction-side-selector"), "{error}");
    }

    #[test]
    fn a_measurement_only_entry_is_rejected() {
        let mut value = typed_valid();
        value["entry"] = json!([{
            "kind": "measurement",
            "claim_id": "CLM-0038",
            "timeframe": "1h",
            "operator": "gte",
            "value": 1.5
        }]);
        let error = parse_typed(&value).expect_err("measurement only");
        assert!(
            error.contains("non-direction claim cannot select a side"),
            "{error}"
        );
    }

    #[test]
    fn a_subject_mismatch_is_named() {
        let mut value = typed_valid();
        value["entry"][0] = json!({
            "kind": "event",
            "claim_id": "CLM-0172",
            "timeframe": "1h",
            "event_type": 3,
            "subtype": 2,
            "source": 1,
            "event_code": 9,
            "direction": 0
        });
        let error = parse_typed(&value).expect_err("subject mismatch");
        assert!(error.contains("claim-subject-mismatch"), "{error}");
    }

    #[test]
    fn a_claim_timeframe_mismatch_is_named() {
        let mut value = typed_valid();
        value["entry"][1]["timeframe"] = json!("15m");
        let error = parse_typed(&value).expect_err("timeframe mismatch");
        assert!(error.contains("claim-timeframe-mismatch"), "{error}");
    }

    #[test]
    fn an_unknown_operator_is_named() {
        let mut value = typed_valid();
        value["entry"][1]["operator"] = json!("approx");
        let error = parse_typed(&value).expect_err("unknown operator");
        assert!(error.contains("unknown-operator"), "{error}");
    }

    #[test]
    fn a_duplicate_claim_is_rejected() {
        let mut value = typed_valid();
        value["entry"] = json!([
            value["entry"][0].clone(),
            value["entry"][1].clone(),
            {
                "kind": "measurement",
                "claim_id": "CLM-0038",
                "timeframe": "1h",
                "operator": "gte",
                "value": 2.0
            }
        ]);
        let error = parse_typed(&value).expect_err("duplicate claim");
        assert!(error.contains("duplicated"), "{error}");
    }

    #[test]
    fn v1_rejects_the_v2_measurement_kind() {
        let mut value = typed_valid();
        value["schema"] = json!(SCHEMA);
        value["entry"] = json!([{
            "kind": "measurement",
            "timeframe": "1h",
            "operator": "gte",
            "value": 1.5
        }]);
        let error = parse(&value, "strategy.json").expect_err("v1 rejects measurement");
        assert!(error.to_string().contains("event or state"), "{error}");
    }

    #[test]
    fn v2_rejects_the_bracket_engine() {
        let mut value = typed_valid();
        value["engine"] = json!("compression_bracket");
        let error = parse_typed(&value).expect_err("v2 bracket unsupported");
        assert!(error.contains("event_composite"), "{error}");
    }
}
