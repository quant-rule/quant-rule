//! Strategy model-selection parsing shared by run and stage submission.
//!
//! A coupled run or stage that selects domain models must use a
//! `quantrule.strategy/v12` selection with an exact baseline reference per
//! selected model. Missing, malformed, or legacy strategy files fail closed
//! instead of silently bypassing the accepted-baseline gate.

use quantrule_api::ProfileId;

use crate::state::EvidenceState;

use super::runs::run_models;

/// The v12 strategy model selection parsed from a config bundle, when present.
pub(crate) struct StrategySelection {
    pub(crate) models: Vec<String>,
    pub(crate) baselines: Vec<(String, String)>,
}

pub(crate) fn parse_strategy_selection(
    files: &std::collections::BTreeMap<String, String>,
) -> Result<Option<StrategySelection>, String> {
    let Some(run_text) = files.get("run.json") else {
        return Err("the config bundle has no run.json".to_owned());
    };
    let run: serde_json::Value =
        serde_json::from_str(run_text).map_err(|error| format!("run.json: {error}"))?;
    let declared_models = run_models(run_text)?;
    let Some(strategy_value) = run.get("strategy") else {
        if !declared_models.is_empty() {
            return Err("run.json.models requires a quantrule.strategy/v12 selection".to_owned());
        }
        return Ok(None);
    };
    let strategy_name = strategy_value
        .as_str()
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| "run.json.strategy must be a non-empty file name".to_owned())?;
    let strategy_text = files
        .get(strategy_name)
        .ok_or_else(|| format!("the config bundle has no strategy file {strategy_name}"))?;
    let strategy: serde_json::Value =
        serde_json::from_str(strategy_text).map_err(|error| format!("{strategy_name}: {error}"))?;
    let schema = strategy
        .get("schema")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    if schema != "quantrule.strategy/v12" {
        if !declared_models.is_empty() {
            return Err(format!(
                "run.json.models requires a quantrule.strategy/v12 selection; {strategy_name} is {schema}"
            ));
        }
        if strategy.get("models").is_some() || strategy.get("model_baselines").is_some() {
            return Err(format!(
                "model_baselines requires a quantrule.strategy/v12 strategy; {strategy_name} is {schema}"
            ));
        }
        return Ok(None);
    }
    let mut models = strategy
        .get("models")
        .and_then(serde_json::Value::as_array)
        .filter(|values| !values.is_empty())
        .ok_or_else(|| "a v12 strategy needs a non-empty models selection".to_owned())?
        .iter()
        .map(|value| {
            let model = value
                .as_str()
                .filter(|model| !model.trim().is_empty())
                .ok_or_else(|| "a selected model identity is not a non-empty string".to_owned())?;
            let identity = quantrule_api::Identity::parse(model).map_err(|error| {
                format!("selected model {model} is invalid: {}", error.reason())
            })?;
            if identity.kind() != quantrule_api::IdentityKind::Model {
                return Err(format!("selected model {model} is not a model identity"));
            }
            Ok(model.to_owned())
        })
        .collect::<Result<Vec<_>, String>>()?;
    if models
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        != models.len()
    {
        return Err("the strategy repeats a selected model identity".to_owned());
    }
    models.sort();
    if !declared_models.is_empty() && declared_models != models {
        return Err("run.json.models and the strategy models selection disagree".to_owned());
    }
    let baseline_map = strategy
        .get("model_baselines")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(|| {
            "a v12 strategy needs a model_baselines map (model-baseline-missing)".to_owned()
        })?;
    if baseline_map
        .keys()
        .any(|key| !models.iter().any(|model| model == key))
    {
        return Err("model_baselines names a model that is not selected".to_owned());
    }
    let mut baselines = Vec::with_capacity(models.len());
    for model in &models {
        let Some(baseline) = baseline_map
            .get(model)
            .and_then(serde_json::Value::as_str)
            .filter(|baseline| !baseline.trim().is_empty())
        else {
            return Err(format!(
                "model-baseline-missing: {model} has no baseline reference"
            ));
        };
        if baseline.contains('/') || baseline.contains('\\') {
            return Err(format!(
                "model-baseline-invalid: {model} baseline reference must not be a path"
            ));
        }
        baselines.push((model.clone(), baseline.to_owned()));
    }
    Ok(Some(StrategySelection { models, baselines }))
}

pub(crate) async fn require_accepted_model_baselines(
    state: &EvidenceState,
    profile: &ProfileId,
    baselines: &[(String, String)],
) -> Result<(), String> {
    let rows = super::research::store(state)
        .map_err(|_| "the research ledger is unavailable".to_owned())?
        .baselines(profile.clone())
        .await
        .map_err(|error| error.to_string())?;
    let accepted: std::collections::BTreeMap<String, Option<String>> =
        super::research::current_model_baselines(&rows)
            .map(|record| (record.baseline_id.clone(), record.model_version.clone()))
            .collect();
    for (model, baseline) in baselines {
        let Some(owner) = accepted.get(baseline) else {
            return Err(format!(
                "model-baseline-unknown: {model} names baseline {baseline}, which is not an accepted baseline"
            ));
        };
        if owner.as_deref() != Some(model.as_str()) {
            return Err(format!(
                "model-baseline-mismatch: baseline {baseline} belongs to {}, not {model}",
                owner.as_deref().unwrap_or("no model identity")
            ));
        }
    }
    Ok(())
}
