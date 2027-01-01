//! The upstream proxy families.
//!
//! One module per upstream owns its path allowlist and handler. The shared
//! profile validation, upstream lookup, header filtering, transfer deadline,
//! and error mapping live here; a family module may not rebuild them.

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

use std::sync::Arc;
use std::time::Duration;

use axum::extract::Request;
use axum::http::Method;
use axum::response::{IntoResponse, Response};
use quantrule_api::{ErrorCode, ProfileId};
use quantrule_runtime::client::{ClientError, HttpServiceClient, REQUEST_TIMEOUT, Service};

use crate::server::{
    ApiFailure, AppState, failure, proxy_request_headers, proxy_response, request_profile,
    request_user,
};

/// The upstream a proxy family forwards to.
#[derive(Debug, Clone, Copy)]
pub(super) enum ProxyTarget {
    /// The data service.
    Data,
    /// The model service.
    Model,
    /// The evidence service.
    Evidence,
    /// The simulation service.
    Simulation,
}

impl ProxyTarget {
    fn service(self) -> Service {
        match self {
            Self::Data => Service::Data,
            Self::Model => Service::Model,
            Self::Evidence => Service::Evidence,
            Self::Simulation => Service::Simulation,
        }
    }

    fn upstream(self, state: &AppState) -> Option<&Arc<HttpServiceClient>> {
        match self {
            Self::Data => state.upstream.as_ref(),
            Self::Model => state.model_upstream.as_ref(),
            Self::Evidence => state.evidence_upstream.as_ref(),
            Self::Simulation => state.simulation_upstream.as_ref(),
        }
    }

    fn not_configured(self) -> &'static str {
        match self {
            Self::Data => "the data service is not configured",
            Self::Model => "the model service is not configured",
            Self::Evidence => "the evidence service is not configured",
            Self::Simulation => "the simulation service is not configured",
        }
    }

    fn not_route(self) -> &'static str {
        match self {
            Self::Data => "the path is not a data route",
            Self::Model => "the path is not a model route",
            Self::Evidence => "the path is not an evidence route",
            Self::Simulation => "the path is not a simulation route",
        }
    }
}

/// A streaming upload/download, a model compute, a derived document, or a
/// signal create gets a transfer deadline.
pub(crate) const LONG_REQUEST_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// The deadline for one proxied request.
///
/// A candle download, an artifact download, a dataset/config/pack upload, a
/// model compute or event inspection, a derived analysis/chart/document read,
/// a signal create, or a signal-byte download can outlive the default read
/// deadline; every other call keeps it.
pub(crate) fn proxy_deadline(method: &Method, path: &str) -> Duration {
    let path = normalize_api_path(path);
    let long = (method == Method::POST
        && matches!(
            path,
            "/catalog/datasets"
                | "/catalog/datasets/tolerant"
                | "/catalog/configs"
                | "/catalog/packs"
                | "/model/compute"
                | "/signals"
        ))
        || (method == Method::GET
            && (path.starts_with("/datasets/")
                || path.contains("/artifacts/")
                || path == "/inspect/events"
                || path == "/model/elpm/report"
                || (path.starts_with("/runs/")
                    && (path.ends_with("/analysis")
                        || path.ends_with("/charts")
                        || path.ends_with("/charts.zip")
                        || path.contains("/charts/")))
                || (path.starts_with("/signals/") && path.ends_with("/bytes"))
                || path.ends_with("/report.pdf")
                || path.ends_with("/comparison.pdf")
                || path.ends_with("/review.pdf")));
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

/// Whether every path segment is non-empty and neither `.` nor `..`.
pub(super) fn clean_path_segments(path: &str) -> bool {
    !path
        .trim_start_matches('/')
        .split('/')
        .any(|segment| segment.is_empty() || segment == ".." || segment == ".")
}

/// Forward one proxied request under the deadline its route needs.
///
/// The deadline is chosen from the public route before a handler rewrites the
/// path for an internal upstream; `/inspect/events` becomes
/// `/internal/v1/events` and must keep the compute deadline.
pub(super) async fn forward_upstream(
    upstream: &HttpServiceClient,
    service: Service,
    request: Request<axum::body::Body>,
    deadline: Duration,
) -> Result<Response, ClientError> {
    upstream
        .forward_with_deadline(service, request, deadline)
        .await
}

/// Validate the profile, resolve the target upstream, apply the path allowlist,
/// prepare the forwarded request, and return the upstream response.
async fn forward_family(
    state: &AppState,
    request: Request<axum::body::Body>,
    target: ProxyTarget,
    allow: Option<fn(&str) -> bool>,
    prepare: impl FnOnce(
        Request<axum::body::Body>,
        &ProfileId,
    ) -> Result<Request<axum::body::Body>, ApiFailure>,
) -> Result<Response, ApiFailure> {
    let profile = {
        let user = request_user(&request);
        let headers = request.headers();
        request_profile(state, headers, user.as_ref()).await?
    };
    let Some(upstream) = target.upstream(state) else {
        return Err(failure(
            ErrorCode::ServiceUnavailable,
            target.not_configured(),
        ));
    };
    if let Some(allow) = allow
        && !allow(request.uri().path())
    {
        return Err(failure(ErrorCode::RouteNotFound, target.not_route()));
    }
    let deadline = proxy_deadline(request.method(), request.uri().path());
    let forwarded = prepare(request, &profile)?;
    let response = forward_upstream(upstream.as_ref(), target.service(), forwarded, deadline)
        .await
        .map_err(|error| failure(ErrorCode::ServiceUnavailable, error.public_message()))?;
    Ok(proxy_response(response))
}

/// Restore the original public URI and replace the forwarded headers.
pub(super) fn preserve_original_request(
    request: Request<axum::body::Body>,
    profile: &ProfileId,
) -> Result<Request<axum::body::Body>, ApiFailure> {
    let original = request
        .extensions()
        .get::<axum::extract::OriginalUri>()
        .map(|original| original.0.clone());
    let (parts, body) = request.into_parts();
    let mut forwarded = Request::from_parts(parts, body);
    if let Some(original) = original {
        *forwarded.uri_mut() = original;
    }
    let headers = proxy_request_headers(forwarded.headers(), profile);
    *forwarded.headers_mut() = headers;
    Ok(forwarded)
}

/// Run one proxy handler and convert its error envelope into a response.
pub(super) async fn respond_family(
    state: &AppState,
    request: Request<axum::body::Body>,
    target: ProxyTarget,
    allow: Option<fn(&str) -> bool>,
    prepare: impl FnOnce(
        Request<axum::body::Body>,
        &ProfileId,
    ) -> Result<Request<axum::body::Body>, ApiFailure>,
) -> Response {
    match forward_family(state, request, target, allow, prepare).await {
        Ok(response) => response,
        Err(error) => error.into_response(),
    }
}
