//! The local default profile.
//!
//! The shell stores one profile id, and only when the operator chose it with
//! `profile use`. A `--profile` flag always wins and is never written here: a
//! one-off call must not change the next session. The file is a convenience,
//! not a source of truth; the server decides whether the profile exists.

use std::fs;
use std::path::{Path, PathBuf};

use quantrule_api::ProfileId;

use crate::auth_store::{ensure_home, remove_file, replace_file, write_private};
use crate::error::RunError;

/// The file name inside the shell's home directory.
const PROFILE_FILE: &str = "profile";

/// The shell's state directory, from `QUANTRULE_HOME`, `HOME`, `USERPROFILE`,
/// or `HOMEDRIVE` + `HOMEPATH`, in that order.
///
/// `QUANTRULE_HOME` names the directory itself, so a test can keep its state in
/// a temporary directory without touching the operator's home. Windows
/// PowerShell sets neither `HOME` nor a POSIX home; it sets `USERPROFILE`, and a
/// service account may set only `HOMEDRIVE` and `HOMEPATH`.
pub(crate) fn home() -> Option<PathBuf> {
    resolve_home(
        std::env::var_os("QUANTRULE_HOME").map(PathBuf::from),
        std::env::var_os("HOME").map(PathBuf::from),
        std::env::var_os("USERPROFILE").map(PathBuf::from),
        std::env::var_os("HOMEDRIVE").map(PathBuf::from),
        std::env::var_os("HOMEPATH").map(PathBuf::from),
    )
}

/// Resolve the state directory from one value per source.
///
/// The function is pure so the precedence is tested without mutating the
/// process environment.
pub(crate) fn resolve_home(
    quantrule_home: Option<PathBuf>,
    home: Option<PathBuf>,
    user_profile: Option<PathBuf>,
    home_drive: Option<PathBuf>,
    home_path: Option<PathBuf>,
) -> Option<PathBuf> {
    let non_empty = |path: PathBuf| (!path.as_os_str().is_empty()).then_some(path);
    if let Some(path) = quantrule_home.and_then(non_empty) {
        return Some(path);
    }
    if let Some(path) = home.and_then(non_empty) {
        return Some(path.join(".quantrule"));
    }
    if let Some(path) = user_profile.and_then(non_empty) {
        return Some(path.join(".quantrule"));
    }
    match (
        home_drive.and_then(non_empty),
        home_path.and_then(non_empty),
    ) {
        (Some(drive), Some(path)) => Some(drive.join(path).join(".quantrule")),
        _ => None,
    }
}

/// Read the stored profile, or `None` when no default was chosen.
///
/// # Errors
///
/// Returns [`RunError::Profile`] when the file is unreadable or does not hold a
/// valid profile id. A malformed default is reported rather than replaced, so a
/// typo cannot silently move the next request to another profile.
pub(crate) fn load(home: &Path) -> Result<Option<ProfileId>, RunError> {
    let path = home.join(PROFILE_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(RunError::file(path.display(), error)),
    };
    let value = text.trim();
    if value.is_empty() {
        return Ok(None);
    }
    ProfileId::parse(value).map(Some).map_err(|error| {
        RunError::Profile(format!(
            "the stored profile in {} is invalid: {error}",
            path.display()
        ))
    })
}

/// Write the default profile atomically.
///
/// # Errors
///
/// Returns [`RunError::file`] when the directory or the file cannot be written.
pub(crate) fn store(home: &Path, profile: &ProfileId) -> Result<(), RunError> {
    ensure_home(home)?;
    let target = home.join(PROFILE_FILE);
    let temporary = home.join(format!("{PROFILE_FILE}.tmp"));
    // Use the same fresh exclusive temp writer as the stored session. Removing
    // a stale temp first also unlinks a planted symlink without touching its
    // target; `create_new` then refuses a concurrent replacement.
    remove_file(&temporary)?;
    let body = format!("{profile}\n");
    if let Err(error) = write_private(&temporary, body.as_bytes()) {
        let _ = fs::remove_file(&temporary);
        return Err(RunError::file(temporary.display(), error));
    }
    if let Err(error) = replace_file(&temporary, &target) {
        let _ = fs::remove_file(&temporary);
        return Err(RunError::file(target.display(), error));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{load, resolve_home, store};
    use quantrule_api::ProfileId;
    use std::path::PathBuf;

    fn temporary_home(name: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("quantrule-profile-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn the_state_directory_prefers_quantrule_home_then_home_then_windows() {
        let quantrule = Some(PathBuf::from("/state"));
        let home = Some(PathBuf::from("/home/operator"));
        let user_profile = Some(PathBuf::from("C:\\Users\\operator"));
        let drive = Some(PathBuf::from("C:"));
        let path = Some(PathBuf::from("\\Users\\operator"));
        let windows = user_profile
            .clone()
            .expect("a Windows profile")
            .join(".quantrule");
        let drive_path = drive
            .clone()
            .expect("a drive")
            .join(path.clone().expect("a path"))
            .join(".quantrule");

        assert_eq!(
            resolve_home(
                quantrule.clone(),
                home.clone(),
                user_profile.clone(),
                drive.clone(),
                path.clone()
            ),
            Some(PathBuf::from("/state"))
        );
        assert_eq!(
            resolve_home(
                None,
                home,
                user_profile.clone(),
                drive.clone(),
                path.clone()
            ),
            Some(PathBuf::from("/home/operator/.quantrule"))
        );
        assert_eq!(
            resolve_home(None, None, user_profile, drive.clone(), path.clone()),
            Some(windows)
        );
        assert_eq!(
            resolve_home(None, None, None, drive, path),
            Some(drive_path)
        );
        assert_eq!(resolve_home(None, None, None, None, None), None);
    }

    #[test]
    fn an_empty_quantrule_home_falls_through_to_home() {
        assert_eq!(
            resolve_home(
                Some(PathBuf::new()),
                Some(PathBuf::from("/home/operator")),
                None,
                None,
                None
            ),
            Some(PathBuf::from("/home/operator/.quantrule"))
        );
    }

    #[test]
    fn a_missing_file_means_no_default() {
        let home = temporary_home("missing");
        assert_eq!(load(&home).expect("a missing file is not an error"), None);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_stored_profile_round_trips() {
        let home = temporary_home("round-trip");
        let profile = ProfileId::parse("research").expect("valid profile");
        store(&home, &profile).expect("the profile is stored");
        assert_eq!(load(&home).expect("the profile loads"), Some(profile));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_malformed_default_is_reported_and_not_replaced() {
        let home = temporary_home("malformed");
        store(&home, &ProfileId::parse("research").expect("valid profile"))
            .expect("the directory exists");
        std::fs::write(home.join("profile"), "Not A Profile\n").expect("the fixture is written");
        let error = load(&home).expect_err("a malformed value must fail");
        assert!(error.to_string().contains("is invalid"), "{error}");
        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_temp_path_does_not_clobber_its_target() {
        let home = temporary_home("symlink-temp");
        let sentinel = temporary_home("symlink-sentinel");
        std::fs::create_dir_all(&home).expect("home");
        std::fs::write(&sentinel, b"sentinel bytes").expect("sentinel");
        std::os::unix::fs::symlink(&sentinel, home.join("profile.tmp")).expect("symlink");
        let profile = ProfileId::parse("research").expect("valid profile");
        store(&home, &profile).expect("the profile is stored");
        assert_eq!(
            std::fs::read(&sentinel).expect("sentinel readable"),
            b"sentinel bytes"
        );
        assert_eq!(load(&home).expect("the profile loads"), Some(profile));
        let _ = std::fs::remove_dir_all(&home);
        let _ = std::fs::remove_file(&sentinel);
    }
}
