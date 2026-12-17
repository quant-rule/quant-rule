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

/// Returns all 15 candidate domain-model manifests in fixed order.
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

/// Whether the line has an executable vertical-slice artifact today.
#[must_use]
pub fn is_executable_model(line: &str) -> bool {
    matches!(line, "trend" | "volatility")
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
        "volatility" => Some(VOLATILITY_COLUMNS),
        _ => None,
    }
}

/// Returns the event codes published by an executable domain model.
#[must_use]
pub fn artifact_event_codes(line: &str) -> Option<Vec<u16>> {
    is_executable_model(line).then(|| events_for_model(line))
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
        assert!(is_executable_model("volatility"));
        assert!(!is_executable_model("liquidity"));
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
        assert_eq!(total_indicators, 52);
        let mut total_events = 0_usize;
        for model in candidate_models() {
            let events = artifact_event_codes(model.line);
            let _ = events;
            for code in super::events_for_model(model.line) {
                assert_eq!(owner_model_for_event(code), Some(model.line));
                total_events += 1;
            }
        }
        assert_eq!(total_events, 154);
        assert_eq!(super::events_for_model("trend").len(), 7);
        assert_eq!(super::events_for_model("volatility").len(), 17);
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
        assert!(!trend.contains(&"atr"));
        assert!(!trend.contains(&"rsi"));
        assert!(volatility.contains(&"atr"));
        assert!(volatility.contains(&"volatility_asymmetry"));
        assert!(!volatility.contains(&"ema_fast"));
        assert_eq!(
            artifact_event_codes("trend").expect("trend events").len(),
            7
        );
        assert_eq!(
            artifact_event_codes("volatility")
                .expect("volatility events")
                .len(),
            17
        );
        assert!(artifact_reading_columns("liquidity").is_none());
        assert!(artifact_event_codes("liquidity").is_none());
    }
}
