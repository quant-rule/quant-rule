//! Manifest and provenance serialization for a backtest bundle.
//!
//! The helpers read each stage's provenance and write the backtest manifest and
//! stage provenance. They compute no engine value and define no artifact order
//! beyond the fixed stage list.

use std::path::Path;

use serde_json::{Value, json};

use crate::config::RunConfig;

use super::BacktestRunError;

/// One stage's provenance summary for the backtest manifest.
pub(super) struct StageInfo {
    stage: &'static str,
    artifact: &'static str,
    schema: String,
    data_version: String,
    config_id: String,
    hash: String,
}

/// Read one stage's provenance summary from the bundle root.
pub(super) fn stage_info(
    root: &Path,
    stage: &'static str,
    artifact: &'static str,
) -> Result<StageInfo, BacktestRunError> {
    let path = root.join(stage).join("provenance.json");
    let text = std::fs::read_to_string(&path).map_err(|error| BacktestRunError::Manifest {
        path: path.clone(),
        message: error.to_string(),
    })?;
    let value: Value = serde_json::from_str(&text).map_err(|error| BacktestRunError::Manifest {
        path: path.clone(),
        message: format!("not JSON: {error}"),
    })?;
    let object = value
        .as_object()
        .ok_or_else(|| BacktestRunError::Manifest {
            path: path.clone(),
            message: "the provenance root is not an object".to_owned(),
        })?;
    let schema = object
        .get("schema")
        .and_then(Value::as_str)
        .ok_or_else(|| BacktestRunError::Manifest {
            path: path.clone(),
            message: "schema is missing".to_owned(),
        })?
        .to_owned();
    let data_version = object
        .get("data_version")
        .and_then(Value::as_str)
        .ok_or_else(|| BacktestRunError::Manifest {
            path: path.clone(),
            message: "data_version is missing".to_owned(),
        })?
        .to_owned();
    let config_id = object
        .get("config_id")
        .or_else(|| object.get("config_hash"))
        .and_then(Value::as_str)
        .ok_or_else(|| BacktestRunError::Manifest {
            path: path.clone(),
            message: "config identity is missing".to_owned(),
        })?
        .to_owned();
    let hash = crate::fingerprint::fnv1a(text.as_bytes());
    Ok(StageInfo {
        stage,
        artifact,
        schema,
        data_version,
        config_id,
        hash,
    })
}

/// Render the backtest manifest bytes.
pub(super) fn manifest_bytes(
    config: &RunConfig,
    strategy_config_id: &str,
    data_version_digest: Option<&str>,
    stages: &[StageInfo],
) -> Result<Vec<u8>, BacktestRunError> {
    let mut value = json!({
        "schema": "quantrule.backtest-manifest/v1",
        "run": config.name,
        "data_version": config.data.data_version,
        "data_version_digest": data_version_digest,
        "config_id": config.config_hash,
        "model_input_hash": config.model_input_hash,
        "strategy_config_id": strategy_config_id,
        "code_commit": "unknown",
        "seed": Value::Null,
        "period": {
            "from": config.data.from,
            "to": config.data.to,
        },
        "stage_order": ["model", "strategy", "execution", "portfolio"],
        "stages": stages.iter().map(|stage| json!({
            "stage": stage.stage,
            "path": stage.stage,
            "provenance": format!("{}/provenance.json", stage.stage),
            "provenance_hash": stage.hash,
        })).collect::<Vec<Value>>(),
    });
    if let Some(references) = config.references_provenance() {
        value["references"] = references;
    }
    let mut bytes = serde_json::to_vec(&value).map_err(BacktestRunError::Json)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Render the backtest stage provenance bytes.
pub(super) fn backtest_provenance_bytes(
    config: &RunConfig,
    data_version_digest: Option<&str>,
    stages: &[StageInfo],
) -> Result<Vec<u8>, BacktestRunError> {
    let mut value = json!({
        "schema": "quantrule.stage-provenance/v1",
        "stage": "backtest",
        "artifact": "backtest",
        "data_version": config.data.data_version,
        "data_version_digest": data_version_digest,
        "config_id": config.config_hash,
        "code_commit": "unknown",
        "source_artifacts": stages.iter().map(|stage| json!({
            "stage": stage.stage,
            "artifact": stage.artifact,
            "schema": stage.schema,
            "data_version": stage.data_version,
            "config_id": stage.config_id,
        })).collect::<Vec<Value>>(),
        "seed": Value::Null,
        "period": {
            "from": config.data.from,
            "to": config.data.to,
        },
        "artifacts": ["manifest.json", "model", "strategy", "execution", "portfolio", "provenance.json"],
    });
    if let Some(references) = config.references_provenance() {
        value["references"] = references;
    }
    let mut bytes = serde_json::to_vec(&value).map_err(BacktestRunError::Json)?;
    bytes.push(b'\n');
    Ok(bytes)
}
