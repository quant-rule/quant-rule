//! The research-ledger HTTP surface.
//!
//! The routes expose the v3 pre-registration, its pipeline link and digest, the
//! human decision, the published-number comparison, and the append-only
//! baseline and invalidation lists. The service owns the ledger; the gateway
//! only proxies. A stage artifact is never accepted as a pipeline run.

mod compare;
mod create;
mod decision;
mod registry;
mod validate;

use std::sync::Arc;

use axum::Router;
use axum::routing::{get, post};
use quantrule_api::{
    BaselineRecord, Digest, ErrorCode, ImprovementManifest, ImprovementPartition,
    ImprovementRunDetail, ImprovementRunDetailView, ImprovementRunState, ImprovementRunSummary,
    ImprovementRunSummaryView, ImprovementTier, ProfileId, ReferenceKind, RunId, RunState,
    date_to_epoch,
};
use quantrule_runtime::clock;
use quantrule_service_api::{ConfigBundle, DatasetObject, RunRecord};
use serde_json::Value;

use crate::actions::{improvement_detail_actions, improvement_summary_actions};
use crate::research::{ImprovementStore, ImprovementStoreError};
use crate::routes::{ApiFailure, failure};
use crate::state::EvidenceState;

pub(crate) use compare::load_comparison;

/// The research routes before state is attached.
pub(super) fn routes() -> Router<Arc<EvidenceState>> {
    Router::new()
        .route("/research/runs", get(create::list).post(create::create))
        .route("/research/validate", post(validate::validate))
        .route(
            "/research/runs/{id}",
            get(create::show).delete(create::erase),
        )
        .route("/research/runs/{id}/archive", post(create::archive))
        .route("/research/runs/{id}/submit", post(create::submit))
        .route("/research/runs/{id}/compare", get(compare::compare))
        .route("/research/runs/{id}/decision", post(decision::decide))
        .route("/research/baselines", get(registry::baselines))
        .route("/research/baselines/{tier}", get(registry::baseline))
        .route("/research/invalidations", get(registry::invalidations))
}

/// The configured improvement store.
pub(super) fn store(state: &EvidenceState) -> Result<&Arc<dyn ImprovementStore>, ApiFailure> {
    state
        .improvements
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no improvement store is configured"))
}

/// Build the detail view with the actions its state allows.
pub(super) fn detail_view(detail: ImprovementRunDetail) -> ImprovementRunDetailView {
    let allowed_actions = improvement_detail_actions(detail.state);
    ImprovementRunDetailView {
        improvement: detail,
        allowed_actions,
    }
}

/// Build the summary view with the actions its state and archive marker allow.
pub(super) fn summary_view(summary: ImprovementRunSummary) -> ImprovementRunSummaryView {
    let allowed_actions = improvement_summary_actions(summary.state, summary.archived_at.is_some());
    ImprovementRunSummaryView {
        improvement: summary,
        allowed_actions,
    }
}

/// Read one record or return the stable not-found error.
pub(super) async fn load(
    store: &dyn ImprovementStore,
    profile: &ProfileId,
    improvement_id: &str,
) -> Result<ImprovementRunDetail, ApiFailure> {
    store
        .get(profile.clone(), improvement_id.to_owned())
        .await
        .map_err(store_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchNotFound,
                format!("improvement run {improvement_id} is unknown"),
            )
        })
}

/// Link the canonical digest lazily when the linked pipeline run has succeeded.
pub(super) async fn refresh_digest(
    state: &EvidenceState,
    store: &dyn ImprovementStore,
    profile: &ProfileId,
    detail: ImprovementRunDetail,
) -> Result<ImprovementRunDetail, ApiFailure> {
    if detail.canonical_digest.is_some() {
        return Ok(detail);
    }
    let Some(run_id) = detail.pipeline_run_id.clone() else {
        return Ok(detail);
    };
    let Some(runs) = state.runs.as_ref() else {
        return Ok(detail);
    };
    let Some(record) = runs
        .get(profile.clone(), run_id.to_string())
        .await
        .map_err(store_failure)?
    else {
        return Ok(detail);
    };
    if record.status != RunState::Succeeded {
        return Ok(detail);
    }
    let Some(digest) = record.digest else {
        return Ok(detail);
    };
    match store
        .link_digest(profile.clone(), detail.improvement_id.clone(), digest)
        .await
    {
        Ok(updated) => Ok(updated),
        Err(error) if error.to_string().contains("already") => {
            load(store, profile, &detail.improvement_id).await
        }
        Err(error) => Err(store_failure(error)),
    }
}

/// The linked pipeline run, or the conflict that says it is missing.
pub(super) async fn linked_run(
    state: &EvidenceState,
    profile: &ProfileId,
    detail: &ImprovementRunDetail,
) -> Result<RunRecord, ApiFailure> {
    let Some(run_id) = detail.pipeline_run_id.clone() else {
        return Err(failure(
            ErrorCode::ResearchConflict,
            "the improvement run has no linked pipeline run",
        ));
    };
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    runs.get(profile.clone(), run_id.to_string())
        .await
        .map_err(store_failure)?
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchConflict,
                format!("the linked pipeline run {run_id} is unknown"),
            )
        })
}

/// Read one JSON artifact published by a run.
///
/// The artifact is found by name in the run's verified set and read by the
/// content hash the run recorded. A missing object or invalid JSON is an error
/// for the caller to turn into a note or a conflict.
pub(super) async fn artifact_json(
    state: &EvidenceState,
    record: &RunRecord,
    name: &str,
) -> Result<Option<Value>, String> {
    let Some(artifact) = record
        .artifacts
        .iter()
        .find(|artifact| artifact.name == name)
    else {
        return Ok(None);
    };
    let Some(objects) = state.objects.as_ref() else {
        return Err("no object store is configured".to_owned());
    };
    let bytes = crate::evidence::artifacts::read_blob(objects, &artifact.sha256, &artifact.name)
        .await
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 != artifact.bytes || Digest::sha256(&bytes) != artifact.sha256 {
        return Err(format!(
            "{name} does not match its recorded length and hash"
        ));
    }
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| format!("{name} is not JSON: {error}"))
}

/// Build the v3 manifest from a create request and the server-owned fields.
pub(super) fn manifest(
    request: &quantrule_api::CreateImprovementRequest,
    improvement_id: String,
    created_utc: String,
) -> ImprovementManifest {
    let frozen = match request.tier {
        ImprovementTier::Model => vec![ImprovementTier::Strategy, ImprovementTier::Portfolio],
        ImprovementTier::Strategy => vec![ImprovementTier::Model, ImprovementTier::Portfolio],
        ImprovementTier::Portfolio => vec![ImprovementTier::Model, ImprovementTier::Strategy],
    };
    let holdout_access = match request.partition {
        ImprovementPartition::PortfolioHoldout => quantrule_api::HoldoutAccess::Final,
        _ => quantrule_api::HoldoutAccess::None,
    };
    ImprovementManifest {
        schema: quantrule_api::IMPROVEMENT_RUN_SCHEMA.to_owned(),
        improvement_id,
        tier: request.tier,
        hypothesis: request.hypothesis.clone(),
        created_utc,
        changed: request.tier,
        frozen,
        partition: request.partition,
        data_version: request.data_version.clone(),
        config_id: request.config_id.clone(),
        criteria_id: request.criteria_id.clone(),
        green_criteria: request.green_criteria.clone(),
        holdout_access,
        baseline: request.baseline.clone(),
        code_commit: request.code_commit.clone(),
        seed: request.seed,
        command: Some("run submit".to_owned()),
        analytics: request.analytics,
    }
}

/// The first acceptance date that counts as current after the 2026-12-12 reset.
///
/// The evidence service seeds pre-reset baselines and tombstones so the
/// append-only history is not lost. They are readable, but a baseline accepted
/// before the reset is not the current tier baseline.
const CURRENT_BASELINE_FROM: &str = "2026-12-12";

/// Every post-reset accepted baseline that no later row supersedes.
///
/// A pre-reset row is historical even when no later row supersedes it. The
/// committed registry and the status index are the human-owned source of truth;
/// this filter keeps the evidence service from reporting a purged baseline as
/// current, and selection gates share it so superseded history cannot authorize
/// a strategy.
pub(super) fn current_baselines(rows: &[BaselineRecord]) -> impl Iterator<Item = &BaselineRecord> {
    rows.iter().filter(move |row| {
        row.accepted_on.as_str() >= CURRENT_BASELINE_FROM
            && !rows.iter().any(|other| {
                other.tier == row.tier
                    && other.supersedes.as_deref() == Some(row.baseline_id.as_str())
            })
    })
}

/// The accepted baseline for one tier that no later row supersedes.
pub(super) fn current_baseline(
    rows: &[BaselineRecord],
    tier: ImprovementTier,
) -> Option<&BaselineRecord> {
    current_baselines(rows).find(|row| row.tier == tier)
}

/// The current accepted model baselines a v12 strategy may reference.
pub(super) fn current_model_baselines(
    rows: &[BaselineRecord],
) -> impl Iterator<Item = &BaselineRecord> {
    current_baselines(rows).filter(|row| row.tier == ImprovementTier::Model)
}

/// Allocate the next two-digit sequence for a tier and date.
///
/// The store owns a monotonic per-profile/tier/date sequence, so an id that was
/// allocated is never returned again even after its record is archived or
/// erased. The store allocation is atomic; the route only formats the id.
pub(super) async fn next_id(
    store: &dyn ImprovementStore,
    profile: &ProfileId,
    tier: ImprovementTier,
    date: &str,
) -> Result<String, ApiFailure> {
    let sequence = store
        .allocate_improvement_sequence(profile.clone(), tier, date.to_owned())
        .await
        .map_err(store_failure)?;
    if sequence > 99 {
        return Err(failure(
            ErrorCode::ResearchConflict,
            format!("the {tier:?} sequence for {date} is exhausted"),
        ));
    }
    Ok(format!("{}-{date}-{sequence:02}", tier.id_prefix()))
}

/// Parse the bundle's `run.json`.
pub(super) fn run_document(config: &ConfigBundle) -> Result<Value, String> {
    let Some(body) = config.files.get("run.json") else {
        return Err("the config has no run.json".to_owned());
    };
    serde_json::from_str(body).map_err(|error| format!("run.json is not JSON: {error}"))
}

/// Read one document referenced by a field in `run.json`.
///
/// The bundle keys referenced documents by the relative name written in
/// `run.json`; the name is not fixed by the config contract.
pub(super) fn referenced_document(
    config: &ConfigBundle,
    run: &Value,
    field: &str,
    fallback: Option<&str>,
) -> Option<Value> {
    let name = run.get(field).and_then(Value::as_str).or(fallback)?;
    let body = config.files.get(name)?;
    serde_json::from_str(body).ok()
}

/// The model artifact a v5 config cites, if any.
pub(super) fn model_artifact_id(config: &ConfigBundle) -> Option<Digest> {
    config
        .references
        .iter()
        .find(|reference| reference.kind == ReferenceKind::ModelArtifact)
        .map(|reference| reference.id.clone())
}

/// Refuse a config that is not a full coupled run.
pub(super) fn require_coupled(config: &ConfigBundle) -> Result<(), String> {
    let value = run_document(config)?;
    let coupled = if value.get("schema").and_then(Value::as_str) == Some("quantrule.run/v5") {
        value
            .get("strategy_pack")
            .is_some_and(|pack| pack.is_object())
    } else {
        value
            .get("strategy")
            .and_then(Value::as_str)
            .is_some_and(|strategy| !strategy.trim().is_empty())
    };
    if coupled {
        Ok(())
    } else {
        Err(
            "a research run needs a full run config with a strategy; a model-only config is not accepted"
                .to_owned(),
        )
    }
}

/// Refuse a research config whose data window leaves its declared partition.
///
/// A partition is not a label: a `strategy_dev` manifest must not read the
/// 2024 validation window. The config's own `from`/`to` are authoritative when
/// present; a missing side is checked against the dataset coverage, because the
/// run would otherwise read that side in full.
pub(super) async fn ensure_partition_window(
    state: &EvidenceState,
    profile: &ProfileId,
    config: &ConfigBundle,
    partition: ImprovementPartition,
    data_version: &Digest,
) -> Result<(), ApiFailure> {
    let run =
        run_document(config).map_err(|message| failure(ErrorCode::ResearchInvalid, message))?;
    let name = run
        .get("data")
        .and_then(Value::as_str)
        .unwrap_or("data.json");
    let Some(body) = config.files.get(name) else {
        return Err(failure(
            ErrorCode::ResearchInvalid,
            format!("the run config has no {name} to check against the partition"),
        ));
    };
    let value: Value = serde_json::from_str(body).map_err(|error| {
        failure(
            ErrorCode::ResearchInvalid,
            format!("{name} is not JSON: {error}"),
        )
    })?;
    let from = value.get("from").and_then(Value::as_str);
    let to = value.get("to").and_then(Value::as_str);
    let (partition_from, partition_to) = partition.window();
    let outside = |window: &str| {
        failure(
            ErrorCode::ResearchInvalid,
            format!(
                "the run config data window {window} is outside the {} partition {partition_from}..{partition_to}",
                partition.as_str()
            ),
        )
    };
    if let Some(from) = from
        && (from < partition_from || from > partition_to)
    {
        return Err(outside(from));
    }
    if let Some(to) = to
        && (to < partition_from || to > partition_to)
    {
        return Err(outside(to));
    }
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured to check the dataset coverage",
        )
    })?;
    let dataset: Option<DatasetObject> = data
        .dataset_object(profile.clone(), data_version.to_string())
        .await
        .map_err(|error| failure(ErrorCode::ServiceUnavailable, error.to_string()))?;
    let dataset = dataset.ok_or_else(|| {
        failure(
            ErrorCode::DatasetNotFound,
            format!("dataset {data_version} is unknown"),
        )
    })?;
    let (start, end) = partition.unix_window();
    if from.is_none() && dataset.first_bar < start {
        return Err(failure(
            ErrorCode::ResearchInvalid,
            format!(
                "the dataset starts before the {} partition {partition_from}",
                partition.as_str()
            ),
        ));
    }
    if to.is_none() && dataset.last_bar >= end {
        return Err(failure(
            ErrorCode::ResearchInvalid,
            format!(
                "the dataset ends after the {} partition {partition_to}",
                partition.as_str()
            ),
        ));
    }
    if let Some(from) = from
        && dataset.first_bar > date_to_epoch(from)
    {
        return Err(failure(
            ErrorCode::ResearchInvalid,
            format!("the dataset starts after the declared data window {from}"),
        ));
    }
    if let Some(to) = to
        && dataset.last_bar < date_to_epoch(to)
    {
        return Err(failure(
            ErrorCode::ResearchInvalid,
            format!("the dataset ends before the declared data window {to}"),
        ));
    }
    Ok(())
}

/// Map a lower-level validation failure onto the research error family.
pub(super) fn validation_failure(error: ApiFailure) -> ApiFailure {
    let (status, body) = error;
    let envelope = body.0;
    match envelope.error.code {
        ErrorCode::DatasetNotFound
        | ErrorCode::DatasetInvalid
        | ErrorCode::ConfigInvalid
        | ErrorCode::RunInvalid
        | ErrorCode::RunModelArtifactInvalid => {
            failure(ErrorCode::ResearchInvalid, envelope.error.message)
        }
        _ => (status, axum::Json(envelope)),
    }
}

/// Map a store failure onto the public envelope.
pub(super) fn store_failure(error: impl std::fmt::Display) -> ApiFailure {
    let message = error.to_string();
    if message.contains("already")
        || message.contains("needs")
        || message.contains("decision")
        || message.contains("submitted")
        || message.contains("registered")
    {
        failure(ErrorCode::ResearchConflict, message)
    } else {
        failure(ErrorCode::Internal, message)
    }
}

/// The decision error is a conflict when it names a state or duplicate rule.
pub(super) fn decision_failure(error: ImprovementStoreError) -> ApiFailure {
    let message = error.to_string();
    if message.contains("already")
        || message.contains("needs")
        || message.contains("decision")
        || message.contains("submitted")
        || message.contains("registered")
    {
        failure(ErrorCode::ResearchConflict, message)
    } else {
        failure(ErrorCode::Internal, message)
    }
}

/// The UTC timestamp for a server-generated field.
pub(super) fn now() -> Result<String, ApiFailure> {
    clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))
}

/// The calendar date of an RFC 3339 UTC timestamp.
pub(super) fn date_of(timestamp: &str) -> String {
    timestamp
        .split_once('T')
        .map_or(timestamp, |(date, _)| date)
        .to_owned()
}

/// Parse a tier path or filter.
pub(super) fn parse_tier(value: &str) -> Result<ImprovementTier, ApiFailure> {
    ImprovementTier::parse(value).ok_or_else(|| {
        failure(
            ErrorCode::ResearchInvalid,
            format!("unknown improvement tier {value}"),
        )
    })
}

/// Parse a state filter.
pub(super) fn parse_state(value: &str) -> Result<ImprovementRunState, ApiFailure> {
    ImprovementRunState::parse(value).ok_or_else(|| {
        failure(
            ErrorCode::ResearchInvalid,
            format!("unknown improvement state {value}"),
        )
    })
}

/// A pipeline run id parsed from a stored string.
pub(super) fn parse_run_id(value: &str) -> Option<RunId> {
    Digest::parse(value).ok().map(RunId)
}
