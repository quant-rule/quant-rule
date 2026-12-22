//! Config path resolution and safe error labels.
//!
//! A `run.json` reference is a name inside the bundle. An absolute path or a
//! `..` component is refused before the loader reads it, so an uploaded bundle
//! cannot escape its staging root.

use std::path::{Component, Path, PathBuf};

use super::error::ConfigError;

/// The file's own name, for an error message that never prints its path.
pub(super) fn file_name(path: &Path) -> &str {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("run.json")
}

/// Resolve one config reference inside the run file's directory.
pub(super) fn referenced_path(
    base: &Path,
    name: &str,
    run_name: &str,
    field: &str,
) -> Result<PathBuf, ConfigError> {
    let path = Path::new(name);
    if path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_) | Component::CurDir))
    {
        return Err(ConfigError::range(
            run_name,
            field,
            "a relative path inside the config directory",
            name,
        ));
    }
    Ok(base.join(path))
}

/// The referenced name's final component, for the same reason.
pub(super) fn display(name: &str) -> &str {
    Path::new(name)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(name)
}
