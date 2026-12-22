//! The simulation service's HTTP surface.
//!
//! The research routes live here. The service trusts the profile the
//! gateway injects and owns no profile store. It has no queue, no run store, no
//! model client, and no strategy input; `/internal/v1/*` is not served.
//!
//! The gateway forwards the client path unchanged, so the same routes answer at
//! the root and under `/api/v1`.

pub mod chart;
pub mod check;
pub mod exit_lab;
pub mod marks;
pub mod meta;
pub mod review;
pub mod review_pdf;
pub mod runs;

use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use quantrule_api::{ErrorCode, HealthReport, ProfileId, VersionInfo};
use quantrule_runtime::adapters::ObjectStore;
pub(crate) use quantrule_runtime::http::{ApiFailure, failure, request_profile};

use crate::bundle::BundleError;
use crate::records::RunRecord;
use crate::research::ResearchError;
use crate::state::SimulationState;
use crate::store::{SimulationStore, StoreError};

/// The routes before state is attached.
fn routes() -> Router<Arc<SimulationState>> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/version", get(version))
        .route(
            "/simulation/runs",
            get(runs::list_runs).post(runs::create_run),
        )
        .route(
            "/simulation/runs/{id}",
            get(runs::get_run).delete(runs::erase_run),
        )
        .route("/simulation/runs/{id}/archive", post(runs::archive_run))
        .route("/simulation/runs/{id}/windows", post(runs::select_windows))
        .route(
            "/simulation/runs/{id}/windows/{chart}/series",
            get(runs::get_series),
        )
        .route(
            "/simulation/runs/{id}/windows/{chart}/chart.svg",
            get(chart::get_chart),
        )
        .route("/simulation/runs/{id}/meta", get(meta::get_meta))
        .route(
            "/simulation/runs/{id}/marks",
            get(marks::list_marks).post(marks::create_mark),
        )
        .route("/simulation/runs/{id}/review", get(review::get_review))
        .route(
            "/simulation/runs/{id}/review.pdf",
            get(review_pdf::get_review_pdf),
        )
        .route(
            "/simulation/runs/{id}/marks/{mark_id}",
            delete(marks::delete_mark),
        )
        .route("/simulation/runs/{id}/oracle", post(marks::run_oracle))
        .route(
            "/simulation/runs/{id}/check",
            get(check::show_check).post(check::run_check),
        )
        .route(
            "/simulation/runs/{id}/exit-lab",
            post(exit_lab::run_exit_lab),
        )
        .route(
            "/simulation/runs/{id}/decision",
            post(check::record_decision),
        )
}

/// Build the service router.
pub fn router(state: Arc<SimulationState>) -> Router {
    Router::new()
        .merge(routes())
        .nest("/api/v1", routes())
        .with_state(state)
}

async fn health(State(state): State<Arc<SimulationState>>) -> Json<HealthReport> {
    let digest = state.version.image_digest.clone();
    Json(state.health.report(digest).await)
}

async fn ready(State(state): State<Arc<SimulationState>>) -> (StatusCode, Json<HealthReport>) {
    let digest = state.version.image_digest.clone();
    let (ready, report) = state.health.readiness(digest).await;
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(report))
}

async fn version(State(state): State<Arc<SimulationState>>) -> Json<VersionInfo> {
    Json(state.version.clone())
}

/// Read the repository, or say the service has none.
pub(crate) fn store(state: &SimulationState) -> Result<&Arc<dyn SimulationStore>, ApiFailure> {
    state.store.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            "no simulation repository is configured",
        )
    })
}

/// Read the object store, or say the service has none.
pub(crate) fn objects(state: &SimulationState) -> Result<&Arc<dyn ObjectStore>, ApiFailure> {
    state.objects.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no object store is configured",
        )
    })
}

/// Load one run in the profile, or `404`.
pub(crate) async fn load_run(
    state: &SimulationState,
    profile: &ProfileId,
    sim_id: &str,
) -> Result<RunRecord, ApiFailure> {
    let found = store(state)?
        .get(profile.clone(), sim_id.to_owned())
        .await
        .map_err(store_failure)?;
    found.ok_or_else(|| {
        failure(
            ErrorCode::SimulationNotFound,
            format!("simulation {sim_id} is unknown"),
        )
    })
}

/// Map a store failure onto the public envelope.
pub(crate) fn store_failure(error: StoreError) -> ApiFailure {
    match error {
        StoreError::NotFound => failure(ErrorCode::SimulationNotFound, error.to_string()),
        StoreError::Locked => failure(ErrorCode::SimulationLocked, error.to_string()),
        StoreError::Conflict(message) => failure(ErrorCode::SimulationLocked, message),
        StoreError::Invalid(message) | StoreError::Backend(message) => {
            failure(ErrorCode::Internal, message)
        }
    }
}

/// Map a research failure onto the public envelope.
pub(crate) fn research_failure(error: ResearchError) -> ApiFailure {
    match error {
        ResearchError::NoSelection | ResearchError::UnknownChart(_) => {
            failure(ErrorCode::SimulationMarkInvalid, error.to_string())
        }
        ResearchError::Mark(message) => failure(ErrorCode::SimulationMarkInvalid, message),
        ResearchError::CheckIncomplete(_) => {
            failure(ErrorCode::SimulationCheckIncomplete, error.to_string())
        }
        ResearchError::Selection(message)
        | ResearchError::Oracle(message)
        | ResearchError::Check(message) => failure(ErrorCode::Internal, message),
    }
}

/// Map a bundle failure onto the public envelope.
pub(crate) fn bundle_failure(error: BundleError) -> ApiFailure {
    match error {
        BundleError::Missing | BundleError::DigestMismatch => {
            failure(ErrorCode::SimulationNotFound, error.to_string())
        }
        BundleError::Unavailable => failure(ErrorCode::ServiceUnavailable, error.to_string()),
        BundleError::Malformed(message) => failure(ErrorCode::SimulationMarkInvalid, message),
        BundleError::MissingIdentity(_) | BundleError::Empty => {
            failure(ErrorCode::SimulationMarkInvalid, error.to_string())
        }
    }
}
