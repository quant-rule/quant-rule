//! The evidence service's HTTP surface.
//!
//! The public routes are the ones the gateway proxies: runs and research
//! memory. The service trusts the profile header the gateway injects; it owns no
//! profile store. The internal routes expose the worker lifecycle: claim, read,
//! computed, and failed. No internal response carries an artifact payload.

mod documents;
mod governance;
pub mod hypotheses;
pub mod internal;
pub mod lineage;
mod models;
mod operations;
mod overview;
mod programme;
mod research;
pub mod runs;
pub mod stage_internal;
pub mod stages;
pub(crate) mod strategy_selection;

use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use quantrule_api::{ErrorCode, HealthReport, VersionInfo};
use quantrule_runtime::client::ClientError;
pub(crate) use quantrule_runtime::http::{ApiFailure, failure, request_profile};

use crate::state::EvidenceState;

/// Map a data-service client failure onto the public envelope.
///
/// A transport failure is a 503 `service.unavailable`; an undecodable body is a
/// 500 `internal`. A 4xx the caller did not expect is an internal defect,
/// because the gateway already validated the request.
pub(crate) fn data_failure(error: ClientError) -> ApiFailure {
    match &error {
        ClientError::InvalidResponse { .. } | ClientError::InvalidBase { .. } => {
            failure(ErrorCode::Internal, error.public_message())
        }
        ClientError::Status { message, .. } if message.starts_with("pack.not_found:") => {
            failure(ErrorCode::PackNotFound, message.clone())
        }
        ClientError::Unreachable { .. }
        | ClientError::Timeout { .. }
        | ClientError::Unconfigured { .. }
        | ClientError::Interrupted { .. }
        | ClientError::Status { .. } => {
            failure(ErrorCode::ServiceUnavailable, error.public_message())
        }
    }
}

/// The routes before state is attached.
fn routes() -> Router<Arc<EvidenceState>> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/version", get(version))
        .route("/operations", get(operations::get_operations))
        .route("/overview", get(overview::get_overview))
        .route("/programme", get(programme::get_programme))
        .route("/runs", get(runs::list_runs).post(runs::submit_run))
        .route("/runs/{id}", get(runs::get_run).delete(runs::erase_run))
        .route(
            "/runs/{id}/annotations",
            get(runs::list_annotations).post(runs::append_annotation),
        )
        .route("/runs/{id}/archive", post(runs::archive_run))
        .route("/runs/{id}/cancel", post(runs::cancel_run))
        .route("/runs/{id}/artifacts/{*name}", get(runs::get_run_artifact))
        .route("/runs/{id}/report", get(runs::report::get_run_report))
        .route("/runs/{id}/report.pdf", get(documents::get_run_report_pdf))
        .route("/runs/{id}/analysis", get(runs::get_run_analysis))
        .route("/runs/{id}/charts", get(runs::get_run_charts))
        .route("/runs/{id}/charts/{chart}", get(runs::get_run_chart))
        .route("/runs/{id}/charts.zip", get(runs::get_run_chart_zip))
        .route("/runs/{id}/trades", get(runs::trades::get_run_trades))
        .route("/runs/{id}/equity", get(runs::equity::get_run_equity))
        .route("/runs/{id}/compare", get(runs::compare::get_run_compare))
        .route("/runs/{id}/digest", get(runs::get_run_digest))
        .route("/runs/{id}/lineage", get(lineage::get_lineage))
        .route("/hypotheses", post(hypotheses::create_hypothesis))
        .route("/hypotheses/{fingerprint}", get(hypotheses::get_hypothesis))
        .route("/stages/{kind}/runs", post(stages::submit_stage))
        .route("/stages/runs", get(stages::list_stages))
        .route(
            "/stages/runs/{id}",
            get(stages::get_stage).delete(stages::delete_stage),
        )
        .route(
            "/stages/runs/{id}/artifacts",
            get(stages::get_stage_artifacts),
        )
        .route(
            "/stages/runs/{id}/artifacts/{*name}",
            get(stages::get_stage_artifact),
        )
        .route("/stages/runs/{id}/cancel", post(stages::cancel_stage))
        .route("/internal/v1/runs/{id}", get(internal::get_run))
        .route(
            "/internal/v1/runs/{id}/submitters",
            get(internal::get_submitters),
        )
        .route("/internal/v1/runs/{id}/claim", post(internal::claim_run))
        .route(
            "/internal/v1/runs/{id}/heartbeat",
            post(internal::heartbeat_run),
        )
        .route(
            "/internal/v1/runs/{id}/computed",
            post(internal::computed_run),
        )
        .route("/internal/v1/runs/{id}/failed", post(internal::failed_run))
        .route(
            "/internal/v1/runs/{id}/lineage",
            get(lineage::get_lineage).put(lineage::record_lineage),
        )
        .route("/internal/v1/stages/{id}", get(stage_internal::get_stage))
        .route(
            "/internal/v1/stages/by-artifact/{kind}/{artifact_id}",
            get(stage_internal::find_stage_by_artifact),
        )
        .route(
            "/internal/v1/stages/{id}/claim",
            post(stage_internal::claim_stage),
        )
        .route(
            "/internal/v1/stages/{id}/heartbeat",
            post(stage_internal::heartbeat_stage),
        )
        .route(
            "/internal/v1/stages/{id}/computed",
            post(stage_internal::computed_stage),
        )
        .route(
            "/internal/v1/stages/{id}/failed",
            post(stage_internal::failed_stage),
        )
        .route(
            "/internal/v1/stage-artifacts/{id}/references",
            post(stage_internal::add_stage_artifact_reference),
        )
        .route(
            "/internal/v1/stage-artifacts/{id}/references/release",
            post(stage_internal::release_stage_artifact_reference),
        )
        .merge(research::routes())
        .route(
            "/research/runs/{id}/comparison.pdf",
            get(documents::get_comparison_pdf),
        )
        .merge(governance::routes())
        .merge(models::routes())
}

/// Build the service router.
///
/// The gateway forwards the client path unchanged, so the same routes answer at
/// the root and under `/api/v1`. `/internal/v1` is service-to-service only.
pub fn router(state: Arc<EvidenceState>) -> Router {
    Router::new()
        .merge(routes())
        .nest("/api/v1", routes())
        .with_state(state)
}

async fn health(State(state): State<Arc<EvidenceState>>) -> Json<HealthReport> {
    let digest = state.version.image_digest.clone();
    Json(state.health.report(digest).await)
}

async fn ready(State(state): State<Arc<EvidenceState>>) -> (StatusCode, Json<HealthReport>) {
    let digest = state.version.image_digest.clone();
    let (ready, report) = state.health.readiness(digest).await;
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(report))
}

async fn version(State(state): State<Arc<EvidenceState>>) -> Json<VersionInfo> {
    Json(state.version.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_pack_keeps_its_code() {
        let (status, Json(envelope)) =
            data_failure(quantrule_runtime::client::ClientError::Status {
                service: quantrule_runtime::client::Service::Data,
                status: 404,
                message: "pack.not_found: pack sha256:0000 is unknown".to_owned(),
            });
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(envelope.error.code, ErrorCode::PackNotFound);
    }
}
