//! The model roster and model-selection command executors.

use std::io::Write;

use quantrule_api::{ModelPortfolioView, ModelSelectionView};

use crate::client::{Client, encode};
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

/// Read and print the model roster, grades, and accepted baselines.
pub(crate) fn models(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), RunError> {
    let response = client.get("/models")?;
    let view: ModelPortfolioView = serde_json::from_slice(&response.body)
        .map_err(|error| RunError::decode("/models", error))?;
    let json = serde_json::to_value(&view)
        .map_err(|error| RunError::decode("the local JSON view", error))?;
    output::emit(globals.json, json, stdout, |writer| {
        output::models(writer, &view)
    })
}

/// Read and print one configuration's model selection.
pub(crate) fn model_selection(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    config_id: &str,
) -> Result<(), RunError> {
    let path = format!("/models/selection/{}", encode(config_id));
    let response = client.get(&path)?;
    let view: ModelSelectionView =
        serde_json::from_slice(&response.body).map_err(|error| RunError::decode(&path, error))?;
    let json = serde_json::to_value(&view)
        .map_err(|error| RunError::decode("the local JSON view", error))?;
    output::emit(globals.json, json, stdout, |writer| {
        output::model_selection(writer, &view)
    })
}
