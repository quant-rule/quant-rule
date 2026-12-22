//! The multi-model research governance HTTP surface.
//!
//! These routes write and read immutable governance records. A route never
//! evaluates a claim, never edits evidence, and never changes a baseline:
//! acceptance is a separate record that references passing evidence and a
//! validator decision.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{
    AcceptanceDecision, Digest, EXPERIMENT_LEDGER_SCHEMA, ErrorCode, EvidenceContract,
    ExperimentLedgerEntry, ImprovementPartition, PROBE_EXECUTION_SCHEMA, ProbeExecutionResult,
    ProfileId, ResearchProbeManifest, ResearchProgrammeVersion, SubmitRunRequest,
    ValidatorDecision,
};
use quantrule_research::{ProbeResult, ResearchProbe};
use serde::Deserialize;

use super::research::{ensure_partition_window, model_artifact_id, now, require_coupled};
use super::runs::{submit_validated_pipeline, validated_config};
use super::{ApiFailure, failure, request_profile};
use crate::governance::{
    GovernanceError, GovernanceStore, WriteOutcome, validate_acceptance, validate_evidence,
    validate_experiment, validate_probe, validate_programme_version, validate_validator_decision,
};
use crate::state::EvidenceState;

/// Optional query filter for governance lists.
#[derive(Debug, Deserialize)]
pub(crate) struct GovernanceListQuery {
    limit: Option<usize>,
    claim_id: Option<String>,
}

fn store(state: &EvidenceState) -> Result<&Arc<dyn GovernanceStore>, ApiFailure> {
    state
        .governance
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no governance store is configured"))
}

fn invalid(message: &str) -> ApiFailure {
    failure(ErrorCode::ResearchInvalid, message)
}

fn validation_failure(error: GovernanceError) -> ApiFailure {
    failure(ErrorCode::ResearchInvalid, error.to_string())
}

/// A frozen probe names exact content hashes for its fixed control strategy,
/// execution config, and portfolio config. Execution refuses a bundle whose
/// files do not match those hashes, so a caller cannot substitute a different
/// control configuration after the probe was frozen.
fn require_probe_config(
    probe: &ResearchProbe,
    config: &quantrule_service_api::ConfigBundle,
) -> Result<(), ApiFailure> {
    for (field, file, expected) in [
        ("control_strategy", "strategy.json", &probe.control_strategy),
        (
            "execution_config",
            "execution.json",
            &probe.execution_config,
        ),
        (
            "portfolio_config",
            "portfolio.json",
            &probe.portfolio_config,
        ),
    ] {
        let body = config.files.get(file).ok_or_else(|| {
            invalid(&format!(
                "the probe {field} requires the frozen config file {file}"
            ))
        })?;
        let actual = Digest::sha256(body.as_bytes()).to_string();
        if &actual != expected {
            return Err(invalid(&format!(
                "the probe {field} hash does not match the submitted {file}"
            )));
        }
    }
    Ok(())
}

fn governance_failure(error: GovernanceError) -> ApiFailure {
    let message = error.to_string();
    if message.contains("already")
        || message.contains("unknown")
        || message.contains("must be")
        || message.contains("parent")
        || message.contains("chronological")
        || message.contains("before")
        || message.contains("needs")
        || message.contains("another")
        || message.contains("does not exist")
    {
        failure(ErrorCode::ResearchConflict, message)
    } else {
        failure(ErrorCode::Internal, message)
    }
}

fn limit(query: &GovernanceListQuery) -> usize {
    query.limit.unwrap_or(200).clamp(1, 1_000)
}

fn accepted<T: Clone>(outcome: &WriteOutcome<T>) -> StatusCode {
    if outcome.created() {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    }
}

/// Freeze one programme version.
pub(crate) async fn create_programme_version(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(programme_id): Path<String>,
    payload: Result<Json<ResearchProgrammeVersion>, JsonRejection>,
) -> Result<(StatusCode, Json<ResearchProgrammeVersion>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(version) =
        payload.map_err(|_| invalid("the body is not a research programme version"))?;
    if version.programme_id != programme_id {
        return Err(invalid(
            "the programme version body does not match the path programme id",
        ));
    }
    validate_programme_version(&version).map_err(validation_failure)?;
    let outcome = store(&state)?
        .create_programme_version(profile, version)
        .await
        .map_err(governance_failure)?;
    Ok((accepted(&outcome), Json(outcome.record().clone())))
}

/// List one programme's frozen versions.
pub(crate) async fn list_programme_versions(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(programme_id): Path<String>,
) -> Result<Json<Vec<ResearchProgrammeVersion>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let rows = store(&state)?
        .programme_versions(profile, programme_id)
        .await
        .map_err(governance_failure)?;
    Ok(Json(rows))
}

/// Read one frozen programme version.
pub(crate) async fn get_programme_version(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    path: Result<Path<(String, u32)>, PathRejection>,
) -> Result<Json<ResearchProgrammeVersion>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Path((programme_id, version)) =
        path.map_err(|_| invalid("the programme version path is invalid"))?;
    store(&state)?
        .programme_version(profile, programme_id.clone(), version)
        .await
        .map_err(governance_failure)?
        .map(Json)
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchNotFound,
                format!("programme {programme_id} version {version} is unknown"),
            )
        })
}

/// Append one experiment-ledger entry.
pub(crate) async fn append_experiment(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    payload: Result<Json<ExperimentLedgerEntry>, JsonRejection>,
) -> Result<(StatusCode, Json<ExperimentLedgerEntry>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(entry) = payload.map_err(|_| invalid("the body is not an experiment-ledger entry"))?;
    validate_experiment(&entry).map_err(validation_failure)?;
    let outcome = store(&state)?
        .append_experiment(profile, entry)
        .await
        .map_err(governance_failure)?;
    Ok((accepted(&outcome), Json(outcome.record().clone())))
}

/// List experiment-ledger entries chronologically.
pub(crate) async fn list_experiments(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    query: Result<Query<GovernanceListQuery>, QueryRejection>,
) -> Result<Json<Vec<ExperimentLedgerEntry>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| invalid("the query is not a governance list filter"))?;
    let rows = store(&state)?
        .experiments(profile, limit(&query))
        .await
        .map_err(governance_failure)?;
    Ok(Json(rows))
}

/// Append one immutable evidence record.
pub(crate) async fn append_evidence(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    payload: Result<Json<EvidenceContract>, JsonRejection>,
) -> Result<(StatusCode, Json<EvidenceContract>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(record) = payload.map_err(|_| invalid("the body is not an evidence record"))?;
    validate_evidence(&record).map_err(validation_failure)?;
    let outcome = store(&state)?
        .append_evidence(profile, record)
        .await
        .map_err(governance_failure)?;
    Ok((accepted(&outcome), Json(outcome.record().clone())))
}

/// List evidence records, optionally filtered by claim identity.
pub(crate) async fn list_evidence(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    query: Result<Query<GovernanceListQuery>, QueryRejection>,
) -> Result<Json<Vec<EvidenceContract>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| invalid("the query is not a governance list filter"))?;
    let limit = limit(&query);
    let rows = store(&state)?
        .evidence(profile, query.claim_id, limit)
        .await
        .map_err(governance_failure)?;
    Ok(Json(rows))
}

/// Read one evidence record.
pub(crate) async fn get_evidence(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(evidence_id): Path<String>,
) -> Result<Json<EvidenceContract>, ApiFailure> {
    let profile = request_profile(&headers)?;
    store(&state)?
        .evidence_record(profile, evidence_id.clone())
        .await
        .map_err(governance_failure)?
        .map(Json)
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchNotFound,
                format!("evidence record {evidence_id} is unknown"),
            )
        })
}

/// Append one separate validator decision.
pub(crate) async fn append_validator_decision(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    payload: Result<Json<ValidatorDecision>, JsonRejection>,
) -> Result<(StatusCode, Json<ValidatorDecision>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(decision) = payload.map_err(|_| invalid("the body is not a validator decision"))?;
    validate_validator_decision(&decision).map_err(validation_failure)?;
    let outcome = store(&state)?
        .append_validator_decision(profile, decision)
        .await
        .map_err(governance_failure)?;
    Ok((accepted(&outcome), Json(outcome.record().clone())))
}

/// List validator decisions.
pub(crate) async fn list_validator_decisions(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    query: Result<Query<GovernanceListQuery>, QueryRejection>,
) -> Result<Json<Vec<ValidatorDecision>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| invalid("the query is not a governance list filter"))?;
    let rows = store(&state)?
        .validator_decisions(profile, limit(&query))
        .await
        .map_err(governance_failure)?;
    Ok(Json(rows))
}

/// Append one separate human acceptance decision.
pub(crate) async fn append_acceptance(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    payload: Result<Json<AcceptanceDecision>, JsonRejection>,
) -> Result<(StatusCode, Json<AcceptanceDecision>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(decision) = payload.map_err(|_| invalid("the body is not an acceptance decision"))?;
    validate_acceptance(&decision).map_err(validation_failure)?;
    let outcome = store(&state)?
        .append_acceptance(profile, decision)
        .await
        .map_err(governance_failure)?;
    Ok((accepted(&outcome), Json(outcome.record().clone())))
}

/// List acceptance decisions.
pub(crate) async fn list_acceptances(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    query: Result<Query<GovernanceListQuery>, QueryRejection>,
) -> Result<Json<Vec<AcceptanceDecision>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| invalid("the query is not a governance list filter"))?;
    let rows = store(&state)?
        .acceptances(profile, limit(&query))
        .await
        .map_err(governance_failure)?;
    Ok(Json(rows))
}

/// Freeze one research probe.
pub(crate) async fn freeze_probe(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    payload: Result<Json<ResearchProbeManifest>, JsonRejection>,
) -> Result<(StatusCode, Json<ResearchProbeManifest>), ApiFailure> {
    let profile: ProfileId = request_profile(&headers)?;
    let Json(probe) = payload.map_err(|_| invalid("the body is not a research probe"))?;
    validate_probe(&probe).map_err(validation_failure)?;
    let frozen_at = now()?;
    let outcome = store(&state)?
        .freeze_probe(profile, probe, frozen_at)
        .await
        .map_err(governance_failure)?;
    Ok((accepted(&outcome), Json(outcome.record().clone())))
}

/// List frozen research probes.
pub(crate) async fn list_probes(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<ResearchProbeManifest>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let rows = store(&state)?
        .probes(profile)
        .await
        .map_err(governance_failure)?;
    Ok(Json(rows))
}

/// One synthetic/designated fixture evaluation request.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProbeEvaluationBody {
    observations: Vec<f64>,
}

/// Evaluate one frozen research probe on a synthetic/designated fixture.
pub(crate) async fn evaluate_probe(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(probe_id): Path<String>,
    payload: Result<Json<ProbeEvaluationBody>, JsonRejection>,
) -> Result<Json<ProbeResult>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(body) = payload.map_err(|_| invalid("the body is not a probe fixture"))?;
    let manifest = store(&state)?
        .probe(profile, probe_id.clone())
        .await
        .map_err(governance_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchNotFound,
                format!("research probe {probe_id} is unknown"),
            )
        })?;
    let probe: ResearchProbe = serde_json::from_value(
        serde_json::to_value(&manifest)
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    )
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let result = probe
        .evaluate_fixture(&body.observations)
        .map_err(|error| invalid(&error.to_string()))?;
    Ok(Json(result))
}

/// One coupled model-tier probe execution request.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProbeExecuteBody {
    data_version: Digest,
    config_id: String,
}

/// Execute one frozen research probe through the coupled model-tier pipeline
/// path and append its diagnostic experiment-ledger entry.
///
/// Only the `model_dev` partition window is accepted, so confirmation/validation
/// data cannot be read through a probe. The result is diagnostic-only: no claim
/// acceptance, evidence record, validator decision, or baseline is created.
pub(crate) async fn execute_probe(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(probe_id): Path<String>,
    payload: Result<Json<ProbeExecuteBody>, JsonRejection>,
) -> Result<(StatusCode, Json<ProbeExecutionResult>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(body) = payload.map_err(|_| invalid("the body is not a probe execution request"))?;
    let manifest = store(&state)?
        .probe(profile.clone(), probe_id.clone())
        .await
        .map_err(governance_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchNotFound,
                format!("research probe {probe_id} is unknown"),
            )
        })?;
    let probe: ResearchProbe = serde_json::from_value(
        serde_json::to_value(&manifest)
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    )
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if !probe
        .verify_hash()
        .map_err(|error| invalid(&error.to_string()))?
    {
        return Err(invalid("the frozen probe hash does not match its content"));
    }
    if probe.production_strategy_can_select()
        || probe.production_strategy_selectable
        || !probe.research_only
    {
        return Err(invalid(
            "a production-selectable or non-research-only probe cannot execute",
        ));
    }
    let mut submit = SubmitRunRequest {
        data_version: body.data_version.clone(),
        config_id: body.config_id.clone(),
        model_artifact_id: None,
    };
    let config = validated_config(&state, &profile, &submit).await?;
    submit.model_artifact_id = model_artifact_id(&config);
    require_probe_config(&probe, &config)?;
    require_coupled(&config).map_err(|message| failure(ErrorCode::ResearchInvalid, message))?;
    let run_json = config.files.get("run.json").ok_or_else(|| {
        failure(
            ErrorCode::ResearchInvalid,
            "the config bundle has no run.json",
        )
    })?;
    let run: serde_json::Value = serde_json::from_str(run_json)
        .map_err(|error| failure(ErrorCode::ResearchInvalid, format!("run.json: {error}")))?;
    let config_model = run
        .get("model_id")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if config_model != probe.model_id {
        return Err(failure(
            ErrorCode::ResearchInvalid,
            format!(
                "the probe candidate model {} does not match the config model {config_model}",
                probe.model_id
            ),
        ));
    }
    ensure_partition_window(
        &state,
        &profile,
        &config,
        ImprovementPartition::ModelDev,
        &body.data_version,
    )
    .await?;
    let (response, record) = submit_validated_pipeline(&state, &profile, submit, config).await?;
    let experiment_id = format!("EXP-{probe_id}-{}", response.run_id);
    let entry = ExperimentLedgerEntry {
        schema: EXPERIMENT_LEDGER_SCHEMA.to_owned(),
        experiment_id: experiment_id.clone(),
        preregistered_at: record.submitted_at.clone(),
        config_hash: record.config_hash.to_string(),
        code_hash: probe.manifest_hash.clone(),
        parent_hypothesis: Some(probe_id.clone()),
        partition: "model_dev".to_owned(),
        result_ref: Some(format!("run:{}", response.run_id)),
        amendment_of: None,
        payload: serde_json::json!({
            "kind": "coupled_probe_execution",
            "probe_id": probe_id,
            "model_id": probe.model_id,
            "manifest_hash": probe.manifest_hash,
            "diagnostic_claims": probe.diagnostic_claims,
            "evaluation_rules": probe.evaluation_rules,
            "control_strategy": probe.control_strategy,
            "execution_config": probe.execution_config,
            "portfolio_config": probe.portfolio_config,
            "run_id": response.run_id.to_string(),
            "diagnostic_only": true,
            "claim_acceptance_created": false,
            "production_strategy_selectable": false,
        }),
    };
    validate_experiment(&entry).map_err(validation_failure)?;
    store(&state)?
        .append_experiment(profile, entry)
        .await
        .map_err(governance_failure)?;
    let status = if response.created {
        StatusCode::ACCEPTED
    } else {
        StatusCode::OK
    };
    let result = ProbeExecutionResult {
        schema: PROBE_EXECUTION_SCHEMA.to_owned(),
        probe_id,
        model_id: probe.model_id,
        manifest_hash: probe.manifest_hash,
        run_id: response.run_id,
        run_status: response.status,
        created: response.created,
        experiment_id,
        partition: "model_dev".to_owned(),
        diagnostic_only: true,
        claim_acceptance_created: false,
        production_strategy_selectable: false,
    };
    Ok((status, Json(result)))
}

/// Read one frozen research probe.
pub(crate) async fn get_probe(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(probe_id): Path<String>,
) -> Result<Json<ResearchProbeManifest>, ApiFailure> {
    let profile = request_profile(&headers)?;
    store(&state)?
        .probe(profile, probe_id.clone())
        .await
        .map_err(governance_failure)?
        .map(Json)
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchNotFound,
                format!("research probe {probe_id} is unknown"),
            )
        })
}

/// The governance routes before state is attached.
pub(super) fn routes() -> axum::Router<Arc<EvidenceState>> {
    use axum::routing::{get, post};
    axum::Router::new()
        .route(
            "/research/governance/programmes/{programme_id}/versions",
            get(list_programme_versions).post(create_programme_version),
        )
        .route(
            "/research/governance/programmes/{programme_id}/versions/{version}",
            get(get_programme_version),
        )
        .route(
            "/research/governance/experiments",
            get(list_experiments).post(append_experiment),
        )
        .route(
            "/research/governance/evidence",
            get(list_evidence).post(append_evidence),
        )
        .route(
            "/research/governance/evidence/{evidence_id}",
            get(get_evidence),
        )
        .route(
            "/research/governance/validator-decisions",
            get(list_validator_decisions).post(append_validator_decision),
        )
        .route(
            "/research/governance/acceptances",
            get(list_acceptances).post(append_acceptance),
        )
        .route(
            "/research/governance/probes",
            get(list_probes).post(freeze_probe),
        )
        .route("/research/governance/probes/{probe_id}", get(get_probe))
        .route(
            "/research/governance/probes/{probe_id}/evaluate",
            post(evaluate_probe),
        )
        .route(
            "/research/governance/probes/{probe_id}/execute",
            post(execute_probe),
        )
}
