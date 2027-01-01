//! The model-service proxy.
//!
//! The same boundary as the data proxy: validate the profile, replace any
//! client-supplied value with the validated one, filter the headers, stream the
//! body, and pass the status, content type, ETag, and error envelope through. An
//! unreachable service is `503 service.unavailable` with no local fallback.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::response::Response;

use super::{ProxyTarget, preserve_original_request, respond_family};
use crate::server::AppState;

/// Forward a model request to `qr-model`.
pub(crate) async fn proxy_model(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    respond_family(
        &state,
        request,
        ProxyTarget::Model,
        Some(model_path_allowed),
        preserve_original_request,
    )
    .await
}

/// A path the model proxy owns. `/internal/v1` is never in this set.
fn model_path_allowed(path: &str) -> bool {
    const PREFIXES: [&str; 1] = ["/model"];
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
    use super::model_path_allowed;

    #[test]
    fn empty_and_dot_segments_are_refused() {
        assert!(model_path_allowed("/model/compute"));
        assert!(!model_path_allowed("/model//compute"));
        assert!(!model_path_allowed("/model/./compute"));
        assert!(!model_path_allowed("/model/../compute"));
    }
}
