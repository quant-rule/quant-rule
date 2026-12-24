//! The model event-inspection proxy.
//!
//! The public path is `/inspect/events`, but inspection computes a model, and
//! the data service never computes one. The gateway validates the profile,
//! keeps the query, and sends the request to the model service's internal
//! event-batch route. The client cannot choose another internal path: the
//! gateway builds it here.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{Method, header};
use axum::response::Response;
use quantrule_api::{ErrorCode, ProfileId};

use super::super::http::proxy_request_headers;
use super::{ProxyTarget, respond_family};
use crate::server::{ApiFailure, AppState, failure};

/// Forward an event inspection to `qr-model`.
pub(crate) async fn proxy_events(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    respond_family(&state, request, ProxyTarget::Model, None, prepare_events).await
}

fn prepare_events(
    request: Request<axum::body::Body>,
    profile: &ProfileId,
) -> Result<Request<axum::body::Body>, ApiFailure> {
    let query = request
        .uri()
        .query()
        .map(|query| format!("?{query}"))
        .unwrap_or_default();
    let headers = proxy_request_headers(request.headers(), profile);
    let mut forwarded = Request::builder()
        .method(Method::GET)
        .uri(format!("/internal/v1/events{query}"))
        .body(axum::body::Body::empty())
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    *forwarded.headers_mut() = headers;
    // The synthesized body is empty regardless of what the client sent. Strip
    // every framing header so the upstream cannot wait for a body the gateway
    // discarded.
    forwarded.headers_mut().remove(header::CONTENT_LENGTH);
    forwarded.headers_mut().remove(header::TRANSFER_ENCODING);
    Ok(forwarded)
}
