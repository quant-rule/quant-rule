//! Run, model-input, and bundle identities for configuration files.
//!
//! The run fingerprint hashes the exact file bytes and content references so
//! the catalog, run record, and stage provenance name one value. The model
//! input hash covers only the data-version label, model config bytes, and
//! effective ladder, so strategy-only changes reuse a model artifact.

use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;

use quantrule_api::{Digest, RunArtifactReference};
use quantrule_data::Timeframe;
use serde_json::Value;

use super::data::DataConfig;
use super::error::ConfigError;
use super::path::file_name;
use super::run::{ConfigPaths, RUN_SCHEMA_V5};
use crate::pack::{ReferenceKind, RunReferences};

/// Recomputes a bundled run's catalog identity from its stored files.
///
/// The loader hashes the bytes it reads from disk. A service that receives the
/// bundle as a map must reach the same identity without materializing the files
/// and without trusting the recorded hash, so this is the one definition both
/// paths use.
///
/// # Errors
///
/// Returns a message when `run.json` is missing or malformed, when a file the
/// run names is absent, or when a v5 reference cannot be resolved.
pub fn fingerprint_bundle(
    files: &BTreeMap<String, String>,
    references: &[RunArtifactReference],
) -> Result<Digest, String> {
    let run_text = files
        .get("run.json")
        .ok_or_else(|| "the bundle has no run.json".to_owned())?;
    let run: Value =
        serde_json::from_str(run_text).map_err(|error| format!("run.json is not JSON: {error}"))?;
    let schema = run
        .get("schema")
        .and_then(Value::as_str)
        .ok_or_else(|| "run.json names no schema".to_owned())?;
    let data_key = run
        .get("data")
        .and_then(Value::as_str)
        .ok_or_else(|| "run.json names no data file".to_owned())?;
    let model_key = run
        .get("model")
        .and_then(Value::as_str)
        .ok_or_else(|| "run.json names no model file".to_owned())?;

    let mut keys = vec!["run.json", data_key, model_key];
    if schema != RUN_SCHEMA_V5 {
        for field in ["execution", "portfolio", "strategy"] {
            if let Some(key) = run.get(field).and_then(Value::as_str) {
                keys.push(key);
            }
        }
    }

    let mut bytes = Vec::new();
    for key in keys {
        let body = files
            .get(key)
            .ok_or_else(|| format!("the bundle has no {key}"))?;
        bytes.extend_from_slice(body.as_bytes());
        bytes.push(0);
    }
    if schema == RUN_SCHEMA_V5 {
        for kind in [
            ReferenceKind::ModelArtifact,
            ReferenceKind::StrategyPack,
            ReferenceKind::SignalArtifact,
            ReferenceKind::PortfolioPolicy,
            ReferenceKind::ExecutionModel,
        ] {
            if let Some(reference) = references.iter().find(|reference| reference.kind == kind) {
                bytes.extend_from_slice(kind.code().as_bytes());
                bytes.push(0);
                bytes.extend_from_slice(reference.hash.to_string().as_bytes());
                bytes.push(0);
            }
        }
    }
    Ok(Digest::sha256(&bytes))
}

/// The canonical SHA-256 identity of the legacy config file bytes.
///
/// The data service hashes the same files with the same order and a NUL
/// separator, so the catalog's `config_hash`, the run record, and the stage
/// provenance name one value. The hash is an identity, not a security
/// primitive; it is stable for the same bytes.
pub(super) fn fingerprint_legacy(paths: &ConfigPaths) -> Result<String, ConfigError> {
    let mut files: Vec<&PathBuf> = vec![&paths.run, &paths.data, &paths.model];
    if let Some(execution) = &paths.execution {
        files.push(execution);
    }
    if let Some(portfolio) = &paths.portfolio {
        files.push(portfolio);
    }
    if let Some(strategy) = &paths.strategy {
        files.push(strategy);
    }
    Ok(Digest::sha256(&file_bytes(&files)?).to_string())
}

/// The v5 identity: the run, data, and model files, then every content hash.
///
/// The run file already carries the references, so changing any pack or signal
/// changes the run bytes. The explicit tags keep the identity readable and make
/// the contribution of each reference independent of the run file's key order.
pub(super) fn fingerprint_v5(
    paths: &ConfigPaths,
    references: &RunReferences,
) -> Result<String, ConfigError> {
    let mut bytes = file_bytes(&[&paths.run, &paths.data, &paths.model])?;
    for (kind, reference) in references.each() {
        bytes.extend_from_slice(kind.code().as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(reference.hash.to_string().as_bytes());
        bytes.push(0);
    }
    Ok(Digest::sha256(&bytes).to_string())
}

fn file_bytes(files: &[&PathBuf]) -> Result<Vec<u8>, ConfigError> {
    let mut bytes = Vec::new();
    for path in files {
        let content = std::fs::read(path).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => ConfigError::missing_file(file_name(path)),
            _ => ConfigError::unreadable_file(file_name(path)),
        })?;
        bytes.extend_from_slice(&content);
        // A separator prevents the concatenation of two files from colliding
        // with a different split. The data service uses the same byte.
        bytes.push(0);
    }
    Ok(bytes)
}

/// The model-input identity: the data version label, the model config bytes,
/// the effective model ladder, the requested period bounds, and the timestamp
/// convention.
///
/// The full [`fingerprint_legacy`] and [`fingerprint_v5`] identities cover the
/// strategy and every pack, so they change when a research object changes. The
/// model artifact must survive that change; this hash covers only the inputs the
/// model consumes.
pub(super) fn model_input_hash(
    paths: &ConfigPaths,
    data: &DataConfig,
    model_ladder: Option<&[Timeframe]>,
) -> Result<String, ConfigError> {
    let model_bytes = std::fs::read(&paths.model).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => ConfigError::missing_file(file_name(&paths.model)),
        _ => ConfigError::unreadable_file(file_name(&paths.model)),
    })?;
    let ladder: Vec<String> = model_ladder
        .unwrap_or(&data.available_timeframes)
        .iter()
        .map(|timeframe| timeframe.code().to_owned())
        .collect();
    Ok(quantrule_api::model_input_hash(
        &data.data_version,
        &model_bytes,
        &ladder,
        data.from.as_deref(),
        data.to.as_deref(),
        &data.timestamp_convention,
    )
    .to_string())
}
