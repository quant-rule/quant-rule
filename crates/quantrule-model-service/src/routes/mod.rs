//! The model service's HTTP surface.
//!
//! The public routes are the model compute and ELPM report the gateway proxies;
//! the internal routes are the content-addressed bundle and event inspection
//! surfaces service-to-service callers consume. The service trusts the profile
//! header the gateway validates and injects: it owns no profile store and never
//! reads a run schema.
//!
//! One submodule owns each endpoint family; this module owns the route table
//! and the shared health/version surface. The public response is unchanged from
//! the coupled gateway route: the same request deserialization, the same data
//! reads through [`DataClient`], the same compute, and the same [`ModelObject`]
//! bytes.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Json, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use quantrule_api::{HealthReport, VersionInfo};

use self::bundle::compute_bundle;
use self::compute::compute_model;
use self::elpm::elpm_report;
use self::events::event_batch;
use crate::state::ModelState;

pub(super) fn admit_compute(
    state: &ModelState,
) -> Result<tokio::sync::OwnedSemaphorePermit, quantrule_runtime::http::ApiFailure> {
    state.compute_gate.clone().try_acquire_owned().map_err(|_| {
        quantrule_runtime::http::failure(
            quantrule_api::ErrorCode::ServiceUnavailable,
            "the model compute capacity is busy; retry later",
        )
    })
}

mod bundle;
mod compute;
mod elpm;
mod events;
mod inputs;
#[cfg(test)]
mod tests;

/// The routes before state is attached.
fn routes() -> Router<Arc<ModelState>> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/version", get(version))
        .route("/model/compute", post(compute_model))
        .route("/model/elpm/report", get(elpm_report))
        .route("/internal/v1/events", get(event_batch))
        .route("/internal/v1/model/bundle", post(compute_bundle))
}

/// Build the service router.
///
/// The gateway forwards the client path unchanged, so the public route answers at
/// the root and under `/api/v1`. `/internal/v1` is service-to-service only and is
/// never proxied by the gateway.
pub fn router(state: Arc<ModelState>) -> Router {
    Router::new()
        .merge(routes())
        .nest("/api/v1", routes())
        .with_state(state)
}

async fn health(State(state): State<Arc<ModelState>>) -> Json<HealthReport> {
    let digest = state.version.image_digest.clone();
    Json(state.health.report(digest).await)
}

async fn ready(State(state): State<Arc<ModelState>>) -> (StatusCode, Json<HealthReport>) {
    let digest = state.version.image_digest.clone();
    let (ready, report) = state.health.readiness(digest).await;
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(report))
}

async fn version(State(state): State<Arc<ModelState>>) -> Json<VersionInfo> {
    Json(state.version.clone())
}
