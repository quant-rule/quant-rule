//! The gateway route table.
//!
//! This is the only module that names a public path. A route names the handler
//! that owns its upstream family; the handler and its allowlist live in that
//! family's proxy module.

use std::net::IpAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::uri::Authority;
use axum::http::{HeaderValue, Method, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, delete, get, post};

use quantrule_api::ErrorCode;

use super::probe::{health, ready, version};
use super::proxy::{proxy_data, proxy_events, proxy_evidence, proxy_model, proxy_simulation};
use super::{AppState, failure};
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
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            host_origin_gate,
        ))
        .layer(middleware::from_fn_with_state(
            Arc::clone(&state),
            admission_gate,
        ))
        .layer(middleware::from_fn(security_headers));
    quantrule_runtime::observability::instrument(
        router,
        state.metrics.clone(),
        state.request_ids.clone(),
    )
}

/// Bound concurrent in-flight requests so a stalled client cannot consume
/// unbounded task and connection capacity. The permit is held for the whole
/// request and released when the response future completes.
async fn admission_gate(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Response {
    let Ok(permit) = Arc::clone(&state.inflight).try_acquire_owned() else {
        return failure(
            ErrorCode::ServiceUnavailable,
            "too many concurrent requests; retry shortly",
        )
        .into_response();
    };
    let response = next.run(request).await;
    drop(permit);
    response
}

/// Refuse a request whose Host is not served by this gateway and a browser
/// mutation whose Origin disagrees with its Host.
///
/// This is the DNS-rebinding boundary for the unauthenticated loopback profile
/// and the accounts/token proxies: loopback names, IP literals, the configured
/// public origin, and explicit `QR_ALLOWED_HOSTS` entries are served; an
/// arbitrary attacker hostname is not.
async fn host_origin_gate(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Response {
    let headers = request.headers();
    let public_url = state
        .auth
        .as_ref()
        .and_then(|auth| auth.config.public_url.as_deref());
    let allowed = std::env::var("QR_ALLOWED_HOSTS").unwrap_or_default();
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    if let Some(host) = host
        && !host_header_allowed(host, public_url, &allowed)
    {
        return super::failure(
            quantrule_api::ErrorCode::RouteNotFound,
            "the requested host is not served by this gateway",
        )
        .into_response();
    }
    let mutation = !matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );
    if mutation
        && let Some(origin) = headers
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
        && let Some(host) = host
        && !origin_matches_host(origin, host)
    {
        return super::failure(
            quantrule_api::ErrorCode::AuthInvalid,
            "the request origin does not match the host",
        )
        .into_response();
    }
    next.run(request).await
}

fn host_without_port(host: &str) -> Option<String> {
    let authority: Authority = host.trim().parse().ok()?;
    Some(
        authority
            .host()
            .trim_matches(['[', ']'])
            .to_ascii_lowercase(),
    )
}

fn host_header_allowed(host: &str, public_url: Option<&str>, allowed_hosts: &str) -> bool {
    let Some(host) = host_without_port(host) else {
        return false;
    };
    if host == "localhost" || host.parse::<IpAddr>().is_ok() {
        return true;
    }
    if let Some(public) = public_url
        && let Ok(uri) = public.parse::<Uri>()
        && let Some(authority) = uri.authority()
        && authority
            .host()
            .trim_matches(['[', ']'])
            .eq_ignore_ascii_case(&host)
    {
        return true;
    }
    allowed_hosts
        .split(',')
        .map(|entry| entry.trim().trim_matches(['[', ']']).to_ascii_lowercase())
        .filter(|entry| !entry.is_empty())
        .any(|entry| entry == host)
}

fn origin_matches_host(origin: &str, host: &str) -> bool {
    let Ok(origin_uri) = origin.parse::<Uri>() else {
        return false;
    };
    let Some(origin_authority) = origin_uri.authority() else {
        return false;
    };
    let Ok(request_authority) = host.trim().parse::<Authority>() else {
        return false;
    };
    let origin_host = origin_authority
        .host()
        .trim_matches(['[', ']'])
        .to_ascii_lowercase();
    let request_host = request_authority
        .host()
        .trim_matches(['[', ']'])
        .to_ascii_lowercase();
    if origin_host != request_host {
        return false;
    }
    // Compare ports only when the Origin carries one; default ports are
    // normalized by the browser origin, and an omitted Host port cannot be
    // distinguished from the scheme default here.
    match (origin_authority.port_u16(), request_authority.port_u16()) {
        (Some(left), Some(right)) => left == right,
        (Some(_), None) => false,
        _ => true,
    }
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

#[cfg(test)]
mod tests {
    use super::{host_header_allowed, origin_matches_host};

    #[test]
    fn local_and_ip_literal_hosts_are_allowed_but_rebinding_names_are_not() {
        assert!(host_header_allowed("127.0.0.1:8080", None, ""));
        assert!(host_header_allowed("localhost:8080", None, ""));
        assert!(host_header_allowed("[::1]:8080", None, ""));
        assert!(host_header_allowed("10.0.0.5:8080", None, ""));
        assert!(!host_header_allowed("attacker.example:8080", None, ""));
        assert!(host_header_allowed(
            "quantrule.example",
            Some("https://quantrule.example"),
            ""
        ));
        assert!(host_header_allowed("lan.example", None, "lan.example"));
    }

    #[test]
    fn a_cross_site_origin_does_not_match_the_host() {
        assert!(origin_matches_host(
            "http://localhost:8080",
            "localhost:8080"
        ));
        assert!(!origin_matches_host(
            "https://attacker.example",
            "localhost:8080"
        ));
        assert!(!origin_matches_host(
            "http://localhost:9999",
            "localhost:8080"
        ));
    }
}
