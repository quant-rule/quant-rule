//! Assessment manifest parsing and validation.
//!
//! A manifest freezes an expert-assessment dossier: the snapshot commit, the
//! briefing, the ordered files that must appear in full, the exclusions, and
//! the output paths. It is the input contract for the assessment builder and
//! the record the assessments checker validates.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path};

use serde_json::Value;

/// One ordered part of a dossier.
#[derive(Debug, Clone)]
pub(crate) struct Part {
    pub(crate) title: String,
    pub(crate) files: Vec<String>,
}

/// One documented exclusion.
#[derive(Debug, Clone)]
pub(crate) struct Excluded {
    pub(crate) path: String,
    pub(crate) reason: String,
}

/// The resolved assessment manifest.
#[derive(Debug, Clone)]
pub(crate) struct Manifest {
    pub(crate) id: String,
    pub(crate) date: String,
    pub(crate) status: String,
    pub(crate) audience: String,
    pub(crate) subject: String,
    pub(crate) title: String,
    pub(crate) briefing: String,
    pub(crate) snapshot_commit: String,
    pub(crate) release: Option<String>,
    pub(crate) model: Option<String>,
    pub(crate) registry: Option<String>,
    pub(crate) parts: Vec<Part>,
    pub(crate) excluded: Vec<Excluded>,
    pub(crate) md_output: String,
    pub(crate) pdf_output: String,
}

const STATUSES: [&str; 5] = ["draft", "sent", "answered", "closed", "superseded"];
const AUDIENCES: [&str; 4] = ["quant", "cs-architecture", "security", "full"];
const SENSITIVE_PREFIXES: [&str; 8] = [
    "secrets/",
    "secret/",
    "data/sources/",
    "target/",
    "node_modules/",
    ".git/",
    "private/",
    "reference-keys/",
];

/// Load and validate a manifest from disk.
pub(crate) fn load(path: &Path) -> Result<Manifest, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
    parse(&value)
}

/// Validate one manifest JSON value.
pub(crate) fn parse(value: &Value) -> Result<Manifest, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "assessment manifest must be an object".to_owned())?;
    if object.get("schema").and_then(Value::as_str) != Some("quantrule.assessment/v1") {
        return Err("assessment manifest schema must be quantrule.assessment/v1".to_owned());
    }
    let id = required_string(object, "id")?;
    validate_id(&id)?;
    let date = required_string(object, "date")?;
    if !is_date(&date) || date != id[7..17] {
        return Err("assessment date must be YYYY-MM-DD and match the id date".to_owned());
    }
    let status = required_string(object, "status")?;
    if !STATUSES.contains(&status.as_str()) {
        return Err(format!("assessment status {status} is not valid"));
    }
    let audience = required_string(object, "audience")?;
    if !AUDIENCES.contains(&audience.as_str()) {
        return Err(format!("assessment audience {audience} is not valid"));
    }
    let subject = required_string(object, "subject")?;
    let title = required_string(object, "title")?;
    let briefing = required_string(object, "briefing")?;
    validate_path(&briefing)?;
    let snapshot = object
        .get("snapshot")
        .and_then(Value::as_object)
        .ok_or_else(|| "assessment snapshot must be an object".to_owned())?;
    let snapshot_commit = required_string(snapshot, "commit")?;
    if snapshot_commit.len() != 40 || !snapshot_commit.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("assessment snapshot.commit must be 40 hex characters".to_owned());
    }
    let release = optional_string(snapshot, "release");
    let model = optional_string(snapshot, "model");
    let registry = optional_string(snapshot, "registry");
    let parts_value = object
        .get("parts")
        .and_then(Value::as_array)
        .ok_or_else(|| "assessment parts must be an array".to_owned())?;
    if parts_value.is_empty() {
        return Err("assessment parts must not be empty".to_owned());
    }
    let mut parts = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, part_value) in parts_value.iter().enumerate() {
        let part = part_value
            .as_object()
            .ok_or_else(|| format!("assessment parts[{index}] must be an object"))?;
        let title = required_string(part, "title")?;
        let files = part
            .get("files")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("assessment parts[{index}].files must be an array"))?;
        if files.is_empty() {
            return Err(format!("assessment parts[{index}].files must not be empty"));
        }
        let mut resolved = Vec::new();
        for file in files {
            let file = file
                .as_str()
                .ok_or_else(|| format!("assessment parts[{index}] file must be a string"))?;
            validate_path(file)?;
            reject_sensitive(file)?;
            if !seen.insert(file.to_owned()) {
                return Err(format!("assessment file {file} is repeated"));
            }
            resolved.push(file.to_owned());
        }
        parts.push(Part {
            title,
            files: resolved,
        });
    }
    let mut excluded = Vec::new();
    if let Some(values) = object.get("excluded") {
        let values = values
            .as_array()
            .ok_or_else(|| "assessment excluded must be an array".to_owned())?;
        for (index, value) in values.iter().enumerate() {
            let item = value
                .as_object()
                .ok_or_else(|| format!("assessment excluded[{index}] must be an object"))?;
            let path = required_string(item, "path")?;
            validate_path(&path)?;
            let reason = required_string(item, "reason")?;
            excluded.push(Excluded { path, reason });
        }
    }
    let outputs = object
        .get("outputs")
        .and_then(Value::as_object)
        .ok_or_else(|| "assessment outputs must be an object".to_owned())?;
    let md_output = required_string(outputs, "md")?;
    let pdf_output = required_string(outputs, "pdf")?;
    validate_path(&md_output)?;
    validate_path(&pdf_output)?;
    if !md_output.ends_with(".md") || !pdf_output.ends_with(".pdf") {
        return Err("assessment outputs must be a .md file and a .pdf file".to_owned());
    }
    Ok(Manifest {
        id,
        date,
        status,
        audience,
        subject,
        title,
        briefing,
        snapshot_commit,
        release,
        model,
        registry,
        parts,
        excluded,
        md_output,
        pdf_output,
    })
}

/// Reject a path that is absolute, escapes the repository, or is sensitive.
pub(crate) fn validate_path(path: &str) -> Result<(), String> {
    if path.trim().is_empty() {
        return Err("assessment path must not be empty".to_owned());
    }
    let candidate = Path::new(path);
    if candidate.is_absolute() {
        return Err(format!("assessment path {path} must be repo-relative"));
    }
    for component in candidate.components() {
        match component {
            Component::Normal(_) => {}
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("assessment path {path} escapes the repository"));
            }
        }
    }
    if path.contains('\\') {
        return Err(format!("assessment path {path} must use POSIX separators"));
    }
    Ok(())
}

/// Reject secrets, raw candle data, and generated directories.
pub(crate) fn reject_sensitive(path: &str) -> Result<(), String> {
    let lower = path.to_ascii_lowercase();
    if SENSITIVE_PREFIXES
        .iter()
        .any(|prefix| lower.starts_with(prefix))
    {
        return Err(format!(
            "assessment path {path} is excluded by the inclusion policy"
        ));
    }
    if lower.ends_with(".env")
        || lower.contains("/.env")
        || lower.ends_with(".pem")
        || lower.ends_with(".key")
        || lower.ends_with(".p12")
    {
        return Err(format!(
            "assessment path {path} looks like a credential or private key"
        ));
    }
    Ok(())
}

/// The assessment id must be `ASSESS-YYYY-MM-DD-NN`.
pub(crate) fn validate_id(id: &str) -> Result<(), String> {
    let bytes = id.as_bytes();
    let shape = bytes.len() == 20
        && id.starts_with("ASSESS-")
        && bytes[7..11].iter().all(u8::is_ascii_digit)
        && bytes[11] == b'-'
        && bytes[12..14].iter().all(u8::is_ascii_digit)
        && bytes[14] == b'-'
        && bytes[15..17].iter().all(u8::is_ascii_digit)
        && bytes[17] == b'-'
        && bytes[18..20].iter().all(u8::is_ascii_digit);
    if !shape {
        return Err(format!(
            "assessment id {id} must match ASSESS-YYYY-MM-DD-NN"
        ));
    }
    Ok(())
}

pub(crate) fn is_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let Ok(month) = value[5..7].parse::<u8>() else {
        return false;
    };
    let Ok(day) = value[8..10].parse::<u8>() else {
        return false;
    };
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

fn required_string(object: &serde_json::Map<String, Value>, key: &str) -> Result<String, String> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("assessment field {key} must be a non-empty string"))
}

fn optional_string(object: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    object
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned)
}
