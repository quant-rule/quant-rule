//! The secret-file contract shared by runtime configuration and the gateway.
//!
//! A secret-bearing variable names an absolute file path; the value is read
//! once under the documented byte, newline, whitespace, and encoding rules.
//! This module owns the secret file seam and the bearer-token format check; it
//! never prints, hashes, or logs a secret value.

use std::io;
use std::path::Path;

use super::ConfigError;

/// The largest accepted secret file, in bytes.
pub const MAX_SECRET_FILE_BYTES: usize = 8 * 1024;
/// The minimum bearer-token length, in bytes.
pub const MIN_BEARER_TOKEN_BYTES: usize = 32;

/// Why a secret file or its contents were rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretError {
    /// The path is relative.
    NotAbsolute,
    /// The file cannot be read.
    Unreadable,
    /// The file is larger than [`MAX_SECRET_FILE_BYTES`].
    TooLarge,
    /// The bytes are not UTF-8.
    NotUtf8,
    /// The contents contain a NUL byte.
    Nul,
    /// The value is empty after the trailing newline is stripped.
    Empty,
    /// The value has leading or trailing whitespace.
    Whitespace,
    /// The value contains an embedded newline or carriage return.
    EmbeddedNewline,
    /// The file is accessible by group or others.
    Permissions,
}

impl SecretError {
    /// A stable reason, safe to log and use as a metric label.
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::NotAbsolute => "must be an absolute path",
            Self::Unreadable => "cannot be read",
            Self::TooLarge => "must be at most 8 KiB",
            Self::NotUtf8 => "must be UTF-8",
            Self::Nul => "must not contain NUL",
            Self::Empty => "must not be empty",
            Self::Whitespace => "must not have leading or trailing whitespace",
            Self::EmbeddedNewline => "must not contain an embedded newline",
            Self::Permissions => "must not be accessible by group or others",
        }
    }
}

/// Reads the bytes of one secret file.
///
/// The production implementation reads the filesystem; tests inject a map so a
/// test never touches `/run/secrets`. The reader is a seam, not a policy: path,
/// size, encoding, newline and whitespace rules are applied by
/// [`parse_secret_contents`] and [`read_secret_file`].
pub trait SecretFileReader: Send + Sync {
    /// Read the file at `path`.
    ///
    /// # Errors
    ///
    /// Returns the underlying I/O error.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
}

/// The production secret-file reader.
#[derive(Debug, Clone, Copy, Default)]
pub struct FileSecretReader;

/// The stable I/O error marker for a secret file with group/other permissions.
#[cfg(unix)]
fn permissions_denied() -> io::Error {
    io::Error::new(
        io::ErrorKind::PermissionDenied,
        SecretError::Permissions.reason(),
    )
}

impl SecretFileReader for FileSecretReader {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = std::fs::metadata(path)?;
            if metadata.permissions().mode() & 0o077 != 0 {
                return Err(permissions_denied());
            }
        }
        std::fs::read(path)
    }
}

/// A reader used by [`Config::from_map`], which cannot read files.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct UnreadableSecretFiles;

impl SecretFileReader for UnreadableSecretFiles {
    fn read(&self, _path: &Path) -> io::Result<Vec<u8>> {
        Err(io::Error::from(io::ErrorKind::NotFound))
    }
}

/// Parse one secret file's bytes under the documented file contract.
///
/// The contract strips exactly one trailing `\n` and an optional preceding
/// `\r`, then rejects an empty value, leading or trailing whitespace, an
/// embedded newline, a NUL and invalid UTF-8. The value itself is returned
/// unchanged. An error names the rule, never the value.
///
/// # Errors
///
/// Returns [`SecretError`] when the contents are outside the contract.
pub fn parse_secret_contents(contents: &[u8]) -> Result<String, SecretError> {
    if contents.len() > MAX_SECRET_FILE_BYTES {
        return Err(SecretError::TooLarge);
    }
    let text = std::str::from_utf8(contents).map_err(|_| SecretError::NotUtf8)?;
    if text.as_bytes().contains(&0) {
        return Err(SecretError::Nul);
    }
    let value = text
        .strip_suffix('\n')
        .map_or(text, |rest| rest.strip_suffix('\r').unwrap_or(rest));
    if value.trim().is_empty() {
        return Err(SecretError::Empty);
    }
    if value.trim() != value {
        return Err(SecretError::Whitespace);
    }
    if value.contains(['\n', '\r']) {
        return Err(SecretError::EmbeddedNewline);
    }
    Ok(value.to_owned())
}

/// Read and parse one secret file.
///
/// # Errors
///
/// Returns [`ConfigError::Secret`] naming the `_FILE` variable when the path is
/// relative, unreadable, or outside the file contract.
pub fn read_secret_file(
    name: &'static str,
    path: &Path,
    reader: &impl SecretFileReader,
) -> Result<String, ConfigError> {
    if !path.is_absolute() {
        return Err(ConfigError::Secret {
            name,
            reason: SecretError::NotAbsolute.reason(),
        });
    }
    let contents = reader.read(path).map_err(|error| ConfigError::Secret {
        name,
        reason: if error.kind() == io::ErrorKind::PermissionDenied {
            SecretError::Permissions.reason()
        } else {
            SecretError::Unreadable.reason()
        },
    })?;
    parse_secret_contents(&contents).map_err(|error| ConfigError::Secret {
        name,
        reason: error.reason(),
    })
}

/// Validate one bearer-token value.
///
/// The gateway compares the bytes after `Bearer `, so a token containing
/// whitespace or a control character can never match. A short value is refused
/// because the documented token is 256 bits rendered as lowercase hexadecimal.
///
/// # Errors
///
/// Returns a stable reason the value is not a token. The value itself is never
/// included.
pub fn validate_bearer_token(value: &str) -> Result<(), &'static str> {
    if value.len() < MIN_BEARER_TOKEN_BYTES {
        return Err("must be at least 32 characters");
    }
    if !value.bytes().all(|byte| (0x21..=0x7e).contains(&byte)) {
        return Err("must be visible ASCII without spaces");
    }
    Ok(())
}

/// Whether a URL authority carries userinfo.
///
/// A secret in an endpoint URL would end up in `Config` debug output, an error
/// message and a deployment descriptor. `QR_OBJECT_STORE_URL` therefore refuses
/// it and the credentials come from their own files.
pub(super) fn has_url_userinfo(value: &str) -> bool {
    let authority = value
        .split_once("://")
        .map_or(value, |(_scheme, rest)| rest)
        .split('/')
        .next()
        .unwrap_or_default();
    authority.contains('@')
}
