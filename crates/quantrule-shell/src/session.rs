//! Where a command's gateway, profile, and token come from.
//!
//! The base URL and token are deployment configuration; the profile is
//! organisation. The precedence is fixed: an explicit `--profile` wins, then
//! `QUANTRULE_PROFILE`, then the locally stored default, then the profile
//! selected at sign-in, then `default`. An explicit `--token` wins, then
//! `QUANTRULE_TOKEN`/`QUANTRULE_TOKEN_FILE`, then the stored CLI session. A
//! stored value is never replaced because the server refused it; the refusal
//! must reach the operator.

use std::env;
use std::path::PathBuf;

use quantrule_api::ProfileId;

use crate::auth_store::{self, StoredSession};
use crate::client::{Client, DEFAULT_API_URL};
use crate::command::GlobalOptions;
use crate::error::RunError;
use crate::profile;
use crate::token::{self, BearerToken};

/// The environment variable that names the gateway base.
pub(crate) const API_URL_ENV: &str = "QUANTRULE_API_URL";
/// The environment variable that selects a profile.
pub(crate) const PROFILE_ENV: &str = "QUANTRULE_PROFILE";
/// The environment variable that names the shell's local state directory.
pub(crate) const HOME_ENV: &str = "QUANTRULE_HOME";

/// One shell session's transport configuration.
pub(crate) struct Session {
    base_url: String,
    explicit: Option<ProfileId>,
    environment: Option<ProfileId>,
    home: Option<PathBuf>,
    token: Option<BearerToken>,
    stored: Option<StoredSession>,
}

impl Session {
    /// Resolve the gateway URL and the profile precedence.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Usage`] when `--profile` is not a valid profile id,
    /// or when `QUANTRULE_TOKEN` is not UTF-8 or not a valid token. Returns
    /// [`RunError::Session`] when the stored session is malformed.
    pub(crate) fn new(globals: &GlobalOptions) -> Result<Self, RunError> {
        let base_url = env::var(API_URL_ENV)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| DEFAULT_API_URL.to_owned());
        let explicit = globals
            .profile
            .as_deref()
            .map(ProfileId::parse)
            .transpose()
            .map_err(|error| RunError::Usage(format!("--profile {error}")))?;
        let environment = env::var(PROFILE_ENV)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .map(|value| {
                ProfileId::parse(&value)
                    .map_err(|error| RunError::Usage(format!("{PROFILE_ENV} {error}")))
            })
            .transpose()?;
        let home = profile::home();
        let stored = match home.as_deref() {
            Some(home) => auth_store::load(home)?,
            None => None,
        };
        let environment_token = token::from_environment().map_err(RunError::Usage)?;
        let token = match &globals.token {
            Some(token) => Some(token.clone()),
            None => match environment_token {
                Some(token) => Some(token),
                None => stored
                    .as_ref()
                    .map(|session| {
                        BearerToken::parse(&session.token)
                            .map_err(|reason| RunError::Session(format!("stored session {reason}")))
                    })
                    .transpose()?,
            },
        };
        Ok(Self {
            base_url,
            explicit,
            environment,
            home,
            token,
            stored,
        })
    }

    /// The profile this session uses.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Profile`] when the stored default is malformed.
    pub(crate) fn profile(&self) -> Result<ProfileId, RunError> {
        if let Some(profile) = &self.explicit {
            return Ok(profile.clone());
        }
        if let Some(profile) = &self.environment {
            return Ok(profile.clone());
        }
        if let Some(home) = &self.home
            && let Some(profile) = profile::load(home)?
        {
            return Ok(profile);
        }
        if let Some(session) = &self.stored
            && let Ok(profile) = ProfileId::parse(&session.default_profile)
        {
            return Ok(profile);
        }
        Ok(ProfileId::default())
    }

    /// The stored CLI session token, when one is present and valid.
    #[must_use]
    pub(crate) fn stored_token(&self) -> Option<BearerToken> {
        self.stored
            .as_ref()
            .and_then(|session| BearerToken::parse(&session.token).ok())
    }

    /// The gateway base this session uses.
    #[must_use]
    pub(crate) fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Build the client for this session.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Session::profile`] and
    /// [`Client::new`].
    pub(crate) fn client(&self) -> Result<Client, RunError> {
        Client::new(self.base_url.clone(), self.profile()?, self.token.clone())
    }

    /// Store a new default profile.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Profile`] when no state directory can be resolved,
    /// and [`RunError::File`] when the file cannot be written.
    pub(crate) fn store_default(&self, profile: &ProfileId) -> Result<(), RunError> {
        let Some(home) = &self.home else {
            return Err(RunError::Profile(format!(
                "set {HOME_ENV}, HOME, or USERPROFILE before storing a default profile"
            )));
        };
        profile::store(home, profile)
    }

    /// Store a sign-in session and its default profile.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Profile`] when no state directory can be resolved,
    /// and [`RunError::File`] when the session or profile cannot be written.
    pub(crate) fn store_session(&self, session: &StoredSession) -> Result<(), RunError> {
        let Some(home) = &self.home else {
            return Err(RunError::Profile(format!(
                "set {HOME_ENV}, HOME, or USERPROFILE before storing a session"
            )));
        };
        auth_store::store(home, session)?;
        let profile = ProfileId::parse(&session.default_profile).map_err(|error| {
            RunError::Session(format!("the session profile is invalid: {error}"))
        })?;
        profile::store(home, &profile)
    }

    /// Remember which address a code was requested for.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Profile`] when no state directory can be resolved,
    /// and [`RunError::File`] when the file cannot be written.
    pub(crate) fn store_pending_email(&self, email: &str) -> Result<(), RunError> {
        let Some(home) = &self.home else {
            return Err(RunError::Profile(format!(
                "set {HOME_ENV}, HOME, or USERPROFILE before requesting a sign-in code"
            )));
        };
        auth_store::store_pending_email(home, email)
    }

    /// Read the address a code was requested for.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::File`] when the pending file exists but cannot be
    /// read.
    pub(crate) fn pending_email(&self) -> Result<Option<String>, RunError> {
        match &self.home {
            Some(home) => auth_store::load_pending_email(home),
            None => Ok(None),
        }
    }

    /// Remove the pending sign-in address.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::File`] when the file exists but cannot be removed.
    pub(crate) fn clear_pending_email(&self) -> Result<(), RunError> {
        match &self.home {
            Some(home) => auth_store::clear_pending_email(home),
            None => Ok(()),
        }
    }

    /// Remove the stored session and default profile.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Profile`] when no state directory is resolved, and
    /// [`RunError::File`] when a file exists but cannot be removed.
    pub(crate) fn clear_session(&self) -> Result<(), RunError> {
        let Some(home) = &self.home else {
            return Ok(());
        };
        auth_store::clear(home)?;
        let profile_path = home.join("profile");
        match std::fs::remove_file(&profile_path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(RunError::file(profile_path.display(), error)),
        }
    }
}
