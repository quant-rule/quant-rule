//! Model-bundle assembly shared by the report and backtest commands.
//!
//! The module computes the flat report, renders every artifact, and writes the
//! bundle. It does not parse arguments or choose the run input.

use std::io::Write;
use std::path::{Path, PathBuf};

use quantrule_api::{Identity, IdentityKind};
use quantrule_data::Timeframe;
use quantrule_model::input::MarketStateConfig;
use quantrule_model::portfolio;
use quantrule_model::report::FlatReport;
use quantrule_model::run::ModelRun;
use quantrule_model::spec::v2::{ModelSpecV2, SpecRun};
use quantrule_model::spec::{ModelSpec, SpecEvaluation};
use serde_json::{Value, json};

use super::cache::{
    ComputationIdentityInputs, artifact_cache_key, computation_identity, model_manifest_hash,
};
use super::error::ModelBundleError;
use super::provenance::{config_files, spec_provenance, spec_v2_provenance};
use super::{artifacts, liquidity_bundle, period_label, simulation};
use crate::artifact::render_report::{self, Provenance};
use crate::config::RunConfig;
use crate::pipeline;

/// The paths and bytes of a written model bundle.
pub struct BundleOutput {
    /// The bundle root.
    pub path: PathBuf,
    /// The artifact names written under the root.
    pub names: Vec<String>,
    /// The result envelope for `--json` output.
    pub json: Vec<u8>,
}

/// Writes a model bundle from a completed model run.
///
/// # Errors
///
/// Returns [`ModelBundleError`] when the report or an artifact fails.
pub fn model_bundle_from(
    config: &RunConfig,
    out: &Path,
    model_run: &ModelRun,
) -> Result<BundleOutput, ModelBundleError> {
    model_bundle_from_with_identity(
        config,
        out,
        model_run,
        &config.data.data_version,
        concat!("quantrule-app@", env!("CARGO_PKG_VERSION")),
        concat!("quantrule-runtime@", env!("CARGO_PKG_VERSION")),
    )
}

/// Writes a model bundle with explicit catalog data identity and build/runtime
/// identities, used when the caller (for example the model service) knows the
/// immutable catalog digest and image digest.
///
/// # Errors
///
/// Returns [`ModelBundleError`] when the report or an artifact fails.
pub fn model_bundle_from_with_identity(
    config: &RunConfig,
    out: &Path,
    model_run: &ModelRun,
    data_identity: &str,
    code_identity: &str,
    runtime_version: &str,
) -> Result<BundleOutput, ModelBundleError> {
    // A run may narrow the model to `model_timeframes`; the bundle then describes
    // exactly the frames the model computed. Using the data ladder here would
    // publish absent `bars: 0` frames and contradict the model run and manifest.
    let ladder: Vec<u64> = match &config.model_ladder {
        Some(ladder) => pipeline::ladder_secs_for(ladder),
        None => pipeline::ladder_secs_for(&config.data.available_timeframes),
    };
    model_bundle_with(
        config,
        out,
        model_run,
        &ladder,
        &config.model,
        None,
        data_identity,
        code_identity,
        runtime_version,
    )
}

/// The spec artifacts a model bundle publishes.
pub enum SpecRunArtifacts<'a> {
    /// v1 conditions only.
    V1 {
        /// The parsed v1 spec.
        spec: &'a ModelSpec,
        /// The per-condition evaluation.
        evaluation: &'a SpecEvaluation,
        /// The spec file name as written.
        file: String,
        /// The spec content fingerprint.
        hash: String,
    },
    /// v2 prediction and optional conditions.
    V2 {
        /// The parsed v2 spec.
        spec: &'a ModelSpecV2,
        /// The completed v2 run.
        run: &'a SpecRun,
        /// The spec file name as written.
        file: String,
        /// The spec content fingerprint.
        hash: String,
        /// The panel source identities, including the evaluated instrument.
        panel_sources: Vec<Value>,
    },
}

/// Writes the model bundle for a spec run.
///
/// # Errors
///
/// Returns a [`ModelBundleError`] when the report or an artifact fails.
pub fn model_bundle_with_spec(
    config: &RunConfig,
    out: &Path,
    model_run: &ModelRun,
    ladder: &[u64],
    effective_model: &MarketStateConfig,
    spec: &SpecRunArtifacts<'_>,
) -> Result<BundleOutput, ModelBundleError> {
    model_bundle_with(
        config,
        out,
        model_run,
        ladder,
        effective_model,
        Some(spec),
        &config.data.data_version,
        concat!("quantrule-app@", env!("CARGO_PKG_VERSION")),
        concat!("quantrule-runtime@", env!("CARGO_PKG_VERSION")),
    )
}

// The arguments are the independent bundle inputs; grouping them would add a
// wrapper that enforces no invariant.
#[allow(clippy::too_many_arguments)]
fn model_bundle_with(
    config: &RunConfig,
    out: &Path,
    model_run: &ModelRun,
    ladder: &[u64],
    effective_model: &MarketStateConfig,
    spec: Option<&SpecRunArtifacts<'_>>,
    data_identity: &str,
    code_identity: &str,
    runtime_version: &str,
) -> Result<BundleOutput, ModelBundleError> {
    config
        .data
        .canonical_metadata()
        .map_err(|error| ModelBundleError::Output(std::io::Error::other(error.to_string())))?;
    if let Some(line) = candidate_model_line(config) {
        if !portfolio::is_executable_model(line) {
            return Err(ModelBundleError::Output(std::io::Error::other(format!(
                "model line {line} has no executable artifact contract"
            ))));
        }
        if line == "cross-asset" {
            return cross_asset_model_bundle(
                config,
                out,
                ladder,
                effective_model,
                spec,
                data_identity,
                code_identity,
                runtime_version,
            );
        }
        if line == "liquidity" {
            return liquidity_bundle::liquidity_model_bundle(
                config,
                out,
                model_run,
                ladder,
                effective_model,
                data_identity,
                code_identity,
                runtime_version,
            );
        }
        return domain_model_bundle(
            config,
            out,
            model_run,
            ladder,
            effective_model,
            line,
            data_identity,
            code_identity,
            runtime_version,
        );
    }
    let bundle = out.join("model");
    render_report::ensure_available(&bundle).map_err(ModelBundleError::Bundle)?;
    std::fs::create_dir_all(&bundle).map_err(ModelBundleError::Output)?;

    let convention = config
        .data
        .canonical_timestamp_convention()
        .map_err(|error| ModelBundleError::Output(std::io::Error::other(error.to_string())))?;
    let report = FlatReport::compute_with_session_and_convention(
        model_run,
        ladder,
        &config.data.session,
        convention,
    );
    if report
        .timeframes
        .iter()
        .all(|timeframe| timeframe.bars == 0)
    {
        return Err(ModelBundleError::EmptyPeriod {
            period: period_label(config),
        });
    }
    let first_open_time = report
        .timeframes
        .iter()
        .filter_map(|timeframe| timeframe.first_open_time)
        .min();
    let last_open_time = report
        .timeframes
        .iter()
        .filter_map(|timeframe| timeframe.last_open_time)
        .max();

    let summary =
        render_report::summary_bytes(&report, &config.data.data_version, &period_label(config))
            .map_err(ModelBundleError::Output)?;
    let json = render_report::json_bytes(
        &report,
        config.model_id.as_deref(),
        &config.data.data_version,
        config.data.from.as_deref(),
        config.data.to.as_deref(),
    )
    .map_err(ModelBundleError::Output)?;
    let result = render_report::model_result_bytes(
        &report,
        ladder,
        config.model_id.as_deref(),
        &config.data.data_version,
        config.data.from.as_deref(),
        config.data.to.as_deref(),
        &crate::config::effective_json(effective_model),
    )
    .map_err(ModelBundleError::Output)?;
    write_bundle_file(&bundle, "summary.txt", &summary)?;
    write_bundle_file(&bundle, "report.json", &json)?;
    write_bundle_file(&bundle, "result.json", &result)?;
    drop(result);

    let readings_csv = artifacts::readings_csv(model_run, ladder);
    write_bundle_file(&bundle, "readings.csv", readings_csv.as_bytes())?;
    drop(readings_csv);
    let events_csv = match spec {
        Some(SpecRunArtifacts::V2 { run, .. }) => {
            artifacts::spec_events_csv(run, run.active_events())
        }
        _ => artifacts::events_csv(model_run, ladder),
    };
    write_bundle_file(&bundle, "events.csv", events_csv.as_bytes())?;
    drop(events_csv);
    let levels_csv = artifacts::levels_csv(model_run, ladder);
    write_bundle_file(&bundle, "levels.csv", levels_csv.as_bytes())?;
    drop(levels_csv);
    let legs_csv = artifacts::legs_csv(model_run, ladder);
    write_bundle_file(&bundle, "legs.csv", legs_csv.as_bytes())?;
    drop(legs_csv);

    let mut optional_names = Vec::new();
    let conditions_csv = match spec {
        Some(SpecRunArtifacts::V1 { evaluation, .. }) => {
            Some(artifacts::conditions_csv(evaluation, model_run))
        }
        Some(SpecRunArtifacts::V2 { run, .. }) => run
            .conditions()
            .map(|evaluation| artifacts::conditions_csv(evaluation, model_run)),
        None => None,
    };
    if let Some(csv) = conditions_csv {
        write_bundle_file(&bundle, "conditions.csv", csv.as_bytes())?;
        optional_names.push("conditions.csv");
    }
    let prediction_csv = match spec {
        Some(SpecRunArtifacts::V2 { run, .. }) => Some(artifacts::prediction_csv(run)),
        _ => None,
    };
    if let Some(csv) = prediction_csv {
        write_bundle_file(&bundle, "prediction.csv", csv.as_bytes())?;
        optional_names.push("prediction.csv");
    }
    let panel_csv = match spec {
        Some(SpecRunArtifacts::V2 { spec, run, .. }) => run.panel_readings().map(|readings| {
            artifacts::panel_csv(
                readings,
                spec.panel_instruments.first().map_or("", String::as_str),
                run.evaluation_timeframe_secs(),
                &config.data.timestamp_convention,
            )
        }),
        _ => None,
    };
    if let Some(csv) = panel_csv {
        write_bundle_file(&bundle, "panel.csv", csv.as_bytes())?;
        optional_names.push("panel.csv");
    }
    let session_csv = match spec {
        Some(SpecRunArtifacts::V2 { run, .. }) => run.session_readings().map(|readings| {
            let candles = run
                .base()
                .timeframe(run.evaluation_timeframe_secs())
                .map_or(&[][..], |timeframe| timeframe.candles());
            artifacts::session_csv(candles, readings)
        }),
        _ => None,
    };
    if let Some(csv) = session_csv {
        write_bundle_file(&bundle, "session.csv", csv.as_bytes())?;
        optional_names.push("session.csv");
    }

    let simulation_names: Vec<String> = ladder
        .iter()
        .filter(|seconds| simulation::has_simulation(model_run, **seconds))
        .map(|seconds| format!("simulation-{}.json", timeframe_label(*seconds)))
        .collect();
    let mut name_list = vec![
        "summary.txt",
        "report.json",
        "result.json",
        "readings.csv",
        "events.csv",
        "levels.csv",
        "legs.csv",
        "provenance.json",
    ];
    name_list.extend(optional_names);
    name_list.extend(simulation_names.iter().map(String::as_str));
    let names = artifact_names(&name_list);
    let files = config_files(config);
    let spec_value = spec.map(|spec| match spec {
        SpecRunArtifacts::V1 {
            spec,
            evaluation,
            file,
            hash,
        } => spec_provenance(spec, evaluation, file, hash),
        SpecRunArtifacts::V2 {
            spec,
            run,
            file,
            hash,
            panel_sources,
        } => spec_v2_provenance(spec, run, file, hash, panel_sources),
    });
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
        config: json!({
            "model_id": config.model_id,
            "execution_id": config.execution_id,
            "portfolio_id": config.portfolio_id,
            "model": crate::config::effective_json(effective_model),
            "ladder": ladder.iter().map(|seconds| timeframe_label(*seconds)).collect::<Vec<_>>(),
        }),
        spec: spec_value,
        artifacts: &names,
        active_events: None,
    })
    .map_err(ModelBundleError::Output)?;

    write_bundle_file(&bundle, "provenance.json", &provenance)?;
    for seconds in ladder {
        if !simulation::has_simulation(model_run, *seconds) {
            continue;
        }
        let name = format!("simulation-{}.json", timeframe_label(*seconds));
        let path = bundle.join(&name);
        let file = std::fs::File::create(&path).map_err(|error| {
            ModelBundleError::Output(std::io::Error::other(format!("write {name}: {error}")))
        })?;
        let mut writer = std::io::BufWriter::new(file);
        match simulation::write_simulation_json(
            &mut writer,
            model_run,
            *seconds,
            &config.data.data_version,
            &config.model_input_hash,
            config.model_id.as_deref(),
        ) {
            Ok(Some(())) => {}
            Ok(None) => {
                return Err(ModelBundleError::Output(std::io::Error::other(format!(
                    "write {name}: the simulation bundle vanished"
                ))));
            }
            Err(error) => {
                return Err(ModelBundleError::Output(std::io::Error::other(format!(
                    "write {name}: {error}"
                ))));
            }
        }
        writer.flush().map_err(|error| {
            ModelBundleError::Output(std::io::Error::other(format!("write {name}: {error}")))
        })?;
    }
    Ok(BundleOutput {
        path: bundle,
        names,
        json,
    })
}

fn candidate_model_line(config: &RunConfig) -> Option<&'static str> {
    let identity = Identity::parse(config.model_id.as_deref()?).ok()?;
    if identity.kind() != IdentityKind::Model {
        return None;
    }
    portfolio::candidate_model(identity.line()).map(|model| model.line)
}

/// Write a domain-model artifact containing only its bound outputs and owned
/// events. Runtime provenance records ownership and dependencies, never
/// validation grades or acceptance state.
// The arguments are the independent bundle inputs; grouping them would add a
// wrapper that enforces no invariant.
#[allow(clippy::too_many_arguments)]
fn domain_model_bundle(
    config: &RunConfig,
    out: &Path,
    model_run: &ModelRun,
    ladder: &[u64],
    effective_model: &MarketStateConfig,
    line: &'static str,
    data_identity: &str,
    code_identity: &str,
    runtime_version: &str,
) -> Result<BundleOutput, ModelBundleError> {
    let manifest = portfolio::candidate_model(line).ok_or_else(|| {
        ModelBundleError::Output(std::io::Error::other(format!(
            "the domain model manifest for {line} is missing"
        )))
    })?;
    let columns = portfolio::artifact_reading_columns(line).ok_or_else(|| {
        ModelBundleError::Output(std::io::Error::other(format!(
            "the domain model {line} has no reading-column contract"
        )))
    })?;
    let codes = portfolio::artifact_event_codes(line).ok_or_else(|| {
        ModelBundleError::Output(std::io::Error::other(format!(
            "the domain model {line} has no event-ownership contract"
        )))
    })?;
    let events: Vec<String> = codes
        .iter()
        .filter_map(|code| {
            quantrule_backtest::strategy::registry::event_id(*code).map(str::to_owned)
        })
        .collect();

    let bundle = out.join("model");
    render_report::ensure_available(&bundle).map_err(ModelBundleError::Bundle)?;
    std::fs::create_dir_all(&bundle).map_err(ModelBundleError::Output)?;

    let full_readings =
        artifacts::domain_readings_csv(model_run, ladder, &config.data.timestamp_convention);
    let readings = artifacts::filter_csv_columns(&full_readings, columns)
        .map_err(|message| ModelBundleError::Output(std::io::Error::other(message)))?;
    let full_events =
        artifacts::domain_events_csv(model_run, ladder, &config.data.timestamp_convention);
    let owned_events = artifacts::filter_events_csv(&full_events, &codes)
        .map_err(|message| ModelBundleError::Output(std::io::Error::other(message)))?;
    write_bundle_file(&bundle, "readings.csv", readings.as_bytes())?;
    write_bundle_file(&bundle, "events.csv", owned_events.as_bytes())?;

    let convention = config
        .data
        .canonical_timestamp_convention()
        .map_err(|error| ModelBundleError::Output(std::io::Error::other(error.to_string())))?;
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
    let computation = computation_identity(&ComputationIdentityInputs {
        data_version: data_identity,
        universe_version: &config.data.universe_version,
        model_id,
        manifest_hash: &manifest_hash.to_string(),
        registry_version: quantrule_model::REGISTRY_VERSION,
        indicator_dependencies: &dependencies,
        dependency_fingerprint,
        parameters_hash: &config.model_input_hash,
        code_identity,
        runtime_version,
        timeframes: timeframe_labels,
        alignment_policy: "bar-start-open/bar-end-close/available-at-bar-end",
        output_schema: "quantrule.model-domain-artifact/v1",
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
        "bar_start": if config.data.timestamp_convention == "close" {
            "timestamp - timeframe_secs"
        } else {
            "timestamp"
        },
        "bar_end": if config.data.timestamp_convention == "close" {
            "timestamp"
        } else {
            "timestamp + timeframe_secs"
        },
        "timestamp_convention": config.data.timestamp_convention,
        "available_at": if config.data.timestamp_convention == "close" {
            "timestamp"
        } else {
            "timestamp + timeframe_secs"
        },
        "adjustment_policy": config.data.adjustment_policy,
        "universe_version": config.data.universe_version,
        "session": config.data.session.canonical_token(),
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
        config: json!({
            "model_id": config.model_id,
            "execution_id": config.execution_id,
            "portfolio_id": config.portfolio_id,
            "model": crate::config::effective_json(effective_model),
            "ladder": ladder.iter().map(|seconds| timeframe_label(*seconds)).collect::<Vec<_>>(),
            "model_portfolio": portfolio_metadata,
        }),
        spec: None,
        artifacts: &names,
        active_events: Some(&events),
    })
    .map_err(ModelBundleError::Output)?;
    write_bundle_file(&bundle, "provenance.json", &provenance)?;

    let json = serde_json::to_vec(&json!({
        "schema": "quantrule.model-portfolio-bundle/v1",
        "model_version": config.model_id,
        "model_line": line,
        "artifacts": names,
    }))
    .map_err(|error| ModelBundleError::Output(std::io::Error::other(error)))?;
    Ok(BundleOutput {
        path: bundle,
        names,
        json,
    })
}

// The arguments are the independent bundle inputs; grouping them would add a
// wrapper that enforces no invariant.
#[allow(clippy::too_many_arguments)]
fn cross_asset_model_bundle(
    config: &RunConfig,
    out: &Path,
    ladder: &[u64],
    effective_model: &MarketStateConfig,
    spec: Option<&SpecRunArtifacts<'_>>,
    data_identity: &str,
    code_identity: &str,
    runtime_version: &str,
) -> Result<BundleOutput, ModelBundleError> {
    let Some(SpecRunArtifacts::V2 { spec, run, .. }) = spec else {
        return Err(ModelBundleError::Output(std::io::Error::other(
            "model line cross-asset requires a quantrule.model-spec/v2 panel run",
        )));
    };
    let line = "cross-asset";
    let manifest = portfolio::candidate_model(line).ok_or_else(|| {
        ModelBundleError::Output(std::io::Error::other(format!(
            "the domain model manifest for {line} is missing"
        )))
    })?;
    let columns = portfolio::artifact_reading_columns(line).ok_or_else(|| {
        ModelBundleError::Output(std::io::Error::other(format!(
            "the domain model {line} has no reading-column contract"
        )))
    })?;
    let codes = portfolio::artifact_event_codes(line).ok_or_else(|| {
        ModelBundleError::Output(std::io::Error::other(format!(
            "the domain model {line} has no event-ownership contract"
        )))
    })?;
    let events: Vec<String> = codes
        .iter()
        .filter_map(|code| {
            quantrule_backtest::strategy::registry::event_id(*code).map(str::to_owned)
        })
        .collect();
    let bundle = out.join("model");
    render_report::ensure_available(&bundle).map_err(ModelBundleError::Bundle)?;
    std::fs::create_dir_all(&bundle).map_err(ModelBundleError::Output)?;
    let full_readings = artifacts::cross_asset_readings_csv(run, &config.data.timestamp_convention)
        .map_err(|message| ModelBundleError::Output(std::io::Error::other(message)))?;
    let readings = artifacts::filter_csv_columns(&full_readings, columns)
        .map_err(|message| ModelBundleError::Output(std::io::Error::other(message)))?;
    let owned_events =
        artifacts::domain_spec_events_csv(run, &codes, &config.data.timestamp_convention);
    let panel = run
        .panel_readings()
        .ok_or_else(|| ModelBundleError::Output(std::io::Error::other("no panel readings")))?;
    let leader = spec
        .panel_instruments
        .first()
        .map_or(run.instrument(), String::as_str);
    let panel_csv = artifacts::panel_csv(
        panel,
        leader,
        run.evaluation_timeframe_secs(),
        &config.data.timestamp_convention,
    );
    write_bundle_file(&bundle, "readings.csv", readings.as_bytes())?;
    write_bundle_file(&bundle, "events.csv", owned_events.as_bytes())?;
    write_bundle_file(&bundle, "panel.csv", panel_csv.as_bytes())?;

    let timeframe_secs = run.evaluation_timeframe_secs();
    let timeframe = run.base().timeframe(timeframe_secs);
    let convention = config
        .data
        .canonical_timestamp_convention()
        .map_err(|error| ModelBundleError::Output(std::io::Error::other(error.to_string())))?;
    let interval = i64::try_from(timeframe_secs).unwrap_or(i64::MAX);
    let first_open_time = timeframe
        .and_then(|timeframe| timeframe.candles().first())
        .map(|candle| convention.bar_start(candle.timestamp(), interval));
    let last_open_time = timeframe
        .and_then(|timeframe| timeframe.candles().last())
        .map(|candle| convention.bar_start(candle.timestamp(), interval));
    let names = vec![
        "events.csv".to_owned(),
        "panel.csv".to_owned(),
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
    let computation = computation_identity(&ComputationIdentityInputs {
        data_version: data_identity,
        universe_version: &config.data.universe_version,
        model_id,
        manifest_hash: &manifest_hash.to_string(),
        registry_version: quantrule_model::REGISTRY_VERSION,
        indicator_dependencies: &dependencies,
        dependency_fingerprint,
        parameters_hash: &config.model_input_hash,
        code_identity,
        runtime_version,
        timeframes: timeframe_labels,
        alignment_policy: "point-in-time-common-timestamp/no-forward-fill",
        output_schema: "quantrule.model-cross-asset-artifact/v1",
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
        "panel_instruments": spec.panel_instruments,
        "panel_alignment": {
            "policy": if spec.panel_max_staleness_secs == 0 {
                "exact-common-closed-timestamp"
            } else {
                "as-of-bounded-staleness"
            },
            "max_staleness_secs": spec.panel_max_staleness_secs,
            "forward_fill": false,
            "source_identity": "panel_provenance"
        },
        "session": config.data.session.canonical_token(),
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
    let spec_value = json!({
        "schema": spec.schema,
        "id": spec.id,
        "instrument": spec.instrument,
        "family": spec.family,
        "ladder": spec.timeframes,
        "evaluation_timeframe": spec.evaluation_timeframe_secs,
        "registry_version": quantrule_model::REGISTRY_VERSION,
        "panel_instruments": spec.panel_instruments,
        "panel_max_staleness_secs": spec.panel_max_staleness_secs,
    });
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
        config: json!({
            "model_id": config.model_id,
            "model": crate::config::effective_json(effective_model),
            "ladder": ladder.iter().map(|seconds| timeframe_label(*seconds)).collect::<Vec<_>>(),
            "model_portfolio": portfolio_metadata,
        }),
        spec: Some(spec_value),
        artifacts: &names,
        active_events: Some(&events),
    })
    .map_err(ModelBundleError::Output)?;
    write_bundle_file(&bundle, "provenance.json", &provenance)?;
    let json = serde_json::to_vec(&json!({
        "schema": "quantrule.model-portfolio-bundle/v1",
        "model_version": config.model_id,
        "model_line": line,
        "artifacts": names,
    }))
    .map_err(|error| ModelBundleError::Output(std::io::Error::other(error)))?;
    Ok(BundleOutput {
        path: bundle,
        names,
        json,
    })
}

fn write_bundle_file(bundle: &Path, name: &str, bytes: &[u8]) -> Result<(), ModelBundleError> {
    std::fs::write(bundle.join(name), bytes).map_err(|error| {
        ModelBundleError::Output(std::io::Error::other(format!("write {name}: {error}")))
    })
}

fn artifact_names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn timeframe_label(timeframe_secs: u64) -> &'static str {
    Timeframe::ALL
        .iter()
        .find(|timeframe| u64::from(timeframe.seconds()) == timeframe_secs)
        .map_or("15m", |timeframe| timeframe.code())
}
