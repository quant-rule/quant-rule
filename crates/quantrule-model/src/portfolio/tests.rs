use std::collections::BTreeSet;

use super::{
    BASE_ARTIFACT_COLUMNS, affected_models_by_indicator_change, artifact_event_codes,
    artifact_reading_columns, candidate_model, candidate_models, indicator_dependency_closure,
    indicators_for_model, is_executable_model, owner_model_for_event, owner_model_for_indicator,
};

#[test]
fn the_candidate_portfolio_has_fifteen_unique_lines() {
    let models = candidate_models();
    assert_eq!(models.len(), 15);
    let lines: BTreeSet<&str> = models.iter().map(|model| model.line).collect();
    assert_eq!(lines.len(), 15);
    for model in &models {
        assert!(!model.line.is_empty());
        assert!(!model.area.is_empty());
        assert_eq!(candidate_model(model.line), Some(*model));
    }
    assert!(is_executable_model("trend"));
    assert!(is_executable_model("momentum"));
    assert!(is_executable_model("volatility"));
    assert!(is_executable_model("risk"));
    assert!(is_executable_model("volume"));
    assert!(is_executable_model("participation"));
    assert!(is_executable_model("flow"));
    assert!(is_executable_model("price-action"));
    assert!(is_executable_model("structure"));
    assert!(is_executable_model("progression"));
    assert!(is_executable_model("path"));
    assert!(is_executable_model("session"));
    assert!(is_executable_model("calendar"));
    assert!(is_executable_model("cross-asset"));
    assert!(is_executable_model("liquidity"));
    assert!(!candidate_model("liquidation-pressure").is_some());
    assert!(!is_executable_model("liquidation-pressure"));
}

#[test]
fn every_active_registry_entry_has_one_owner_model() {
    for indicator in indicators_for_model("trend")
        .into_iter()
        .chain(indicators_for_model("volatility"))
    {
        assert!(owner_model_for_indicator(indicator).is_some());
    }
    let mut total_indicators = 0_usize;
    for model in candidate_models() {
        let indicators = indicators_for_model(model.line);
        for indicator in &indicators {
            assert_eq!(
                owner_model_for_indicator(indicator),
                Some(model.line),
                "{indicator}"
            );
        }
        total_indicators += indicators.len();
    }
    assert_eq!(total_indicators, 88);
    let mut total_events = 0_usize;
    for model in candidate_models() {
        let events = artifact_event_codes(model.line);
        let _ = events;
        for code in super::events_for_model(model.line) {
            assert_eq!(owner_model_for_event(code), Some(model.line));
            total_events += 1;
        }
    }
    assert_eq!(total_events, 188);
    assert_eq!(super::events_for_model("trend").len(), 9);
    assert_eq!(super::events_for_model("volatility").len(), 18);
}

#[test]
fn shared_computation_dependencies_propagate_to_every_dependent_model() {
    let atr = affected_models_by_indicator_change("atr");
    assert!(atr.contains(&"risk"), "{atr:?}");
    assert!(atr.contains(&"volatility"), "{atr:?}");
    assert!(
        atr.len() >= 3,
        "shared ATR has several dependent models: {atr:?}"
    );
    let rvol = affected_models_by_indicator_change("rvol");
    assert_eq!(rvol, vec!["participation", "volatility", "volume"]);
    let volume_profile = affected_models_by_indicator_change("volume_profile");
    assert!(
        volume_profile.contains(&"participation"),
        "the high-activity test event depends on POC: {volume_profile:?}"
    );
    assert!(volume_profile.contains(&"volume"));
    assert!(indicator_dependency_closure("context").contains(&"atr"));
    assert_eq!(affected_models_by_indicator_change("ema"), vec!["trend"]);
}

#[test]
fn event_level_dependencies_enter_the_closure_and_fingerprint_inputs() {
    use super::{
        EVENT_INPUTS, event_inputs, model_computation_dependencies, model_indicator_closure,
    };

    assert!(event_inputs(crate::events::codes::SIGNAL_PROFILE_VA_BREAKOUT).contains(&"rvol"));
    assert!(
        event_inputs(crate::events::codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST)
            .contains(&"volume_profile")
    );
    assert!(EVENT_INPUTS.contains(&(37, "rvol")));
    assert!(EVENT_INPUTS.contains(&(169, "volume_profile")));
    assert!(EVENT_INPUTS.contains(&(81, "pivots")));
    assert!(EVENT_INPUTS.contains(&(81, "swing_structure")));
    assert!(
        model_indicator_closure("price-action").contains(&"pivots"),
        "event 81 needs confirmed pivots in the price-action closure"
    );
    assert!(
        model_indicator_closure("price-action").contains(&"swing_structure"),
        "event 81 needs the structure series in the price-action closure"
    );
    assert!(affected_models_by_indicator_change("swing_structure").contains(&"price-action"));
    let volume_closure = model_indicator_closure("volume");
    assert!(volume_closure.contains(&"rvol"));
    assert!(!volume_closure.contains(&"absorption"));
    let participation_closure = model_indicator_closure("participation");
    assert!(participation_closure.contains(&"volume_profile"));
    assert!(!participation_closure.contains(&"absorption"));
    assert!(model_computation_dependencies("volume").contains(&"rvol"));
    assert!(model_computation_dependencies("participation").contains(&"volume_profile"));
    assert!(!model_computation_dependencies("participation").contains(&"absorption"));
}

#[test]
fn executable_artifact_slices_are_isolated_and_keep_base_columns() {
    let trend = artifact_reading_columns("trend").expect("trend slice");
    let volatility = artifact_reading_columns("volatility").expect("volatility slice");
    for column in BASE_ARTIFACT_COLUMNS {
        assert!(trend.contains(column), "trend lacks base column {column}");
        assert!(
            volatility.contains(column),
            "volatility lacks base column {column}"
        );
    }
    assert!(trend.contains(&"ema_fast"));
    assert!(trend.contains(&"supertrend"));
    assert!(trend.contains(&"ichimoku_cloud_upper"));
    assert!(!trend.contains(&"atr"));
    assert!(!trend.contains(&"rsi"));
    assert!(volatility.contains(&"atr"));
    assert!(volatility.contains(&"volatility_asymmetry"));
    assert!(volatility.contains(&"bollinger_bandwidth"));
    assert!(volatility.contains(&"chaikin_volatility"));
    assert!(!volatility.contains(&"ema_fast"));
    assert_eq!(
        artifact_event_codes("trend").expect("trend events").len(),
        9
    );
    assert_eq!(
        artifact_event_codes("volatility")
            .expect("volatility events")
            .len(),
        18
    );

    for line in [
        "trend",
        "momentum",
        "volatility",
        "risk",
        "volume",
        "participation",
        "flow",
        "liquidity",
        "price-action",
        "structure",
        "progression",
        "path",
        "cross-asset",
        "session",
        "calendar",
    ] {
        let columns = artifact_reading_columns(line).unwrap_or_else(|| panic!("{line} slice"));
        let unique: BTreeSet<&str> = columns.iter().copied().collect();
        assert_eq!(unique.len(), columns.len(), "{line} has duplicate columns");
        for column in BASE_ARTIFACT_COLUMNS {
            assert!(
                columns.contains(column),
                "{line} lacks base column {column}"
            );
        }
        assert!(
            columns.len() > BASE_ARTIFACT_COLUMNS.len(),
            "{line} publishes no measurement column"
        );
        assert!(artifact_event_codes(line).is_some(), "{line} events");
    }

    let momentum = artifact_reading_columns("momentum").expect("momentum slice");
    assert!(momentum.contains(&"rsi"));
    assert!(momentum.contains(&"momentum_atr"));
    assert!(!momentum.contains(&"ema_fast"));
    assert!(!momentum.contains(&"atr"));
    let risk = artifact_reading_columns("risk").expect("risk slice");
    assert!(risk.contains(&"downside_risk"));
    assert!(risk.contains(&"drawdown_atr"));
    assert!(!risk.contains(&"rsi"));
    let volume = artifact_reading_columns("volume").expect("volume slice");
    assert!(volume.contains(&"vwap"));
    assert!(volume.contains(&"poc"));
    assert!(!volume.contains(&"obv"));
    let participation = artifact_reading_columns("participation").expect("participation");
    assert!(participation.contains(&"rvol_fast"));
    assert!(participation.contains(&"climax_strength"));
    assert!(!participation.contains(&"atr"));
    let flow = artifact_reading_columns("flow").expect("flow slice");
    assert!(flow.contains(&"obv"));
    assert!(flow.contains(&"mfi"));
    assert!(!flow.contains(&"vwap"));
    let price_action = artifact_reading_columns("price-action").expect("price-action");
    assert!(price_action.contains(&"pattern_code"));
    assert!(!price_action.contains(&"vwap"));
    let structure = artifact_reading_columns("structure").expect("structure slice");
    assert!(structure.contains(&"fib_618"));
    assert!(structure.contains(&"donchian_position"));
    assert!(!structure.contains(&"rsi"));
    let progression = artifact_reading_columns("progression").expect("progression slice");
    assert!(progression.contains(&"progress"));
    assert!(progression.contains(&"leg_direction"));
    assert!(!progression.contains(&"rsi"));
    let path = artifact_reading_columns("path").expect("path slice");
    assert!(path.contains(&"path_efficiency"));
    assert!(!path.contains(&"ema_fast"));
    let session = artifact_reading_columns("session").expect("session slice");
    assert!(session.contains(&"opening_range_atr"));
    assert!(session.contains(&"session_vwap"));
    assert!(!session.contains(&"calendar_bucket"));
    let calendar = artifact_reading_columns("calendar").expect("calendar slice");
    assert!(calendar.contains(&"calendar_bucket"));
    assert!(!calendar.contains(&"session_code"));

    let cross_asset = artifact_reading_columns("cross-asset").expect("cross-asset slice");
    assert!(cross_asset.contains(&"relative_strength"));
    assert!(cross_asset.contains(&"relative_strength_slope"));
    assert!(cross_asset.contains(&"leadership_rotation"));
    assert!(cross_asset.contains(&"cross_asset_spread"));
    assert!(artifact_event_codes("cross-asset").is_some());
    let liquidity = artifact_reading_columns("liquidity").expect("liquidity slice");
    assert!(liquidity.contains(&"close_location_volume_pressure"));
    assert!(liquidity.contains(&"price_impact_proxy"));
    assert!(liquidity.contains(&"volume_per_range"));
    assert!(liquidity.contains(&"confirmed_pivot_rejection"));
    assert!(liquidity.contains(&"liquidation_pressure_imbalance"));
    assert!(liquidity.contains(&"liquidation_pressure_abs_imbalance"));
    assert!(liquidity.contains(&"long_5x_band_a_mass"));
    assert!(liquidity.contains(&"short_100x_out_of_range_mass"));
    assert_eq!(
        liquidity
            .iter()
            .filter(|column| column.ends_with("_mass"))
            .count(),
        80
    );
    assert!(artifact_event_codes("liquidity").is_some());
}

#[test]
fn the_pivot_consuming_indicators_declare_the_pivots_dependency() {
    for indicator in [
        "bos_choch",
        "fibonacci",
        "horizontal_band",
        "level_strength",
        "swing_structure",
    ] {
        let closure = indicator_dependency_closure(indicator);
        assert!(closure.contains(&"pivots"), "{indicator}: {closure:?}");
    }
}
