use super::{Condition, SCHEMA, StateField, StrategyEngine, parse};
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
