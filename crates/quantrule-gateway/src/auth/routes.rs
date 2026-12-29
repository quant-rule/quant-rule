//! Account HTTP routes.
//!
//! Every handler owns one use case. The link token and the short code are two
//! views of one login row; the browser receives a cookie and the CLI receives a
//! bearer token. Neither is ever stored in plaintext.

use std::sync::Arc;
use std::time::Duration;

use axum::Extension;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use quantrule_api::{
    AccountView, AuthProfile, AuthStatus, CreateTokenRequest, CreatedToken, ErrorCode, LoginClient,
    LoginRequest, LoginResponse, NotificationPreferences, ProfileId, ProfileSummary, Registration,
    SessionKind, SessionList, SessionSummary, UpdateAccountRequest, UserSummary,
    VerifyLoginRequest, VerifyLoginResponse,
};

use super::mailer::login_message;
use super::model::{LoginRecord, SessionRecord, UserRecord};
use super::store::LoginRequestOutcome;
use super::token::{hash_code, hash_secret, normalize_code};
use super::{CurrentUser, SESSION_COOKIE, email_local_part, now_seconds, shifted};
use crate::config::{is_legacy_owner, normalize_email};
use crate::profile::ProfileRecord;
use crate::profile::routes::summary;
use crate::server::{ApiFailure, AppState, failure};
use quantrule_runtime::clock::rfc3339;

/// The public auth mode.
pub async fn auth_status(State(state): State<Arc<AppState>>) -> Json<AuthStatus> {
    let (registration, mail_configured) = state
        .auth
        .as_ref()
        .map(|auth| (auth.config.registration, auth.mailer.is_some()))
        .unwrap_or((Registration::Open, false));
    Json(AuthStatus {
        mode: state.auth_mode,
        registration,
        mail_configured,
    })
}

/// Request a sign-in link and code.
pub async fn request_login(
    State(state): State<Arc<AppState>>,
    payload: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<LoginResponse>), ApiFailure> {
    let Some(auth) = state.auth.as_ref() else {
        return Err(failure(
            ErrorCode::AuthModeDisabled,
            "this gateway is not in accounts mode",
        ));
    };
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::AuthEmailInvalid,
            "the body is not a login request",
        )
    })?;
    let email = normalize_email(&request.email)
        .map_err(|error| failure(ErrorCode::AuthEmailInvalid, error.to_string()))?;
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    let existing = auth
        .store
        .find_user_by_email(&email.0)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    let allowed = match existing.as_ref() {
        Some(user) => {
            user.is_active()
                && (auth.config.registration == Registration::Open
                    || user.email_verified_at.is_some())
        }
        None => auth.config.registration == Registration::Open,
    };
    // Admission is uniform for every syntactically valid address: the cooldown
    // and global throttle consume the same accounting whether the account is
    // known, inactive, unverified, or absent. Only the mail side effect below
    // is suppressed for an ineligible address.
    let global_since = shifted(now, -60);
    let since = shifted(now, -(auth.config.login_cooldown.as_secs() as i64));
    match auth
        .store
        .record_request_if_allowed(
            &email.0,
            &rfc3339(now),
            &global_since,
            &since,
            u64::from(auth.config.login_global_per_minute),
        )
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })? {
        LoginRequestOutcome::Recorded => {}
        LoginRequestOutcome::RateLimited => {
            return Err(failure(
                ErrorCode::AuthRateLimited,
                "too many sign-in requests; try again shortly",
            ));
        }
    }
    if !allowed {
        return Ok((
            StatusCode::ACCEPTED,
            Json(LoginResponse { requested: true }),
        ));
    }
    let user = match existing {
        Some(user) => user,
        None => {
            let user = UserRecord {
                user_id: auth.tokens.id(),
                email: email.0.clone(),
                status: "active".to_owned(),
                created_at: rfc3339(now),
                email_verified_at: None,
            };
            auth.store
                .create_user(user.clone())
                .await
                .map_err(|_error| {
                    failure(
                        ErrorCode::Internal,
                        "the gateway could not complete the request",
                    )
                })?;
            user
        }
    };
    let link_token = auth.tokens.login_token();
    let code = auth.tokens.code();
    let login = LoginRecord {
        login_id: auth.tokens.id(),
        email: email.0.clone(),
        user_id: Some(user.user_id.clone()),
        link_hash: hash_secret(&link_token),
        code_hash: hash_code(&auth.config.code_pepper, &normalize_code(&code)),
        purpose: "login".to_owned(),
        created_at: rfc3339(now),
        expires_at: shifted(now, auth.config.login_ttl.as_secs() as i64),
        consumed_at: None,
        attempts: 0,
    };
    auth.store.create_login(login).await.map_err(|_error| {
        failure(
            ErrorCode::Internal,
            "the gateway could not complete the request",
        )
    })?;
    let Some(mailer) = auth.mailer.as_ref() else {
        return Err(failure(
            ErrorCode::MailUnavailable,
            "the mail transport is not configured",
        ));
    };
    let public_url = auth.config.public_url.as_deref().unwrap_or_default();
    let message = login_message(public_url, &email.0, &link_token, &code);
    // Delivery is off the request path so an SMTP stall or retry cannot reveal
    // whether the address was allowed by response latency.
    let mailer = Arc::clone(mailer);
    tokio::spawn(async move {
        let mut last_error = None;
        for attempt in 0..3_u8 {
            match mailer.send(message.clone()).await {
                Ok(()) => {
                    last_error = None;
                    break;
                }
                Err(error) => {
                    last_error = Some(error);
                    if attempt < 2 {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                }
            }
        }
        if let Some(error) = last_error {
            // The address was accepted and the login row exists; a send
            // failure must not become an account-existence oracle. The
            // operator sees the warning; the user can request a new code after
            // the cooldown.
            tracing::warn!(error = %error, "the sign-in email was not sent");
        }
    });
    Ok((
        StatusCode::ACCEPTED,
        Json(LoginResponse { requested: true }),
    ))
}

/// Complete a sign-in.
pub async fn verify_login(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    payload: Result<Json<VerifyLoginRequest>, JsonRejection>,
) -> Result<Response, ApiFailure> {
    let Some(auth) = state.auth.as_ref() else {
        return Err(failure(
            ErrorCode::AuthModeDisabled,
            "this gateway is not in accounts mode",
        ));
    };
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::AuthInvalid,
            "the body is not a verification request",
        )
    })?;
    // `/auth/verify` is public because it starts the session, but a browser
    // sign-in is a state-changing cookie mutation. A cross-site form must not
    // be able to log the victim into the attacker's account. The CLI path has
    // no cookie and no origin, so it remains allowed.
    if request.client == LoginClient::Browser
        && !super::middleware::origin_matches(&state, &headers)
    {
        return Err(failure(
            ErrorCode::AuthInvalid,
            "the browser sign-in origin does not match the configured public origin",
        ));
    }
    let link_hash = request
        .token
        .as_deref()
        .filter(|token| !token.trim().is_empty())
        .map(hash_secret);
    let code_hash = request
        .code
        .as_deref()
        .map(normalize_code)
        .filter(|code| !code.is_empty())
        .map(|code| hash_code(&auth.config.code_pepper, &code));
    if link_hash.is_some() && code_hash.is_some() {
        return Err(failure(
            ErrorCode::AuthInvalid,
            "provide either the link token or the code, not both",
        ));
    }
    if link_hash.is_none() && code_hash.is_none() {
        return Err(failure(
            ErrorCode::AuthInvalid,
            "provide the link token or the code",
        ));
    }
    // A short code is looked up under its sign-in request. Without the address
    // an attacker could try a code across every live row, and a wrong guess
    // could not decrement the budget on the row it targeted.
    let email = request
        .email
        .as_deref()
        .map(normalize_email)
        .transpose()
        .map_err(|error| failure(ErrorCode::AuthEmailInvalid, error.to_string()))?
        .map(|email| email.0);
    if code_hash.is_some() && email.is_none() {
        return Err(failure(
            ErrorCode::AuthInvalid,
            "provide the email that received the code",
        ));
    }
    // A public verify endpoint needs its own bound. The store caps a single
    // code at five attempts; this caps one address (for a code) or one token
    // (for a link) and a separate replica-global ceiling before the lookup, so
    // neither a rotating set of codes nor an unauthenticated link-token burst
    // can drive unbounded work or consume a shared `verify:unknown` bucket.
    // Links are high-entropy and need a materially higher shared ceiling:
    // otherwise a rotating invalid-token burst would lock out legitimate links
    // at the code-verification global cap.
    let global_limit = auth.config.login_global_per_minute.max(1) as usize;
    // Keep an emergency replica-global backstop high enough that an
    // unauthenticated burst of distinct addresses or tokens cannot exhaust it
    // and lock out legitimate sign-ins. The per-address/per-token key and the
    // store's five-attempt code budget remain the primary bounds.
    let backstop = global_limit.saturating_mul(100).max(100);
    let (global_key, verify_key) = if code_hash.is_some() {
        (
            ("verify:code:global", backstop),
            format!("verify:code:{}", email.as_deref().unwrap_or("missing")),
        )
    } else {
        (
            ("verify:link:global", backstop),
            format!("verify:link:{}", link_hash.as_deref().unwrap_or("missing")),
        )
    };
    if !auth
        .verify_limiter
        .allow(&[(global_key.0, global_key.1), (&verify_key, 10)])
    {
        return Err(failure(
            ErrorCode::AuthRateLimited,
            "too many verification attempts; try again shortly",
        ));
    }
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    let now_text = rfc3339(now);
    let grant = auth
        .store
        .consume_login(
            email.as_deref(),
            link_hash.as_deref(),
            code_hash.as_deref(),
            &now_text,
        )
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?
        .ok_or_else(|| {
            failure(
                ErrorCode::AuthInvalid,
                "the link or code is invalid, expired, or already used",
            )
        })?;
    let user_id = grant.user_id.ok_or_else(|| {
        failure(
            ErrorCode::AuthInvalid,
            "the sign-in request has no user; request a new link",
        )
    })?;
    let mut user = auth
        .store
        .find_user_by_id(&user_id)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?
        .ok_or_else(|| failure(ErrorCode::AuthInvalid, "the user no longer exists"))?;
    if !user.is_active() {
        return Err(failure(ErrorCode::AuthInvalid, "the account is disabled"));
    }
    auth.store
        .verify_user(&user.user_id, &now_text)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    if user.email_verified_at.is_none() {
        user.email_verified_at = Some(now_text.clone());
    }
    if let Some(profile_store) = state.profiles.as_ref()
        && is_legacy_owner(auth.config.legacy_owner_email.as_deref(), &user.email)
    {
        profile_store
            .claim_unowned(&user.user_id)
            .await
            .map_err(|_error| {
                failure(
                    ErrorCode::Internal,
                    "the gateway could not complete the request",
                )
            })?;
    }
    let profiles = profiles_for_user(&state, &user).await?;
    let default_profile = profiles
        .first()
        .map(|profile| profile.profile_id.clone())
        .unwrap_or_default();
    let profiles = auth_profiles(profiles);
    let kind = match request.client {
        LoginClient::Browser => SessionKind::Browser,
        LoginClient::Cli => SessionKind::Cli,
    };
    let raw_token = auth.tokens.session_token(false);
    let session = SessionRecord {
        session_id: auth.tokens.id(),
        user_id: user.user_id.clone(),
        token_hash: hash_secret(&raw_token),
        kind,
        label: None,
        created_at: now_text,
        last_used_at: None,
        expires_at: shifted(now, auth.config.session_ttl.as_secs() as i64),
        revoked_at: None,
    };
    auth.store.create_session(session).await.map_err(|_error| {
        failure(
            ErrorCode::Internal,
            "the gateway could not complete the request",
        )
    })?;
    let body = VerifyLoginResponse {
        user: user_summary(&user),
        profiles,
        default_profile,
        session_token: (kind == SessionKind::Cli).then_some(raw_token.clone()),
    };
    let mut response = Json(body).into_response();
    if kind == SessionKind::Browser {
        response
            .headers_mut()
            .insert(header::SET_COOKIE, cookie_value(&state, &raw_token));
    }
    Ok(response)
}

/// Read the signed-in session.
pub async fn current_session(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<VerifyLoginResponse>, ApiFailure> {
    let current = require_user(&state, user)?;
    let profiles = profiles_for_user(&state, &current.user).await?;
    let default_profile = profiles
        .first()
        .map(|profile| profile.profile_id.clone())
        .unwrap_or_default();
    Ok(Json(VerifyLoginResponse {
        user: user_summary(&current.user),
        profiles: auth_profiles(profiles),
        default_profile,
        session_token: None,
    }))
}

/// Sign out the current session.
pub async fn logout(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Response, ApiFailure> {
    let Some(auth) = state.auth.as_ref() else {
        return Err(failure(
            ErrorCode::AuthModeDisabled,
            "this gateway is not in accounts mode",
        ));
    };
    let current = require_user(&state, user)?;
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    auth.store
        .revoke_session(
            &current.session.session_id,
            &current.user.user_id,
            &rfc3339(now),
        )
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    let mut response = StatusCode::NO_CONTENT.into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, clear_cookie_value(&state));
    Ok(response)
}

/// Read the signed-in account.
pub async fn account(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<AccountView>, ApiFailure> {
    let current = require_user(&state, user)?;
    let auth = state
        .auth
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::AuthModeDisabled, "accounts are disabled"))?;
    let preferences = auth
        .store
        .preferences(&current.user.user_id)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    let profiles = profiles_for_user(&state, &current.user).await?;
    let profiles = profile_summaries(&state, profiles).await?;
    Ok(Json(AccountView {
        user: user_summary(&current.user),
        preferences,
        profiles,
    }))
}

/// Update notification preferences.
pub async fn update_account(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
    payload: Result<Json<UpdateAccountRequest>, JsonRejection>,
) -> Result<Json<AccountView>, ApiFailure> {
    let current = require_user(&state, user)?;
    let auth = state
        .auth
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::AuthModeDisabled, "accounts are disabled"))?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::AccountInvalid,
            "the body is not an account update",
        )
    })?;
    let mut preferences = auth
        .store
        .preferences(&current.user.user_id)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    if let Some(value) = request.run_succeeded {
        preferences.run_succeeded = value;
    }
    if let Some(value) = request.run_failed {
        preferences.run_failed = value;
    }
    if let Some(value) = request.research_decided {
        preferences.research_decided = value;
    }
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    auth.store
        .set_preferences(&current.user.user_id, preferences, &rfc3339(now))
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    let profiles = profiles_for_user(&state, &current.user).await?;
    let profiles = profile_summaries(&state, profiles).await?;
    Ok(Json(AccountView {
        user: user_summary(&current.user),
        preferences,
        profiles,
    }))
}

/// List sessions and agent tokens.
pub async fn list_sessions(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<SessionList>, ApiFailure> {
    let current = require_user(&state, user)?;
    let auth = state
        .auth
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::AuthModeDisabled, "accounts are disabled"))?;
    let sessions = auth
        .store
        .list_sessions(&current.user.user_id)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    Ok(Json(SessionList {
        sessions: sessions.iter().map(session_summary).collect(),
    }))
}

/// Revoke one session or agent token.
pub async fn revoke_session(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
    Path(session_id): Path<String>,
) -> Result<StatusCode, ApiFailure> {
    let current = require_user(&state, user)?;
    let auth = state
        .auth
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::AuthModeDisabled, "accounts are disabled"))?;
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    let revoked = auth
        .store
        .revoke_session(&session_id, &current.user.user_id, &rfc3339(now))
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    if revoked {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(failure(
            ErrorCode::SessionNotFound,
            "the session is unknown",
        ))
    }
}

/// Create a named agent token.
pub async fn create_token(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
    payload: Result<Json<CreateTokenRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<CreatedToken>), ApiFailure> {
    let current = require_user(&state, user)?;
    let auth = state
        .auth
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::AuthModeDisabled, "accounts are disabled"))?;
    if current.session.kind == SessionKind::Api {
        return Err(failure(
            ErrorCode::AuthInvalid,
            "an agent token cannot create another token; sign in with a browser or CLI session",
        ));
    }
    let Json(request) =
        payload.map_err(|_| failure(ErrorCode::AuthInvalid, "the body is not a token request"))?;
    let name = request.name.trim();
    if name.is_empty() || name.len() > 64 {
        return Err(failure(
            ErrorCode::AuthInvalid,
            "an agent token needs a name of 1 to 64 characters",
        ));
    }
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    let days = request
        .expires_in_days
        .unwrap_or(auth.config.agent_token_ttl_days)
        .clamp(1, auth.config.agent_token_ttl_days);
    let raw = auth.tokens.session_token(true);
    let session = SessionRecord {
        session_id: auth.tokens.id(),
        user_id: current.user.user_id.clone(),
        token_hash: hash_secret(&raw),
        kind: SessionKind::Api,
        label: Some(name.to_owned()),
        created_at: rfc3339(now),
        last_used_at: None,
        expires_at: shifted(now, i64::from(days) * 86_400),
        revoked_at: None,
    };
    auth.store
        .create_session(session.clone())
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    Ok((
        StatusCode::CREATED,
        Json(CreatedToken {
            token: raw,
            session: session_summary(&session),
        }),
    ))
}

/// List named agent tokens.
pub async fn list_tokens(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<SessionList>, ApiFailure> {
    let current = require_user(&state, user)?;
    let auth = state
        .auth
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::AuthModeDisabled, "accounts are disabled"))?;
    let sessions = auth
        .store
        .list_sessions(&current.user.user_id)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    Ok(Json(SessionList {
        sessions: sessions
            .iter()
            .filter(|session| session.kind == SessionKind::Api)
            .map(session_summary)
            .collect(),
    }))
}

/// Revoke one named agent token.
pub async fn revoke_token(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
    Path(session_id): Path<String>,
) -> Result<StatusCode, ApiFailure> {
    let current = require_user(&state, user)?;
    let auth = state
        .auth
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::AuthModeDisabled, "accounts are disabled"))?;
    let sessions = auth
        .store
        .list_sessions(&current.user.user_id)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    if !sessions
        .iter()
        .any(|session| session.session_id == session_id && session.kind == SessionKind::Api)
    {
        return Err(failure(ErrorCode::TokenNotFound, "the token is unknown"));
    }
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    let revoked = auth
        .store
        .revoke_session(&session_id, &current.user.user_id, &rfc3339(now))
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    if revoked {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(failure(ErrorCode::TokenNotFound, "the token is unknown"))
    }
}

pub(crate) fn require_user(
    state: &AppState,
    user: Option<Extension<CurrentUser>>,
) -> Result<CurrentUser, ApiFailure> {
    if state.auth_mode == quantrule_api::AuthMode::Open {
        return Err(failure(
            ErrorCode::AuthModeDisabled,
            "this gateway is single-user; accounts are disabled",
        ));
    }
    user.map(|Extension(current)| current)
        .ok_or_else(|| failure(ErrorCode::AuthRequired, "sign in is required"))
}

async fn profiles_for_user(
    state: &AppState,
    user: &UserRecord,
) -> Result<Vec<ProfileRecord>, ApiFailure> {
    let Some(store) = state.profiles.as_ref() else {
        return Ok(Vec::new());
    };
    let mut records = store.list_owned(&user.user_id).await.map_err(|_error| {
        failure(
            ErrorCode::Internal,
            "the gateway could not complete the request",
        )
    })?;
    if records.is_empty() {
        let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
        let id = personal_profile_id(&user.user_id);
        let record = ProfileRecord {
            profile_id: id.clone(),
            name: email_local_part(&user.email),
            created_at: rfc3339(now),
            owner_user_id: Some(user.user_id.clone()),
        };
        // A concurrent sign-in may have created the personal profile between
        // the first list and this write. Re-read and only fail when the store
        // reported an error and the profile is still absent.
        let create_error = store.create(record).await.err();
        records = store.list_owned(&user.user_id).await.map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
        if records.is_empty() && create_error.is_some() {
            return Err(failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            ));
        }
    }
    Ok(records)
}

fn auth_profiles(records: Vec<ProfileRecord>) -> Vec<AuthProfile> {
    records
        .into_iter()
        .map(|record| AuthProfile {
            profile_id: record.profile_id,
            name: record.name,
        })
        .collect()
}

async fn profile_summaries(
    state: &AppState,
    records: Vec<ProfileRecord>,
) -> Result<Vec<ProfileSummary>, ApiFailure> {
    let mut summaries = Vec::with_capacity(records.len());
    for record in records {
        summaries.push(summary(state, record).await?);
    }
    Ok(summaries)
}

fn personal_profile_id(user_id: &str) -> ProfileId {
    // The full user id is unique and fits the profile-id length. A short prefix
    // collides for ids that share a timestamp or counter prefix, which lets two
    // users land on the same personal profile.
    let candidate = format!("u-{user_id}");
    ProfileId::parse(&candidate).unwrap_or_default()
}

fn user_summary(user: &UserRecord) -> UserSummary {
    UserSummary {
        user_id: user.user_id.clone(),
        email: user.email.clone(),
        email_verified_at: user.email_verified_at.clone(),
    }
}

fn session_summary(session: &SessionRecord) -> SessionSummary {
    SessionSummary {
        session_id: session.session_id.clone(),
        kind: session.kind,
        label: session.label.clone(),
        created_at: session.created_at.clone(),
        last_used_at: session.last_used_at.clone(),
        expires_at: session.expires_at.clone(),
        revoked_at: session.revoked_at.clone(),
    }
}

fn uses_secure_cookie(state: &AppState) -> bool {
    state
        .auth
        .as_ref()
        .and_then(|auth| auth.config.public_url.as_deref())
        .is_some_and(|url| url.starts_with("https://"))
}

fn cookie_value(state: &AppState, token: &str) -> HeaderValue {
    let max_age = state
        .auth
        .as_ref()
        .map(|auth| auth.config.session_ttl.as_secs())
        .unwrap_or(0);
    let value = format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{}",
        if uses_secure_cookie(state) {
            "; Secure"
        } else {
            ""
        }
    );
    HeaderValue::from_str(&value).unwrap_or_else(|_| HeaderValue::from_static("qr_session="))
}

fn clear_cookie_value(state: &AppState) -> HeaderValue {
    let value = format!(
        "{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}",
        if uses_secure_cookie(state) {
            "; Secure"
        } else {
            ""
        }
    );
    HeaderValue::from_str(&value).unwrap_or_else(|_| {
        HeaderValue::from_static("qr_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
    })
}

/// Read one preference topic from a set of rows.
#[must_use]
pub fn enabled(preferences: NotificationPreferences, topic: &str) -> bool {
    match topic {
        "run_succeeded" => preferences.run_succeeded,
        "run_failed" => preferences.run_failed,
        "research_decided" => preferences.research_decided,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::personal_profile_id;

    #[test]
    fn personal_profile_ids_do_not_collide_on_a_shared_prefix() {
        let left = personal_profile_id("00000000000000000000000000000001");
        let right = personal_profile_id("00000000000000000000000000000002");
        assert_ne!(left, right);
    }
}
