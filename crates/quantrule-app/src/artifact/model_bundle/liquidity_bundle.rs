//! The liquidity line's combined artifact bundle.
//!
//! The bundle carries the existing liquidity proxy columns and the unified
//! ELPM mass outputs in one `readings.csv`, the separate sparse
//! `distribution.ndjson` stream, and the line's owned events. When the model
//! configuration has no optional ELPM block the mass columns are null and the
//! distribution stream is empty, never fabricated zeros. The distribution is
//! written as the availability marker so a failed write never publishes a
//! partial bundle.

use std::io;
use std::path::Path;

use quantrule_api::Digest;
use quantrule_data::Timeframe;
use quantrule_model::input::MarketStateConfig;
use quantrule_model::portfolio;
use quantrule_model::run::ModelRun;
use serde_json::json;

use super::BundleOutput;
use super::artifacts;
use super::cache::{
    ComputationIdentityInputs, artifact_cache_key, computation_identity, model_manifest_hash,
};
use super::error::ModelBundleError;
use super::provenance::config_files;
use crate::artifact::elpm::{
    ELPM_ARTIFACT_SCHEMA, ELPM_DISTRIBUTION_SCHEMA, grid_identity, production_distribution_ndjson,
};
use crate::artifact::render_report::{self, Provenance};
use crate::config::RunConfig;

// The arguments are the independent bundle inputs; grouping them would add a
// wrapper that enforces no invariant.
#[allow(clippy::too_many_arguments)]
pub(super) fn liquidity_model_bundle(
    config: &RunConfig,
    out: &Path,
    model_run: &ModelRun,
    ladder: &[u64],
    effective_model: &MarketStateConfig,
    data_identity: &str,
    code_identity: &str,
    runtime_version: &str,
) -> Result<BundleOutput, ModelBundleError> {
    let line = "liquidity";
    let manifest = portfolio::candidate_model(line)
        .ok_or_else(|| io_error("the liquidity domain model manifest is missing"))?;
    let columns = portfolio::artifact_reading_columns(line)
        .ok_or_else(|| io_error("liquidity has no reading-column contract"))?;
    let codes = portfolio::artifact_event_codes(line)
        .ok_or_else(|| io_error("liquidity has no event-ownership contract"))?;
    let events: Vec<String> = codes
        .iter()
        .filter_map(|code| {
            quantrule_backtest::strategy::registry::event_id(*code).map(str::to_owned)
        })
        .collect();

    let full_readings =
        artifacts::domain_readings_csv(model_run, ladder, &config.data.timestamp_convention);
    let readings = artifacts::filter_csv_columns(&full_readings, columns)
        .map_err(|message| ModelBundleError::Output(io::Error::other(message)))?;
    let full_events =
        artifacts::domain_events_csv(model_run, ladder, &config.data.timestamp_convention);
    let owned_events = artifacts::filter_events_csv(&full_events, &codes)
        .map_err(|message| ModelBundleError::Output(io::Error::other(message)))?;
    let elpm_settings = effective_model.elpm();
    let grid = match elpm_settings {
        Some(settings) => Some(grid_identity(settings).map_err(io_error)?),
        None => None,
    };
    let distribution = if grid.is_some() {
        production_distribution_ndjson(model_run, ladder).map_err(io_error)?
    } else {
        String::new()
    };

    let bundle = out.join("model");
    render_report::ensure_available(&bundle).map_err(ModelBundleError::Bundle)?;

    let convention = config
        .data
        .canonical_timestamp_convention()
        .map_err(|error| io_error(error.to_string()))?;
    let first_open_time = ladder
        .iter()
        .filter_map(|seconds| {
            let timeframe = model_run.timeframe(*seconds)?;
            let candle = timeframe.candles().first()?;
            Some(convention.bar_start(
                candle.timestamp(),
                i64::try_from(*seconds).unwrap_or(i64::MAX),
            ))
        })
        .min();
    let last_open_time = ladder
        .iter()
        .filter_map(|seconds| {
            let timeframe = model_run.timeframe(*seconds)?;
            let candle = timeframe.candles().last()?;
            Some(convention.bar_start(
                candle.timestamp(),
                i64::try_from(*seconds).unwrap_or(i64::MAX),
            ))
        })
        .max();
    let names = vec![
        "distribution.ndjson".to_owned(),
        "events.csv".to_owned(),
        "provenance.json".to_owned(),
        "readings.csv".to_owned(),
    ];
    let files = config_files(config);
    let model_id = config.model_id.as_deref().unwrap_or("unknown");
    let timeframe_labels: Vec<String> = ladder
        .iter()
        .map(|seconds| timeframe_label(*seconds).to_owned())
        .collect();
    let manifest_hash = model_manifest_hash(
        line,
        model_id,
        quantrule_model::REGISTRY_VERSION,
        &timeframe_labels,
    );
    let dependencies = portfolio::model_computation_dependencies(line);
    let dependency_fingerprint = portfolio::model_dependency_fingerprint(line).unwrap_or("missing");
    let parameters_seed = grid.as_ref().map_or_else(
        || config.model_input_hash.clone(),
        |grid| {
            let bytes = serde_json::to_vec(&grid.metadata).unwrap_or_default();
            format!(
                "{}|{}|{}",
                config.model_input_hash,
                grid.hash,
                Digest::sha256(&bytes)
            )
        },
    );
    let parameters_hash = Digest::sha256(parameters_seed.as_bytes()).to_string();
    let computation = computation_identity(&ComputationIdentityInputs {
        data_version: data_identity,
        universe_version: &config.data.universe_version,
        model_id,
        manifest_hash: &manifest_hash.to_string(),
        registry_version: quantrule_model::REGISTRY_VERSION,
        indicator_dependencies: &dependencies,
        dependency_fingerprint,
        parameters_hash: &parameters_hash,
        code_identity,
        runtime_version,
        timeframes: timeframe_labels,
        alignment_policy: "bar-start-open/bar-end-close/available-at-bar-end",
        output_schema: ELPM_ARTIFACT_SCHEMA,
    });
    let cache_key = artifact_cache_key(&computation).to_string();
    let canonical_input = json!({
        "instrument": config.data.instrument,
        "data_version": config.data.data_version,
        "data_identity": data_identity,
        "price_denomination": config.data.price_denomination,
        "volume_denomination": config.data.volume_denomination,
        "bar_interval": "per-row timeframe_secs",
        "row_timeframe_column": "timeframe_secs",
        "bar_start": if config.data.timestamp_convention == "close" { "timestamp - timeframe_secs" } else { "timestamp" },
        "bar_end": if config.data.timestamp_convention == "close" { "timestamp" } else { "timestamp + timeframe_secs" },
        "timestamp_convention": config.data.timestamp_convention,
        "available_at": if config.data.timestamp_convention == "close" { "timestamp" } else { "timestamp + timeframe_secs" },
        "adjustment_policy": config.data.adjustment_policy,
        "universe_version": config.data.universe_version,
        "session": config.data.session.canonical_token(),
        "elpm_distribution": {
            "schema": ELPM_DISTRIBUTION_SCHEMA,
            "artifact": "distribution.ndjson",
            "ordering": "timeframe_secs_then_bar_index_then_side_then_scenario_then_signed_price_bin_index"
        }
    });
    let portfolio_metadata = json!({
        "schema": portfolio::MODEL_PORTFOLIO_SCHEMA,
        "model_line": line,
        "area": manifest.area,
        "manifest_hash": manifest_hash.to_string(),
        "cache_key": cache_key,
        "indicator_bindings": portfolio::indicators_for_model(line),
        "owned_events": codes,
        "computation_dependencies": dependencies,
        "computation_identity": computation,
        "canonical_input": canonical_input,
    });
    let mut config_value = json!({
        "model_id": config.model_id,
        "execution_id": config.execution_id,
        "portfolio_id": config.portfolio_id,
        "model": crate::config::effective_json(effective_model),
        "ladder": ladder.iter().map(|seconds| timeframe_label(*seconds)).collect::<Vec<_>>(),
        "model_portfolio": portfolio_metadata,
    });
    if let Some(grid) = &grid {
        config_value["elpm"] = grid.metadata.clone();
    }
    let provenance = render_report::provenance_bytes(&Provenance {
        report: "model",
        model_id: config.model_id.as_deref(),
        data_version: &config.data.data_version,
        config_hash: &config.model_input_hash,
        from: config.data.from.as_deref(),
        to: config.data.to.as_deref(),
        first_open_time,
        last_open_time,
        timestamp_convention: &config.data.timestamp_convention,
        config_files: &files,
        config: config_value,
        spec: None,
        artifacts: &names,
        active_events: Some(&events),
    })
    .map_err(ModelBundleError::Output)?;
    let artifacts_vec: Vec<(&str, Vec<u8>)> = vec![
        ("events.csv", owned_events.into_bytes()),
        ("readings.csv", readings.into_bytes()),
        ("distribution.ndjson", distribution.into_bytes()),
    ];
    render_report::write_stage_bundle(&bundle, &artifacts_vec, &provenance, "distribution.ndjson")
        .map_err(ModelBundleError::Bundle)?;

    let json = serde_json::to_vec(&json!({
        "schema": "quantrule.model-portfolio-bundle/v1",
        "model_version": config.model_id,
        "model_line": line,
        "artifacts": names,
    }))
    .map_err(|error| ModelBundleError::Output(io::Error::other(error)))?;
    Ok(BundleOutput {
        path: bundle,
        names,
        json,
    })
}

fn io_error(message: impl Into<String>) -> ModelBundleError {
    ModelBundleError::Output(io::Error::other(message.into()))
}

fn timeframe_label(timeframe_secs: u64) -> &'static str {
    Timeframe::ALL
        .iter()
        .find(|timeframe| u64::from(timeframe.seconds()) == timeframe_secs)
        .map_or("15m", |timeframe| timeframe.code())
}
