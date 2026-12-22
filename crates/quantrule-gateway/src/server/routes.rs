//! The gateway route table.
//!
//! This is the only module that names a public path. A route names the handler
//! that owns its upstream family; the handler and its allowlist live in that
//! family's proxy module.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Uri, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{any, delete, get, post};

use super::AppState;
use super::probe::{health, ready, version};
use super::proxy::{proxy_data, proxy_events, proxy_evidence, proxy_model, proxy_simulation};
use crate::auth::routes::{
    account, auth_status, create_token, current_session, list_sessions, list_tokens, logout,
    request_login, revoke_session, revoke_token, update_account, verify_login,
};
use crate::document_email::{
    preview_research_comparison_email, preview_simulation_review_email,
    send_research_comparison_email, send_simulation_review_email,
};
use crate::profile::{create_profile, list_profiles};
use crate::report_email::{preview_report_email, send_report_email};

/// The API routes, before state and the body limit are attached.
fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/version", get(version))
        .route("/auth/status", get(auth_status))
        .route("/auth/request", post(request_login))
        .route("/auth/verify", post(verify_login))
        .route("/auth/session", get(current_session))
        .route("/auth/logout", post(logout))
        .route("/auth/sessions", get(list_sessions))
        .route("/auth/sessions/{id}", delete(revoke_session))
        .route("/auth/tokens", get(list_tokens).post(create_token))
        .route("/auth/tokens/{id}", delete(revoke_token))
        .route("/account", get(account).patch(update_account))
        .route("/profiles", get(list_profiles).post(create_profile))
        .route("/runs", any(proxy_evidence))
        .route("/runs/{id}", any(proxy_evidence))
        .route("/runs/{id}/annotations", any(proxy_evidence))
        .route("/runs/{id}/archive", any(proxy_evidence))
        .route("/runs/{id}/cancel", any(proxy_evidence))
        .route("/runs/{id}/digest", any(proxy_evidence))
        .route("/runs/{id}/report", any(proxy_evidence))
        .route("/runs/{id}/report.pdf", any(proxy_evidence))
        .route("/runs/{id}/analysis", any(proxy_evidence))
        .route("/runs/{id}/charts", any(proxy_evidence))
        .route("/runs/{id}/charts/{chart}", any(proxy_evidence))
        .route("/runs/{id}/charts.zip", any(proxy_evidence))
        .route("/runs/{id}/email/preview", get(preview_report_email))
        .route("/runs/{id}/email", post(send_report_email))
        .route(
            "/research/runs/{id}/email/preview",
            get(preview_research_comparison_email),
        )
        .route(
            "/research/runs/{id}/email",
            post(send_research_comparison_email),
        )
        .route(
            "/simulation/runs/{id}/email/preview",
            get(preview_simulation_review_email),
        )
        .route(
            "/simulation/runs/{id}/email",
            post(send_simulation_review_email),
        )
        .route("/runs/{id}/trades", any(proxy_evidence))
        .route("/runs/{id}/equity", any(proxy_evidence))
        .route("/runs/{id}/compare", any(proxy_evidence))
        .route("/runs/{id}/lineage", any(proxy_evidence))
        .route("/runs/{id}/artifacts/{*name}", any(proxy_evidence))
        .route("/hypotheses", any(proxy_evidence))
        .route("/hypotheses/{*rest}", any(proxy_evidence))
        .route("/overview", any(proxy_evidence))
        .route("/programme", any(proxy_evidence))
        .route("/models", any(proxy_evidence))
        .route("/models/{*rest}", any(proxy_evidence))
        .route("/research", any(proxy_evidence))
        .route("/research/{*rest}", any(proxy_evidence))
        .route("/operations", any(proxy_evidence))
        .route("/operations/{*rest}", any(proxy_evidence))
        .route("/stages", any(proxy_evidence))
        .route("/stages/{*rest}", any(proxy_evidence))
        .route("/catalog", any(proxy_data))
        .route("/catalog/{*rest}", any(proxy_data))
        .route("/datasets/{*rest}", any(proxy_data))
        .route(
            "/signals",
            post(crate::signal_proxy::proxy_signal_create).get(proxy_data),
        )
        .route("/signals/{id}", get(proxy_data))
        .route("/signals/{id}/bytes", get(proxy_data))
        .route("/inspect/events", get(proxy_events))
        .route("/inspect/{*rest}", any(proxy_data))
        .route("/model", any(proxy_model))
        .route("/model/{*rest}", any(proxy_model))
        .route("/simulation", any(proxy_simulation))
        .route("/simulation/{*rest}", any(proxy_simulation))
}

/// Build the router.
///
/// The client speaks `/api/v1`, the base in the contract. The same routes answer
/// at the root so a probe and a same-origin operator keep working without the
/// prefix. The API routes carry the bearer seam; the fallback does not, so the
/// static client stays reachable when a token is configured.
pub fn router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .merge(routes())
        .nest("/api/v1", routes())
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            crate::auth::middleware::authorize,
        ))
        // The contract gate wraps authentication: a stale or header-less client
        // is refused with its contract mismatch before a credential is read.
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            crate::contract_gate::enforce,
        ))
        // An authenticated response can carry an account, a profile scope, or a
        // run payload. A shared cache must never replay one to another reader.
        .layer(middleware::from_fn(no_store));
    let router = Router::new()
        .merge(api)
        .fallback(static_client)
        .with_state(Arc::clone(&state))
        .layer(middleware::from_fn(security_headers));
    quantrule_runtime::observability::instrument(
        router,
        state.metrics.clone(),
        state.request_ids.clone(),
    )
}

/// Refuse framing and sniffing on every gateway response.
///
/// The supported local stack serves the browser directly, so the gateway
/// cannot rely on an ingress to add these headers.
async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    response.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("frame-ancestors 'none'"),
    );
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

/// Mark every API response as non-cacheable.
async fn no_store(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Serve the built client, or the SPA entry point, for a non-API path.
async fn static_client(
    State(state): State<Arc<AppState>>,
    method: axum::http::Method,
    uri: Uri,
) -> Response {
    let sign_in = uri.path() == "/auth" || uri.path().starts_with("/auth/");
    let mut response = crate::static_files::serve(&state, &uri, &method).await;
    if sign_in {
        // The fragment carries the one-time link token. A referrer would leak
        // it to any resource the sign-in page loads.
        response.headers_mut().insert(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        );
    }
    response
}
