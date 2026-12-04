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
use axum::response::{IntoResponse, Response};
use quantrule_api::ErrorCode;
use quantrule_runtime::client::Service;

use super::forward_upstream;
use crate::server::{
    ApiFailure, AppState, failure, proxy_request_headers, proxy_response, request_profile,
};

/// Forward an event inspection to `qr-model`.
pub(crate) async fn proxy_events(
    State(state): State<Arc<AppState>>,
    request: Request<axum::body::Body>,
) -> Response {
    match forward_events(&state, request).await {
        Ok(response) => response,
        Err(failure) => failure.into_response(),
    }
}

async fn forward_events(
    state: &AppState,
    request: Request<axum::body::Body>,
) -> Result<Response, ApiFailure> {
    let profile = {
        let user = crate::server::request_user(&request);
        let headers = request.headers();
        request_profile(state, headers, user.as_ref()).await?
    };
    let Some(upstream) = state.model_upstream.as_ref() else {
        return Err(failure(
            ErrorCode::ServiceUnavailable,
            "the model service is not configured",
        ));
    };
    let query = request
        .uri()
        .query()
        .map(|query| format!("?{query}"))
        .unwrap_or_default();
    let headers = proxy_request_headers(request.headers(), &profile);
    let mut forwarded = Request::builder()
        .method(Method::GET)
        .uri(format!("/internal/v1/events{query}"))
        .body(axum::body::Body::empty())
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    *forwarded.headers_mut() = headers;
    // The synthesized body is empty regardless of what the client sent. Strip
    // every framing header so the upstream cannot wait for a body the gateway
    // discarded.
    forwarded.headers_mut().remove(header::CONTENT_LENGTH);
    forwarded.headers_mut().remove(header::TRANSFER_ENCODING);
    let response = forward_upstream(upstream.as_ref(), Service::Model, forwarded)
        .await
        .map_err(|error| {
            failure(
                ErrorCode::ServiceUnavailable,
                format!("the model service is unavailable: {error}"),
            )
        })?;
    Ok(proxy_response(response))
}
