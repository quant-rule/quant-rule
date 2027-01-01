//! The data-service proxy.
//!
//! The gateway validates the profile, replaces any client-supplied profile
//! value with the validated one, filters the request headers to the allowlist,
//! and streams the body. The status, content type, ETag, and error envelope are
//! passed through unchanged. An unreachable service is `503 service.unavailable`
//! with no local fallback.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::response::Response;

use super::{ProxyTarget, preserve_original_request, respond_family};
use crate::server::AppState;

/// Forward a data request to `qr-data`.
pub(crate) async fn proxy_data(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    respond_family(
        &state,
        request,
        ProxyTarget::Data,
        Some(data_path_allowed),
        preserve_original_request,
    )
    .await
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
    }) && super::clean_path_segments(path)
}

#[cfg(test)]
mod tests {
    use super::data_path_allowed;

    #[test]
    fn empty_and_dot_segments_are_refused() {
        assert!(data_path_allowed("/catalog/configs"));
        assert!(data_path_allowed("/datasets/sha256:abc/candles"));
        assert!(!data_path_allowed("/catalog//configs"));
        assert!(!data_path_allowed("/catalog/./configs"));
        assert!(!data_path_allowed("/catalog/../configs"));
        assert!(!data_path_allowed("/catalog/configs/"));
    }
}
