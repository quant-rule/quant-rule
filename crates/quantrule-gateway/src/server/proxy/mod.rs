//! The upstream proxy families.
//!
//! One module per upstream owns its path allowlist, handler, and forwarder.
//! The shared transfer deadline and forwarder live here; a family module may
//! not build its own.

pub(super) mod data;
pub(super) mod events;
pub(super) mod evidence;
pub(super) mod model;
pub(super) mod simulation;

pub(crate) use data::proxy_data;
pub(crate) use events::proxy_events;
pub(crate) use evidence::proxy_evidence;
pub(crate) use model::proxy_model;
pub(crate) use simulation::proxy_simulation;

use std::time::Duration;

use axum::extract::Request;
use axum::http::Method;
use axum::response::Response;
use quantrule_runtime::client::{ClientError, HttpServiceClient, REQUEST_TIMEOUT, Service};

/// A streaming upload/download, a model compute, or a signal create gets a
/// transfer deadline.
pub(crate) const LONG_REQUEST_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// The deadline for one proxied request.
///
/// A candle download, an artifact download, a dataset upload, a model compute,
/// a signal create, or a signal-byte download can outlive the default read
/// deadline; every other call keeps it.
pub(crate) fn proxy_deadline(method: &Method, path: &str) -> Duration {
    let path = normalize_api_path(path);
    let long = (method == Method::POST
        && matches!(
            path,
            "/catalog/datasets" | "/catalog/datasets/tolerant" | "/model/compute" | "/signals"
        ))
        || (method == Method::GET
            && (path.starts_with("/datasets/")
                || path.contains("/artifacts/")
                || (path.starts_with("/signals/") && path.ends_with("/bytes"))));
    if long {
        LONG_REQUEST_TIMEOUT
    } else {
        REQUEST_TIMEOUT
    }
}

/// Strip the documented client base before matching a route.
///
/// The data and model proxies forward the original URI, which carries
/// `/api/v1`; the root-form routes remain valid for probes and same-origin
/// callers. Both bases must choose the same deadline.
fn normalize_api_path(path: &str) -> &str {
    path.strip_prefix("/api/v1")
        .filter(|rest: &&str| rest.is_empty() || rest.starts_with('/'))
        .unwrap_or(path)
}

/// Forward one proxied request under the deadline its route needs.
pub(super) async fn forward_upstream(
    upstream: &HttpServiceClient,
    service: Service,
    request: Request<axum::body::Body>,
) -> Result<Response, ClientError> {
    let deadline = proxy_deadline(request.method(), request.uri().path());
    upstream
        .forward_with_deadline(service, request, deadline)
        .await
}
