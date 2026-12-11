//! Account commands.
//!
//! The shell stores an opaque session token after `auth verify`, never prints
//! it, and uses the same bearer header as the rest of the client. The one
//! exception is `auth token create`: an agent token is shown once, deliberately,
//! because the user asked to create it.

use std::io::Write;

use quantrule_api::{
    AccountView, AuthStatus, CreateTokenRequest, CreatedToken, LoginClient, LoginRequest,
    SessionList, UpdateAccountRequest, UserSummary, VerifyLoginRequest, VerifyLoginResponse,
};
use serde_json::json;

use crate::auth_store::StoredSession;
use crate::client::Client;
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;
use crate::session::Session;

pub(super) fn auth_status(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/auth/status")?;
    let status: AuthStatus = serde_json::from_slice::<AuthStatus>(&response.body)
        .map_err(|error| RunError::decode("/auth/status", error))?;
    output::emit(
        globals.json,
        serde_json::to_value(&status)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| {
            writeln!(writer, "mode: {}", status.mode.as_str())?;
            writeln!(writer, "registration: {}", status.registration.as_str())?;
            writeln!(
                writer,
                "mail: {}",
                if status.mail_configured {
                    "configured"
                } else {
                    "disabled"
                }
            )
        },
    )
}

pub(super) fn auth_login(
    session: &Session,
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    email: &str,
) -> Result<(), RunError> {
    let request = LoginRequest {
        email: email.trim().to_owned(),
    };
    let body = serde_json::to_string(&request)
        .map_err(|error| RunError::decode("the login request", error))?;
    let response = client.post_json("/auth/request", &body)?;
    let answer: quantrule_api::LoginResponse =
        serde_json::from_slice::<quantrule_api::LoginResponse>(&response.body)
            .map_err(|error| RunError::decode("/auth/request", error))?;
    session.store_pending_email(&request.email)?;
    output::emit(
        globals.json,
        serde_json::to_value(&answer)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| {
            writeln!(writer, "requested: {}", answer.requested)?;
            writeln!(
                writer,
                "check {} for the sign-in link and code, then run: auth verify <code>",
                request.email
            )
        },
    )
}

pub(super) fn auth_verify(
    session: &Session,
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    code: &str,
) -> Result<(), RunError> {
    let email = session.pending_email()?.ok_or_else(|| {
        RunError::Usage(
            "no sign-in request is pending; run `auth login <email>` before `auth verify <code>`"
                .to_owned(),
        )
    })?;
    let request = VerifyLoginRequest {
        token: None,
        code: Some(code.trim().to_owned()),
        email: Some(email),
        client: LoginClient::Cli,
    };
    let body = serde_json::to_string(&request)
        .map_err(|error| RunError::decode("the verify request", error))?;
    let response = client.post_json("/auth/verify", &body)?;
    let verified: VerifyLoginResponse =
        serde_json::from_slice::<VerifyLoginResponse>(&response.body)
            .map_err(|error| RunError::decode("/auth/verify", error))?;
    let token = verified
        .session_token
        .clone()
        .ok_or_else(|| RunError::Api {
            code: String::from("auth.invalid"),
            message: String::from("the gateway did not return a CLI session token"),
        })?;
    session.store_session(&StoredSession {
        token,
        email: verified.user.email.clone(),
        user_id: verified.user.user_id.clone(),
        default_profile: verified.default_profile.to_string(),
    })?;
    session.clear_pending_email()?;
    let view = json!({
        "user": verified.user,
        "profiles": verified.profiles,
        "default_profile": verified.default_profile,
    });
    output::emit(globals.json, view, stdout, |writer| {
        writeln!(writer, "signed in as {}", verified.user.email)?;
        writeln!(writer, "user: {}", verified.user.user_id)?;
        writeln!(writer, "profile: {}", verified.default_profile)?;
        for profile in &verified.profiles {
            writeln!(
                writer,
                "owned profile: {} ({})",
                profile.profile_id, profile.name
            )?;
        }
        writeln!(writer, "profiles: {}", verified.profiles.len())
    })
}

pub(super) fn auth_logout(
    session: &Session,
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    // The stored session is the thing this command signs out. An explicit or
    // environment token may have selected another principal for the current
    // invocation; revoking that token instead would leave the stored session
    // live and delete the local file.
    let response = if let Some(token) = session.stored_token() {
        Client::new(
            session.base_url().to_owned(),
            session.profile()?,
            Some(token),
        )?
        .post_empty("/auth/logout")
    } else {
        client.post_empty("/auth/logout")
    };
    match response {
        Ok(_) => {}
        Err(RunError::Api { code, .. })
            if code == "auth.required"
                || code == "auth.unauthorized"
                || code == "auth.mode_disabled" => {}
        Err(error) => return Err(error),
    }
    session.clear_session()?;
    session.clear_pending_email()?;
    output::emit(
        globals.json,
        json!({"signed_out": true}),
        stdout,
        |writer| writeln!(writer, "signed out"),
    )
}

pub(super) fn auth_whoami(
    session: &Session,
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/auth/session")?;
    let current: VerifyLoginResponse =
        serde_json::from_slice::<VerifyLoginResponse>(&response.body)
            .map_err(|error| RunError::decode("/auth/session", error))?;
    let status_response = client.get("/auth/status")?;
    let status: AuthStatus = serde_json::from_slice::<AuthStatus>(&status_response.body)
        .map_err(|error| RunError::decode("/auth/status", error))?;
    let active = session.profile()?.to_string();
    let default_profile = current.default_profile.to_string();
    output::emit(
        globals.json,
        serde_json::to_value(&current)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| {
            output::whoami(
                writer,
                &output::Whoami {
                    email: &current.user.email,
                    user_id: &current.user.user_id,
                    mode: status.mode.as_str(),
                    default_profile: &default_profile,
                    active: &active,
                    profiles: &current.profiles,
                    color: globals.color,
                },
            )
        },
    )
}

pub(super) fn auth_session_list(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/auth/sessions")?;
    let list: SessionList = serde_json::from_slice::<SessionList>(&response.body)
        .map_err(|error| RunError::decode("/auth/sessions", error))?;
    output::emit(
        globals.json,
        serde_json::to_value(&list)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| {
            if list.sessions.is_empty() {
                writeln!(writer, "no sessions")?;
                return Ok(());
            }
            for session in &list.sessions {
                writeln!(
                    writer,
                    "{}  {}  {}  created {}  expires {}  last used {}  {}",
                    session.session_id,
                    session.kind.as_str(),
                    session.label.as_deref().unwrap_or("-"),
                    session.created_at,
                    session.expires_at,
                    session.last_used_at.as_deref().unwrap_or("never"),
                    if session.revoked_at.is_some() {
                        "revoked"
                    } else {
                        "active"
                    }
                )?;
            }
            Ok(())
        },
    )
}

pub(super) fn auth_session_revoke(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    session_id: &str,
) -> Result<(), RunError> {
    let path = format!("/auth/sessions/{}", crate::client::encode(session_id));
    client.delete_empty(&path)?;
    output::emit(
        globals.json,
        json!({"revoked": session_id}),
        stdout,
        |writer| writeln!(writer, "revoked: {session_id}"),
    )
}

pub(super) fn auth_token_create(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    name: &str,
    expires_in_days: Option<u32>,
) -> Result<(), RunError> {
    let request = CreateTokenRequest {
        name: name.trim().to_owned(),
        expires_in_days,
    };
    let body = serde_json::to_string(&request)
        .map_err(|error| RunError::decode("the token request", error))?;
    let response = client.post_json("/auth/tokens", &body)?;
    let created: CreatedToken = serde_json::from_slice::<CreatedToken>(&response.body)
        .map_err(|error| RunError::decode("/auth/tokens", error))?;
    output::emit(
        globals.json,
        serde_json::to_value(&created)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| {
            writeln!(
                writer,
                "name: {}",
                created.session.label.as_deref().unwrap_or("")
            )?;
            writeln!(writer, "session: {}", created.session.session_id)?;
            writeln!(writer, "expires: {}", created.session.expires_at)?;
            writeln!(writer)?;
            writeln!(writer, "token: {}", created.token)?;
            writeln!(
                writer,
                "copy this token now; it is stored hashed and cannot be shown again"
            )
        },
    )
}

pub(super) fn auth_token_list(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/auth/tokens")?;
    let list: SessionList = serde_json::from_slice::<SessionList>(&response.body)
        .map_err(|error| RunError::decode("/auth/tokens", error))?;
    output::emit(
        globals.json,
        serde_json::to_value(&list)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| {
            if list.sessions.is_empty() {
                writeln!(writer, "no agent tokens")?;
                return Ok(());
            }
            for session in &list.sessions {
                writeln!(
                    writer,
                    "{}  {}  expires {}  last used {}  {}",
                    session.session_id,
                    session.label.as_deref().unwrap_or("-"),
                    session.expires_at,
                    session.last_used_at.as_deref().unwrap_or("never"),
                    if session.revoked_at.is_some() {
                        "revoked"
                    } else {
                        "active"
                    }
                )?;
            }
            Ok(())
        },
    )
}

pub(super) fn auth_token_revoke(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    session_id: &str,
) -> Result<(), RunError> {
    let path = format!("/auth/tokens/{}", crate::client::encode(session_id));
    client.delete_empty(&path)?;
    output::emit(
        globals.json,
        json!({"revoked": session_id}),
        stdout,
        |writer| writeln!(writer, "revoked: {session_id}"),
    )
}

pub(super) fn account_show(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/account")?;
    let account: AccountView = serde_json::from_slice::<AccountView>(&response.body)
        .map_err(|error| RunError::decode("/account", error))?;
    output::emit(
        globals.json,
        serde_json::to_value(&account)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| {
            writeln!(writer, "ACCOUNT")?;
            writeln!(writer, "  {:<20} {}", "EMAIL", account.user.email)?;
            writeln!(writer, "  {:<20} {}", "USER", account.user.user_id)?;
            writeln!(writer, "PREFERENCES")?;
            writeln!(writer, "  {:<20} {:<8}", "PREFERENCE", "VALUE")?;
            for (name, value) in [
                ("run_succeeded", account.preferences.run_succeeded),
                ("run_failed", account.preferences.run_failed),
                ("research_decided", account.preferences.research_decided),
            ] {
                writeln!(writer, "  {name:<20} {value:<8}")?;
            }
            writeln!(writer, "PROFILES")?;
            writeln!(writer, "  {:<20} NAME", "ID")?;
            for profile in &account.profiles {
                writeln!(writer, "  {:<20} {}", profile.profile_id, profile.name)?;
            }
            Ok(())
        },
    )
}

pub(super) fn account_notify(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    run_succeeded: Option<bool>,
    run_failed: Option<bool>,
    research_decided: Option<bool>,
) -> Result<(), RunError> {
    let request = UpdateAccountRequest {
        run_succeeded,
        run_failed,
        research_decided,
    };
    let body = serde_json::to_string(&request)
        .map_err(|error| RunError::decode("the account request", error))?;
    let response = client.patch_json("/account", &body)?;
    let account: AccountView = serde_json::from_slice::<AccountView>(&response.body)
        .map_err(|error| RunError::decode("/account", error))?;
    output::emit(
        globals.json,
        serde_json::to_value(&account)
            .map_err(|error| RunError::decode("the local JSON view", error))?,
        stdout,
        |writer| {
            writeln!(
                writer,
                "run_succeeded: {}",
                account.preferences.run_succeeded
            )?;
            writeln!(writer, "run_failed: {}", account.preferences.run_failed)?;
            writeln!(
                writer,
                "research_decided: {}",
                account.preferences.research_decided
            )
        },
    )
}

/// A user summary without the raw fields of the envelope around it.
#[allow(dead_code)]
fn _user_view(user: &UserSummary) -> serde_json::Value {
    json!({"user_id": user.user_id, "email": user.email})
}
