//! Model roster, baseline/grade, and strategy model-selection reads.
//!
//! The roster is built from the embedded registry and the accepted baseline
//! ledger. The selection view reads a configuration's v12 strategy declaration
//! and joins each selected model to its roster entry, baseline reference, and
//! claim grades. Neither route recomputes a metric or writes a record.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use quantrule_api::{
    Digest, ErrorCode, MODEL_SELECTION_VIEW_SCHEMA, ModelPortfolioView, ModelSelectionView,
    SelectedModel,
};
use serde_json::Value;

use super::research::{current_model_baselines, store as research_store};
use super::{ApiFailure, data_failure, failure, request_profile};
use crate::model_catalog;
use crate::state::EvidenceState;

/// Read the complete model portfolio roster and accepted baselines.
pub(crate) async fn roster(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
) -> Result<Json<ModelPortfolioView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let catalog = model_catalog::catalog()
        .map_err(|message| failure(ErrorCode::Internal, message.clone()))?;
    let improvements = research_store(&state)?;
    let baselines = improvements
        .baselines(profile)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(catalog.view(baselines)))
}

/// Read one configuration's v12 model selection and claim grades.
pub(crate) async fn selection(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(config_id): Path<String>,
) -> Result<Json<ModelSelectionView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    quantrule_runtime::client::validate_reference_id(&config_id)
        .map_err(|reason| failure(ErrorCode::ConfigInvalid, format!("the config id {reason}")))?;
    let catalog = model_catalog::catalog()
        .map_err(|message| failure(ErrorCode::Internal, message.clone()))?;
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let config = data
        .config_bundle(profile.clone(), config_id.clone())
        .await
        .map_err(data_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                format!("config {config_id} is unknown"),
            )
        })?;
    if !config.valid {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            config
                .message
                .unwrap_or_else(|| "the config is invalid".to_owned()),
        ));
    }
    let run_text = config.files.get("run.json").ok_or_else(|| {
        failure(
            ErrorCode::ConfigInvalid,
            "the config bundle has no run.json",
        )
    })?;
    let run: Value = serde_json::from_str(run_text)
        .map_err(|error| failure(ErrorCode::ConfigInvalid, format!("run.json: {error}")))?;
    let strategy_name = run
        .get("strategy")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                "the config names no strategy for model selection",
            )
        })?;
    let strategy_text = config.files.get(strategy_name).ok_or_else(|| {
        failure(
            ErrorCode::ConfigInvalid,
            format!("the config bundle has no strategy file {strategy_name}"),
        )
    })?;
    let strategy: Value = serde_json::from_str(strategy_text).map_err(|error| {
        failure(
            ErrorCode::ConfigInvalid,
            format!("{strategy_name} is not JSON: {error}"),
        )
    })?;
    let schema = strategy.get("schema").and_then(Value::as_str).unwrap_or("");
    if schema != "quantrule.strategy/v12" {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            format!("the strategy schema is {schema}, not quantrule.strategy/v12"),
        ));
    }
    let models = strategy
        .get("models")
        .and_then(Value::as_array)
        .filter(|values| !values.is_empty())
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                "the v12 strategy has no non-empty models selection",
            )
        })?;
    let baselines = strategy
        .get("model_baselines")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                "the v12 strategy has no model_baselines map",
            )
        })?;
    let claim_ids: BTreeSet<String> = collect_claim_ids(&strategy).into_iter().collect();
    let baseline_rows = research_store(&state)?
        .baselines(profile.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let accepted_baselines: BTreeMap<String, Option<String>> =
        current_model_baselines(&baseline_rows)
            .map(|record| (record.baseline_id.clone(), record.model_version.clone()))
            .collect();
    let mut selected_models = Vec::with_capacity(models.len());
    let mut pairs = Vec::with_capacity(models.len());
    for value in models {
        let model_id = value
            .as_str()
            .filter(|id| !id.trim().is_empty())
            .ok_or_else(|| {
                failure(
                    ErrorCode::ConfigInvalid,
                    "a selected model identity is not a non-empty string",
                )
            })?;
        let baseline_ref = baselines
            .get(model_id)
            .and_then(Value::as_str)
            .filter(|baseline| !baseline.trim().is_empty())
            .ok_or_else(|| {
                failure(
                    ErrorCode::ConfigInvalid,
                    format!("model-baseline-missing: {model_id} has no baseline reference"),
                )
            })?;
        let Some(owner) = accepted_baselines.get(baseline_ref) else {
            return Err(failure(
                ErrorCode::ConfigInvalid,
                format!(
                    "model-baseline-unknown: {model_id} names baseline {baseline_ref}, which is not an accepted baseline"
                ),
            ));
        };
        if owner.as_deref() != Some(model_id) {
            return Err(failure(
                ErrorCode::ConfigInvalid,
                format!(
                    "model-baseline-mismatch: baseline {baseline_ref} belongs to {}, not {model_id}",
                    owner.as_deref().unwrap_or("no model identity")
                ),
            ));
        }
        let line = model_line(model_id);
        let entry = line.and_then(|line| catalog.model(line));
        let claims = entry.map(|entry| entry.claims.clone()).unwrap_or_default();
        let eligible_claims = claims.iter().filter(|claim| claim.eligible).count() as u64;
        let total_claims = claims.len() as u64;
        let referenced: Vec<String> = claim_ids
            .iter()
            .filter(|claim_id| claims.iter().any(|claim| &claim.claim_id == *claim_id))
            .cloned()
            .collect();
        pairs.push((model_id.to_owned(), baseline_ref.to_owned()));
        selected_models.push(SelectedModel {
            model_id: model_id.to_owned(),
            owner_model: line.map(str::to_owned),
            baseline_ref: baseline_ref.to_owned(),
            executable: line.is_some(),
            claim_ids: referenced,
            claims,
            eligible_claims,
            total_claims,
        });
    }
    let selection_bytes = serde_json::to_vec(&pairs).map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the selection digest failed: {error}"),
        )
    })?;
    let selection_digest = Digest::sha256(&selection_bytes);
    Ok(Json(ModelSelectionView {
        schema: MODEL_SELECTION_VIEW_SCHEMA.to_owned(),
        config_id,
        strategy_id: strategy
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        selection_digest,
        selected_models,
    }))
}

fn model_line(model_id: &str) -> Option<&str> {
    let rest = model_id.strip_prefix("model:")?;
    let (line, date) = rest.split_once('@')?;
    if line.is_empty() || date.is_empty() {
        return None;
    }
    Some(line)
}

fn collect_claim_ids(value: &Value) -> Vec<String> {
    let mut found = Vec::new();
    fn visit(value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Object(object) => {
                for (key, child) in object {
                    if key == "claim_id"
                        && let Some(claim) = child.as_str()
                        && !claim.trim().is_empty()
                    {
                        found.push(claim.to_owned());
                    } else {
                        visit(child, found);
                    }
                }
            }
            Value::Array(values) => {
                for child in values {
                    visit(child, found);
                }
            }
            _ => {}
        }
    }
    visit(value, &mut found);
    found.sort();
    found.dedup();
    found
}

/// The model routes before state is attached.
pub(super) fn routes() -> axum::Router<Arc<EvidenceState>> {
    use axum::routing::get;
    axum::Router::new()
        .route("/models", get(roster))
        .route("/models/selection/{config_id}", get(selection))
}
