//! The read-only research preflight.
//!
//! The route applies the create route's config, partition-window, manifest, and
//! green-criteria validation without allocating an id or writing a record. A
//! validation failure is a successful dry-run with a failed check, so the
//! client can show every rule; a transport or server failure is still an error.

use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, State};
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{
    CreateImprovementRequest, ErrorCode, HoldoutAccess, ImprovementPartition, ResearchCheck,
    ResearchValidation, SubmitRunRequest,
};
use quantrule_service_api::ConfigBundle;
use serde_json::Value;

use super::{
    date_of, ensure_partition_window, manifest, now, referenced_document, require_coupled,
    run_document,
};
use crate::routes::runs::validated_config;
use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

/// Validate one pre-registration without creating it.
pub(crate) async fn validate(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    payload: Result<Json<CreateImprovementRequest>, JsonRejection>,
) -> Result<Json<ResearchValidation>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the body is not an improvement-run request",
        )
    })?;

    let submit = SubmitRunRequest {
        data_version: request.data_version.clone(),
        config_id: request.config_id.clone(),
        model_artifact_id: None,
    };
    let mut checks = Vec::new();
    let mut config: Option<ConfigBundle> = None;
    match validated_config(&state, &profile, &submit).await {
        Ok(bundle) => {
            checks.push(pass("config"));
            config = Some(bundle);
        }
        Err(error) => {
            if let Some(message) = client_message(&error) {
                checks.push(fail("config", message));
            } else {
                return Err(error);
            }
        }
    }

    if let Some(bundle) = &config {
        match require_coupled(bundle) {
            Ok(()) => checks.push(pass("coupled")),
            Err(message) => checks.push(fail("coupled", message)),
        }
        match ensure_partition_window(
            &state,
            &profile,
            bundle,
            request.partition,
            &request.data_version,
        )
        .await
        {
            Ok(()) => checks.push(pass("partition")),
            Err(error) => {
                if let Some(message) = client_message(&error) {
                    checks.push(fail("partition", message));
                } else {
                    return Err(error);
                }
            }
        }
    } else {
        checks.push(fail(
            "coupled",
            "the config is not valid, so the coupled run was not checked",
        ));
        checks.push(fail(
            "partition",
            "the config is not valid, so the partition window was not checked",
        ));
    }

    let created_utc = now()?;
    let date = date_of(&created_utc);
    let placeholder_id = format!("{}-{date}-01", request.tier.id_prefix());
    let candidate = manifest(&request, placeholder_id, created_utc);
    match candidate.validate() {
        Ok(()) => checks.push(pass("manifest")),
        Err(error) => checks.push(fail("manifest", error.to_string())),
    }

    let (config_from, config_to, fee_rate, slippage_bps) = config
        .as_ref()
        .map(config_context)
        .unwrap_or((None, None, None, None));
    let (dataset_first_bar, dataset_last_bar) = dataset_window(&state, &profile, &request).await?;
    let holdout_access = match request.partition {
        ImprovementPartition::PortfolioHoldout => HoldoutAccess::Final,
        _ => HoldoutAccess::None,
    };
    let valid = checks.iter().all(|check| check.passed);
    Ok(Json(ResearchValidation {
        valid,
        tier: request.tier,
        partition: request.partition,
        holdout_access,
        config_from,
        config_to,
        dataset_first_bar,
        dataset_last_bar,
        fee_rate,
        slippage_bps,
        checks,
    }))
}

fn pass(id: &str) -> ResearchCheck {
    ResearchCheck {
        id: id.to_owned(),
        passed: true,
        message: None,
    }
}

fn fail(id: &str, message: impl Into<String>) -> ResearchCheck {
    ResearchCheck {
        id: id.to_owned(),
        passed: false,
        message: Some(message.into()),
    }
}

/// A 4xx failure is a validation finding; a 5xx failure is an infrastructure error.
fn client_message(error: &ApiFailure) -> Option<String> {
    let (status, body) = error;
    (*status == StatusCode::BAD_REQUEST
        || *status == StatusCode::NOT_FOUND
        || *status == StatusCode::CONFLICT
        || *status == StatusCode::UNPROCESSABLE_ENTITY)
        .then(|| body.0.error.message.clone())
}

fn config_context(
    config: &ConfigBundle,
) -> (Option<String>, Option<String>, Option<f64>, Option<f64>) {
    let run = run_document(config).ok();
    let data = run
        .as_ref()
        .and_then(|run| referenced_document(config, run, "data", Some("data.json")));
    let execution = run
        .as_ref()
        .and_then(|run| referenced_document(config, run, "execution", Some("execution.json")));
    (
        data.as_ref()
            .and_then(|value| value.get("from"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        data.as_ref()
            .and_then(|value| value.get("to"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        execution
            .as_ref()
            .and_then(|value| value.get("fee_rate"))
            .and_then(Value::as_f64),
        execution
            .as_ref()
            .and_then(|value| value.get("slippage_bps"))
            .and_then(Value::as_f64),
    )
}

async fn dataset_window(
    state: &EvidenceState,
    profile: &quantrule_api::ProfileId,
    request: &CreateImprovementRequest,
) -> Result<(Option<u64>, Option<u64>), ApiFailure> {
    let Some(data) = state.data.as_ref() else {
        return Ok((None, None));
    };
    let dataset = data
        .dataset_object(profile.clone(), request.data_version.to_string())
        .await
        .map_err(|error| failure(ErrorCode::ServiceUnavailable, error.to_string()))?;
    Ok(dataset
        .map(|object| (Some(object.first_bar), Some(object.last_bar)))
        .unwrap_or((None, None)))
}
