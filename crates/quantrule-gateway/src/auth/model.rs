//! Account records that cross the gateway store seam.
//!
//! These records never carry a raw token. A session and a login row store only
//! a SHA-256 hash; the raw value exists in the request, the email, or the
//! browser cookie and nowhere else.

use quantrule_api::{NotificationPreferences, SessionKind};

/// Maximum short-code attempts before a login row is consumed.
pub const MAX_LOGIN_ATTEMPTS: u32 = 5;
/// Maximum result-email claim attempts per `(user, kind, subject)`.
pub const MAX_EMAIL_ATTEMPTS: u32 = 5;

/// Convert an attempt limit for a SQL integer parameter.
#[must_use]
pub fn attempt_limit_i32(limit: u32) -> i32 {
    i32::try_from(limit).unwrap_or(i32::MAX)
}

/// One verified or pending user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRecord {
    /// Stable gateway user id.
    pub user_id: String,
    /// Normalized email.
    pub email: String,
    /// Whether the account may sign in. Disabled users can be kept for audit.
    pub status: String,
    /// Server-assigned creation time, RFC 3339 UTC.
    pub created_at: String,
    /// When the email was first verified.
    pub email_verified_at: Option<String>,
}

impl UserRecord {
    /// Whether the user is active.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
}

/// One browser, CLI, or agent session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    /// Stable session id.
    pub session_id: String,
    /// The owning user.
    pub user_id: String,
    /// SHA-256 hex of the raw token.
    pub token_hash: String,
    /// Browser, CLI, or named agent token.
    pub kind: SessionKind,
    /// The human label for an agent token.
    pub label: Option<String>,
    /// Server-assigned creation time, RFC 3339 UTC.
    pub created_at: String,
    /// Last accepted use.
    pub last_used_at: Option<String>,
    /// Expiry.
    pub expires_at: String,
    /// Revocation time.
    pub revoked_at: Option<String>,
}

impl SessionRecord {
    /// Whether the session is currently usable.
    #[must_use]
    pub fn is_live(&self, now: &str) -> bool {
        self.revoked_at.is_none() && self.expires_at.as_str() > now
    }
}

/// One sign-in link and its short code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginRecord {
    /// Stable login id.
    pub login_id: String,
    /// Normalized email.
    pub email: String,
    /// The user, when the request created one.
    pub user_id: Option<String>,
    /// SHA-256 hex of the link token.
    pub link_hash: String,
    /// SHA-256 hex of the short code.
    pub code_hash: String,
    /// `login` for a normal request.
    pub purpose: String,
    /// Server-assigned creation time.
    pub created_at: String,
    /// Expiry.
    pub expires_at: String,
    /// When consumed.
    pub consumed_at: Option<String>,
    /// Code attempts.
    pub attempts: u32,
}

impl LoginRecord {
    /// Whether the row can still be consumed.
    #[must_use]
    pub fn is_live(&self, now: &str) -> bool {
        self.consumed_at.is_none()
            && self.expires_at.as_str() > now
            && self.attempts < MAX_LOGIN_ATTEMPTS
    }
}

/// What a consumed login authorizes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginGrant {
    /// The row that was consumed.
    pub login_id: String,
    /// The normalized email.
    pub email: String,
    /// The existing user, when one was already known.
    pub user_id: Option<String>,
}

/// One session and its user, as resolved by the middleware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionGrant {
    /// The signed-in user.
    pub user: UserRecord,
    /// The accepted session.
    pub session: SessionRecord,
}

/// The result of a rate-limit count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestCount(pub u64);

/// Preferences keyed by the stable topic string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreferenceRows {
    /// The current values.
    pub values: NotificationPreferences,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(expires: &str, revoked: Option<&str>) -> SessionRecord {
        SessionRecord {
            session_id: "s".to_owned(),
            user_id: "u".to_owned(),
            token_hash: "h".to_owned(),
            kind: SessionKind::Browser,
            label: None,
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            last_used_at: None,
            expires_at: expires.to_owned(),
            revoked_at: revoked.map(str::to_owned),
        }
    }

    #[test]
    fn a_session_is_live_before_expiry_and_not_after() {
        assert!(session("2026-12-05T00:00:00Z", None).is_live("2026-12-04T12:00:00Z"));
        assert!(!session("2026-12-04T00:00:00Z", None).is_live("2026-12-04T00:00:00Z"));
        assert!(
            !session("2026-12-05T00:00:00Z", Some("2026-12-04T01:00:00Z"))
                .is_live("2026-12-04T12:00:00Z")
        );
    }
}
