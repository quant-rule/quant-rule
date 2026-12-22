//! The staged backtest: strategy, execution, and portfolio from a model bundle.
//!
//! The model is not recomputed. A materialized model bundle is copied into the
//! run bundle and the shared stage loop reads the published bars, so the
//! coupled and staged paths share one strategy, execution, and portfolio
//! implementation. The bundle is the handoff; this module never computes an
//! indicator or a model state.

use std::path::{Path, PathBuf};

use crate::artifact::render_report;
use crate::config::{RunConfig, StrategyConfig};
use crate::stages::backtest::{BacktestOutcome, BacktestRunError, BundleFeed, run_stages};
use crate::stages::strategy::{ModelBundle, validate_context};
use quantrule_backtest::strategy::Condition;

/// One staged backtest request.
pub struct BacktestFromModelRequest<'a> {
    /// The run configuration path.
    pub config: &'a Path,
    /// The strategy configuration path.
    pub strategy: &'a Path,
    /// The materialized model bundle directory.
    pub model: &'a Path,
    /// The output root; the run configuration's root when `None`.
    pub out: Option<&'a Path>,
    /// The catalog configuration hash, when the materialized config rewrote a
    /// data source path.
    pub config_hash: Option<&'a str>,
    /// The content identity of the input candles, when the caller knows it.
    pub data_version_digest: Option<&'a str>,
    /// The model bundle's provenance bytes, when the caller already holds the
    /// verified bundle and does not want it copied into the run directory.
    pub model_reference: Option<&'a [u8]>,
}

/// One multi-model staged backtest request.
pub struct BacktestFromModelsRequest<'a> {
    /// The run configuration path.
    pub config: &'a Path,
    /// The strategy configuration path.
    pub strategy: &'a Path,
    /// The materialized model bundle directories, in canonical model order.
    pub models: &'a [PathBuf],
    /// The reference-only model-selection manifest bytes, when present.
    pub selection: Option<&'a [u8]>,
    /// The output root; the run configuration's root when `None`.
    pub out: Option<&'a Path>,
    /// The catalog configuration hash, when the materialized config rewrote a
    /// data source path.
    pub config_hash: Option<&'a str>,
    /// The content identity of the input candles, when the caller knows it.
    pub data_version_digest: Option<&'a str>,
    /// The primary model bundle's provenance bytes, when already verified.
    pub model_reference: Option<&'a [u8]>,
}

/// Refuse a strategy condition that names an event the model bundle does not
/// publish.
fn validate_event_availability(
    strategy_config: &StrategyConfig,
    bundle: &ModelBundle,
) -> Result<(), BacktestRunError> {
    for condition in strategy_config
        .entry_conditions()
        .iter()
        .chain(strategy_config.exit_conditions())
    {
        if let Condition::Event {
            timeframe_secs,
            event_code: Some(event_code),
            ..
        } = *condition
        {
            let timeframe = u64::from(timeframe_secs);
            if !bundle.contains_event(timeframe, event_code) {
                return Err(BacktestRunError::MissingEvent {
                    timeframe_secs: timeframe,
                    event_code,
                });
            }
        }
    }
    for condition in strategy_config
        .claim_entry_conditions()
        .iter()
        .chain(strategy_config.claim_exit_conditions())
    {
        if let quantrule_backtest::strategy::ClaimCondition::Event(event) = *condition {
            let timeframe = u64::from(event.timeframe_secs);
            if !bundle.contains_event(timeframe, event.event_code) {
                return Err(BacktestRunError::MissingEvent {
                    timeframe_secs: timeframe,
                    event_code: event.event_code,
                });
            }
        }
    }
    Ok(())
}

/// Runs strategy, execution, and portfolio from a published model bundle.
///
/// The model artifact set is copied into `<out>/backtest/model` byte for byte,
/// so the run bundle records the same model the worker consumed. The stage loop
/// then reads the published readings, events, and candles from that bundle.
///
/// # Errors
///
/// Returns [`BacktestRunError`] when the config, strategy, model bundle, stage
/// bundle, manifest, or writer fails.
pub fn run(request: &BacktestFromModelRequest<'_>) -> Result<BacktestOutcome, BacktestRunError> {
    let mut config = RunConfig::load(request.config).map_err(BacktestRunError::Config)?;
    if let Some(hash) = request.config_hash {
        config.config_hash = hash.to_owned();
    }
    let (strategy_config, strategy_config_id) =
        crate::config::load_strategy(request.strategy).map_err(BacktestRunError::StrategyConfig)?;
    run_resolved(
        &config,
        &strategy_config,
        &strategy_config_id,
        request.model,
        request.out,
        request.data_version_digest,
        request.model_reference,
    )
}

/// Whether two data-version labels can name the same input.
///
/// A config may carry the caller's coverage label while a rewritten distributed
/// config carries the catalog digest; one digest and one label are not a
/// mismatch. Two labels, or two digests, must agree.
fn labels_compatible(expected: &str, found: &str) -> bool {
    expected == found || expected.starts_with("sha256:") != found.starts_with("sha256:")
}

/// Runs the staged backtest from an already-resolved run and strategy.
///
/// The v5 worker resolves the pack and artifact references once, then calls
/// this seam. The resolved config is threaded through every stage, so no stage
/// re-reads the run file and loses the references it cannot resolve.
///
/// # Errors
///
/// Returns [`BacktestRunError`] when the model bundle, context, stage bundle,
/// manifest, or writer fails.
pub fn run_resolved(
    config: &RunConfig,
    strategy_config: &StrategyConfig,
    strategy_config_id: &str,
    model: &Path,
    out: Option<&Path>,
    data_version_digest: Option<&str>,
    model_reference: Option<&[u8]>,
) -> Result<BacktestOutcome, BacktestRunError> {
    let out = out.map_or_else(|| config.output_root.clone(), Path::to_path_buf);
    let root = out.join("backtest");
    render_report::ensure_available(&root).map_err(BacktestRunError::Bundle)?;

    let execution = u64::from(config.execution.fill_timeframe.seconds());
    let bundle =
        ModelBundle::load(model).map_err(|error| BacktestRunError::Model(error.to_string()))?;
    // The local staged path has only the config's data-version label to compare.
    // A distributed worker passes the catalog digest and verifies the model
    // manifest itself, so a differing human label is not a second identity.
    if data_version_digest.is_none()
        && !labels_compatible(&config.data.data_version, &bundle.data_version)
    {
        return Err(BacktestRunError::DataIdentity {
            expected: config.data.data_version.clone(),
            found: bundle.data_version.clone(),
        });
    }
    validate_context(strategy_config, Some(execution), |timeframe| {
        bundle.contains_timeframe(timeframe)
    })
    .map_err(BacktestRunError::Context)?;
    if !bundle.contains_timeframe(execution) {
        return Err(BacktestRunError::MissingTimeframe {
            timeframe_secs: execution,
        });
    }
    validate_event_availability(strategy_config, &bundle)?;
    match model_reference {
        // The worker already verified and uploaded every model artifact. The
        // run records the bundle's provenance and content identity instead of
        // copying the whole bundle into each run directory.
        Some(provenance) => {
            let model_dir = root.join("model");
            std::fs::create_dir_all(&model_dir).map_err(|error| {
                BacktestRunError::Model(format!(
                    "cannot create the model reference directory {}: {error}",
                    model_dir.display()
                ))
            })?;
            std::fs::write(model_dir.join("provenance.json"), provenance).map_err(|error| {
                BacktestRunError::Model(format!(
                    "cannot write the model reference {}: {error}",
                    model_dir.join("provenance.json").display()
                ))
            })?;
            // Qualification reads the model result from the run bundle. A
            // promoted run otherwise carries only the reference provenance, so
            // copy the one flat result document the qualification reader needs.
            let result = model.join("result.json");
            if result.is_file() {
                std::fs::copy(&result, model_dir.join("result.json")).map_err(|error| {
                    BacktestRunError::Model(format!(
                        "cannot copy the model result {}: {error}",
                        result.display()
                    ))
                })?;
            }
        }
        None => copy_bundle(model, &root.join("model"))?,
    }
    let feed = BundleFeed::new(&bundle, execution);
    let signal_rows = config
        .v5
        .as_ref()
        .and_then(|v5| v5.signal_artifact.as_ref())
        .map(crate::signal::artifact::SignalArtifact::rows);
    run_stages(
        config,
        strategy_config,
        strategy_config_id,
        signal_rows,
        data_version_digest,
        &feed,
        &root,
    )
}

/// Runs strategy, execution, and portfolio from one or more published model
/// bundles.
///
/// The merged bundle feeds the shared strategy stage loop; the primary model
/// bundle is preserved under `model/` for the legacy report readers and the
/// reference-only selection manifest is written beside it.
///
/// # Errors
///
/// Returns [`BacktestRunError`] when the config, strategy, model bundles, stage
/// bundle, manifest, or writer fails.
pub fn run_models(
    request: &BacktestFromModelsRequest<'_>,
) -> Result<BacktestOutcome, BacktestRunError> {
    let mut config = RunConfig::load(request.config).map_err(BacktestRunError::Config)?;
    if let Some(hash) = request.config_hash {
        config.config_hash = hash.to_owned();
    }
    let (strategy_config, strategy_config_id) =
        crate::config::load_strategy(request.strategy).map_err(BacktestRunError::StrategyConfig)?;
    run_resolved_models(
        &config,
        &strategy_config,
        &strategy_config_id,
        request.models,
        request.selection,
        request.model_reference,
        request.out,
        request.data_version_digest,
    )
}

/// Runs the staged backtest from an already-resolved run over several model
/// bundles.
///
/// # Errors
///
/// Returns [`BacktestRunError`] when the merged model bundle, context, stage
/// bundle, manifest, or writer fails.
// The arguments are the resolved run inputs; grouping them would add a wrapper
// that enforces no invariant.
#[allow(clippy::too_many_arguments)]
pub fn run_resolved_models(
    config: &RunConfig,
    strategy_config: &StrategyConfig,
    strategy_config_id: &str,
    models: &[PathBuf],
    selection: Option<&[u8]>,
    model_reference: Option<&[u8]>,
    out: Option<&Path>,
    data_version_digest: Option<&str>,
) -> Result<BacktestOutcome, BacktestRunError> {
    let out = out.map_or_else(|| config.output_root.clone(), Path::to_path_buf);
    let root = out.join("backtest");
    render_report::ensure_available(&root).map_err(BacktestRunError::Bundle)?;
    let paths: Vec<&Path> = models.iter().map(PathBuf::as_path).collect();
    let bundle = ModelBundle::load_many(&paths)
        .map_err(|error| BacktestRunError::Model(error.to_string()))?;
    let execution = u64::from(config.execution.fill_timeframe.seconds());
    if data_version_digest.is_none()
        && !labels_compatible(&config.data.data_version, &bundle.data_version)
    {
        return Err(BacktestRunError::DataIdentity {
            expected: config.data.data_version.clone(),
            found: bundle.data_version.clone(),
        });
    }
    validate_context(strategy_config, Some(execution), |timeframe| {
        bundle.contains_timeframe(timeframe)
    })
    .map_err(BacktestRunError::Context)?;
    if !bundle.contains_timeframe(execution) {
        return Err(BacktestRunError::MissingTimeframe {
            timeframe_secs: execution,
        });
    }
    validate_event_availability(strategy_config, &bundle)?;
    let model_dir = root.join("model");
    std::fs::create_dir_all(&model_dir).map_err(|error| {
        BacktestRunError::Model(format!(
            "cannot create the model reference directory {}: {error}",
            model_dir.display()
        ))
    })?;
    match model_reference {
        Some(provenance) => {
            std::fs::write(model_dir.join("provenance.json"), provenance).map_err(|error| {
                BacktestRunError::Model(format!(
                    "cannot write the model reference {}: {error}",
                    model_dir.join("provenance.json").display()
                ))
            })?;
        }
        None => {
            let primary = models.first().ok_or_else(|| {
                BacktestRunError::Model("the multi-model request names no model".to_owned())
            })?;
            copy_bundle(primary, &model_dir)?;
        }
    }
    if let Some(bytes) = selection {
        std::fs::write(model_dir.join("selection.json"), bytes).map_err(|error| {
            BacktestRunError::Model(format!(
                "cannot write the model selection {}: {error}",
                model_dir.join("selection.json").display()
            ))
        })?;
    }
    let feed = BundleFeed::new(&bundle, execution);
    run_stages(
        config,
        strategy_config,
        strategy_config_id,
        None,
        data_version_digest,
        &feed,
        &root,
    )
}

/// Copy a flat model bundle into the run bundle without changing a byte.
///
/// The model writer publishes flat artifacts; a subdirectory would be a different
/// contract, so it is refused rather than silently flattened.
fn copy_bundle(source: &Path, target: &Path) -> Result<(), BacktestRunError> {
    std::fs::create_dir_all(target).map_err(|error| {
        BacktestRunError::Model(format!(
            "cannot create the model bundle directory {}: {error}",
            target.display()
        ))
    })?;
    let mut entries: Vec<PathBuf> = std::fs::read_dir(source)
        .map_err(|error| {
            BacktestRunError::Model(format!(
                "cannot read the model bundle {}: {error}",
                source.display()
            ))
        })?
        .map(|entry| {
            entry.map(|entry| entry.path()).map_err(|error| {
                BacktestRunError::Model(format!(
                    "cannot read the model bundle {}: {error}",
                    source.display()
                ))
            })
        })
        .collect::<Result<_, _>>()?;
    entries.sort();
    for path in entries {
        if !path.is_file() {
            return Err(BacktestRunError::Model(format!(
                "{}: a model bundle holds files only",
                path.display()
            )));
        }
        let Some(name) = path.file_name() else {
            return Err(BacktestRunError::Model(format!(
                "{}: a model artifact has no name",
                path.display()
            )));
        };
        std::fs::copy(&path, target.join(name)).map_err(|error| {
            BacktestRunError::Model(format!(
                "cannot copy the model artifact {}: {error}",
                path.display()
            ))
        })?;
    }
    Ok(())
}
