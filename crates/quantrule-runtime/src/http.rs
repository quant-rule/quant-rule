//! Shared HTTP envelope and profile-header helpers.
//!
//! The error envelope and the injected profile header have one implementation.
//! A service supplies its own state, routes, and health probes; this module
//! must not grow a handler.

use axum::Json;
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{ErrorCode, ErrorEnvelope, PROFILE_HEADER, ProfileId};

/// A failed request: a status and the shared envelope.
pub type ApiFailure = (StatusCode, Json<ErrorEnvelope>);

/// Build one failure response.
pub fn failure(code: ErrorCode, message: impl Into<String>) -> ApiFailure {
    let status = StatusCode::from_u16(code.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    (status, Json(ErrorEnvelope::of(code, message)))
}

/// Read the injected profile header.
///
/// The gateway validates that the profile exists and injects the normalized
/// value. A service trusts that value; a direct caller cannot reach it on the
/// published surface.
///
/// # Errors
///
/// Returns `ProfileNotFound` when the header is missing, and `ProfileInvalid`
/// when it is not text or not a valid profile identifier.
pub fn request_profile(headers: &HeaderMap) -> Result<ProfileId, ApiFailure> {
    let Some(value) = headers.get(PROFILE_HEADER) else {
        return Err(failure(
            ErrorCode::ProfileNotFound,
            format!("{PROFILE_HEADER} is required"),
        ));
    };
    let text = value
        .to_str()
        .map_err(|_| failure(ErrorCode::ProfileInvalid, "the profile header is not text"))?;
    ProfileId::parse(text).map_err(|error| failure(ErrorCode::ProfileInvalid, error.to_string()))
}
