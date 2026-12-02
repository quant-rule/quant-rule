//! The evidence-service proxy.
//!
//! The same boundary as the data and model proxies: validate the profile,
//! replace any client-supplied value with the validated one, filter the
//! headers, stream the body, and pass the status, content type, ETag, and error
//! envelope through. An unreachable service is `503 service.unavailable` with no
//! local fallback. The gateway writes no run row.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use quantrule_api::{ErrorCode, ErrorEnvelope};
use quantrule_runtime::client::Service;

use super::super::http::artifact_name;
use super::forward_upstream;
use crate::server::{
    ApiFailure, AppState, failure, proxy_request_headers, proxy_response, request_profile,
};

/// Forward a run or hypothesis request to `qr-evidence`.
pub(crate) async fn proxy_evidence(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    match forward_evidence(&state, request).await {
        Ok(response) => response,
        Err(failure) => failure.into_response(),
    }
}

async fn forward_evidence(
    state: &AppState,
    request: Request<axum::body::Body>,
) -> Result<Response, ApiFailure> {
    let profile = {
        let headers = request.headers();
        request_profile(state, headers).await?
    };
    let Some(upstream) = state.evidence_upstream.as_ref() else {
        return Err(failure(
            ErrorCode::ServiceUnavailable,
            "the evidence service is not configured",
        ));
    };
    if !evidence_path_allowed(request.uri().path()) {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorEnvelope::of(
                ErrorCode::Internal,
                "the path is not an evidence route",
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
    let response = forward_upstream(upstream.as_ref(), Service::Evidence, forwarded)
        .await
        .map_err(|error| {
            failure(
                ErrorCode::ServiceUnavailable,
                format!("the evidence service is unavailable: {error}"),
            )
        })?;
    Ok(proxy_response(response))
}

/// A path the evidence proxy owns. `/internal/v1` is never in this set.
///
/// An artifact name is a relative path: nested names such as
/// `execution/fills.csv` are served, while an absolute path, an empty segment,
/// a `.` or `..` segment, a backslash, or an encoded separator or parent path
/// is refused before it reaches evidence.
fn evidence_path_allowed(path: &str) -> bool {
    const PREFIXES: [&str; 7] = [
        "/overview",
        "/programme",
        "/runs",
        "/stages",
        "/hypotheses",
        "/research",
        "/operations",
    ];
    let lowered = path.to_ascii_lowercase();
    if lowered.contains("%2e") || lowered.contains("%2f") || lowered.contains("%5c") {
        return false;
    }
    let allowed = PREFIXES.iter().any(|prefix| {
        path.strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }) && !path
        .trim_start_matches('/')
        .split('/')
        .any(|segment| segment.is_empty() || segment == ".." || segment == ".");
    allowed
        && artifact_name(path).is_none_or(|name| {
            !name.is_empty()
                && !name.starts_with('/')
                && !name.contains('\\')
                && name
                    .split('/')
                    .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
        })
}
