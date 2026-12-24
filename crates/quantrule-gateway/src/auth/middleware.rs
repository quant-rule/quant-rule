//! The one request gate.
//!
//! Open mode passes every request. Token mode compares the released shared
//! bearer token. Accounts mode resolves a cookie or bearer session and inserts
//! the principal into the request; a route never parses a credential itself.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{HeaderMap, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use quantrule_api::{AuthMode, ErrorCode};

use super::model::SessionGrant;
use super::token::hash_secret;
use super::{CurrentUser, SESSION_COOKIE, now_seconds};
use crate::server::{AppState, failure};

/// The paths that answer without an account session.
const OPEN_PATHS: [&str; 9] = [
    "/health",
    "/ready",
    "/version",
    "/auth/status",
    "/auth/request",
    "/auth/verify",
    "/api/v1/health",
    "/api/v1/ready",
    "/api/v1/version",
];

/// Resolve the request principal and enforce the active mode.
pub(crate) async fn authorize(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Response {
    match state.auth_mode {
        AuthMode::Open => next.run(request).await,
        AuthMode::Token => authorize_token(&state, request, next).await,
        AuthMode::Accounts => authorize_accounts(&state, request, next).await,
    }
}

async fn authorize_token(state: &AppState, request: Request, next: Next) -> Response {
    let Some(source) = state.token_source.as_ref() else {
        return token_unauthorized("token mode has no configured bearer token");
    };
    let expected = source.current();
    if is_open_path(request.uri().path()) {
        return next.run(request).await;
    }
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    let allowed = presented.is_some_and(|value| {
        value
            .strip_prefix("Bearer ")
            .is_some_and(|token| tokens_match(token.as_bytes(), expected.as_bytes()))
    });
    if allowed {
        return next.run(request).await;
    }
    token_unauthorized("a bearer token is required")
}

async fn authorize_accounts(state: &AppState, mut request: Request, next: Next) -> Response {
    if is_open_path(request.uri().path()) {
        return next.run(request).await;
    }
    let Some(auth) = state.auth.as_ref() else {
        return failure(ErrorCode::Internal, "accounts mode has no account store").into_response();
    };
    let cookie_token = cookie_value(request.headers(), SESSION_COOKIE);
    let bearer = bearer_value(request.headers());
    let (token, from_cookie) = match (bearer, cookie_token) {
        (Some(token), _) => (token, false),
        (None, Some(token)) => (token, true),
        (None, None) => return unauthorized("sign in is required"),
    };
    let now = match now_seconds() {
        Ok(now) => quantrule_runtime::clock::rfc3339(now),
        Err(error) => return failure(ErrorCode::Internal, error).into_response(),
    };
    let grant: Option<SessionGrant> = match auth
        .store
        .session_for_token(&hash_secret(&token), &now)
        .await
    {
        Ok(grant) => grant,
        Err(_error) => {
            return failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
            .into_response();
        }
    };
    let Some(grant) = grant else {
        return unauthorized("the session is invalid or expired");
    };
    if from_cookie && is_mutation(request.method()) && !origin_matches(state, request.headers()) {
        return failure(
            ErrorCode::AuthInvalid,
            "the request origin does not match the configured public origin",
        )
        .into_response();
    }
    request.extensions_mut().insert(CurrentUser {
        user: grant.user,
        session: grant.session,
    });
    next.run(request).await
}

fn is_open_path(path: &str) -> bool {
    let path = path
        .strip_prefix("/api/v1")
        .filter(|rest| rest.is_empty() || rest.starts_with('/'))
        .unwrap_or(path);
    OPEN_PATHS.contains(&path)
}

fn is_mutation(method: &Method) -> bool {
    !matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
}

pub(crate) fn origin_matches(state: &AppState, headers: &HeaderMap) -> bool {
    let Some(origin) = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
    else {
        // A browser always sends Origin on a state-changing request. Refusing
        // an absent one keeps a cookie from acting as a bearer credential for
        // a cross-site form or a script that can suppress the header.
        return false;
    };
    let Some(public_url) = state
        .auth
        .as_ref()
        .and_then(|auth| auth.config.public_url.as_deref())
    else {
        return false;
    };
    let Ok(origin) = crate::config::normalize_public_url(origin) else {
        return false;
    };
    let Ok(public_url) = crate::config::normalize_public_url(public_url) else {
        return false;
    };
    origin == public_url
}

fn bearer_value(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::to_owned)
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .and_then(|cookies| {
            cookies.split(';').find_map(|cookie| {
                let (key, value) = cookie.trim().split_once('=')?;
                (key == name).then(|| value.to_owned())
            })
        })
}

fn unauthorized(message: &str) -> Response {
    let mut response = failure(ErrorCode::AuthRequired, message).into_response();
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        header::HeaderValue::from_static("Bearer"),
    );
    response
}

fn token_unauthorized(message: &str) -> Response {
    let mut response = failure(ErrorCode::Unauthorized, message).into_response();
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        header::HeaderValue::from_static("Bearer"),
    );
    response
}

/// Compare two secrets without an early exit.
fn tokens_match(presented: &[u8], expected: &[u8]) -> bool {
    let mut difference = presented.len() ^ expected.len();
    for index in 0..presented.len().max(expected.len()) {
        let left = presented.get(index).copied().unwrap_or(0);
        let right = expected.get(index).copied().unwrap_or(0);
        difference |= usize::from(left ^ right);
    }
    difference == 0
}

#[cfg(test)]
mod tests {
    use super::{is_open_path, tokens_match};

    #[test]
    fn equal_tokens_match() {
        assert!(tokens_match(b"secret", b"secret"));
    }

    #[test]
    fn a_wrong_token_does_not_match() {
        assert!(!tokens_match(b"secrez", b"secret"));
        assert!(!tokens_match(b"secre", b"secret"));
        assert!(!tokens_match(b"secret!", b"secret"));
        assert!(!tokens_match(b"", b"secret"));
    }

    #[test]
    fn the_open_paths_accept_both_bases() {
        assert!(is_open_path("/auth/request"));
        assert!(is_open_path("/api/v1/auth/request"));
        assert!(!is_open_path("/api/v1/auth/session"));
        assert!(!is_open_path("/profiles"));
    }
}
