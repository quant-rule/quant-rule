//! The evidence-service proxy.
//!
//! The same boundary as the data and model proxies: validate the profile,
//! replace any client-supplied value with the validated one, filter the
//! headers, stream the body, and pass the status, content type, ETag, and error
//! envelope through. An unreachable service is `503 service.unavailable` with no
//! local fallback. The gateway writes no run row.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::response::Response;

use super::super::http::artifact_name;
use super::{ProxyTarget, preserve_original_request, respond_family};
use crate::server::AppState;

/// Forward a run or hypothesis request to `qr-evidence`.
pub(crate) async fn proxy_evidence(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    respond_family(
        &state,
        request,
        ProxyTarget::Evidence,
        Some(evidence_path_allowed),
        preserve_original_request,
    )
    .await
}

/// A path the evidence proxy owns. `/internal/v1` is never in this set.
///
/// An artifact name is a relative path: nested names such as
/// `execution/fills.csv` are served, while an absolute path, an empty segment,
/// a `.` or `..` segment, a backslash, or an encoded separator or parent path
/// is refused before it reaches evidence.
fn evidence_path_allowed(path: &str) -> bool {
    const PREFIXES: [&str; 8] = [
        "/overview",
        "/programme",
        "/models",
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
