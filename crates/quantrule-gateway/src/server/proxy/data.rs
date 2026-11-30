//! The data-service proxy.
//!
//! The gateway validates the profile, replaces any client-supplied profile
//! value with the validated one, filters the request headers to the allowlist,
//! and streams the body. The status, content type, ETag, and error envelope are
//! passed through unchanged. An unreachable service is `503 service.unavailable`
//! with no local fallback.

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

/// Forward a data request to `qr-data`.
pub(crate) async fn proxy_data(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    match forward_data(&state, request).await {
        Ok(response) => response,
        Err(failure) => failure.into_response(),
    }
}

async fn forward_data(
    state: &AppState,
    request: Request<axum::body::Body>,
) -> Result<Response, ApiFailure> {
    let profile = {
        let headers = request.headers();
        request_profile(state, headers).await?
    };
    let Some(upstream) = state.upstream.as_ref() else {
        return Err(failure(
            ErrorCode::ServiceUnavailable,
            "the data service is not configured",
        ));
    };
    if !data_path_allowed(request.uri().path()) {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorEnvelope::of(
                ErrorCode::Internal,
                "the path is not a data route",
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
    let response = forward_upstream(upstream.as_ref(), Service::Data, forwarded)
        .await
        .map_err(|error| {
            failure(
                ErrorCode::ServiceUnavailable,
                format!("the data service is unavailable: {error}"),
            )
        })?;
    Ok(proxy_response(response))
}

/// A path the data proxy owns. `/internal/v1` is never in this set.
fn data_path_allowed(path: &str) -> bool {
    const PREFIXES: [&str; 4] = ["/catalog", "/datasets", "/inspect", "/signals"];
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
