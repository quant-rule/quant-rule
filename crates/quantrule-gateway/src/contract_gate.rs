//! The unavoidable client-contract gate.
//!
//! Every API request except the probe surface must carry the generated client
//! contract hash this gateway speaks. A missing or different hash is refused
//! before the auth seam or any handler runs, so a stale shell or a tab left
//! open across a deployment cannot execute an operation against an incompatible
//! contract.
//!
//! `/health`, `/ready`, and `/version` stay open so probes and the connection
//! screen can report which contract the gateway expects.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use quantrule_api::{CLIENT_CONTRACT_HEADER, ErrorCode};

use crate::server::{AppState, failure};

/// Paths served without a client-contract header: liveness, readiness, and the
/// version report that names the expected hash. Both the `/api/v1` base and
/// the root base are open.
const OPEN_PATHS: [&str; 6] = [
    "/health",
    "/ready",
    "/version",
    "/api/v1/health",
    "/api/v1/ready",
    "/api/v1/version",
];

/// Refuse any non-probe API request whose client contract does not match.
pub(crate) async fn enforce(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Response {
    if OPEN_PATHS.contains(&request.uri().path()) {
        return next.run(request).await;
    }
    let expected = state.version.client_contract.as_str();
    match reported(request.headers()) {
        Some(value) if value == expected => next.run(request).await,
        Some(value) => failure(
            ErrorCode::ClientContractMismatch,
            format!(
                "the client contract {value} does not match the gateway contract {expected}"
            ),
        )
        .into_response(),
        None => failure(
            ErrorCode::ClientContractMismatch,
            format!(
                "{CLIENT_CONTRACT_HEADER} is required; the gateway expects {expected}, the client reported none"
            ),
        )
        .into_response(),
    }
}

fn reported(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(CLIENT_CONTRACT_HEADER)
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::OPEN_PATHS;

    #[test]
    fn only_the_probe_surface_is_open() {
        for path in OPEN_PATHS {
            assert!(OPEN_PATHS.contains(&path));
        }
        assert!(!OPEN_PATHS.contains(&"/profiles"));
        assert!(!OPEN_PATHS.contains(&"/api/v1/profiles"));
        assert!(!OPEN_PATHS.contains(&"/api/v1/runs"));
    }
}
