//! Shared HTTP helpers for the gateway surface.
//!
//! The profile header, the error envelope, and the forwarded request and
//! response headers are one implementation. A proxy module may not rebuild
//! them; that is what keeps the five upstream families on one boundary.

use axum::http::{HeaderMap, header};
use axum::response::Response;
use quantrule_api::{AuthMode, ErrorCode, PROFILE_HEADER, ProfileId};
use quantrule_runtime::client::ClientError;

use crate::auth::CurrentUser;
pub(crate) use quantrule_runtime::http::{ApiFailure, failure};
use quantrule_runtime::request_id::{
    REQUEST_ID_HEADER, TRACEPARENT_HEADER, is_valid_request_id, parse_traceparent,
};

use super::AppState;

/// Map a service client failure onto the public envelope.
///
/// A transport failure is a 503 `service.unavailable`; an undecodable body is a
/// 500 `internal`. A 4xx the caller did not expect is an internal defect, not a
/// client error, because the gateway already validated the request.
pub(crate) fn service_failure(error: ClientError) -> ApiFailure {
    match &error {
        ClientError::InvalidResponse { .. } | ClientError::InvalidBase { .. } => {
            failure(ErrorCode::Internal, error.public_message())
        }
        ClientError::Unreachable { .. }
        | ClientError::Timeout { .. }
        | ClientError::Unconfigured { .. }
        | ClientError::Interrupted { .. }
        | ClientError::Status { .. } => {
            failure(ErrorCode::ServiceUnavailable, error.public_message())
        }
    }
}

/// Read the profile header and confirm the profile exists and, in accounts
/// mode, belongs to the signed-in user. Every record is scoped, so a request
/// without one is refused rather than defaulted.
pub(crate) async fn request_profile(
    state: &AppState,
    headers: &HeaderMap,
    user: Option<&CurrentUser>,
) -> Result<ProfileId, ApiFailure> {
    if state.auth_mode == AuthMode::Accounts && user.is_none() {
        return Err(failure(
            ErrorCode::AuthRequired,
            "sign in is required before selecting a profile",
        ));
    }
    let Some(value) = headers.get(PROFILE_HEADER) else {
        return Err(failure(
            ErrorCode::ProfileNotFound,
            format!("{PROFILE_HEADER} is required"),
        ));
    };
    let text = value
        .to_str()
        .map_err(|_| failure(ErrorCode::ProfileInvalid, "the profile header is not text"))?;
    let profile = ProfileId::parse(text)
        .map_err(|error| failure(ErrorCode::ProfileInvalid, error.to_string()))?;
    let store = state
        .profiles
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no profile store is configured"))?;
    let found = match user {
        Some(current) => {
            store
                .get_owned(profile.clone(), &current.user.user_id)
                .await
        }
        None => store.get(profile.clone()).await,
    };
    match found {
        Ok(Some(_)) => Ok(profile),
        Ok(None) => Err(failure(
            ErrorCode::ProfileNotFound,
            format!("profile {profile} is unknown"),
        )),
        Err(_error) => Err(failure(
            ErrorCode::Internal,
            "the gateway could not complete the request",
        )),
    }
}

/// The signed-in principal, when the request carries one.
#[must_use]
pub(crate) fn request_user(request: &axum::extract::Request) -> Option<CurrentUser> {
    request.extensions().get::<CurrentUser>().cloned()
}

/// The request headers the gateway forwards. Everything else, including a
/// client-set profile, host, authorization, and internal headers, is dropped.
///
/// Request framing belongs to the gateway: `content-length` and
/// `transfer-encoding` are dropped so hyper sets the framing from the body it
/// actually forwards. A client length cannot then describe a body the gateway
/// rewrote or discarded.
///
/// The two observability headers are re-validated here even though the gateway
/// middleware has already normalized them: a handler that builds a request
/// without the middleware must not be able to forward an unchecked value.
pub(crate) fn proxy_request_headers(source: &HeaderMap, profile: &ProfileId) -> HeaderMap {
    const ALLOWED: [&str; 3] = ["content-type", "accept", "if-none-match"];
    let mut headers = HeaderMap::new();
    for name in ALLOWED {
        if let Some(value) = source.get(name) {
            headers.insert(header::HeaderName::from_static(name), value.clone());
        }
    }
    if let Some(value) = source
        .get(REQUEST_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .filter(|value| is_valid_request_id(value))
        .and_then(|value| header::HeaderValue::from_str(value).ok())
    {
        headers.insert(header::HeaderName::from_static(REQUEST_ID_HEADER), value);
    }
    if let Some(context) = source
        .get(TRACEPARENT_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(parse_traceparent)
        .and_then(|context| header::HeaderValue::from_str(&context.traceparent).ok())
    {
        headers.insert(header::HeaderName::from_static(TRACEPARENT_HEADER), context);
    }
    if let Ok(value) = header::HeaderValue::from_str(profile.as_str()) {
        headers.insert(
            header::HeaderName::from_static("x-quantrule-profile"),
            value,
        );
    }
    headers
}

/// The response headers the gateway forwards. A hop-by-hop header is dropped.
pub(crate) fn proxy_response(response: Response<axum::body::Body>) -> Response {
    const ALLOWED: [&str; 9] = [
        "content-type",
        "content-length",
        "etag",
        "last-modified",
        "cache-control",
        "content-disposition",
        "x-quantrule-document-schema",
        "x-quantrule-renderer-version",
        "x-quantrule-document-sha256",
    ];
    let (parts, body) = response.into_parts();
    let mut filtered = HeaderMap::new();
    for name in ALLOWED {
        if let Some(value) = parts.headers.get(name) {
            filtered.insert(header::HeaderName::from_static(name), value.clone());
        }
    }
    let mut response = Response::new(body);
    *response.status_mut() = parts.status;
    *response.version_mut() = parts.version;
    *response.headers_mut() = filtered;
    response
}

/// The nested artifact name in an artifact download path.
pub(super) fn artifact_name(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("/runs/")?;
    let (id, name) = rest.split_once("/artifacts/")?;
    if id.is_empty() {
        return None;
    }
    Some(name)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::http::HeaderValue;
    use quantrule_api::{AuthMode, ProfileId, SessionKind};
    use quantrule_runtime::HealthRegistry;
    use quantrule_runtime::adapters::BoxFuture;

    use super::*;
    use crate::auth::model::{SessionRecord, UserRecord};
    use crate::profile::{MemoryProfiles, ProfileError, ProfileRecord, ProfileStore};
    use crate::server::{AppState, Services};

    struct BypassOwnership {
        inner: Arc<MemoryProfiles>,
    }

    impl ProfileStore for BypassOwnership {
        fn create(&self, record: ProfileRecord) -> BoxFuture<Result<(), ProfileError>> {
            self.inner.create(record)
        }

        fn get(
            &self,
            profile_id: ProfileId,
        ) -> BoxFuture<Result<Option<ProfileRecord>, ProfileError>> {
            self.inner.get(profile_id)
        }

        fn get_owned(
            &self,
            profile_id: ProfileId,
            _user_id: &str,
        ) -> BoxFuture<Result<Option<ProfileRecord>, ProfileError>> {
            // The mutation: ignore the owner, as a missing ownership check
            // would. The matrix test must fail when this is the store.
            self.inner.get(profile_id)
        }

        fn list(&self) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
            self.inner.list()
        }

        fn list_owned(&self, user_id: &str) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
            self.inner.list_owned(user_id)
        }

        fn claim_unowned(
            &self,
            user_id: &str,
        ) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
            self.inner.claim_unowned(user_id)
        }
    }

    fn user() -> UserRecord {
        UserRecord {
            user_id: "bob".to_owned(),
            email: "bob@quantrule.test".to_owned(),
            status: "active".to_owned(),
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            email_verified_at: Some("2026-12-04T00:00:00Z".to_owned()),
        }
    }

    fn current() -> CurrentUser {
        CurrentUser {
            user: user(),
            session: SessionRecord {
                session_id: "s".to_owned(),
                user_id: "bob".to_owned(),
                token_hash: "h".to_owned(),
                kind: SessionKind::Browser,
                label: None,
                created_at: "2026-12-04T00:00:00Z".to_owned(),
                last_used_at: None,
                expires_at: "2026-12-05T00:00:00Z".to_owned(),
                revoked_at: None,
            },
        }
    }

    async fn state_with(profiles: Arc<dyn ProfileStore>) -> Arc<AppState> {
        Arc::new(AppState::with_services(
            &quantrule_runtime::Config::default(),
            HealthRegistry::new(),
            Services {
                profiles: Some(profiles),
                auth_mode: AuthMode::Accounts,
                ..Services::default()
            },
        ))
    }

    #[tokio::test]
    async fn removing_the_ownership_check_makes_another_users_profile_pass() {
        let inner = Arc::new(MemoryProfiles::default());
        inner
            .create(ProfileRecord {
                profile_id: ProfileId::parse("alice-research").expect("profile"),
                name: "Alice research".to_owned(),
                created_at: "2026-12-04T00:00:00Z".to_owned(),
                owner_user_id: Some("alice".to_owned()),
            })
            .await
            .expect("profile");
        let headers = HeaderMap::from_iter([(
            header::HeaderName::from_static("x-quantrule-profile"),
            HeaderValue::from_static("alice-research"),
        )]);
        let normal = state_with(inner.clone()).await;
        assert!(
            request_profile(&normal, &headers, Some(&current()))
                .await
                .is_err(),
            "the real store refuses Bob"
        );
        let bypass = state_with(Arc::new(BypassOwnership { inner })).await;
        assert!(
            request_profile(&bypass, &headers, Some(&current()))
                .await
                .is_ok(),
            "the mutation proves the matrix depends on the ownership check"
        );
    }
}
