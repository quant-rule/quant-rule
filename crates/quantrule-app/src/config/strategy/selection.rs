//! Model-selection, baseline, and claim-composition parsing for strategy v12.
//!
//! Kept separate from the strategy parser so each file stays cohesive and
//! under the source-size limit.

use quantrule_api::{Identity, IdentityKind};
use serde_json::{Map, Value};

use super::super::error::ConfigError;
use super::super::read::{self, ROOT};

pub(super) fn parse_model_selection(
    file: &str,
    object: &Map<String, Value>,
) -> Result<Vec<String>, ConfigError> {
    let values = read::array(file, "$.models", read::field(file, ROOT, object, "models")?)?;
    if values.is_empty() {
        return Err(ConfigError::range(
            file,
            "$.models",
            "a non-empty selection of executable domain models",
            "[]",
        ));
    }
    let mut selected = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let path = read::index("$.models", index);
        let text = read::non_empty_string(file, &path, value)?;
        let identity = Identity::parse(text).map_err(|error| {
            ConfigError::range(
                file,
                &path,
                &format!("model:<line>@<YYYY-MM-DD> ({})", error.reason()),
                text,
            )
        })?;
        if identity.kind() != IdentityKind::Model {
            return Err(ConfigError::range(
                file,
                &path,
                "model:<line>@<YYYY-MM-DD>",
                text,
            ));
        }
        if quantrule_model::portfolio::candidate_model(identity.line()).is_none() {
            return Err(ConfigError::range(
                file,
                &path,
                "a candidate domain-model line",
                identity.line(),
            ));
        }
        if !quantrule_model::portfolio::is_executable_model(identity.line()) {
            return Err(ConfigError::range(
                file,
                &path,
                "an executable domain model",
                identity.line(),
            ));
        }
        if identity.line() == "liquidation-pressure"
            && !quantrule_backtest::strategy::registry::has_eligible_claim_for_model(
                identity.line(),
            )
        {
            return Err(ConfigError::range(
                file,
                &path,
                "an accepted eligible claim for the selected model line",
                "diagnostic-only",
            ));
        }
        if selected.iter().any(|existing| existing == text) {
            return Err(ConfigError::range(
                file,
                &path,
                "a unique selected model identity",
                text,
            ));
        }
        selected.push(text.to_owned());
    }
    Ok(selected)
}

pub(super) fn parse_model_baselines(
    file: &str,
    object: &Map<String, Value>,
    selection: &[String],
) -> Result<Vec<(String, String)>, ConfigError> {
    let value = read::field(file, ROOT, object, "model_baselines").map_err(|_| {
        ConfigError::range(
            file,
            "$.model_baselines",
            "a baseline reference for every selected model (model-baseline-missing)",
            "missing",
        )
    })?;
    let map = read::object(file, "$.model_baselines", value)?;
    let mut baselines = Vec::with_capacity(selection.len());
    for model in selection {
        let path = read::child("$.model_baselines", model);
        let baseline_value = map.get(model).ok_or_else(|| {
            ConfigError::range(
                file,
                &path,
                "an exact baseline reference for every selected model (model-baseline-missing)",
                "missing",
            )
        })?;
        let baseline = read::non_empty_string(file, &path, baseline_value)?;
        if baseline.contains('/') || baseline.contains('\\') {
            return Err(ConfigError::range(
                file,
                &path,
                "a baseline reference, not a path",
                baseline,
            ));
        }
        baselines.push((model.clone(), baseline.to_owned()));
    }
    for key in map.keys() {
        if !selection.iter().any(|model| model == key) {
            return Err(ConfigError::range(
                file,
                &read::child("$.model_baselines", key),
                "a baseline only for a selected model",
                key,
            ));
        }
    }
    Ok(baselines)
}

pub(super) fn parse_claim_compositions(
    file: &str,
    object: &Map<String, Value>,
) -> Result<Vec<(String, String)>, ConfigError> {
    let Some(value) = object.get("claim_compositions") else {
        return Ok(Vec::new());
    };
    let pairs = read::array(file, "$.claim_compositions", value)?;
    let mut compositions = Vec::with_capacity(pairs.len());
    for (index, pair) in pairs.iter().enumerate() {
        let path = read::index("$.claim_compositions", index);
        let items = read::array(file, &path, pair)?;
        if items.len() != 2 {
            return Err(ConfigError::range(
                file,
                &path,
                "a two-claim composition pair",
                &items.len().to_string(),
            ));
        }
        let left = read::non_empty_string(file, &read::index(&path, 0), &items[0])?;
        let right = read::non_empty_string(file, &read::index(&path, 1), &items[1])?;
        if left == right {
            return Err(ConfigError::range(
                file,
                &path,
                "two distinct claim identities",
                left,
            ));
        }
        let canonical = if left < right {
            (left.to_owned(), right.to_owned())
        } else {
            (right.to_owned(), left.to_owned())
        };
        if !compositions.contains(&canonical) {
            compositions.push(canonical);
        }
    }
    Ok(compositions)
}
