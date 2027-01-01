//! The shell's stored account session.
//!
//! The browser keeps an HttpOnly cookie. The shell cannot, so a CLI sign-in
//! writes an opaque bearer token to one file under `QUANTRULE_HOME`. The file is
//! mode 600, is never printed, and is read only when no explicit token or
//! environment token is present.

use std::fmt;
use std::fs;
use std::io::Write;
use std::path::Path;

use quantrule_api::ProfileId;

use crate::error::RunError;
use crate::token::BearerToken;

/// The file name inside the shell's home directory.
const SESSION_FILE: &str = "session.json";
/// The address a code was requested for, between `auth login` and `auth verify`.
const PENDING_FILE: &str = "pending-login.json";

/// Create the shell home private when this call creates it.
pub(crate) fn ensure_home(home: &Path) -> Result<(), RunError> {
    let created = !home.exists();
    fs::create_dir_all(home).map_err(|error| RunError::file(home.display(), error))?;
    #[cfg(unix)]
    if created {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(home, fs::Permissions::from_mode(0o700))
            .map_err(|error| RunError::file(home.display(), error))?;
    }
    Ok(())
}

/// Write one fresh private file. On Unix the mode is set before any bytes are
/// written, so another local user cannot read the token in a creation window.
/// `create_new` refuses an existing file or symlink on every platform.
pub(crate) fn write_private(path: &Path, body: &[u8]) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)?;
        file.write_all(body)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        file.write_all(body)?;
        Ok(())
    }
}

pub(crate) fn remove_file(path: &Path) -> Result<(), RunError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(RunError::file(path.display(), error)),
    }
}

/// Move one fresh private file into place, replacing any existing file.
///
/// Unix renames over the target atomically. Windows refuses to rename onto an
/// existing file, so the old file is removed first; recovery from a corrupt
/// session requires that overwrite to succeed there too.
pub(crate) fn replace_file(temporary: &Path, target: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    match fs::remove_file(target) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::rename(temporary, target)
}

/// One stored CLI session.
pub(crate) struct StoredSession {
    /// The opaque bearer token.
    pub(crate) token: String,
    /// The signed-in email.
    pub(crate) email: String,
    /// The stable user id.
    pub(crate) user_id: String,
    /// The profile the gateway selected at sign-in.
    pub(crate) default_profile: String,
}

impl fmt::Debug for StoredSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StoredSession")
            .field("token", &"<redacted>")
            .field("email", &self.email)
            .field("user_id", &self.user_id)
            .field("default_profile", &self.default_profile)
            .finish()
    }
}

fn parse_session(text: &str) -> Option<StoredSession> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    Some(StoredSession {
        token: value.get("token")?.as_str()?.to_owned(),
        email: value.get("email")?.as_str()?.to_owned(),
        user_id: value.get("user_id")?.as_str()?.to_owned(),
        default_profile: value.get("default_profile")?.as_str()?.to_owned(),
    })
}

/// Load the stored session, if one exists.
///
/// # Errors
///
/// Returns [`RunError::Session`] when the file exists but is not a valid session.
pub(crate) fn load(home: &Path) -> Result<Option<StoredSession>, RunError> {
    let path = home.join(SESSION_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(RunError::file(path.display(), error)),
    };
    let session: StoredSession = parse_session(&text).ok_or_else(|| {
        RunError::Session(format!(
            "the stored session in {} is not valid; sign in again or remove the file",
            path.display()
        ))
    })?;
    if BearerToken::parse(&session.token).is_err()
        || ProfileId::parse(&session.default_profile).is_err()
    {
        return Err(RunError::Session(format!(
            "the stored session in {} is invalid; sign in again or remove the file",
            path.display()
        )));
    }
    Ok(Some(session))
}

/// Write the session atomically with mode 600.
///
/// # Errors
///
/// Returns [`RunError::File`] when the directory or file cannot be written.
pub(crate) fn store(home: &Path, session: &StoredSession) -> Result<(), RunError> {
    ensure_home(home)?;
    let target = home.join(SESSION_FILE);
    let temporary = home.join("session.json.tmp");
    let body = serde_json::to_vec(&serde_json::json!({
        "token": session.token,
        "email": session.email,
        "user_id": session.user_id,
        "default_profile": session.default_profile,
    }))
    .map_err(|error| RunError::decode("the local session", error))?;
    // A crash can leave a private temp behind; remove it before the fresh
    // create so the next sign-in is not blocked.
    remove_file(&temporary)?;
    if let Err(error) = write_private(&temporary, &body) {
        let _ = fs::remove_file(&temporary);
        return Err(RunError::file(temporary.display(), error));
    }
    if let Err(error) = replace_file(&temporary, &target) {
        let _ = fs::remove_file(&temporary);
        return Err(RunError::file(target.display(), error));
    }
    Ok(())
}

/// Remove the stored session. A missing file is already logged out.
///
/// # Errors
///
/// Returns [`RunError::File`] when the file exists but cannot be removed.
pub(crate) fn clear(home: &Path) -> Result<(), RunError> {
    remove_file(&home.join(SESSION_FILE))?;
    remove_file(&home.join("session.json.tmp"))
}

/// Record the address a sign-in code was requested for.
///
/// # Errors
///
/// Returns [`RunError::File`] when the directory or file cannot be written.
pub(crate) fn store_pending_email(home: &Path, email: &str) -> Result<(), RunError> {
    ensure_home(home)?;
    let target = home.join(PENDING_FILE);
    let temporary = home.join("pending-login.json.tmp");
    let body = serde_json::to_vec(&serde_json::json!({ "email": email }))
        .map_err(|error| RunError::decode("the pending sign-in", error))?;
    remove_file(&temporary)?;
    if let Err(error) = write_private(&temporary, &body) {
        let _ = fs::remove_file(&temporary);
        return Err(RunError::file(temporary.display(), error));
    }
    if let Err(error) = replace_file(&temporary, &target) {
        let _ = fs::remove_file(&temporary);
        return Err(RunError::file(target.display(), error));
    }
    Ok(())
}

/// Read the address a sign-in code was requested for.
///
/// # Errors
///
/// Returns [`RunError::File`] when the file exists but cannot be read.
pub(crate) fn load_pending_email(home: &Path) -> Result<Option<String>, RunError> {
    let path = home.join(PENDING_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(RunError::file(path.display(), error)),
    };
    let value: serde_json::Value = serde_json::from_str(&text).map_err(|_| {
        RunError::Session(format!(
            "the pending sign-in in {} is not valid; run auth login again",
            path.display()
        ))
    })?;
    Ok(value
        .get("email")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned))
}

/// Remove the pending sign-in address.
///
/// # Errors
///
/// Returns [`RunError::File`] when the file exists but cannot be removed.
pub(crate) fn clear_pending_email(home: &Path) -> Result<(), RunError> {
    remove_file(&home.join(PENDING_FILE))?;
    remove_file(&home.join("pending-login.json.tmp"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("quantrule-session-{}-{name}", std::process::id()))
    }

    fn session() -> StoredSession {
        StoredSession {
            token: "qrs_example_token_0123456789abcdef".to_owned(),
            email: "alice@quantrule.test".to_owned(),
            user_id: "u1".to_owned(),
            default_profile: "alice".to_owned(),
        }
    }

    #[test]
    fn a_session_round_trips_with_owner_only_permissions() {
        let home = home("round-trip");
        let _ = fs::remove_dir_all(&home);
        store(&home, &session()).expect("store");
        assert_eq!(
            load(&home).expect("load").expect("some").email,
            "alice@quantrule.test"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(home.join(SESSION_FILE))
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
            let home_mode = fs::metadata(&home)
                .expect("home metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(home_mode, 0o700);
        }
        clear(&home).expect("clear");
        assert!(load(&home).expect("missing").is_none());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn a_failed_store_removes_the_private_temp() {
        let home = home("failed-store");
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(home.join(SESSION_FILE)).expect("target directory");
        assert!(store(&home, &session()).is_err());
        assert!(!home.join("session.json.tmp").exists());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn a_crash_temp_is_removed_before_a_new_store() {
        let home = home("stale-temp");
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(&home).expect("dir");
        fs::write(home.join("session.json.tmp"), "stale").expect("stale temp");
        store(&home, &session()).expect("store");
        assert!(!home.join("session.json.tmp").exists());
        clear(&home).expect("clear");
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn debug_never_renders_the_token() {
        let rendered = format!("{:?}", session());
        assert!(!rendered.contains("qrs_example"), "{rendered}");
    }

    #[test]
    fn a_malformed_file_is_reported() {
        let home = home("malformed");
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(&home).expect("dir");
        fs::write(home.join(SESSION_FILE), "{").expect("write");
        assert!(load(&home).is_err());
        let _ = fs::remove_dir_all(&home);
    }

    #[test]
    fn a_new_session_replaces_a_corrupt_file() {
        let home = home("replace-corrupt");
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(&home).expect("dir");
        fs::write(home.join(SESSION_FILE), "{").expect("write");
        store(&home, &session()).expect("store over the corrupt file");
        assert_eq!(
            load(&home).expect("load").expect("some").email,
            "alice@quantrule.test"
        );
        let _ = fs::remove_dir_all(&home);
    }
}
