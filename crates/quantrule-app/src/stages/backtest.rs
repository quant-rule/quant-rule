//! The `backtest run` command: the coupled stage runner.
//!
//! The command computes the model, then interleaves the strategy, execution,
//! and portfolio engines so the strategy sees the position execution actually
//! holds. It writes the same stage bundles as the standalone commands and a
//! manifest that names every artifact. It adds no domain logic of its own.

use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use quantrule_backtest::execution::{
    ExecutionEngine, ExecutionError, Fill, OrderIntent, OrderRecord, Rejection,
};
use quantrule_backtest::portfolio::{PortfolioLedger, PortfolioLedgerError};
use quantrule_backtest::strategy::{Decision, EventStrategyInput};
use quantrule_data::{Candle, TimestampConvention};
use quantrule_model::timeframe::TimeframeModel;
use serde_json::{Value, json};

use crate::artifact::model_bundle::model_bundle_from;
use crate::artifact::render_report::{self, BundleWriteError};
use crate::artifact::write::{AtomicWriteError, write_atomic};
use crate::config::{ConfigError, RunConfig, StrategyConfig};
use crate::pipeline::{self, PipelineError};
use crate::signal::artifact::SignalRow;
use crate::stages::execution::policy::{
    RiskSizing, cap_entry_quantity, entry_notional_cap, gate_decision, reserve_entry_costs,
    risk_budget,
};
use crate::stages::execution::{
    ExecutionArtifactMeta, ExecutionRunError, write_bundle as write_execution,
};
use crate::stages::portfolio::{self, PortfolioRunError};
use crate::stages::signal_replay::{self, SignalReplayError};
use crate::stages::strategy::{
    BarRow, DecisionCounts, ModelBundle, StrategyArtifactMeta, StrategyContextError, artifacts,
    decision_record, validate_context,
};

/// The backtest command failed.
#[derive(Debug)]
pub enum BacktestRunError {
    /// The run configuration is invalid.
    Config(ConfigError),
    /// The strategy configuration is invalid.
    StrategyConfig(ConfigError),
    /// The model stage failed.
    Pipeline(PipelineError),
    /// The strategy's timeframes do not fit the model and run.
    Context(StrategyContextError),
    /// The model bundle could not be read or written.
    Model(String),
    /// A strategy artifact could not be encoded.
    StrategyArtifact(crate::stages::strategy::StrategyRunError),
    /// The execution engine rejected a caller invariant.
    Execution(ExecutionError),
    /// The portfolio ledger rejected a fill or a mark.
    Ledger(PortfolioLedgerError),
    /// The execution bundle could not be written.
    ExecutionBundle(ExecutionRunError),
    /// The portfolio replay failed.
    Portfolio(PortfolioRunError),
    /// The signal artifact could not be replayed against the model bars.
    SignalReplay(SignalReplayError),
    /// A stage bundle could not be written.
    Bundle(BundleWriteError),
    /// A manifest file could not be written.
    Export(AtomicWriteError),
    /// The manifest could not be encoded.
    Json(serde_json::Error),
    /// A stage provenance could not be read.
    Manifest {
        /// The artifact path.
        path: PathBuf,
        /// What is wrong.
        message: String,
    },
    /// The execution timeframe is absent from the model.
    MissingTimeframe {
        /// The timeframe in seconds.
        timeframe_secs: u64,
    },
    /// A strategy names an event the model bundle does not publish.
    MissingEvent {
        /// The source timeframe in seconds.
        timeframe_secs: u64,
        /// The stable event code.
        event_code: u16,
    },
    /// The model bundle and the run config name different data identities.
    DataIdentity {
        /// The config's data version.
        expected: String,
        /// The model bundle's data version.
        found: String,
    },
    /// The writer failed.
    Output(io::Error),
}

impl fmt::Display for BacktestRunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(error) => error.fmt(formatter),
            Self::StrategyConfig(error) => error.fmt(formatter),
            Self::Pipeline(PipelineError::Source(error)) => error.fmt(formatter),
            Self::Pipeline(PipelineError::EmptyPeriod) => {
                formatter.write_str("the requested period selected no candle")
            }
            Self::Pipeline(PipelineError::Metadata(message)) => {
                write!(formatter, "invalid canonical metadata: {message}")
            }
            Self::Context(error) => error.fmt(formatter),
            Self::Model(message) => formatter.write_str(message),
            Self::StrategyArtifact(error) => error.fmt(formatter),
            Self::Execution(error) => error.fmt(formatter),
            Self::Ledger(error) => error.fmt(formatter),
            Self::ExecutionBundle(error) => error.fmt(formatter),
            Self::Portfolio(error) => error.fmt(formatter),
            Self::SignalReplay(error) => error.fmt(formatter),
            Self::Bundle(error) => error.fmt(formatter),
            Self::Export(error) => error.fmt(formatter),
            Self::Json(error) => write!(formatter, "cannot encode the backtest artifact: {error}"),
            Self::Manifest { path, message } => {
                write!(formatter, "cannot read {}: {message}", path.display())
            }
            Self::MissingTimeframe { timeframe_secs } => write!(
                formatter,
                "the model does not publish the execution timeframe {timeframe_secs}s"
            ),
            Self::MissingEvent {
                timeframe_secs,
                event_code,
            } => write!(
                formatter,
                "the model bundle does not publish event {event_code} on the {timeframe_secs}s timeframe"
            ),
            Self::DataIdentity { expected, found } => write!(
                formatter,
                "the model bundle data version {found} does not match the run config {expected}"
            ),
            Self::Output(error) => write!(formatter, "cannot write output: {error}"),
        }
    }
}

impl std::error::Error for BacktestRunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(error) | Self::StrategyConfig(error) => Some(error),
            Self::Pipeline(PipelineError::Source(error)) => Some(error),
            Self::Pipeline(PipelineError::EmptyPeriod | PipelineError::Metadata(_)) => None,
            Self::Context(error) => Some(error),
            Self::Model(_) => None,
            Self::StrategyArtifact(error) => Some(error),
            Self::Execution(error) => Some(error),
            Self::Ledger(error) => Some(error),
            Self::ExecutionBundle(error) => Some(error),
            Self::Portfolio(error) => Some(error),
            Self::SignalReplay(error) => Some(error),
            Self::Bundle(error) => Some(error),
            Self::Export(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Manifest { .. }
            | Self::MissingTimeframe { .. }
            | Self::MissingEvent { .. }
            | Self::DataIdentity { .. } => None,
            Self::Output(error) => Some(error),
        }
    }
}

/// One coupled backtest request.
pub struct BacktestRequest<'a> {
    /// The run configuration path.
    pub config: &'a Path,
    /// The strategy configuration path.
    pub strategy: &'a Path,
    /// The output root; the run configuration's root when `None`.
    pub out: Option<&'a Path>,
    /// The catalog configuration hash, when the materialized config rewrote a
    /// data source path.
    pub config_hash: Option<&'a str>,
    /// The content identity of the input candles, when the caller knows it.
    pub data_version_digest: Option<&'a str>,
}

/// The written backtest bundle.
pub struct BacktestOutcome {
    /// The bundle root.
    pub root: PathBuf,
    /// The manifest path.
    pub manifest: PathBuf,
    /// The stage directories.
    pub stages: Vec<String>,
    /// The `--json` envelope.
    pub json: Vec<u8>,
}

/// Runs the coupled backtest and writes the stage bundles.
///
/// # Errors
///
/// Returns [`BacktestRunError`] when a config, model, execution, ledger, stage
/// bundle, manifest, or writer fails.
pub fn run(request: &BacktestRequest<'_>) -> Result<BacktestOutcome, BacktestRunError> {
    let mut config = RunConfig::load(request.config).map_err(BacktestRunError::Config)?;
    if let Some(hash) = request.config_hash {
        config.config_hash = hash.to_owned();
    }
    let (strategy_config, strategy_config_id) =
        crate::config::load_strategy(request.strategy).map_err(BacktestRunError::StrategyConfig)?;
    let out = request
        .out
        .map_or_else(|| config.output_root.clone(), Path::to_path_buf);
    let root = out.join("backtest");
    render_report::ensure_available(&root).map_err(BacktestRunError::Bundle)?;

    let fill_timeframe = config.execution.fill_timeframe;
    let execution = u64::from(fill_timeframe.seconds());
    let model_run = pipeline::run_model(&config).map_err(BacktestRunError::Pipeline)?;
    validate_context(&strategy_config, Some(execution), |timeframe| {
        model_run.timeframe(timeframe).is_some()
    })
    .map_err(BacktestRunError::Context)?;
    model_bundle_from(&config, &root, &model_run)
        .map_err(|error| BacktestRunError::Model(error.to_string()))?;

    let timeframe = model_run
        .timeframe(execution)
        .ok_or(BacktestRunError::MissingTimeframe {
            timeframe_secs: execution,
        })?;
    let timestamp_convention = config
        .data
        .canonical_timestamp_convention()
        .map_err(BacktestRunError::Config)?;
    let feed = RunFeed {
        run: &model_run,
        timeframe,
        execution,
        timestamp_convention,
    };
    run_stages(
        &config,
        &strategy_config,
        &strategy_config_id,
        None,
        request.data_version_digest,
        &feed,
        &root,
    )
}

/// The model values the shared stage loop reads.
///
/// The coupled runner projects them from a completed [`ModelRun`]; the staged
/// runner projects the same values from a published model bundle. The loop is
/// one implementation so the two inputs cannot drift.
pub(super) trait BacktestFeed {
    /// The number of execution bars.
    fn len(&self) -> usize;

    /// The execution candle at a position.
    fn candle(&self, position: usize) -> Option<Candle>;

    /// The published bar index at a position.
    fn bar_index(&self, position: usize) -> Option<usize>;

    /// The declared timestamp convention of the feed.
    fn timestamp_convention(&self) -> TimestampConvention;

    /// The published ATR(14) at a position.
    fn atr(&self, position: usize) -> Option<f64>;

    /// The as-of strategy snapshot at a position.
    fn input(
        &self,
        position: usize,
        window_bars: usize,
        context_timeframes: &[u64],
        claims: &[quantrule_backtest::strategy::ClaimRequest],
    ) -> Result<Option<EventStrategyInput>, String>;
}

struct RunFeed<'a> {
    run: &'a quantrule_model::run::ModelRun,
    timeframe: &'a TimeframeModel,
    execution: u64,
    timestamp_convention: TimestampConvention,
}

impl BacktestFeed for RunFeed<'_> {
    fn len(&self) -> usize {
        self.timeframe.candles().len()
    }

    fn candle(&self, position: usize) -> Option<Candle> {
        self.timeframe.candles().get(position).copied()
    }

    fn bar_index(&self, position: usize) -> Option<usize> {
        (position < self.len()).then_some(position)
    }

    fn timestamp_convention(&self) -> TimestampConvention {
        self.timestamp_convention
    }

    fn atr(&self, position: usize) -> Option<f64> {
        self.timeframe
            .bar(position)
            .and_then(|bar| bar.readings.atr14)
    }

    fn input(
        &self,
        position: usize,
        window_bars: usize,
        context_timeframes: &[u64],
        claims: &[quantrule_backtest::strategy::ClaimRequest],
    ) -> Result<Option<EventStrategyInput>, String> {
        let Some(candle) = self.candle(position) else {
            return Ok(None);
        };
        let mut input =
            EventStrategyInput::from_model_run(self.run, self.execution, position, window_bars);
        for timeframe_secs in context_timeframes {
            let Some(context_timeframe) = self.run.timeframe(*timeframe_secs) else {
                continue;
            };
            let execution_interval = i64::try_from(self.execution).unwrap_or(i64::MAX);
            let execution_close = self
                .timestamp_convention
                .bar_end(candle.timestamp(), execution_interval);
            let open_times = context_timeframe.open_times();
            let context_interval = i64::try_from(*timeframe_secs).unwrap_or(i64::MAX);
            let context_position = open_times.partition_point(|open| {
                self.timestamp_convention.bar_end(*open, context_interval) <= execution_close
            });
            if context_position == 0 {
                continue;
            }
            input = input.with_view(self.run, *timeframe_secs, context_position - 1, window_bars);
        }
        for view in &mut input.timeframes {
            for request in claims {
                if request.timeframe_secs != view.timeframe_secs {
                    continue;
                }
                let claim = request.claim;
                let Some(column) = claim.source_column else {
                    return Err(format!(
                        "claim {} has no source_column for projection",
                        claim.claim_id
                    ));
                };
                let Some(timeframe) = self.run.timeframe(view.timeframe_secs) else {
                    return Err(format!(
                        "claim {} needs timeframe {}s, which the model does not publish",
                        claim.claim_id, view.timeframe_secs
                    ));
                };
                let Some(value) = timeframe.reading_column(column, view.bar_index) else {
                    return Err(format!(
                        "claim {} requires reading column '{column}', which the model does not publish",
                        claim.claim_id
                    ));
                };
                view.measurements
                    .push(quantrule_backtest::strategy::TypedMeasurement {
                        claim_id: claim.claim_id,
                        subject: claim.subject,
                        source_column: column,
                        units: claim.units,
                        timeframes: claim.timeframes,
                        horizon_bars: claim.horizon_bars,
                        model_version: claim.model_version,
                        source_version: claim.source_version,
                        definition_sha256: claim.definition_sha256,
                        timeframe_secs: view.timeframe_secs,
                        value: Some(value),
                        availability_bar_index: view.bar_index,
                    });
            }
        }
        Ok(Some(input))
    }
}

pub(super) struct BundleFeed<'a> {
    bundle: &'a ModelBundle,
    execution: u64,
}

impl<'a> BundleFeed<'a> {
    /// A feed over one execution timeframe of a published model bundle.
    pub(super) fn new(bundle: &'a ModelBundle, execution: u64) -> Self {
        Self { bundle, execution }
    }

    fn bars(&self) -> Option<&[BarRow]> {
        self.bundle.bars(self.execution)
    }
}

impl BacktestFeed for BundleFeed<'_> {
    fn len(&self) -> usize {
        self.bars().map_or(0, <[BarRow]>::len)
    }

    fn candle(&self, position: usize) -> Option<Candle> {
        self.bars()?.get(position).map(|row| row.candle)
    }

    fn bar_index(&self, position: usize) -> Option<usize> {
        self.bars()?.get(position).map(|row| row.bar)
    }

    fn timestamp_convention(&self) -> TimestampConvention {
        self.bundle.timestamp_convention()
    }

    fn atr(&self, position: usize) -> Option<f64> {
        self.bars()?.get(position).and_then(|row| row.atr)
    }

    fn input(
        &self,
        position: usize,
        window_bars: usize,
        context_timeframes: &[u64],
        claims: &[quantrule_backtest::strategy::ClaimRequest],
    ) -> Result<Option<EventStrategyInput>, String> {
        let Some(row) = self.bars().and_then(|bars| bars.get(position)) else {
            return Ok(None);
        };
        self.bundle
            .input_with_claims(
                self.execution,
                row.bar,
                window_bars,
                context_timeframes,
                claims,
            )
            .map_err(|error| error.to_string())
    }
}

/// Runs the strategy, execution, and portfolio stages over one model feed.
pub(super) fn run_stages(
    config: &RunConfig,
    strategy_config: &StrategyConfig,
    strategy_config_id: &str,
    signal_rows: Option<&[SignalRow]>,
    data_version_digest: Option<&str>,
    feed: &dyn BacktestFeed,
    root: &Path,
) -> Result<BacktestOutcome, BacktestRunError> {
    let fill_timeframe = config.execution.fill_timeframe;
    let execution = u64::from(fill_timeframe.seconds());
    let execution_interval = i64::try_from(execution).unwrap_or(i64::MAX);
    let timestamp_convention = feed.timestamp_convention();
    let bars = feed.len();
    let window = strategy_config.event_window_bars();
    let context: Vec<u64> = strategy_config
        .context_timeframes
        .iter()
        .map(|timeframe| u64::from(timeframe.seconds()))
        .collect();
    let sizing = config.portfolio.sizing;
    let leverage = config.portfolio.leverage;

    let mut engine =
        ExecutionEngine::new(config.execution.engine).map_err(BacktestRunError::Execution)?;
    let mut ledger = PortfolioLedger::new(config.portfolio).map_err(BacktestRunError::Ledger)?;
    let mut records = Vec::with_capacity(bars);
    let mut counts = DecisionCounts::default();
    let mut orders = Vec::new();
    let mut fills = Vec::new();
    let mut rejections = Vec::new();
    let mut first_open_time = None;
    let mut last_open_time = None;
    let mut pending_exit = None;

    for position in 0..bars {
        let candle = feed
            .candle(position)
            .ok_or_else(|| BacktestRunError::Model(format!("the model has no bar {position}")))?;
        let bar = feed
            .bar_index(position)
            .ok_or_else(|| BacktestRunError::Model(format!("the model has no bar {position}")))?;
        let contiguous = position > 0
            && feed.candle(position - 1).is_some_and(|previous| {
                candle.timestamp() - previous.timestamp() == execution as i64
            });
        first_open_time
            .get_or_insert(timestamp_convention.bar_start(candle.timestamp(), execution_interval));
        last_open_time =
            Some(timestamp_convention.bar_start(candle.timestamp(), execution_interval));

        ledger
            .apply_funding(bar, candle.timestamp(), candle.open(), candle.volume())
            .map_err(BacktestRunError::Ledger)?;
        let batch = engine
            .advance(&candle, contiguous)
            .map_err(BacktestRunError::Execution)?;
        for fill in &batch.fills {
            ledger.apply_fill(fill).map_err(BacktestRunError::Ledger)?;
        }
        collect(batch, &mut orders, &mut fills, &mut rejections);
        ledger
            .mark(bar, candle.timestamp(), candle.close())
            .map_err(BacktestRunError::Ledger)?;

        let input = feed
            .input(
                position,
                window,
                &context,
                &strategy_config.measurement_requests(),
            )
            .map_err(BacktestRunError::Model)?
            .ok_or_else(|| BacktestRunError::Model(format!("the model has no bar {position}")))?
            .with_contiguous(contiguous);

        let position_state = engine.position_view();
        let observed = match signal_rows {
            Some(rows) => signal_replay::decision(
                rows,
                position,
                bar,
                candle.timestamp(),
                execution,
                position_state,
            )
            .map_err(BacktestRunError::SignalReplay)?,
            None => strategy_config.decide(&input, position_state),
        };
        let decision = gate_decision(
            &mut pending_exit,
            observed,
            position_state,
            config.portfolio.min_holding_bars,
        );
        let atr14 = feed.atr(position);
        let record = decision_record(strategy_config, &input, position_state, decision, atr14);
        counts.observe(decision);
        records.push(record);

        let equity = ledger.state().equity;
        let cash = ledger.state().cash;
        let sizing_cap = entry_notional_cap(
            sizing.max_notional(equity, leverage),
            equity,
            config.portfolio.max_exposure,
        );
        let entry_costs = (
            config.portfolio.commission.rate(),
            config.execution.engine.fee_rate(),
            config.execution.engine.slippage_rate(),
        );
        let step = ledger.quantity_step();
        let risk = risk_budget(
            equity,
            config.portfolio.per_trade_risk,
            entry_costs.0,
            entry_costs.1,
            entry_costs.2,
        );
        let (intent, quantity, rejection, quantity_step) = match decision {
            Decision::Hold => (OrderIntent::Hold, None, None, None),
            Decision::Enter(entry) => {
                let quantity = cap_entry_quantity(
                    ledger.size_entry(candle.close()),
                    RiskSizing {
                        equity,
                        close: candle.close(),
                        atr: atr14,
                        stop: entry.intent.stop,
                        per_trade_risk: config.portfolio.per_trade_risk,
                        slippage_rate: entry_costs.2,
                        fee_rate: entry_costs.1,
                        commission_rate: entry_costs.0,
                        step,
                    },
                );
                let max_notional = if entry.intent.side == quantrule_backtest::side::Side::Long {
                    reserve_entry_costs(sizing_cap, cash, entry_costs.0, entry_costs.1)
                } else {
                    sizing_cap
                };
                (
                    OrderIntent::Enter {
                        intent: entry.intent,
                        bar_index: bar,
                        open_time: candle.timestamp(),
                        max_notional: Some(max_notional),
                    },
                    quantity.quantity,
                    quantity.rejection,
                    Some(step),
                )
            }
            Decision::EnterBracket(entry) => {
                // Sizing is side-independent; execution applies the same
                // quantity to either boundary. Either boundary may open a long
                // position, so the cost reserve uses the worst case.
                let quantity = cap_entry_quantity(
                    ledger.size_entry(candle.close()),
                    RiskSizing {
                        equity,
                        close: candle.close(),
                        atr: atr14,
                        stop: entry.intent.stop,
                        per_trade_risk: config.portfolio.per_trade_risk,
                        slippage_rate: entry_costs.2,
                        fee_rate: entry_costs.1,
                        commission_rate: entry_costs.0,
                        step,
                    },
                );
                let max_notional =
                    reserve_entry_costs(sizing_cap, cash, entry_costs.0, entry_costs.1);
                (
                    OrderIntent::EnterBracket {
                        intent: entry.intent,
                        bar_index: bar,
                        open_time: candle.timestamp(),
                        max_notional: Some(max_notional),
                    },
                    quantity.quantity,
                    quantity.rejection,
                    Some(step),
                )
            }
            Decision::Exit(exit) => (
                OrderIntent::Exit {
                    side: exit.side,
                    bar_index: bar,
                    open_time: candle.timestamp(),
                },
                None,
                None,
                None,
            ),
        };
        let batch = engine
            .submit_with_step_reason_and_risk(
                intent,
                quantity,
                rejection,
                atr14,
                quantity_step,
                risk,
            )
            .map_err(BacktestRunError::Execution)?;
        collect(batch, &mut orders, &mut fills, &mut rejections);
    }
    let batch = engine.finish();
    collect(batch, &mut orders, &mut fills, &mut rejections);

    let mut final_orders: BTreeMap<u64, OrderRecord> = BTreeMap::new();
    for order in orders {
        final_orders.insert(order.order_id, order);
    }
    let final_orders: Vec<OrderRecord> = final_orders.into_values().collect();

    let strategy_meta = StrategyArtifactMeta {
        data_version: &config.data.data_version,
        data_version_digest,
        model_config_id: &config.model_input_hash,
        strategy_config_id,
        period_from: config.data.from.as_deref(),
        period_to: config.data.to.as_deref(),
        strategy_id: strategy_config.id.as_deref(),
        engine: strategy_config.engine_name(),
        execution_timeframe: strategy_config.execution_timeframe.code(),
        context_timeframes: strategy_config
            .context_timeframes
            .iter()
            .map(|timeframe| timeframe.code())
            .collect(),
    };
    let strategy_summary = artifacts::summary_bytes(
        &strategy_meta,
        bars,
        first_open_time,
        last_open_time,
        &counts,
    );
    let strategy_decisions =
        artifacts::decisions_ndjson(&records).map_err(BacktestRunError::StrategyArtifact)?;
    let strategy_provenance =
        artifacts::provenance_bytes(&strategy_meta).map_err(BacktestRunError::StrategyArtifact)?;
    let strategy_artifacts = [
        ("summary.txt", strategy_summary.into_bytes()),
        ("decisions.ndjson", strategy_decisions.into_bytes()),
    ];
    render_report::write_stage_bundle(
        &root.join("strategy"),
        &strategy_artifacts,
        &strategy_provenance,
        "decisions.ndjson",
    )
    .map_err(BacktestRunError::Bundle)?;

    let execution_meta = ExecutionArtifactMeta {
        data_version: &config.data.data_version,
        data_version_digest,
        config_id: &config.config_hash,
        strategy_config_id,
        period_from: config.data.from.as_deref(),
        period_to: config.data.to.as_deref(),
        fill_timeframe: fill_timeframe.code(),
        decision_bars: records.len(),
        bars,
        sizing: config.portfolio.sizing,
        sizing_basis: "ledger_current",
        sizing_equity: None,
        max_notional: None,
        fee_rate: config.execution.engine.fee_rate(),
        slippage_bps: config.execution.engine.slippage_bps(),
        max_exposure: config.portfolio.max_exposure,
        per_trade_risk: config.portfolio.per_trade_risk,
        min_holding_bars: config.portfolio.min_holding_bars,
    };
    write_execution(
        &root.join("execution"),
        &final_orders,
        &fills,
        &rejections,
        &execution_meta,
    )
    .map_err(BacktestRunError::ExecutionBundle)?;

    let execution_root = root.join("execution");
    portfolio::replay_resolved_with(config, &execution_root, Some(root), data_version_digest)
        .map_err(BacktestRunError::Portfolio)?;

    let stages = [
        stage_info(root, "model", "model")?,
        stage_info(root, "strategy", "decisions")?,
        stage_info(root, "execution", "fills")?,
        stage_info(root, "portfolio", "portfolio")?,
    ];
    let manifest = manifest_bytes(config, strategy_config_id, data_version_digest, &stages)?;
    let provenance = backtest_provenance_bytes(config, data_version_digest, &stages)?;
    write_atomic(&root.join("provenance.json"), &provenance).map_err(BacktestRunError::Export)?;
    write_atomic(&root.join("manifest.json"), &manifest).map_err(BacktestRunError::Export)?;

    let stages = vec![
        "model".to_owned(),
        "strategy".to_owned(),
        "execution".to_owned(),
        "portfolio".to_owned(),
    ];
    let value = json!({
        "bundle": root,
        "manifest": root.join("manifest.json"),
        "artifacts": ["manifest.json", "model", "strategy", "execution", "portfolio", "provenance.json"],
    });
    let mut json = serde_json::to_vec(&value).map_err(BacktestRunError::Json)?;
    json.push(b'\n');
    Ok(BacktestOutcome {
        manifest: root.join("manifest.json"),
        root: root.to_path_buf(),
        stages,
        json,
    })
}

fn collect(
    batch: quantrule_backtest::execution::ExecutionBatch,
    orders: &mut Vec<OrderRecord>,
    fills: &mut Vec<Fill>,
    rejections: &mut Vec<Rejection>,
) {
    orders.extend(batch.orders);
    fills.extend(batch.fills);
    rejections.extend(batch.rejections);
}

struct StageInfo {
    stage: &'static str,
    artifact: &'static str,
    schema: String,
    data_version: String,
    config_id: String,
    hash: String,
}

fn stage_info(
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

fn manifest_bytes(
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

fn backtest_provenance_bytes(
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

#[cfg(test)]
mod tests {
    use super::{BacktestFeed, RunFeed};
    use crate::fingerprint::fnv1a;
    use quantrule_data::{Candle, TimestampConvention};
    use quantrule_model::input::{MarketStateConfig, TimeframeInput};
    use quantrule_model::run::ModelRun;

    #[test]
    fn the_provenance_fingerprint_is_stable() {
        assert_eq!(fnv1a(b"abc"), fnv1a(b"abc"));
        assert_ne!(fnv1a(b"abc"), fnv1a(b"abd"));
    }

    #[test]
    fn close_convention_selects_the_context_bar_closed_at_the_execution_close() {
        let execution = [
            Candle::new(0, 1_704_067_500, 100.0, 101.0, 99.0, 100.0, Some(1.0))
                .expect("execution candle"),
            Candle::new(1, 1_704_067_800, 100.0, 101.0, 99.0, 100.0, Some(1.0))
                .expect("execution candle"),
        ];
        let context = [
            Candle::new(0, 1_704_067_200, 100.0, 101.0, 99.0, 100.0, Some(1.0))
                .expect("context candle"),
            Candle::new(1, 1_704_070_800, 100.0, 101.0, 99.0, 100.0, Some(1.0))
                .expect("context candle"),
        ];
        let inputs = [
            TimeframeInput {
                timeframe_secs: 300,
                candles: &execution,
            },
            TimeframeInput {
                timeframe_secs: 3_600,
                candles: &context,
            },
        ];
        let run = ModelRun::compute(&inputs, &MarketStateConfig::default());
        let timeframe = run.timeframe(300).expect("execution timeframe");
        let feed = RunFeed {
            run: &run,
            timeframe,
            execution: 300,
            timestamp_convention: TimestampConvention::Close,
        };
        let input = feed
            .input(0, 5, &[3_600], &[])
            .expect("the input is built")
            .expect("the execution bar exists");
        let view = input
            .timeframes
            .iter()
            .find(|view| view.timeframe_secs == 3_600)
            .expect("the context view");
        assert_eq!(view.bar_index, 0);
    }
}
