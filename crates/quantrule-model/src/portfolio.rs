//! Deterministic model-portfolio catalog and domain-model ownership.
//!
//! The registry owns indicator definitions, not an individual domain model.
//! Each active indicator and event is bound to one candidate domain-model line
//! by its taxonomy; a domain model artifact publishes only its bound reading
//! columns and owned events. The module also exposes the shared computation
//! dependency graph so a shared indicator change invalidates every dependent
//! model line, not only the indicator's nominal owner.
//!
//! The catalog is generated from `docs/registry/indicators.json` at build time.
//! It contains no research result, grade, acceptance status, or fitted value.

use std::collections::BTreeSet;

/// The schema token for manifest/provenance portfolio metadata.
pub const MODEL_PORTFOLIO_SCHEMA: &str = "quantrule.model-portfolio/v1";

// The generated candidate list uses the fixed portfolio order.
include!(concat!(env!("OUT_DIR"), "/model_portfolio.rs"));

/// One candidate domain model's stable line and reporting area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DomainModelManifest {
    /// Stable identity line, such as `trend` or `price-action`.
    pub line: &'static str,
    /// Reporting area bound to the model line.
    pub area: &'static str,
}

/// Returns all 16 candidate domain-model manifests in fixed order.
///
/// The list is a design inventory. Only [`is_executable_model`] lines have a
/// vertical-slice artifact contract today; the others remain planned.
#[must_use]
pub fn candidate_models() -> Vec<DomainModelManifest> {
    CANDIDATE_MODELS
        .iter()
        .map(|(line, area)| DomainModelManifest { line, area })
        .collect()
}

/// Looks up one candidate domain-model manifest by its stable line.
#[must_use]
pub fn candidate_model(line: &str) -> Option<DomainModelManifest> {
    CANDIDATE_MODELS
        .iter()
        .find(|(candidate, _)| *candidate == line)
        .map(|(line, area)| DomainModelManifest { line, area })
}

/// Candidate lines whose published outputs fit the single-series model run.
///
/// Every candidate line is executable: fifteen over the single-series model
/// run (including diagnostic `liquidation-pressure` over the optional ELPM
/// configuration) and `cross-asset` over a point-in-time
/// `quantrule.model-spec/v2` panel run.
const EXECUTABLE_MODELS: &[&str] = &[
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
    "liquidation-pressure",
];

/// Whether the line has an executable domain artifact contract today.
#[must_use]
pub fn is_executable_model(line: &str) -> bool {
    EXECUTABLE_MODELS.contains(&line)
}

/// Returns the candidate model line that owns an active indicator definition.
///
/// The indicator definition itself remains owned by the shared registry and
/// library; this lookup names its bound domain model.
#[must_use]
pub fn owner_model_for_indicator(indicator: &str) -> Option<&'static str> {
    INDICATOR_OWNERS
        .binary_search_by_key(&indicator, |(id, _)| *id)
        .ok()
        .map(|index| INDICATOR_OWNERS[index].1)
}

/// Returns the candidate model line that owns an active event code.
#[must_use]
pub fn owner_model_for_event(event_code: u16) -> Option<&'static str> {
    EVENT_OWNERS
        .binary_search_by_key(&event_code, |(code, _)| *code)
        .ok()
        .map(|index| EVENT_OWNERS[index].1)
}

/// Returns the active indicator IDs bound to one candidate model line.
#[must_use]
pub fn indicators_for_model(line: &str) -> Vec<&'static str> {
    INDICATOR_OWNERS
        .iter()
        .filter_map(|(indicator, owner)| (*owner == line).then_some(*indicator))
        .collect()
}

/// Returns the active event codes owned by one candidate model line.
#[must_use]
pub fn events_for_model(line: &str) -> Vec<u16> {
    EVENT_OWNERS
        .iter()
        .filter_map(|(code, owner)| (*owner == line).then_some(*code))
        .collect()
}

/// Returns the deterministic registry-definition fingerprint for one model
/// line's dependency graph (bound indicators, transitive indicator inputs, and
/// owned active events). A change to an unrelated model leaves this value
/// unchanged, enabling dependency-graph cache invalidation.
#[must_use]
pub fn model_dependency_fingerprint(line: &str) -> Option<&'static str> {
    MODEL_DEPENDENCY_FINGERPRINTS
        .iter()
        .find_map(|(model, fingerprint)| (*model == line).then_some(*fingerprint))
}

/// Returns the full active-indicator closure of one model line: its owned
/// indicators and every transitive active-indicator input, sorted.
#[must_use]
pub fn model_indicator_closure(line: &str) -> Vec<&'static str> {
    let mut closure = BTreeSet::new();
    for indicator in indicators_for_model(line) {
        closure.insert(indicator);
        for input in indicator_dependency_closure(indicator) {
            closure.insert(input);
        }
    }
    closure.into_iter().collect()
}

/// Returns the registry event type code for one active event code.
#[must_use]
pub fn event_type_for_code(code: u16) -> Option<u8> {
    EVENT_TYPES
        .binary_search_by_key(&code, |(event_code, _)| *event_code)
        .ok()
        .map(|index| EVENT_TYPES[index].1)
}

/// Returns direct active-indicator inputs of one indicator, sorted.
#[must_use]
pub fn indicator_inputs(indicator: &str) -> Vec<&'static str> {
    INDICATOR_INPUTS
        .iter()
        .filter_map(|(input, dependent)| (*dependent == indicator).then_some(*input))
        .collect()
}

/// Returns the transitive active-indicator dependency closure for an indicator.
#[must_use]
pub fn indicator_dependency_closure(indicator: &str) -> Vec<&'static str> {
    let mut pending = vec![indicator.to_owned()];
    let mut seen = BTreeSet::new();
    let mut found = BTreeSet::new();
    while let Some(current) = pending.pop() {
        if !seen.insert(current.clone()) {
            continue;
        }
        for (input, dependent) in INDICATOR_INPUTS {
            if *dependent == current && seen.insert((*input).to_owned()) {
                found.insert(*input);
                pending.push((*input).to_owned());
            }
        }
    }
    found.into_iter().collect()
}

/// Returns all model lines affected by a change to one indicator definition.
///
/// Includes the indicator's owner model and every model owning an indicator
/// that transitively consumes the changed indicator. A shared indicator
/// implementation can therefore invalidate several model artifacts.
#[must_use]
pub fn affected_models_by_indicator_change(indicator: &str) -> Vec<&'static str> {
    let mut affected = BTreeSet::new();
    let mut pending = vec![indicator.to_owned()];
    let mut seen = BTreeSet::new();
    while let Some(current) = pending.pop() {
        if !seen.insert(current.clone()) {
            continue;
        }
        if let Some(owner) = owner_model_for_indicator(&current) {
            affected.insert(owner);
        }
        for (input, dependent) in INDICATOR_INPUTS {
            if *input == current {
                pending.push((*dependent).to_owned());
            }
        }
    }
    affected.into_iter().collect()
}

/// Returns the fixed reading columns published by an executable domain model.
///
/// Base OHLCV identity columns remain for bar alignment and strategy context;
/// no reading or state owned by another domain model is included.
#[must_use]
pub fn artifact_reading_columns(line: &str) -> Option<&'static [&'static str]> {
    match line {
        "trend" => Some(TREND_COLUMNS),
        "momentum" => Some(MOMENTUM_COLUMNS),
        "volatility" => Some(VOLATILITY_COLUMNS),
        "risk" => Some(RISK_COLUMNS),
        "volume" => Some(VOLUME_COLUMNS),
        "participation" => Some(PARTICIPATION_COLUMNS),
        "flow" => Some(FLOW_COLUMNS),
        "liquidity" => Some(LIQUIDITY_COLUMNS),
        "price-action" => Some(PRICE_ACTION_COLUMNS),
        "structure" => Some(STRUCTURE_COLUMNS),
        "progression" => Some(PROGRESSION_COLUMNS),
        "path" => Some(PATH_COLUMNS),
        "cross-asset" => Some(CROSS_ASSET_COLUMNS),
        "session" => Some(SESSION_COLUMNS),
        "calendar" => Some(CALENDAR_COLUMNS),
        "liquidation-pressure" => Some(LIQUIDATION_PRESSURE_COLUMNS),
        _ => None,
    }
}

/// Returns the event codes published by an executable domain model.
#[must_use]
pub fn artifact_event_codes(line: &str) -> Option<Vec<u16>> {
    is_executable_model(line).then(|| {
        events_for_model(line)
            .into_iter()
            .filter(|code| !LEGACY_ABSORPTION_EVENT_CODES.contains(code))
            .collect()
    })
}

/// Legacy price-core absorption event codes retained for historical registry
/// ownership but excluded from the new participation domain artifact.
const LEGACY_ABSORPTION_EVENT_CODES: &[u16] = &[50, 51, 52];

/// Indicator definitions bound to a domain model artifact, excluding legacy
/// price-core-only aliases that are not published by the new domain model.
#[must_use]
pub fn artifact_indicators_for_model(line: &str) -> Vec<&'static str> {
    indicators_for_model(line)
        .into_iter()
        .filter(|indicator| *indicator != "absorption")
        .collect()
}

/// Returns the shared-indicator dependencies of one executable domain model.
#[must_use]
pub fn model_computation_dependencies(line: &str) -> Vec<&'static str> {
    let mut dependencies = BTreeSet::new();
    for indicator in indicators_for_model(line) {
        for input in indicator_dependency_closure(indicator) {
            dependencies.insert(input);
        }
    }
    dependencies.into_iter().collect()
}

/// The shared base bar identity columns present in every model artifact.
pub const BASE_ARTIFACT_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
];

const TREND_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "ema_fast",
    "ema_mid",
    "ema_slow",
    "ema_stack",
    "macd_line",
    "macd_signal",
    "macd_histogram",
    "macd_state",
    "macd_histogram_state",
    "adx",
    "adx_regime",
    "adx_slope",
    "di_plus",
    "di_minus",
    "di_state",
    "supertrend",
    "supertrend_direction",
    "ichimoku_tenkan",
    "ichimoku_kijun",
    "ichimoku_cloud_upper",
    "ichimoku_cloud_lower",
    "available_at",
];

const VOLATILITY_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "atr",
    "atr_ratio",
    "rvol_ratio",
    "context_code",
    "extended_atr_ratio",
    "atr_slope",
    "vol_regime",
    "range_expansion",
    "mar_fast",
    "mar_slow",
    "mar_ratio",
    "keltner_upper",
    "keltner_lower",
    "keltner_position",
    "upside_share",
    "volatility_asymmetry",
    "bollinger_middle",
    "bollinger_upper",
    "bollinger_lower",
    "bollinger_bandwidth",
    "chaikin_volatility",
    "available_at",
];

const MOMENTUM_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "rsi",
    "rsi_zone",
    "roc",
    "momentum_atr",
    "momentum_atr_slope",
    "stochastic_k",
    "stochastic_d",
    "cci",
    "tsi",
    "available_at",
];

const RISK_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "downside_risk",
    "risk_regime",
    "drawdown_atr",
    "historical_extreme_range_ratio",
    "adverse_close_streak",
    "available_at",
];

const VOLUME_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "vwap",
    "vwap_distance_atr",
    "vwap_slope",
    "vwap_band_upper",
    "vwap_band_lower",
    "poc",
    "vah",
    "val",
    "poc_distance_atr",
    "va_position",
    "profile_skew",
    "profile_concentration",
    "poc_migration",
    "anchored_vwap",
    "available_at",
];

const PARTICIPATION_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "rvol",
    "rvol_fast",
    "rvol_slow",
    "extended_rvol_ratio",
    "rvol_regime",
    "volume_oscillator",
    "climax_flag",
    "climax_direction",
    "climax_strength",
    "rvol_time_of_day",
    "high_activity_limited_progress_flag",
    "high_activity_limited_progress_direction",
    "available_at",
];

const FLOW_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "obv",
    "obv_ma",
    "obv_slope",
    "cmf",
    "cmf_slope",
    "mfi",
    "ad_line",
    "ad_ma",
    "force_index",
    "chaikin_oscillator",
    "available_at",
];

const LIQUIDITY_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "close_location_volume_pressure",
    "price_impact_proxy",
    "volume_per_range",
    "confirmed_pivot_rejection",
    "available_at",
];

const PRICE_ACTION_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "body_ratio",
    "upper_wick_ratio",
    "lower_wick_ratio",
    "close_position",
    "pattern_code",
    "pattern_direction",
    "gap_atr",
    "gap_filled",
    "chart_pattern_code",
    "chart_pattern_direction",
    "available_at",
];

const STRUCTURE_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "structure_state",
    "lower_high_count",
    "lower_low_count",
    "higher_high_count",
    "higher_low_count",
    "fib_direction",
    "fib_low",
    "fib_high",
    "fib_236",
    "fib_382",
    "fib_500",
    "fib_618",
    "fib_786",
    "fib_position",
    "fib_nearest_ratio",
    "fib_nearest_atr",
    "band_upper",
    "band_lower",
    "band_center",
    "band_touches",
    "band_age",
    "band_width_atr",
    "band_position",
    "donchian_upper",
    "donchian_lower",
    "donchian_position",
    "last_pivot_high",
    "last_pivot_low",
    "level_touches",
    "level_age",
    "aroon_up",
    "aroon_down",
    "aroon_osc",
    "equal_highs_lows_flag",
    "equal_highs_lows_level",
    "available_at",
];

const PROGRESSION_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "progression_stage_code",
    "progression_leg_direction",
    "progress",
    "leg_direction",
    "progression_lifecycle_code",
    "measured_move_target",
    "measured_move_target_state",
    "available_at",
];

const PATH_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "path_efficiency",
    "direction_changes",
    "bars_since_high",
    "bars_since_low",
    "range_position",
    "run_length",
    "pullback_depth",
    "bar_overlap_ratio",
    "range_compression_ratio",
    "choppiness_index",
    "available_at",
];

const CROSS_ASSET_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "relative_strength",
    "leader_return",
    "lead_lag",
    "breadth",
    "co_movement",
    "dispersion",
    "relative_strength_slope",
    "leadership_rotation",
    "cross_asset_spread",
    "available_at",
];

const SESSION_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "session_code",
    "session_age",
    "session_vwap",
    "opening_range_high",
    "opening_range_low",
    "opening_range_atr",
    "overnight_return",
    "intraday_return",
    "session_range_atr",
    "time_of_day_baseline",
    "session_opening_gap",
    "session_overlap",
    "opening_range_extension",
    "available_at",
];

const LIQUIDATION_PRESSURE_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "availability",
    "unavailable_reason",
    "distribution_coverage",
    "reference_close",
    "window_start_bar_index",
    "window_end_bar_index",
    "long_5x_band_a_mass",
    "long_5x_band_b_mass",
    "long_5x_band_c_mass",
    "long_5x_band_d_mass",
    "long_5x_band_e_mass",
    "long_5x_band_f_mass",
    "long_5x_band_g_mass",
    "long_10x_band_a_mass",
    "long_10x_band_b_mass",
    "long_10x_band_c_mass",
    "long_10x_band_d_mass",
    "long_10x_band_e_mass",
    "long_10x_band_f_mass",
    "long_10x_band_g_mass",
    "long_20x_band_a_mass",
    "long_20x_band_b_mass",
    "long_20x_band_c_mass",
    "long_20x_band_d_mass",
    "long_20x_band_e_mass",
    "long_20x_band_f_mass",
    "long_20x_band_g_mass",
    "long_50x_band_a_mass",
    "long_50x_band_b_mass",
    "long_50x_band_c_mass",
    "long_50x_band_d_mass",
    "long_50x_band_e_mass",
    "long_50x_band_f_mass",
    "long_50x_band_g_mass",
    "long_100x_band_a_mass",
    "long_100x_band_b_mass",
    "long_100x_band_c_mass",
    "long_100x_band_d_mass",
    "long_100x_band_e_mass",
    "long_100x_band_f_mass",
    "long_100x_band_g_mass",
    "short_5x_band_a_mass",
    "short_5x_band_b_mass",
    "short_5x_band_c_mass",
    "short_5x_band_d_mass",
    "short_5x_band_e_mass",
    "short_5x_band_f_mass",
    "short_5x_band_g_mass",
    "short_10x_band_a_mass",
    "short_10x_band_b_mass",
    "short_10x_band_c_mass",
    "short_10x_band_d_mass",
    "short_10x_band_e_mass",
    "short_10x_band_f_mass",
    "short_10x_band_g_mass",
    "short_20x_band_a_mass",
    "short_20x_band_b_mass",
    "short_20x_band_c_mass",
    "short_20x_band_d_mass",
    "short_20x_band_e_mass",
    "short_20x_band_f_mass",
    "short_20x_band_g_mass",
    "short_50x_band_a_mass",
    "short_50x_band_b_mass",
    "short_50x_band_c_mass",
    "short_50x_band_d_mass",
    "short_50x_band_e_mass",
    "short_50x_band_f_mass",
    "short_50x_band_g_mass",
    "short_100x_band_a_mass",
    "short_100x_band_b_mass",
    "short_100x_band_c_mass",
    "short_100x_band_d_mass",
    "short_100x_band_e_mass",
    "short_100x_band_f_mass",
    "short_100x_band_g_mass",
    "long_5x_out_of_range_mass",
    "long_10x_out_of_range_mass",
    "long_20x_out_of_range_mass",
    "long_50x_out_of_range_mass",
    "long_100x_out_of_range_mass",
    "short_5x_out_of_range_mass",
    "short_10x_out_of_range_mass",
    "short_20x_out_of_range_mass",
    "short_50x_out_of_range_mass",
    "short_100x_out_of_range_mass",
    "available_at",
];

const CALENDAR_COLUMNS: &[&str] = &[
    "timeframe_secs",
    "bar",
    "timestamp",
    "open",
    "high",
    "low",
    "close",
    "volume",
    "calendar_bucket",
    "calendar_seasonality_baseline",
    "available_at",
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{
        BASE_ARTIFACT_COLUMNS, affected_models_by_indicator_change, artifact_event_codes,
        artifact_reading_columns, candidate_model, candidate_models, indicator_dependency_closure,
        indicators_for_model, is_executable_model, owner_model_for_event,
        owner_model_for_indicator,
    };

    #[test]
    fn the_candidate_portfolio_has_sixteen_unique_lines() {
        let models = candidate_models();
        assert_eq!(models.len(), 16);
        let lines: BTreeSet<&str> = models.iter().map(|model| model.line).collect();
        assert_eq!(lines.len(), 16);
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
        assert!(is_executable_model("liquidation-pressure"));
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
        assert_eq!(total_indicators, 87);
        let mut total_events = 0_usize;
        for model in candidate_models() {
            let events = artifact_event_codes(model.line);
            let _ = events;
            for code in super::events_for_model(model.line) {
                assert_eq!(owner_model_for_event(code), Some(model.line));
                total_events += 1;
            }
        }
        assert_eq!(total_events, 174);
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
        assert_eq!(rvol, vec!["participation", "volatility"]);
        assert!(indicator_dependency_closure("context").contains(&"atr"));
        assert_eq!(affected_models_by_indicator_change("ema"), vec!["trend"]);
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
            "liquidation-pressure",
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
        assert!(artifact_event_codes("liquidity").is_some());
        let elpm = artifact_reading_columns("liquidation-pressure").expect("ELPM slice");
        assert!(elpm.contains(&"long_5x_band_a_mass"));
        assert!(elpm.contains(&"short_100x_out_of_range_mass"));
        assert_eq!(
            elpm.iter()
                .filter(|column| column.ends_with("_mass"))
                .count(),
            80
        );
        assert!(artifact_event_codes("liquidation-pressure").is_some());
    }
}
