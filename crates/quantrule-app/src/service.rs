//! The shared application service.
//!
//! One [`AppService`] binds a workspace to the use cases every service adapter
//! needs: list datasets, load and validate a run, compute the model over the
//! configured ladder, and export a deterministic run summary. The service
//! adapters call these methods instead of reaching into the engine crates or
//! repeating path resolution.
//!
//! The service owns file access. The engines remain pure: the service passes
//! validated configuration and loaded candles into them and returns their
//! values unchanged. The browser and command shell reach these use cases only
//! through the gateway and the services.

use std::fs;
use std::path::{Path, PathBuf};

use quantrule_data::{CandleWindow, Timeframe, TimeframeSet};
use quantrule_model::run::ModelRun;
use serde_json::Value;

use crate::artifact::model_bundle::BundleOutput;
use crate::config::{RunConfig, StrategyConfig};
use crate::csv::{SourceError, TolerantWindow};
use crate::dataset::{Dataset, DatasetSummary};
use crate::error::AppError;
use crate::export;
use crate::pack::RunReferenceResolver;
use crate::pipeline::{self, WindowMode};
use crate::stages::analytics::{self, AnalyticsOutcome, AnalyticsRequest, AnalyticsRunError};
use crate::stages::backtest::{self, BacktestOutcome, BacktestRequest, BacktestRunError};
use crate::stages::backtest_from_model::{self, BacktestFromModelRequest};
use crate::stages::data;
use crate::stages::execution::{self, ExecutionOutcome, ExecutionRequest, ExecutionRunError};
use crate::stages::model::{self, ModelReportError, ModelReportRequest};
use crate::stages::portfolio::{self, PortfolioOutcome, PortfolioRequest, PortfolioRunError};
use crate::stages::qualification::{
    self, QualificationOutcome, QualificationRequest, QualificationRunError,
};
use crate::stages::strategy::{
    self, StrategyExplainRequest, StrategyModelsRequest, StrategyOutcome, StrategyRunError,
    StrategyRunRequest,
};
use crate::workspace::Workspace;

/// The application service for one local workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppService {
    workspace: Workspace,
}

impl AppService {
    /// Opens an existing local workspace.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Workspace`] when the root is missing or is not a
    /// directory.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, AppError> {
        Ok(Self {
            workspace: Workspace::open(root)?,
        })
    }

    /// Discovers the nearest enclosing workspace from a file or directory.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Workspace`] when no enclosing workspace exists.
    pub fn discover(start: impl AsRef<Path>) -> Result<Self, AppError> {
        Ok(Self {
            workspace: Workspace::discover(start)?,
        })
    }

    /// Opens the workspace that owns a run configuration.
    ///
    /// A configuration inside a workspace uses that workspace. A standalone
    /// configuration uses its own directory, so validation never requires the
    /// caller to invent a workspace root.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Workspace`] when neither an enclosing workspace nor
    /// the configuration's directory exists.
    pub fn open_for_config(config: impl AsRef<Path>) -> Result<Self, AppError> {
        let config = config.as_ref();
        if let Ok(service) = Self::discover(config) {
            return Ok(service);
        }
        let parent = config
            .parent()
            .filter(|parent| parent.is_dir())
            .unwrap_or_else(|| Path::new("."));
        Self::open(parent)
    }

    /// The workspace this service operates on.
    #[must_use]
    pub fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    /// Lists the local candle datasets in sorted order.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Io`] when a source directory cannot be read.
    pub fn datasets(&self) -> Result<Vec<Dataset>, AppError> {
        self.workspace.datasets()
    }

    /// Summarises one local candle dataset.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Dataset`] or [`AppError::Source`] when the path is
    /// not a valid M1 CSV source.
    pub fn dataset_summary(&self, path: impl AsRef<Path>) -> Result<DatasetSummary, AppError> {
        Dataset::open(path)?.summary()
    }

    /// Loads and validates one run configuration.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Config`] when any file is missing, malformed, or
    /// inconsistent with another file.
    pub fn load_run(&self, path: impl AsRef<Path>) -> Result<RunConfig, AppError> {
        Ok(RunConfig::load(path.as_ref())?)
    }

    /// Loads one run configuration, resolving v5 pack and artifact references.
    ///
    /// This is the use-case seam for a caller that holds the referenced bytes,
    /// such as a config bundle or a test. The data service owns the persistent
    /// pack and artifact catalog that supplies them in production.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Config`] when any file is missing, malformed, or
    /// inconsistent, or when a v5 reference is missing or mismatched.
    pub fn load_run_with(
        &self,
        path: impl AsRef<Path>,
        references: &dyn RunReferenceResolver,
    ) -> Result<RunConfig, AppError> {
        Ok(RunConfig::load_with(path.as_ref(), references)?)
    }

    /// Loads one run and returns its validated summary.
    ///
    /// This is the same work as `run check`: it reads every configuration file,
    /// resolves every path, and applies every cross-config rule without reading
    /// a candle.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Config`] when the run is invalid.
    pub fn check_run(&self, path: impl AsRef<Path>) -> Result<RunSummary, AppError> {
        let config = self.load_run(path)?;
        Ok(RunSummary::from_config(&config))
    }

    /// Loads one run, computes its model over the configured ladder, and
    /// returns the model plus its summary.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Config`] for an invalid run, and
    /// [`AppError::Source`] or [`AppError::Pipeline`] when the candles cannot
    /// be loaded or the selected period is empty.
    pub fn run_model(&self, path: impl AsRef<Path>) -> Result<ModelRunOutcome, AppError> {
        let config = self.load_run(path)?;
        let model = pipeline::run_model(&config)?;
        let summary = ModelRunSummary::from_run(&model);
        Ok(ModelRunOutcome {
            run: RunSummary::from_config(&config),
            model,
            summary,
        })
    }

    /// Exports the validated summary of one run as deterministic JSON.
    ///
    /// The file is written only after the run validates. An existing file is
    /// replaced; the caller chooses a fresh path when it needs an immutable
    /// artifact.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Config`] for an invalid run, and [`AppError::Io`]
    /// when the destination cannot be written.
    pub fn export_run_summary(
        &self,
        config: impl AsRef<Path>,
        out: impl AsRef<Path>,
    ) -> Result<RunSummary, AppError> {
        let summary = self.check_run(config)?;
        export::write_run_summary_file(&summary, out.as_ref())?;
        Ok(summary)
    }

    /// Runs the model report over the configured ladder or a model spec and
    /// writes its bundle.
    ///
    /// # Errors
    ///
    /// Returns [`ModelReportError`] when the configuration, source, model,
    /// spec, or artifact fails.
    pub fn run_model_report(
        request: &ModelReportRequest<'_>,
    ) -> Result<BundleOutput, ModelReportError> {
        model::run_report(request)
    }

    /// Loads a CSV source strictly.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the source or the data engine rejects a row.
    pub fn inspect_candles(path: impl AsRef<Path>) -> Result<CandleWindow, SourceError> {
        data::inspect_candles(path.as_ref())
    }

    /// Loads a CSV source tolerantly.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the source cannot be read or the header is
    /// invalid.
    pub fn inspect_candles_tolerant(path: impl AsRef<Path>) -> Result<TolerantWindow, SourceError> {
        data::inspect_candles_tolerant(path.as_ref())
    }

    /// Builds the supported timeframe ladder from one M1 CSV source.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the source or the data engine rejects a row.
    pub fn inspect_timeframes(path: impl AsRef<Path>) -> Result<TimeframeSet, SourceError> {
        data::inspect_timeframes(path.as_ref())
    }

    /// Computes the event batch over one CSV source.
    ///
    /// # Errors
    ///
    /// Returns [`SourceError`] when the source or the data engine fails.
    pub fn compute_events(
        path: impl AsRef<Path>,
        window: WindowMode,
    ) -> Result<ModelRun, SourceError> {
        data::compute_events(path.as_ref(), window)
    }

    /// Explains one strategy decision from a model bundle.
    ///
    /// # Errors
    ///
    /// Returns [`StrategyRunError`] when the strategy or model bundle is invalid
    /// or the bar is absent.
    pub fn explain_strategy(
        request: &StrategyExplainRequest<'_>,
    ) -> Result<Value, StrategyRunError> {
        strategy::explain(request)
    }

    /// Writes the strategy decisions bundle.
    ///
    /// # Errors
    ///
    /// Returns [`StrategyRunError`] when the strategy or model bundle is
    /// invalid, the engine needs execution feedback, or the bundle fails.
    pub fn run_strategy(
        request: &StrategyRunRequest<'_>,
    ) -> Result<StrategyOutcome, StrategyRunError> {
        strategy::run(request)
    }

    /// Writes the strategy decisions bundle from one or more model bundles.
    ///
    /// # Errors
    ///
    /// Returns [`StrategyRunError`] when the strategy or model bundles are
    /// invalid, the engine needs execution feedback, or the bundle fails.
    pub fn run_strategy_models(
        request: &StrategyModelsRequest<'_>,
    ) -> Result<StrategyOutcome, StrategyRunError> {
        strategy::run_models(request)
    }

    /// Runs the execution stage over a strategy decisions bundle.
    ///
    /// # Errors
    ///
    /// Returns [`ExecutionRunError`] when the configuration, decisions, candles,
    /// execution invariant, or bundle fails.
    pub fn run_execution(
        request: &ExecutionRequest<'_>,
    ) -> Result<ExecutionOutcome, ExecutionRunError> {
        execution::run(request)
    }

    /// Replays an execution fills bundle into portfolio accounting.
    ///
    /// # Errors
    ///
    /// Returns [`PortfolioRunError`] when the configuration, fills, candles,
    /// ledger rule, or bundle fails.
    pub fn replay_portfolio(
        request: &PortfolioRequest<'_>,
    ) -> Result<PortfolioOutcome, PortfolioRunError> {
        portfolio::replay(request)
    }

    /// Runs the coupled model, strategy, execution, and portfolio stages.
    ///
    /// # Errors
    ///
    /// Returns [`BacktestRunError`] when a configuration, model, strategy,
    /// execution, ledger, bundle, or manifest fails.
    pub fn run_backtest(
        request: &BacktestRequest<'_>,
    ) -> Result<BacktestOutcome, BacktestRunError> {
        backtest::run(request)
    }

    /// Runs strategy, execution, and portfolio from a published model bundle.
    ///
    /// The model is not recomputed. The bundle is copied into the run bundle and
    /// the shared stage loop reads its published bars.
    ///
    /// # Errors
    ///
    /// Returns [`BacktestRunError`] when a configuration, strategy, model
    /// bundle, execution, ledger, stage bundle, or manifest fails.
    pub fn run_backtest_from_model(
        request: &BacktestFromModelRequest<'_>,
    ) -> Result<BacktestOutcome, BacktestRunError> {
        backtest_from_model::run(request)
    }

    /// Runs the staged backtest over several frozen model bundles.
    ///
    /// # Errors
    ///
    /// Returns [`BacktestRunError`] when the model bundles, context, stage
    /// bundle, manifest, or writer fails.
    pub fn run_backtest_from_models(
        request: &crate::stages::backtest_from_model::BacktestFromModelsRequest<'_>,
    ) -> Result<BacktestOutcome, BacktestRunError> {
        crate::stages::backtest_from_model::run_models(request)
    }

    /// Runs the staged backtest from an already-resolved run over several
    /// model bundles.
    ///
    /// # Errors
    ///
    /// Returns [`BacktestRunError`] when the merged model bundle, context,
    /// stage bundle, manifest, or writer fails.
    // The arguments mirror the resolved run call; grouping them would add a
    // wrapper that enforces no invariant.
    #[allow(clippy::too_many_arguments)]
    pub fn run_backtest_from_models_resolved(
        config: &RunConfig,
        strategy: &StrategyConfig,
        strategy_id: &str,
        models: &[std::path::PathBuf],
        selection: Option<&[u8]>,
        model_reference: Option<&[u8]>,
        out: Option<&std::path::Path>,
        data_version_digest: Option<&str>,
    ) -> Result<BacktestOutcome, BacktestRunError> {
        crate::stages::backtest_from_model::run_resolved_models(
            config,
            strategy,
            strategy_id,
            models,
            selection,
            model_reference,
            out,
            data_version_digest,
        )
    }

    /// Runs the staged backtest from an already-resolved v5 run.
    ///
    /// The worker resolves the pack and artifact references once; this seam
    /// never re-reads a config file or a pack.
    ///
    /// # Errors
    ///
    /// Returns [`BacktestRunError`] when the model bundle, context, stage
    /// bundle, manifest, or writer fails.
    pub fn run_backtest_from_model_resolved(
        config: &RunConfig,
        strategy: &StrategyConfig,
        strategy_id: &str,
        model: &std::path::Path,
        out: Option<&std::path::Path>,
        data_version_digest: Option<&str>,
        model_reference: Option<&[u8]>,
    ) -> Result<BacktestOutcome, BacktestRunError> {
        backtest_from_model::run_resolved(
            config,
            strategy,
            strategy_id,
            model,
            out,
            data_version_digest,
            model_reference,
        )
    }

    /// Evaluates a backtest bundle against human-owned qualification criteria.
    ///
    /// # Errors
    ///
    /// Returns [`QualificationRunError`] when the criteria, evidence, or bundle
    /// fails.
    pub fn qualify(
        request: &QualificationRequest<'_>,
    ) -> Result<QualificationOutcome, QualificationRunError> {
        qualification::run(request)
    }

    /// Builds the descriptive analytics metrics and tables from a backtest
    /// bundle.
    ///
    /// # Errors
    ///
    /// Returns [`AnalyticsRunError`] when the evidence bundle or the analytics
    /// bundle fails.
    pub fn evaluate_analytics(
        request: &AnalyticsRequest<'_>,
    ) -> Result<AnalyticsOutcome, AnalyticsRunError> {
        analytics::run(request)
    }
}

/// The validated, adapter-facing view of one run.
///
/// Timeframes are published as their stable wire codes, in ladder order. The
/// summary carries configuration identity and composition only; it carries no
/// reading or decision.
#[derive(Debug, Clone, PartialEq)]
pub struct RunSummary {
    /// The run name.
    pub name: String,
    /// The resolved output root.
    pub output_root: PathBuf,
    /// The stable fingerprint of the run's configuration files.
    pub config_hash: String,
    /// The optional model identity.
    pub model_id: Option<String>,
    /// The optional execution identity.
    pub execution_id: Option<String>,
    /// The optional portfolio identity.
    pub portfolio_id: Option<String>,
    /// The configured instrument.
    pub instrument: String,
    /// The caller-supplied data version.
    pub data_version: String,
    /// The resolved M1 source path.
    pub data_source: PathBuf,
    /// The available data ladder, fastest first.
    pub data_timeframes: Vec<String>,
    /// The model ladder, fastest first; the data ladder when not overridden.
    pub model_timeframes: Vec<String>,
    /// The execution fill timeframe.
    pub execution_fill_timeframe: String,
    /// The portfolio's initial cash.
    pub initial_cash: f64,
    /// The portfolio's leverage.
    pub leverage: f64,
    /// The portfolio's position limit.
    pub max_open_positions: u32,
}

impl RunSummary {
    /// Builds the summary from a validated run.
    #[must_use]
    pub fn from_config(config: &RunConfig) -> Self {
        let data_timeframes = codes(&config.data.available_timeframes);
        let model_timeframes = config
            .model_ladder
            .as_deref()
            .map(codes)
            .unwrap_or_else(|| data_timeframes.clone());
        let data_source = fs::canonicalize(&config.data.source.path)
            .unwrap_or_else(|_| config.data.source.path.clone());
        Self {
            name: config.name.clone(),
            output_root: config.output_root.clone(),
            config_hash: config.config_hash.clone(),
            model_id: config.model_id.clone(),
            execution_id: config.execution_id.clone(),
            portfolio_id: config.portfolio_id.clone(),
            instrument: config.data.instrument.clone(),
            data_version: config.data.data_version.clone(),
            data_source,
            data_timeframes,
            model_timeframes,
            execution_fill_timeframe: config.execution.fill_timeframe.code().to_owned(),
            initial_cash: config.portfolio.initial_cash,
            leverage: config.portfolio.leverage,
            max_open_positions: config.portfolio.max_open_positions,
        }
    }
}

/// A completed model run and the adapter-facing views of it.
#[derive(Debug)]
pub struct ModelRunOutcome {
    /// The validated run summary.
    pub run: RunSummary,
    /// The computed model, per timeframe.
    pub model: ModelRun,
    /// Counts derived from the computed model.
    pub summary: ModelRunSummary,
}

/// Deterministic counts for one model run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelRunSummary {
    /// One entry per computed timeframe, fastest first.
    pub timeframes: Vec<TimeframeModelSummary>,
    /// The total published events across the ladder.
    pub events: usize,
}

impl ModelRunSummary {
    /// Counts the computed model without altering it.
    #[must_use]
    pub fn from_run(model: &ModelRun) -> Self {
        let timeframes: Vec<TimeframeModelSummary> = model
            .timeframes()
            .iter()
            .map(|timeframe| TimeframeModelSummary {
                timeframe_secs: timeframe.timeframe_secs(),
                bars: timeframe.len(),
                events: timeframe.events().len(),
                levels: timeframe.levels().len(),
            })
            .collect();
        let events = timeframes.iter().map(|timeframe| timeframe.events).sum();
        Self { timeframes, events }
    }
}

/// Counts for one computed timeframe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeframeModelSummary {
    /// The timeframe in seconds.
    pub timeframe_secs: u64,
    /// The number of closed bars.
    pub bars: usize,
    /// The number of published events.
    pub events: usize,
    /// The number of confirmed levels.
    pub levels: usize,
}

fn codes(timeframes: &[Timeframe]) -> Vec<String> {
    timeframes
        .iter()
        .map(|timeframe| timeframe.code().to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::AppService;

    fn fixture_run() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../quantrule-shell/tests/fixtures/config-run/run.json")
    }

    fn workspace() -> AppService {
        AppService::open(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
            .expect("the repository is a workspace")
    }

    #[test]
    fn the_example_run_checks_without_reading_a_candle() {
        let summary = workspace()
            .check_run(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../config/examples/btcusd-2024/run.json"
            ))
            .expect("the example run is valid");
        assert_eq!(summary.name, "btcusd-2024");
        assert_eq!(summary.instrument, "BTCUSD");
        assert_eq!(summary.model_timeframes, ["1m", "5m", "15m", "1h"]);
        assert_eq!(summary.execution_fill_timeframe, "5m");
    }

    #[test]
    fn a_model_run_is_deterministic() {
        let service = workspace();
        let first = service.run_model(fixture_run()).expect("the fixture runs");
        let second = service.run_model(fixture_run()).expect("the fixture runs");
        assert_eq!(first.run, second.run);
        assert_eq!(first.summary, second.summary);
        assert_eq!(first.model, second.model);
        assert!(first.summary.events > 0);
        assert!(
            first
                .summary
                .timeframes
                .windows(2)
                .all(|pair| pair[0].timeframe_secs < pair[1].timeframe_secs)
        );
    }

    #[test]
    fn an_export_is_byte_deterministic() {
        let out =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/app-service-tests/export");
        std::fs::create_dir_all(&out).expect("the export directory is created");
        let first = out.join("first.json");
        let second = out.join("second.json");
        let service = workspace();
        service
            .export_run_summary(fixture_run(), &first)
            .expect("the first export is written");
        service
            .export_run_summary(fixture_run(), &second)
            .expect("the second export is written");
        assert_eq!(
            std::fs::read(&first).expect("the first export is readable"),
            std::fs::read(&second).expect("the second export is readable")
        );
    }
}
