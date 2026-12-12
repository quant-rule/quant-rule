//! Email accounts, sessions, and the gateway identity boundary.
//!
//! The gateway is the only public surface. In accounts mode every profile-scoped
//! request must resolve a session, and the profile header must name a profile
//! owned by that session's user. The data plane already scopes records by
//! `profile_id`; this module supplies the missing ownership check.

pub mod limiter;
pub mod mailer;
pub mod middleware;
pub mod model;
pub mod retention;
pub mod routes;
pub mod store;
pub mod token;

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use quantrule_api::AuthMode;

use crate::config::AuthConfig;
use mailer::Mailer;
use model::{SessionRecord, UserRecord};
use store::AuthStore;
use token::TokenFactory;

/// The cookie a browser session uses.
pub const SESSION_COOKIE: &str = "qr_session";
/// The header a CLI sets so the verify response carries a bearer token.
pub const LOGIN_CLIENT_HEADER: &str = "x-quantrule-client";

/// The account services a gateway can use.
pub struct AuthState {
    /// Users, sessions, login tokens, and preferences.
    pub store: Arc<dyn AuthStore>,
    /// The mail transport; absent only when accounts are disabled.
    pub mailer: Option<Arc<dyn Mailer>>,
    /// Gateway identity configuration.
    pub config: AuthConfig,
    /// Opaque credential generation.
    pub tokens: Arc<dyn TokenFactory>,
    /// The bounded verify-attempt window for this replica.
    pub verify_limiter: Arc<limiter::AttemptLimiter>,
}

impl std::fmt::Debug for AuthState {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AuthState")
            .field("mode", &self.config.mode)
            .field("mailer", &self.mailer.is_some())
            .finish_non_exhaustive()
    }
}

/// The authenticated principal a request carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CurrentUser {
    /// The user.
    pub user: UserRecord,
    /// The session the credential resolved.
    pub session: SessionRecord,
}

/// The active mode a state reports.
#[must_use]
pub fn mode(state: &AuthState) -> AuthMode {
    state.config.mode
}

/// The current UTC instant in seconds, read only at the service boundary.
///
/// # Errors
///
/// Returns a human message when the host clock is before the Unix epoch.
pub fn now_seconds() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|_| "the system clock is before the Unix epoch".to_owned())
}

/// Format an instant that is `offset` seconds from `now`.
#[must_use]
pub fn shifted(now: u64, offset: i64) -> String {
    if offset >= 0 {
        quantrule_runtime::clock::rfc3339(now.saturating_add(offset as u64))
    } else {
        quantrule_runtime::clock::rfc3339(now.saturating_sub(offset.unsigned_abs()))
    }
}

/// The normalized email local part, used as a personal profile name.
#[must_use]
pub fn email_local_part(email: &str) -> String {
    email
        .split_once('@')
        .map(|(local, _)| local)
        .filter(|local| !local.is_empty())
        .unwrap_or("personal")
        .to_owned()
}
