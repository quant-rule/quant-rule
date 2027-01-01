//! The gateway health surface.
//!
//! `/health` is the local liveness probe. `/ready` is the dependency authority:
//! it aggregates the local checks and every configured upstream's `/ready`, and
//! returns `503` when a required service is down, draining, or unreachable.

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use quantrule_api::{HealthReport, ServiceHealth, ServiceState, VersionInfo};
use quantrule_runtime::client::{HttpServiceClient, Service};

use super::AppState;

/// How long one coalesced readiness answer is reused for an unauthenticated
/// burst before the gateway probes the upstreams again.
const READINESS_CACHE_TTL: Duration = Duration::from_secs(1);

pub(super) async fn health(State(state): State<Arc<AppState>>) -> Json<HealthReport> {
    let digest = state.version.image_digest.clone();
    Json(state.health.report(digest).await)
}

/// The readiness probe: local checks plus every configured upstream's `/ready`.
///
/// `/health` is the local liveness probe; `/ready` is the dependency authority
/// and returns `503` when a required service is down, draining or unreachable.
/// A drain answers immediately without probing an upstream. The expensive
/// fan-out is coalesced and cached briefly so an unauthenticated burst cannot
/// multiply upstream probes.
pub(super) async fn ready(State(state): State<Arc<AppState>>) -> (StatusCode, Json<HealthReport>) {
    let digest = state.version.image_digest.clone();
    if state.health.is_draining() {
        let (_, report) = state.health.readiness(digest).await;
        return (StatusCode::SERVICE_UNAVAILABLE, Json(report));
    }
    let mut cached = state.readiness.lock().await;
    if let Some((computed_at, status, report)) = cached.as_ref()
        && computed_at.elapsed() < READINESS_CACHE_TTL
    {
        return (*status, Json(report.clone()));
    }
    let (status, report) = compute_ready(&state, digest).await;
    *cached = Some((Instant::now(), status, report.clone()));
    (status, Json(report))
}

async fn compute_ready(
    state: &AppState,
    digest: Option<quantrule_api::Digest>,
) -> (StatusCode, HealthReport) {
    let mut report = state.health.report(digest).await;
    for (name, client, service) in [
        ("data", state.upstream.as_ref(), Service::Data),
        ("model", state.model_upstream.as_ref(), Service::Model),
        (
            "evidence",
            state.evidence_upstream.as_ref(),
            Service::Evidence,
        ),
        (
            "simulation",
            state.simulation_upstream.as_ref(),
            Service::Simulation,
        ),
    ] {
        let probe = probe(name, client, service).await;
        report.queue_depth += probe.0;
        report.workers += probe.1;
        report.services.push(probe.2);
    }
    // The seventh service is optional in v2. A missing URL means the profile
    // does not deploy it, not that readiness is down.
    if let Some(client) = state.strategy_upstream.as_ref() {
        let probe = probe("strategy", Some(client), Service::Strategy).await;
        report.queue_depth += probe.0;
        report.workers += probe.1;
        report.services.push(probe.2);
    }
    // The backtest worker publishes its readiness on the internal listener.
    // Include its workers and run-queue depth whenever the URL is configured.
    if let Some(client) = state.backtest_upstream.as_ref() {
        let probe = probe("backtest", Some(client), Service::Backtest).await;
        report.queue_depth += probe.0;
        report.workers += probe.1;
        report.services.push(probe.2);
    }
    // Accounts mode cannot complete a sign-in without a mail transport. The
    // configured transport is reported as a dependency so an operator sees a
    // missing mailer on the same readiness surface as the services.
    if let Some(auth) = state.auth.as_ref() {
        report.services.push(ServiceHealth {
            name: "mail".to_owned(),
            state: if auth.mailer.is_some() {
                ServiceState::Healthy
            } else {
                ServiceState::Down
            },
            detail: auth
                .mailer
                .is_none()
                .then(|| "no mail transport is configured".to_owned()),
        });
    }
    report.state = HealthReport::aggregate(report.services.clone());
    for service in &report.services {
        state
            .metrics
            .set_dependency(service.name.clone(), service.state.is_available());
    }
    let status = if report.state == ServiceState::Down {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::OK
    };
    (status, report)
}

/// Probe one upstream's `/ready` and return its queue depth, worker count and
/// health entry. A draining service answers `503` and is down for routing.
async fn probe(
    name: &str,
    client: Option<&Arc<HttpServiceClient>>,
    service: Service,
) -> (u64, u64, ServiceHealth) {
    match client {
        Some(client) => match client.ready(service).await {
            Ok((status, remote)) if remote.service == name => {
                let down = status == StatusCode::SERVICE_UNAVAILABLE.as_u16()
                    || remote.state == ServiceState::Down;
                let detail = if down {
                    remote
                        .services
                        .iter()
                        .find_map(|entry| entry.detail.clone())
                        .or_else(|| Some("the service is not ready".to_owned()))
                } else {
                    None
                };
                (
                    remote.queue_depth,
                    remote.workers,
                    ServiceHealth {
                        name: name.to_owned(),
                        state: if down {
                            ServiceState::Down
                        } else {
                            remote.state
                        },
                        detail,
                    },
                )
            }
            Ok((_, remote)) => (
                0,
                0,
                ServiceHealth {
                    name: name.to_owned(),
                    state: ServiceState::Down,
                    detail: Some(format!(
                        "the service that answered identifies itself as {:?}",
                        remote.service
                    )),
                },
            ),
            Err(error) => (
                0,
                0,
                ServiceHealth {
                    name: name.to_owned(),
                    state: ServiceState::Down,
                    detail: Some(error.public_message()),
                },
            ),
        },
        None => (
            0,
            0,
            ServiceHealth {
                name: name.to_owned(),
                state: ServiceState::Down,
                detail: Some("not configured".to_owned()),
            },
        ),
    }
}

pub(super) async fn version(State(state): State<Arc<AppState>>) -> Json<VersionInfo> {
    Json(state.version.clone())
}
