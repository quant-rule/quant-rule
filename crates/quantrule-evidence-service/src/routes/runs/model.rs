//! The model identity recorded in a run config.

/// The model identity recorded in a run config, or `none` when absent.
pub(crate) fn model_version(body: &str) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("model_id")
                .and_then(|value| value.as_str())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "none".to_owned())
}

/// The selected model identities declared by a run config's `models` field.
///
/// Returns an empty vector when the field is absent.
///
/// # Errors
///
/// Returns a message when `models` is not a non-empty unique list of model
/// identities.
pub(crate) fn run_models(body: &str) -> Result<Vec<String>, String> {
    let Some(value) = serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|value| value.get("models").cloned())
    else {
        return Ok(Vec::new());
    };
    let values = value
        .as_array()
        .filter(|values| !values.is_empty())
        .ok_or_else(|| "run.json.models must be a non-empty array".to_owned())?;
    let mut models = Vec::with_capacity(values.len());
    for value in values {
        let model = value
            .as_str()
            .filter(|model| !model.trim().is_empty())
            .ok_or_else(|| "run.json.models contains an empty identity".to_owned())?;
        let identity = quantrule_api::Identity::parse(model).map_err(|error| {
            format!(
                "run.json.models has an invalid identity: {}",
                error.reason()
            )
        })?;
        if identity.kind() != quantrule_api::IdentityKind::Model {
            return Err(format!(
                "run.json.models entry {model} is not a model identity"
            ));
        }
        models.push(model.to_owned());
    }
    models.sort();
    let unique: std::collections::BTreeSet<&str> = models.iter().map(String::as_str).collect();
    if unique.len() != models.len() {
        return Err("run.json.models repeats a model identity".to_owned());
    }
    Ok(models)
}
