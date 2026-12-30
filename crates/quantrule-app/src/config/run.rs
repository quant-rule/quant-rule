//! `run.json`: the composition root.
//!
//! The run file names the data, model, execution, and portfolio files, and the
//! output root. This module reads them in contract
//! order, resolves every path against the file that names it, builds the
//! engine configs, and runs the cross-config checks that need more than one
//! file. No candle is read and no output is written here: a config error
//! leaves the filesystem untouched.
//!
//! A `quantrule.run/v4` file names the strategy and the four engine files; a
//! `quantrule.run/v3` file is model-only and must not carry a strategy. A
//! `quantrule.run/v5` file names packs and upstream artifacts by content hash
//! instead of naming strategy, execution, and portfolio files. Because the
//! persistent registry does not exist yet, a v5 run is loaded through
//! [`RunConfig::load_with`] with a supplied [`RunReferenceResolver`]. The legacy
//! [`RunConfig::load`] stays the v3/v4 path and rejects a v5 reference it was
//! not given bytes for.

use std::io;
use std::path::{Path, PathBuf};

use quantrule_api::{Identity, IdentityKind, RunArtifactReference};
use quantrule_backtest::portfolio::PortfolioConfig;
use quantrule_data::Timeframe;
use quantrule_model::input::MarketStateConfig;
use serde_json::Value;

use super::data::{self, DataConfig};
use super::error::ConfigError;
use super::execution::{self, ExecutionRunConfig};
use super::fingerprint::{fingerprint_legacy, fingerprint_v5, model_input_hash};
use super::model;
use super::path::{display, file_name, referenced_path};
use super::portfolio;
use super::read::{self, ROOT};
use super::run_v5::{self, RunV5, V5RunFile};
use super::strategy::StrategyConfig;
use crate::pack::{ContentReference, ReferenceKind, RunReferenceResolver, RunReferences};

pub use super::fingerprint::fingerprint_bundle;

/// The v4 run schema: the strategy is part of the run.
pub const RUN_SCHEMA: &str = "quantrule.run/v4";
/// The model-only schema, accepted without a strategy.
pub const RUN_SCHEMA_V3: &str = "quantrule.run/v3";
/// The research-artifact schema, which references packs by content hash.
pub const RUN_SCHEMA_V5: &str = "quantrule.run/v5";

/// One validated run, ready for the pipeline.
#[derive(Debug, Clone)]
pub struct RunConfig {
    /// The run name, recorded in provenance.
    pub name: String,
    /// The resolved output root.
    pub output_root: PathBuf,
    /// The schema the run file declared.
    pub schema_version: String,
    /// A stable fingerprint of the config files and content references.
    pub config_hash: String,
    /// The model-input identity: data version label, model config bytes, the
    /// effective model ladder, the requested period bounds, and the timestamp
    /// convention. It is invariant under a strategy-only change, so a model
    /// bundle can be reused across strategy cells.
    pub model_input_hash: String,
    /// The resolved config paths. The engine files are absent in a v5 run.
    pub paths: ConfigPaths,
    /// The optional model identity, such as `model:price-core@2026-12-12`.
    pub model_id: Option<String>,
    /// The selected model identities for a multi-model run, sorted. Empty for
    /// a single-model legacy run.
    pub model_ids: Vec<String>,
    /// The optional execution identity, such as `execution:next-open@2026-12-12`.
    pub execution_id: Option<String>,
    /// The optional portfolio identity, such as `portfolio:fixed-risk@2026-12-12`.
    pub portfolio_id: Option<String>,
    /// The data engine's source and ladder.
    pub data: DataConfig,
    /// The optional model ladder. `None` means the full data ladder.
    pub model_ladder: Option<Vec<Timeframe>>,
    /// The model engine's configuration.
    pub model: MarketStateConfig,
    /// The human-owned strategy, when the run config names one.
    pub strategy: Option<StrategyConfig>,
    /// The execution engine's configuration and fill policy.
    pub execution: ExecutionRunConfig,
    /// The portfolio engine's configuration.
    pub portfolio: PortfolioConfig,
    /// The resolved v5 packs and references, absent for v3 and v4.
    pub v5: Option<RunV5>,
}

/// The resolved config files.
#[derive(Debug, Clone)]
pub struct ConfigPaths {
    /// The run file itself.
    pub run: PathBuf,
    /// The data file.
    pub data: PathBuf,
    /// The model file.
    pub model: PathBuf,
    /// The execution file, absent in a v5 run.
    pub execution: Option<PathBuf>,
    /// The portfolio file, absent in a v5 run.
    pub portfolio: Option<PathBuf>,
    /// The strategy file, absent in a v3 or v5 run.
    pub strategy: Option<PathBuf>,
}

impl RunConfig {
    /// Loads and validates a run from its `run.json`.
    ///
    /// This is the v3/v4 path. A v5 run needs [`RunConfig::load_with`] and a
    /// reference resolver supplied by the caller's config bundle; the data
    /// service owns the persistent pack and artifact catalog.
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] naming the file and JSON path when a file is
    /// missing or unreadable, is not JSON, disagrees with its schema, fails a
    /// cross-config check, or is a v5 run whose references were not supplied.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        Self::load_with(path, &NoReferences)
    }

    /// Loads a v5 run's reference set and config hash without resolving packs.
    ///
    /// The data service uses this structural pass to carry the references in
    /// the config bundle. It validates the run, data and model files and every
    /// id/hash pair; it does not read a pack, signal or model body.
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] when the file is not v5, a referenced data or
    /// model file is missing or invalid, or a v5 reference is malformed.
    pub fn load_v5_references(
        path: &Path,
    ) -> Result<(String, Vec<RunArtifactReference>), ConfigError> {
        let (run, paths) = load_v5_structural(path)?;
        let run_name = file_name(path);
        let Some(v5) = &run.v5 else {
            return Err(ConfigError::schema(
                run_name,
                "$.schema",
                RUN_SCHEMA_V5,
                &run.schema,
            ));
        };
        let references = v5.references();
        let config_hash = fingerprint_v5(&paths, &references)?;
        let artifacts = references
            .each()
            .map(|(kind, reference)| RunArtifactReference {
                kind,
                id: reference.id.clone(),
                hash: reference.hash.clone(),
                pack: None,
            })
            .collect();
        Ok((config_hash, artifacts))
    }

    /// Loads and validates a run, resolving v5 pack and artifact references.
    ///
    /// # Errors
    ///
    /// Returns a [`ConfigError`] naming the file and JSON path when a file is
    /// missing or unreadable, is not JSON, disagrees with its schema, fails a
    /// cross-config check, or when a reference is missing, mismatched, or has
    /// the wrong kind.
    pub fn load_with(
        path: &Path,
        references: &dyn RunReferenceResolver,
    ) -> Result<Self, ConfigError> {
        let run_name = file_name(path);
        let run = parse(&load_document(path, run_name)?, run_name)?;
        let base = path.parent().unwrap_or_else(|| Path::new("."));

        let paths = ConfigPaths {
            run: path.to_path_buf(),
            data: referenced_path(base, &run.data, run_name, "$.data")?,
            model: referenced_path(base, &run.model, run_name, "$.model")?,
            execution: run
                .execution
                .as_deref()
                .map(|name| referenced_path(base, name, run_name, "$.execution"))
                .transpose()?,
            portfolio: run
                .portfolio
                .as_deref()
                .map(|name| referenced_path(base, name, run_name, "$.portfolio"))
                .transpose()?,
            strategy: run
                .strategy
                .as_deref()
                .map(|name| referenced_path(base, name, run_name, "$.strategy"))
                .transpose()?,
        };

        let data = data::parse(
            &load_document(&paths.data, display(&run.data))?,
            display(&run.data),
            paths.data.parent().unwrap_or(base),
        )?;
        let model = model::parse(
            &load_document(&paths.model, display(&run.model))?,
            display(&run.model),
        )?;

        let (strategy, execution, portfolio, v5) = match &run.v5 {
            Some(v5_file) => {
                let ladder = run
                    .model_timeframes
                    .as_deref()
                    .unwrap_or(&data.available_timeframes);
                let resolved = run_v5::resolve(
                    run_name,
                    v5_file,
                    &data,
                    run.model_id.as_deref(),
                    ladder,
                    references,
                )?;
                (
                    Some(resolved.strategy),
                    resolved.execution,
                    resolved.portfolio,
                    Some(resolved.v5),
                )
            }
            None => {
                let execution_path = paths
                    .execution
                    .as_ref()
                    .ok_or_else(|| ConfigError::missing_field(run_name, "$.execution"))?;
                let portfolio_path = paths
                    .portfolio
                    .as_ref()
                    .ok_or_else(|| ConfigError::missing_field(run_name, "$.portfolio"))?;
                let execution_name = run.execution.as_deref().unwrap_or("execution.json");
                let portfolio_name = run.portfolio.as_deref().unwrap_or("portfolio.json");
                let execution = execution::parse(
                    &load_document(execution_path, display(execution_name))?,
                    display(execution_name),
                )?;
                let portfolio = portfolio::parse(
                    &load_document(portfolio_path, display(portfolio_name))?,
                    display(portfolio_name),
                )?;
                let strategy = match &paths.strategy {
                    Some(path) => Some(super::strategy::load(path)?.0),
                    None => None,
                };
                (strategy, execution, portfolio, None)
            }
        };

        let config_hash = match &v5 {
            Some(v5) => fingerprint_v5(&paths, &v5.references)?,
            None => fingerprint_legacy(&paths)?,
        };
        let model_input_hash = model_input_hash(&paths, &data, run.model_timeframes.as_deref())?;
        let config = Self {
            name: run.name,
            schema_version: run.schema,
            output_root: base.join(&run.output_root),
            config_hash,
            model_input_hash,
            paths,
            model_id: run.model_id.clone(),
            model_ids: run.models.clone().unwrap_or_default(),
            execution_id: run.execution_id,
            portfolio_id: run.portfolio_id,
            data,
            model_ladder: run.model_timeframes,
            model,
            strategy,
            execution,
            portfolio,
            v5,
        };
        config.validate_cross()?;
        config.validate_identities()?;
        Ok(config)
    }

    /// The v5 references, when this is a v5 run.
    #[must_use]
    pub fn references(&self) -> Option<&RunReferences> {
        self.v5.as_ref().map(|v5| &v5.references)
    }

    /// The v5 reference for one kind, when present.
    #[must_use]
    pub fn reference(&self, kind: ReferenceKind) -> Option<&ContentReference> {
        self.references()
            .and_then(|references| references.for_kind(kind))
    }

    /// The provenance value for the v5 references, when this is a v5 run.
    ///
    /// The backtest manifest and provenance record this value, and the
    /// canonical digest excludes both files, so a reference never changes the
    /// result digest.
    #[must_use]
    pub fn references_provenance(&self) -> Option<serde_json::Value> {
        self.references().map(RunReferences::to_value)
    }

    pub(super) fn validate_identities(&self) -> Result<(), ConfigError> {
        let strategy_models = self
            .strategy
            .as_ref()
            .filter(|strategy| !strategy.model_selection().is_empty())
            .map(|strategy| {
                let mut models = strategy.model_selection().to_vec();
                models.sort();
                models
            });
        validate_identity_fields(IdentityFields {
            run_file: file_name(&self.paths.run),
            model_file: file_name(&self.paths.model),
            model_id: self.model_id.as_deref(),
            model_ids: &self.model_ids,
            execution_id: self.execution_id.as_deref(),
            portfolio_id: self.portfolio_id.as_deref(),
            model: &self.model,
            strategy_models: strategy_models.as_deref(),
        })
    }

    pub(super) fn validate_cross(&self) -> Result<(), ConfigError> {
        let run_file = file_name(&self.paths.run);
        let execution_file = self
            .paths
            .execution
            .as_ref()
            .map_or(run_file, |path| file_name(path));
        let execution_path = if self.v5.is_some() {
            "$.execution_model"
        } else {
            "$.fill_timeframe"
        };

        data::validate_ladder(
            &self.data,
            &self.model,
            file_name(&self.paths.data),
            file_name(&self.paths.model),
        )?;

        if let Some(strategy) = &self.strategy {
            let strategy_file = self
                .paths
                .strategy
                .as_ref()
                .map_or(run_file, |path| file_name(path));
            let strategy_path = if self.v5.is_some() {
                "$.strategy_pack"
            } else {
                "$.execution_timeframe"
            };
            if strategy.execution_timeframe != self.execution.fill_timeframe {
                return Err(ConfigError::inconsistent(
                    strategy_file,
                    strategy_path,
                    self.execution.fill_timeframe.code(),
                    strategy.execution_timeframe.code(),
                ));
            }
            if !self
                .data
                .available_timeframes
                .contains(&strategy.execution_timeframe)
            {
                return Err(ConfigError::inconsistent(
                    strategy_file,
                    strategy_path,
                    "a timeframe from the available data ladder",
                    strategy.execution_timeframe.code(),
                ));
            }
            for timeframe in &strategy.context_timeframes {
                if !self.data.available_timeframes.contains(timeframe) {
                    return Err(ConfigError::inconsistent(
                        strategy_file,
                        strategy_path,
                        "timeframes from the available data ladder",
                        timeframe.code(),
                    ));
                }
            }
            if let Some(ladder) = &self.model_ladder {
                // The worker builds the strategy snapshot from the model
                // ladder; a context or condition timeframe outside it fails
                // after the run has been accepted. Reject it at load instead.
                for timeframe in &strategy.context_timeframes {
                    if !ladder.contains(timeframe) {
                        return Err(ConfigError::inconsistent(
                            run_file,
                            "$.model_timeframes",
                            "a ladder that contains every strategy context timeframe",
                            timeframe.code(),
                        ));
                    }
                }
                let mut condition_timeframes = strategy.condition_timeframes();
                if let Some((seconds, _, _, _)) = strategy.compression_event() {
                    condition_timeframes.push(seconds);
                }
                for seconds in condition_timeframes {
                    if !ladder
                        .iter()
                        .any(|timeframe| u64::from(timeframe.seconds()) == seconds)
                    {
                        return Err(ConfigError::inconsistent(
                            run_file,
                            "$.model_timeframes",
                            "a ladder that contains every strategy condition timeframe",
                            &seconds.to_string(),
                        ));
                    }
                }
            }
        }

        if let Some(ladder) = &self.model_ladder {
            data::validate_model_ladder(
                run_file,
                &self.data,
                ladder,
                Some(self.execution.fill_timeframe),
            )?;
        }

        if !self
            .data
            .available_timeframes
            .contains(&self.execution.fill_timeframe)
        {
            return Err(ConfigError::inconsistent(
                execution_file,
                execution_path,
                "a timeframe from the available data ladder",
                self.execution.fill_timeframe.code(),
            ));
        }
        Ok(())
    }
}

/// Loads the v5 structural files and applies every pack-independent check.
///
/// The catalog and the structural loader have no pack bodies, so they share
/// this validator with the full loader for the identity and ladder rules that
/// depend only on `run.json`, `data.json`, and `model.json`.
fn load_v5_structural(path: &Path) -> Result<(RunFile, ConfigPaths), ConfigError> {
    let run_name = file_name(path);
    let run = parse(&load_document(path, run_name)?, run_name)?;
    if run.v5.is_none() {
        return Err(ConfigError::schema(
            run_name,
            "$.schema",
            RUN_SCHEMA_V5,
            &run.schema,
        ));
    }
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let paths = ConfigPaths {
        run: path.to_path_buf(),
        data: referenced_path(base, &run.data, run_name, "$.data")?,
        model: referenced_path(base, &run.model, run_name, "$.model")?,
        execution: None,
        portfolio: None,
        strategy: None,
    };
    let data_name = display(&run.data);
    let model_name = display(&run.model);
    let data = data::parse(
        &load_document(&paths.data, data_name)?,
        data_name,
        paths.data.parent().unwrap_or(base),
    )?;
    let model = model::parse(&load_document(&paths.model, model_name)?, model_name)?;
    validate_pack_independent(run_name, model_name, data_name, &run, &data, &model)?;
    Ok((run, paths))
}

/// Cross-checks a v5 run's structural files without resolving its packs.
///
/// # Errors
///
/// Returns [`ConfigError`] when the run file is not v5, a referenced data or
/// model file is missing, unreadable, or invalid, or when the identity or
/// data/model/timeframe rules the full loader enforces disagree.
pub(super) fn validate_v5_structure(path: &Path) -> Result<(), ConfigError> {
    load_v5_structural(path).map(|_| ())
}

/// Apply the identity and ladder cross-checks shared by both loaders.
fn validate_pack_independent(
    run_name: &str,
    model_name: &str,
    data_name: &str,
    run: &RunFile,
    data: &DataConfig,
    model: &MarketStateConfig,
) -> Result<(), ConfigError> {
    let model_ids = run.models.as_deref().unwrap_or(&[]);
    validate_identity_fields(IdentityFields {
        run_file: run_name,
        model_file: model_name,
        model_id: run.model_id.as_deref(),
        model_ids,
        execution_id: run.execution_id.as_deref(),
        portfolio_id: run.portfolio_id.as_deref(),
        model,
        strategy_models: None,
    })?;
    data::validate_ladder(data, model, data_name, model_name)?;
    if let Some(ladder) = run.model_timeframes.as_deref() {
        // The execution fill timeframe lives in the execution pack, which the
        // structural path does not resolve; the full loader checks it later.
        data::validate_model_ladder(run_name, data, ladder, None)?;
    }
    Ok(())
}

/// Identity rules shared by the full loader and the v5 structural loader.
struct IdentityFields<'a> {
    run_file: &'a str,
    model_file: &'a str,
    model_id: Option<&'a str>,
    model_ids: &'a [String],
    execution_id: Option<&'a str>,
    portfolio_id: Option<&'a str>,
    model: &'a MarketStateConfig,
    strategy_models: Option<&'a [String]>,
}

fn validate_identity_fields(fields: IdentityFields<'_>) -> Result<(), ConfigError> {
    let IdentityFields {
        run_file,
        model_file,
        model_id,
        model_ids,
        execution_id,
        portfolio_id,
        model,
        strategy_models,
    } = fields;
    // A current run must name its model edition. `none`/`unknown` are
    // legacy-row sentinels, not identities; a current config may not
    // produce one.
    if model_id.is_none() {
        return Err(ConfigError::missing_field(run_file, "$.model_id"));
    }
    let selects_elpm = model_id
        .into_iter()
        .chain(model_ids.iter().map(String::as_str))
        .any(|model| {
            Identity::parse(model).is_ok_and(|identity| {
                identity.kind() == IdentityKind::Model && identity.line() == "liquidation-pressure"
            })
        });
    if selects_elpm && model.elpm().is_none() {
        return Err(ConfigError::missing_field(model_file, "$.elpm"));
    }
    super::selection::validate_selection_fields(run_file, model_id, model_ids, strategy_models)?;
    for (field, value, kind) in [
        ("model_id", model_id, IdentityKind::Model),
        ("execution_id", execution_id, IdentityKind::Execution),
        ("portfolio_id", portfolio_id, IdentityKind::Portfolio),
    ] {
        if let Some(identity) = value {
            let parsed = Identity::parse(identity).map_err(|error| {
                ConfigError::range(
                    run_file,
                    &format!("$.{field}"),
                    &format!("{}:{}", kind, error.reason()),
                    identity,
                )
            })?;
            if parsed.kind() != kind {
                return Err(ConfigError::range(
                    run_file,
                    &format!("$.{field}"),
                    &format!("{kind}:<line>@<YYYY-MM-DD>"),
                    identity,
                ));
            }
        }
    }
    Ok(())
}

/// The parsed `run.json`, before its referenced files are read.
#[derive(Debug)]
pub(super) struct RunFile {
    pub(super) name: String,
    pub(super) schema: String,
    model_id: Option<String>,
    models: Option<Vec<String>>,
    execution_id: Option<String>,
    portfolio_id: Option<String>,
    data: String,
    model: String,
    execution: Option<String>,
    portfolio: Option<String>,
    pub(super) model_timeframes: Option<Vec<Timeframe>>,
    pub(super) output_root: String,
    pub(super) strategy: Option<String>,
    pub(super) v5: Option<V5RunFile>,
}

pub(super) fn parse(value: &Value, file: &str) -> Result<RunFile, ConfigError> {
    let object = read::object(file, ROOT, value)?;
    let schema =
        read::string(file, "$.schema", read::field(file, ROOT, object, "schema")?)?.to_owned();
    let allowed: &[&str] = match schema.as_str() {
        RUN_SCHEMA_V5 => &[
            "schema",
            "name",
            "model_id",
            "execution_id",
            "portfolio_id",
            "data",
            "model",
            "model_artifact",
            "strategy_pack",
            "signal_artifact",
            "portfolio_policy",
            "execution_model",
            "account",
            "execution",
            "portfolio",
            "strategy",
            "model_timeframes",
            "output_root",
        ],
        RUN_SCHEMA => &[
            "schema",
            "name",
            "model_id",
            "models",
            "execution_id",
            "portfolio_id",
            "data",
            "model",
            "execution",
            "portfolio",
            "model_timeframes",
            "output_root",
            "strategy",
        ],
        RUN_SCHEMA_V3 => &[
            "schema",
            "name",
            "model_id",
            "execution_id",
            "portfolio_id",
            "data",
            "model",
            "execution",
            "portfolio",
            "model_timeframes",
            "output_root",
            "strategy",
        ],
        other => {
            return Err(ConfigError::schema(
                file,
                "$.schema",
                "quantrule.run/v5, quantrule.run/v4 or quantrule.run/v3",
                other,
            ));
        }
    };
    read::check_fields(file, ROOT, object, allowed)?;

    let v5 = if schema == RUN_SCHEMA_V5 {
        for (field, replacement) in [
            ("execution", "$.execution_model"),
            ("portfolio", "$.portfolio_policy"),
            ("strategy", "$.strategy_pack"),
            ("execution_id", "$.execution_model"),
            ("portfolio_id", "$.portfolio_policy"),
        ] {
            if object.contains_key(field) {
                return Err(ConfigError::unsupported(
                    file,
                    &format!("$.{field}"),
                    &format!("absent in quantrule.run/v5; use {replacement}"),
                    "present",
                ));
            }
        }
        Some(V5RunFile::parse(file, object)?)
    } else {
        None
    };

    let strategy = match schema.as_str() {
        RUN_SCHEMA => Some(
            read::non_empty_string(
                file,
                "$.strategy",
                read::field(file, ROOT, object, "strategy")?,
            )?
            .to_owned(),
        ),
        RUN_SCHEMA_V3 => {
            if object.contains_key("strategy") {
                return Err(ConfigError::schema(
                    file,
                    "$.strategy",
                    "absent in quantrule.run/v3",
                    "present",
                ));
            }
            None
        }
        RUN_SCHEMA_V5 => None,
        _ => None,
    };
    let execution = if v5.is_some() {
        None
    } else {
        Some(
            read::non_empty_string(
                file,
                "$.execution",
                read::field(file, ROOT, object, "execution")?,
            )?
            .to_owned(),
        )
    };
    let portfolio = if v5.is_some() {
        None
    } else {
        Some(
            read::non_empty_string(
                file,
                "$.portfolio",
                read::field(file, ROOT, object, "portfolio")?,
            )?
            .to_owned(),
        )
    };

    Ok(RunFile {
        name: read::non_empty_string(file, "$.name", read::field(file, ROOT, object, "name")?)?
            .to_owned(),
        schema,
        model_id: optional_identity(file, object, "model_id")?,
        models: super::selection::parse_registered_models(file, object)?,
        execution_id: optional_identity(file, object, "execution_id")?,
        portfolio_id: optional_identity(file, object, "portfolio_id")?,
        data: read::non_empty_string(file, "$.data", read::field(file, ROOT, object, "data")?)?
            .to_owned(),
        model: read::non_empty_string(file, "$.model", read::field(file, ROOT, object, "model")?)?
            .to_owned(),
        execution,
        portfolio,
        model_timeframes: object
            .get("model_timeframes")
            .map(|value| parse_model_timeframes(file, value))
            .transpose()?,
        output_root: read::non_empty_string(
            file,
            "$.output_root",
            read::field(file, ROOT, object, "output_root")?,
        )?
        .to_owned(),
        strategy,
        v5,
    })
}

fn parse_model_timeframes(file: &str, value: &Value) -> Result<Vec<Timeframe>, ConfigError> {
    let values = read::array(file, "$.model_timeframes", value)?;
    if values.is_empty() {
        return Err(ConfigError::range(
            file,
            "$.model_timeframes",
            "a non-empty ascending timeframe list",
            "[]",
        ));
    }
    let mut timeframes: Vec<Timeframe> = Vec::with_capacity(values.len());
    for (index, item) in values.iter().enumerate() {
        let path = read::index("$.model_timeframes", index);
        let timeframe = data::timeframe(file, &path, item)?;
        if let Some(previous) = timeframes.last()
            && previous.seconds() >= timeframe.seconds()
        {
            return Err(ConfigError::range(
                file,
                "$.model_timeframes",
                "strictly ascending, without duplicates",
                &read::observed(value),
            ));
        }
        timeframes.push(timeframe);
    }
    Ok(timeframes)
}

fn optional_identity(
    file: &str,
    object: &serde_json::Map<String, Value>,
    field: &str,
) -> Result<Option<String>, ConfigError> {
    match object.get(field) {
        Some(value) => Ok(Some(
            read::non_empty_string(file, &format!("$.{field}"), value)?.to_owned(),
        )),
        None => Ok(None),
    }
}

fn load_document(path: &Path, file: &str) -> Result<Value, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => ConfigError::missing_file(file),
        _ => ConfigError::unreadable_file(file),
    })?;
    serde_json::from_str(&text).map_err(|error| ConfigError::invalid_json(file, &error.to_string()))
}

/// The no-op resolver used by [`RunConfig::load`].
///
/// A v5 run loaded this way fails at its first reference with a missing-file
/// error, which names the field a caller must supply bytes for.
struct NoReferences;

impl RunReferenceResolver for NoReferences {
    fn resolve(&self, _kind: ReferenceKind, _reference: &ContentReference) -> Option<&[u8]> {
        None
    }
}
