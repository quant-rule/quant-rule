//! Multi-model selection parsing from a config bundle.
//!
//! A coupled run whose strategy is `quantrule.strategy/v12` names one or more
//! selected domain-model identities and their baseline references. This helper
//! reads that reference-only selection from the config bundle without loading
//! any model value, so the worker can fan out model computations by identity.

use std::collections::{BTreeMap, BTreeSet};

use quantrule_api::{Identity, IdentityKind};
use serde_json::Value;

/// The selected model identities and baseline references declared by a v12
/// strategy config bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleModelSelection {
    /// Selected model identities, sorted.
    pub models: Vec<String>,
    /// Baseline reference per selected model identity.
    pub baselines: BTreeMap<String, String>,
}

/// Parse the v12 model selection from the bundle files.
///
/// Returns `Ok(None)` when the config has no strategy or a non-v12 strategy.
///
/// # Errors
///
/// Returns a message when the v12 selection is missing, empty, duplicated, not
/// an executable candidate model identity, or lacks a baseline reference.
pub fn bundle_model_selection(
    files: &BTreeMap<String, String>,
) -> Result<Option<BundleModelSelection>, String> {
    let Some(run_text) = files.get("run.json") else {
        return Err("the config bundle has no run.json".to_owned());
    };
    let run: serde_json::Value =
        serde_json::from_str(run_text).map_err(|error| format!("run.json: {error}"))?;
    let declared_models = match run.get("models") {
        Some(value) => {
            let values = value
                .as_array()
                .filter(|values| !values.is_empty())
                .ok_or_else(|| "run.json.models must be a non-empty array".to_owned())?;
            let mut models = Vec::with_capacity(values.len());
            for value in values {
                let model = value
                    .as_str()
                    .filter(|model| !model.trim().is_empty())
                    .ok_or_else(|| "run.json.models contains an empty identity".to_owned())?;
                validate_model_identity(model)?;
                models.push(model.to_owned());
            }
            let unique: BTreeSet<&str> = models.iter().map(String::as_str).collect();
            if unique.len() != models.len() {
                return Err("run.json.models repeats a model identity".to_owned());
            }
            models.sort();
            Some(models)
        }
        None => None,
    };
    let strategy = match run.get("strategy").and_then(serde_json::Value::as_str) {
        Some(strategy_name) => {
            let strategy_text = files
                .get(strategy_name)
                .ok_or_else(|| format!("the config bundle has no strategy file {strategy_name}"))?;
            let strategy: serde_json::Value = serde_json::from_str(strategy_text)
                .map_err(|error| format!("{strategy_name}: {error}"))?;
            Some(strategy)
        }
        None => None,
    };
    let v12 = strategy.as_ref().filter(|strategy| {
        strategy.get("schema").and_then(serde_json::Value::as_str) == Some("quantrule.strategy/v12")
    });
    let (strategy_models, baselines) = if let Some(strategy) = v12 {
        let values = strategy
            .get("models")
            .and_then(serde_json::Value::as_array)
            .filter(|values| !values.is_empty())
            .ok_or_else(|| "a v12 strategy needs a non-empty models selection".to_owned())?;
        let mut models = Vec::with_capacity(values.len());
        for value in values {
            let model = value
                .as_str()
                .filter(|model| !model.trim().is_empty())
                .ok_or_else(|| "a selected model identity is not a non-empty string".to_owned())?;
            validate_model_identity(model)?;
            models.push(model.to_owned());
        }
        let unique: BTreeSet<&str> = models.iter().map(String::as_str).collect();
        if unique.len() != models.len() {
            return Err("the strategy repeats a selected model identity".to_owned());
        }
        let map = strategy
            .get("model_baselines")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| "a v12 strategy needs a model_baselines map".to_owned())?;
        let mut baselines = BTreeMap::new();
        for model in &models {
            let baseline = map
                .get(model)
                .and_then(serde_json::Value::as_str)
                .filter(|baseline| !baseline.trim().is_empty())
                .ok_or_else(|| {
                    format!("model-baseline-missing: {model} has no baseline reference")
                })?;
            baselines.insert(model.clone(), baseline.to_owned());
        }
        if map.keys().any(|key| !unique.contains(key.as_str())) {
            return Err("model_baselines names a model that is not selected".to_owned());
        }
        models.sort();
        (Some(models), baselines)
    } else {
        (None, BTreeMap::new())
    };
    let models = match (declared_models, strategy_models) {
        (Some(declared), Some(strategy)) => {
            if declared != strategy {
                return Err("run.json.models and the strategy models selection disagree".to_owned());
            }
            Some(declared)
        }
        (Some(declared), None) => Some(declared),
        (None, Some(strategy)) => Some(strategy),
        (None, None) => None,
    };
    let Some(models) = models else {
        return Ok(None);
    };
    Ok(Some(BundleModelSelection { models, baselines }))
}

fn validate_model_identity(model: &str) -> Result<(), String> {
    let identity = Identity::parse(model)
        .map_err(|error| format!("selected model {model} is invalid: {}", error.reason()))?;
    if identity.kind() != IdentityKind::Model
        || quantrule_model::portfolio::candidate_model(identity.line()).is_none()
        || !quantrule_model::portfolio::is_executable_model(identity.line())
    {
        return Err(format!(
            "selected model {model} is not an executable candidate domain model"
        ));
    }
    if identity.line() == "liquidation-pressure"
        && !quantrule_backtest::strategy::registry::has_eligible_claim_for_model(identity.line())
    {
        return Err(format!(
            "selected model {model} is diagnostic-only: no accepted eligible claim"
        ));
    }
    Ok(())
}

impl super::run::RunConfig {
    /// The selected model identities for a multi-model run, sorted.
    ///
    /// A run may declare `models`; a v12 strategy may declare the same set. A
    /// legacy run falls back to its single `model_id`.
    #[must_use]
    pub fn selected_models(&self) -> Vec<String> {
        if !self.model_ids.is_empty() {
            return self.model_ids.clone();
        }
        if let Some(strategy) = &self.strategy
            && !strategy.model_selection().is_empty()
        {
            let mut models = strategy.model_selection().to_vec();
            models.sort();
            models.dedup();
            return models;
        }
        self.model_id.iter().cloned().collect()
    }
}

/// Validate the `models` selection against `model_id` and a v12 strategy.
pub(super) fn validate_model_selection(
    config: &super::run::RunConfig,
) -> Result<(), super::error::ConfigError> {
    use super::error::ConfigError;
    if !config.model_ids.is_empty()
        && let Some(model_id) = config.model_id.as_deref()
        && !config.model_ids.iter().any(|model| model == model_id)
    {
        return Err(ConfigError::range(
            super::path::file_name(&config.paths.run),
            "$.model_id",
            "a selected model identity from $.models",
            model_id,
        ));
    }
    if let Some(strategy) = &config.strategy
        && !strategy.model_selection().is_empty()
    {
        let mut strategy_models = strategy.model_selection().to_vec();
        strategy_models.sort();
        if !config.model_ids.is_empty() && config.model_ids != strategy_models {
            return Err(ConfigError::inconsistent(
                super::path::file_name(&config.paths.run),
                "$.models",
                "the strategy models selection",
                &strategy_models.join(","),
            ));
        }
        if let Some(model_id) = config.model_id.as_deref()
            && !strategy_models.iter().any(|model| model == model_id)
        {
            return Err(ConfigError::range(
                super::path::file_name(&config.paths.run),
                "$.model_id",
                "a selected model identity",
                model_id,
            ));
        }
    }
    Ok(())
}

pub(super) fn parse_registered_models(
    file: &str,
    object: &serde_json::Map<String, Value>,
) -> Result<Option<Vec<String>>, super::error::ConfigError> {
    let Some(value) = object.get("models") else {
        return Ok(None);
    };
    let values = super::read::array(file, "$.models", value)?;
    if values.is_empty() {
        return Err(super::error::ConfigError::range(
            file,
            "$.models",
            "a non-empty list of candidate model identities",
            "[]",
        ));
    }
    let mut models = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let path = super::read::index("$.models", index);
        let text = super::read::non_empty_string(file, &path, value)?;
        let identity = Identity::parse(text).map_err(|error| {
            super::error::ConfigError::range(
                file,
                &path,
                &format!("model:<line>@<YYYY-MM-DD> ({})", error.reason()),
                text,
            )
        })?;
        if identity.kind() != IdentityKind::Model
            || quantrule_model::portfolio::candidate_model(identity.line()).is_none()
            || !quantrule_model::portfolio::is_executable_model(identity.line())
            || (identity.line() == "liquidation-pressure"
                && !quantrule_backtest::strategy::registry::has_eligible_claim_for_model(
                    identity.line(),
                ))
        {
            return Err(super::error::ConfigError::range(
                file,
                &path,
                "an executable candidate domain-model identity",
                text,
            ));
        }
        if models.iter().any(|existing| existing == text) {
            return Err(super::error::ConfigError::range(
                file,
                &path,
                "a unique model identity",
                text,
            ));
        }
        models.push(text.to_owned());
    }
    models.sort();
    Ok(Some(models))
}

#[cfg(test)]
mod tests {
    use super::bundle_model_selection;

    fn files(models: &[&str]) -> std::collections::BTreeMap<String, String> {
        let baselines: serde_json::Map<String, serde_json::Value> = models
            .iter()
            .map(|model| {
                (
                    (*model).to_owned(),
                    serde_json::json!(format!("MODEL-{}", model.replace(':', "-"))),
                )
            })
            .collect();
        let strategy = serde_json::json!({
            "schema": "quantrule.strategy/v12",
            "models": models,
            "model_baselines": baselines,
        });
        std::collections::BTreeMap::from([
            (
                "run.json".to_owned(),
                serde_json::json!({"strategy": "strategy.json"}).to_string(),
            ),
            ("strategy.json".to_owned(), strategy.to_string()),
        ])
    }

    #[test]
    fn the_selection_is_sorted_and_reference_only() {
        let selection = bundle_model_selection(&files(&[
            "model:volatility@2026-12-17",
            "model:trend@2026-12-17",
        ]))
        .expect("selection")
        .expect("v12");
        assert_eq!(
            selection.models,
            ["model:trend@2026-12-17", "model:volatility@2026-12-17"]
        );
        assert_eq!(
            selection
                .baselines
                .get("model:trend@2026-12-17")
                .map(String::as_str),
            Some("MODEL-model-trend@2026-12-17")
        );
    }
}
