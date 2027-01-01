//! The simulation-service proxy.
//!
//! The same boundary as the other proxies: validate the profile, replace any
//! client-supplied value with the validated one, filter the headers, stream the
//! body, and pass the status, content type, ETag, and error envelope through. An
//! unreachable service is `503 service.unavailable` with no local fallback. The
//! gateway keeps no simulation store and writes no simulation row.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::response::Response;

use super::{ProxyTarget, preserve_original_request, respond_family};
use crate::server::AppState;

/// Forward a simulation request to `qr-simulation`.
pub(crate) async fn proxy_simulation(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    respond_family(
        &state,
        request,
        ProxyTarget::Simulation,
        Some(simulation_path_allowed),
        preserve_original_request,
    )
    .await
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
    }) && super::clean_path_segments(path)
}

#[cfg(test)]
mod tests {
    use super::simulation_path_allowed;

    #[test]
    fn empty_and_dot_segments_are_refused() {
        assert!(simulation_path_allowed("/simulation/runs/sim-1"));
        assert!(!simulation_path_allowed("/simulation//runs"));
        assert!(!simulation_path_allowed("/simulation/./runs"));
        assert!(!simulation_path_allowed("/simulation/../runs"));
    }
}
