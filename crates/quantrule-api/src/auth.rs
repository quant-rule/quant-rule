//! Account, session, and notification-preference contract types.
//!
//! The gateway owns identity. These types are the wire shape a client uses to
//! request a sign-in link, complete it, read the signed-in user, and manage
//! agent tokens. They carry no secret configured on the server: a session token
//! is returned only to a client that explicitly asks for the CLI form.

use serde::{Deserialize, Serialize};

use crate::profile::{ProfileId, ProfileSummary};

/// How the deployment decides who may call the API.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMode {
    /// No application authentication; the deployment is a single local user.
    #[default]
    Open,
    /// The released shared bearer token, retained as a legacy deployment gate.
    Token,
    /// Email magic-link accounts with per-user sessions.
    Accounts,
}

impl AuthMode {
    /// The wire value.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Token => "token",
            Self::Accounts => "accounts",
        }
    }
}

/// Whether an unknown email may become a user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Registration {
    /// Any syntactically valid email can register.
    Open,
    /// Only an already verified user can sign in.
    Closed,
}

impl Registration {
    /// The wire value.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
        }
    }
}

/// The public answer to "which auth mode is this gateway in?".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthStatus {
    /// The active mode.
    pub mode: AuthMode,
    /// Whether registration is open.
    pub registration: Registration,
    /// Whether a mail transport is configured.
    pub mail_configured: bool,
}

/// One sign-in request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    /// The email to send the link and code to.
    pub email: String,
}

/// The enumeration-safe answer to a sign-in request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginResponse {
    /// Always true for a syntactically valid request.
    pub requested: bool,
}

/// The client form that completes a sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginClient {
    /// The browser: the gateway sets an HttpOnly cookie.
    #[default]
    Browser,
    /// The CLI: the gateway returns a bearer session token in the body.
    Cli,
}

/// One one-time link token or code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyLoginRequest {
    /// The link token from the email fragment.
    pub token: Option<String>,
    /// The short code from the email body.
    pub code: Option<String>,
    /// The address the code was sent to; required with a code so a wrong
    /// guess can be counted against that sign-in row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Which transport the result should use.
    #[serde(default)]
    pub client: LoginClient,
}

/// The signed-in user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSummary {
    /// Stable gateway user id.
    pub user_id: String,
    /// Normalized email address.
    pub email: String,
    /// When the email was first verified.
    pub email_verified_at: Option<String>,
}

/// The kind of session a row represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    /// A browser cookie session.
    Browser,
    /// A CLI sign-in session.
    Cli,
    /// A named, long-lived agent token.
    Api,
}

impl SessionKind {
    /// The stored wire value.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Browser => "browser",
            Self::Cli => "cli",
            Self::Api => "api",
        }
    }

    /// Parse a stored value.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "browser" => Some(Self::Browser),
            "cli" => Some(Self::Cli),
            "api" => Some(Self::Api),
            _ => None,
        }
    }
}

/// One session or agent token, without its secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSummary {
    /// Stable session id.
    pub session_id: String,
    /// The kind.
    pub kind: SessionKind,
    /// The human label for an agent token.
    pub label: Option<String>,
    /// Server-assigned creation time, RFC 3339 UTC.
    pub created_at: String,
    /// Last accepted use, when recorded.
    pub last_used_at: Option<String>,
    /// Expiry, RFC 3339 UTC.
    pub expires_at: String,
    /// Revocation time, when revoked.
    pub revoked_at: Option<String>,
}

/// One owned profile without the counted summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthProfile {
    /// The profile id.
    pub profile_id: ProfileId,
    /// The human label.
    pub name: String,
}

/// The successful completion of a sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyLoginResponse {
    /// The signed-in user.
    pub user: UserSummary,
    /// The profiles the user owns, without the per-profile counts.
    pub profiles: Vec<AuthProfile>,
    /// The profile a client should select when it has no stored choice.
    pub default_profile: ProfileId,
    /// A bearer token, only when the client asked for the CLI form.
    pub session_token: Option<String>,
}

/// One existing session or agent token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionList {
    /// The session rows, newest first.
    pub sessions: Vec<SessionSummary>,
}

/// A request to create a named agent token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTokenRequest {
    /// A human label, for example `claude-desktop`.
    pub name: String,
    /// Lifetime in days; the server applies its configured cap.
    pub expires_in_days: Option<u32>,
}

/// The one-time creation response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedToken {
    /// The raw token. It is never stored or shown again.
    pub token: String,
    /// The session row the token authenticates.
    pub session: SessionSummary,
}

/// The notification topics a user may opt in to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationPreferences {
    /// Email when a run succeeds.
    pub run_succeeded: bool,
    /// Email when a run fails.
    pub run_failed: bool,
    /// Email when a research decision is recorded.
    pub research_decided: bool,
}

/// A partial preference update.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateAccountRequest {
    /// Set the run-succeeded preference.
    pub run_succeeded: Option<bool>,
    /// Set the run-failed preference.
    pub run_failed: Option<bool>,
    /// Set the research-decision preference.
    pub research_decided: Option<bool>,
}

/// The signed-in account with its preferences and profiles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountView {
    /// The user.
    pub user: UserSummary,
    /// The preferences.
    pub preferences: NotificationPreferences,
    /// The profiles the user owns.
    pub profiles: Vec<ProfileSummary>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_mode_names_are_stable() {
        assert_eq!(AuthMode::Open.as_str(), "open");
        assert_eq!(AuthMode::Token.as_str(), "token");
        assert_eq!(AuthMode::Accounts.as_str(), "accounts");
    }

    #[test]
    fn a_verify_request_defaults_to_the_browser_transport() {
        let request: VerifyLoginRequest =
            serde_json::from_str(r#"{"token":"abc","code":null}"#).expect("request");
        assert_eq!(request.client, LoginClient::Browser);
    }

    #[test]
    fn preferences_default_off() {
        assert_eq!(
            NotificationPreferences::default(),
            NotificationPreferences {
                run_succeeded: false,
                run_failed: false,
                research_decided: false,
            }
        );
    }
}
