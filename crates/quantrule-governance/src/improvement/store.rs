//! Shared improvement run-store helpers: schemas, JSON, and run dates.
//!
//! The v3 improvement run is a research record in the evidence service. This
//! module keeps only the historical v2 manifest/index helpers the governance
//! checks still read; it writes no run store.

use std::fs;
use std::path::Path;

use serde_json::Value;

/// The historical v2 improvement manifest schema.
pub const MANIFEST_SCHEMA: &str = "quantrule.improvement-run/v2";
/// The v2 improvement index schema.
pub const INDEX_SCHEMA: &str = "quantrule.improvement-index/v1";
/// The tiers a historical or v3 improvement record may name.
pub const TIERS: [&str; 3] = ["model", "strategy", "portfolio"];

/// Read one JSON document.
///
/// # Errors
///
/// Returns a message when the file cannot be read or parsed.
pub fn read_json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|error| format!("{}: invalid JSON: {error}", path.display()))
}

/// Write stable pretty JSON with a trailing newline.
///
/// # Errors
///
/// Returns a message when the parent or file cannot be written.
pub fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("{}: cannot encode JSON: {error}", path.display()))?;
    fs::write(path, format!("{text}\n"))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Render a value as compact JSON.
#[must_use]
pub fn compact_json(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// Extract the date segment from a historical run id.
///
/// # Errors
///
/// Returns a message when the run id does not match the schema.
pub fn run_date(run_id: &str) -> Result<String, String> {
    let parts: Vec<&str> = run_id.split('-').collect();
    if parts.len() != 5 || !matches!(parts[0], "MODEL" | "STRATEGY" | "PORTFOLIO") {
        return Err(format!("run_id is not valid: {run_id:?}"));
    }
    Ok(format!("{}-{}-{}", parts[1], parts[2], parts[3]))
}
