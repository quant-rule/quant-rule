//! The simulation-service proxy.
//!
//! The same boundary as the other proxies: validate the profile, replace any
//! client-supplied value with the validated one, filter the headers, stream the
//! body, and pass the status, content type, ETag, and error envelope through. An
//! unreachable service is `503 service.unavailable` with no local fallback. The
//! gateway keeps no simulation store and writes no simulation row.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use quantrule_api::{ErrorCode, ErrorEnvelope};
use quantrule_runtime::client::Service;

use super::forward_upstream;
use crate::server::{
    ApiFailure, AppState, failure, proxy_request_headers, proxy_response, request_profile,
};

/// Forward a simulation request to `qr-simulation`.
pub(crate) async fn proxy_simulation(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    match forward_simulation(&state, request).await {
        Ok(response) => response,
        Err(failure) => failure.into_response(),
    }
}

async fn forward_simulation(
    state: &AppState,
    request: Request<axum::body::Body>,
) -> Result<Response, ApiFailure> {
    let profile = {
        let headers = request.headers();
        request_profile(state, headers).await?
    };
    let Some(upstream) = state.simulation_upstream.as_ref() else {
        return Err(failure(
            ErrorCode::ServiceUnavailable,
            "the simulation service is not configured",
        ));
    };
    if !simulation_path_allowed(request.uri().path()) {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorEnvelope::of(
                ErrorCode::Internal,
                "the path is not a simulation route",
            )),
        ));
    }

    let original = request
        .extensions()
        .get::<axum::extract::OriginalUri>()
        .map(|original| original.0.clone());
    let (parts, body) = request.into_parts();
    let mut forwarded = Request::from_parts(parts, body);
    if let Some(original) = original {
        *forwarded.uri_mut() = original;
    }
    let headers = proxy_request_headers(forwarded.headers(), &profile);
    *forwarded.headers_mut() = headers;
    let response = forward_upstream(upstream.as_ref(), Service::Simulation, forwarded)
        .await
        .map_err(|error| {
            failure(
                ErrorCode::ServiceUnavailable,
                format!("the simulation service is unavailable: {error}"),
            )
        })?;
    Ok(proxy_response(response))
}

/// A path the simulation proxy owns. `/internal/v1` is never in this set.
fn simulation_path_allowed(path: &str) -> bool {
    const PREFIXES: [&str; 1] = ["/simulation"];
    let lowered = path.to_ascii_lowercase();
    if lowered.contains("%2e") || lowered.contains("%2f") || lowered.contains("%5c") {
        return false;
    }
    PREFIXES.iter().any(|prefix| {
        path.strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }) && !path
        .split('/')
        .any(|segment| segment == ".." || segment == ".")
}
