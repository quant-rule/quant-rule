//! The `execution run` command.
//!
//! The command reads a strategy decisions bundle and the run configuration,
//! drives the causal fill engine, and writes the orders, fills, and rejections
//! bundle. The execution stage does not decide direction, and it does not
//! account for cash, equity, or P&L. A standalone run sizes entries from the
//! run's initial cash; the full backtest sizes from the ledger's current equity.

use std::collections::BTreeMap;
use std::fmt;
use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};

use quantrule_backtest::execution::{
    ExecutionBatch, ExecutionEngine, ExecutionError, Fill, FillReason, OrderIntent, OrderRecord,
    OrderSide, OrderState, RejectReason, Rejection, Trigger,
};
use quantrule_backtest::portfolio::PortfolioLedger;
use quantrule_backtest::side::Side;
use quantrule_data::Candle;
use serde_json::{Value, json};

use super::decisions::{DecisionKind, DecisionsBundle, DecisionsError};
use super::policy::{ExitGate, RiskSizing, gate_exit, risk_budget};
use crate::artifact::render_report::{self, BundleWriteError};
use crate::config::{ConfigError, RunConfig};
use crate::csv::SourceError;
use crate::pipeline;

/// The execution command failed.
#[derive(Debug)]
pub enum ExecutionRunError {
    /// The run configuration is invalid.
    Config(ConfigError),
    /// The strategy decisions bundle is invalid.
    Decisions(DecisionsError),
    /// The candle source or the data engine failed.
    Source(SourceError),
    /// The execution engine rejected a caller invariant.
    Execution(ExecutionError),
    /// The interleaved portfolio ledger rejected a movement.
    Ledger(quantrule_backtest::portfolio::PortfolioLedgerError),
    /// The execution timeframe has no candles.
    EmptySeries {
        /// The timeframe code.
        timeframe: &'static str,
    },
    /// The decisions and the run config name different data versions.
    DataVersionMismatch {
        /// The decision artifact's version.
        decisions: String,
        /// The run configuration's version.
        run: String,
    },
    /// A decision names a timeframe other than the run's execution timeframe.
    TimeframeMismatch {
        /// The decision timeframe in seconds.
        decision: u64,
        /// The execution timeframe in seconds.
        execution: u64,
    },
    /// The decisions and the candle series have different lengths.
    DecisionCountMismatch {
        /// The decision count.
        decisions: usize,
        /// The candle count.
        candles: usize,
    },
    /// A decision does not describe the matching candle.
    DecisionBarMismatch {
        /// The candle index.
        index: usize,
        /// The decision's bar index.
        decision_bar: usize,
        /// The decision's open time.
        decision_time: i64,
        /// The candle's open time.
        candle_time: i64,
    },
    /// A bracket decision needs the runner's side-aware sizing.
    UnsupportedBracket {
        /// The decision bar.
        bar: usize,
        /// The upper boundary.
        upper_price: f64,
        /// The lower boundary.
        lower_price: f64,
    },
    /// The output bundle could not be written.
    Bundle(BundleWriteError),
    /// The execution artifact could not be encoded.
    Json(serde_json::Error),
    /// The writer failed.
    Output(io::Error),
}

impl fmt::Display for ExecutionRunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(error) => error.fmt(formatter),
            Self::Decisions(error) => error.fmt(formatter),
            Self::Source(error) => error.fmt(formatter),
            Self::Execution(error) => error.fmt(formatter),
            Self::Ledger(error) => error.fmt(formatter),
            Self::EmptySeries { timeframe } => {
                write!(
                    formatter,
                    "the execution timeframe {timeframe} has no candles"
                )
            }
            Self::DataVersionMismatch { decisions, run } => write!(
                formatter,
                "the decisions data version '{decisions}' does not match the run's '{run}'"
            ),
            Self::TimeframeMismatch {
                decision,
                execution,
            } => write!(
                formatter,
                "a decision names timeframe {decision}s, but the run's execution timeframe is {execution}s"
            ),
            Self::DecisionCountMismatch { decisions, candles } => write!(
                formatter,
                "the bundle has {decisions} decisions, but the execution series has {candles} candles"
            ),
            Self::DecisionBarMismatch {
                index,
                decision_bar,
                decision_time,
                candle_time,
            } => write!(
                formatter,
                "candle {index} is at {candle_time}s, but the decision is bar {decision_bar} at {decision_time}s"
            ),
            Self::UnsupportedBracket {
                bar,
                upper_price,
                lower_price,
            } => write!(
                formatter,
                "the bracket decision at bar {bar} ({lower_price}..{upper_price}) needs the runner's side-aware sizing"
            ),
            Self::Bundle(error) => error.fmt(formatter),
            Self::Json(error) => write!(formatter, "cannot encode the execution artifact: {error}"),
            Self::Output(error) => write!(formatter, "cannot write output: {error}"),
        }
    }
}

impl std::error::Error for ExecutionRunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(error) => Some(error),
            Self::Decisions(error) => Some(error),
            Self::Source(error) => Some(error),
            Self::Execution(error) => Some(error),
            Self::Ledger(error) => Some(error),
            Self::Bundle(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Output(error) => Some(error),
            Self::EmptySeries { .. }
            | Self::DataVersionMismatch { .. }
            | Self::TimeframeMismatch { .. }
            | Self::DecisionCountMismatch { .. }
            | Self::DecisionBarMismatch { .. }
            | Self::UnsupportedBracket { .. } => None,
        }
    }
}

/// One execution-stage request.
pub struct ExecutionRequest<'a> {
    /// The run configuration path.
    pub config: &'a Path,
    /// The strategy decisions bundle directory.
    pub decisions: &'a Path,
    /// The output root; the decisions bundle's parent when `None`.
    pub out: Option<&'a Path>,
    /// The catalog configuration hash, when the materialized config rewrote a
    /// data source path.
    pub config_hash: Option<&'a str>,
    /// The content identity of the input candles, when the caller knows it.
    pub data_version_digest: Option<&'a str>,
}

/// The written execution bundle.
pub struct ExecutionOutcome {
    /// The bundle root.
    pub root: PathBuf,
    /// The artifact names under the root.
    pub artifacts: Vec<String>,
    /// The `--json` envelope.
    pub json: Vec<u8>,
}

/// Runs the execution stage.
///
/// # Errors
///
/// Returns [`ExecutionRunError`] when a config, decision artifact, candle
/// series, execution invariant, or output target fails.
pub fn run(request: &ExecutionRequest<'_>) -> Result<ExecutionOutcome, ExecutionRunError> {
    run_with(request, SizingBasis::InitialCash)
}

/// Runs the execution stage with entries sized from the interleaved ledger's
/// current equity.
///
/// The diagnostic portfolio stage uses this seam so its fills match the
/// coupled fold: sizing, the exposure and risk caps, and the minimum holding
/// all see the same cash and equity the coupled loop sees. The ledger is
/// orchestration here, not execution: the fill engine still receives an
/// explicit quantity and never reads cash.
///
/// # Errors
///
/// Returns [`ExecutionRunError`] when a config, decision artifact, candle
/// series, execution invariant, ledger rule, or output target fails.
pub fn run_ledger_sized(
    request: &ExecutionRequest<'_>,
) -> Result<ExecutionOutcome, ExecutionRunError> {
    run_with(request, SizingBasis::LedgerCurrent)
}

#[derive(Clone, Copy)]
enum SizingBasis {
    InitialCash,
    LedgerCurrent,
}

fn run_with(
    request: &ExecutionRequest<'_>,
    basis: SizingBasis,
) -> Result<ExecutionOutcome, ExecutionRunError> {
    let mut config = RunConfig::load(request.config).map_err(ExecutionRunError::Config)?;
    if let Some(hash) = request.config_hash {
        config.config_hash = hash.to_owned();
    }
    let decisions =
        DecisionsBundle::load(request.decisions).map_err(ExecutionRunError::Decisions)?;
    if decisions.data_version != config.data.data_version {
        return Err(ExecutionRunError::DataVersionMismatch {
            decisions: decisions.data_version,
            run: config.data.data_version.clone(),
        });
    }

    let fill_timeframe = config.execution.fill_timeframe;
    let fill_secs = u64::from(fill_timeframe.seconds());
    for decision in &decisions.decisions {
        if decision.timeframe_secs != fill_secs {
            return Err(ExecutionRunError::TimeframeMismatch {
                decision: decision.timeframe_secs,
                execution: fill_secs,
            });
        }
    }

    let metadata = config
        .data
        .canonical_metadata()
        .map_err(ExecutionRunError::Config)?;
    let set = pipeline::load_set_with_limit_and_convention(
        &config.data.source.path,
        config.data.bounds,
        config.data.max_candles,
        metadata.timestamp_convention,
    )
    .map_err(ExecutionRunError::Source)?;
    let candles: Vec<Candle> = set.series(fill_timeframe).iter().copied().collect();
    if candles.is_empty() {
        return Err(ExecutionRunError::EmptySeries {
            timeframe: fill_timeframe.code(),
        });
    }
    if decisions.decisions.len() != candles.len() {
        return Err(ExecutionRunError::DecisionCountMismatch {
            decisions: decisions.decisions.len(),
            candles: candles.len(),
        });
    }
    let interval = i64::try_from(fill_secs).unwrap_or(i64::MAX);
    for (index, (decision, candle)) in decisions.decisions.iter().zip(candles.iter()).enumerate() {
        let open_time = metadata
            .timestamp_convention
            .bar_start(candle.timestamp(), interval);
        if decision.bar_index != index || decision.open_time != open_time {
            return Err(ExecutionRunError::DecisionBarMismatch {
                index,
                decision_bar: decision.bar_index,
                decision_time: decision.open_time,
                candle_time: open_time,
            });
        }
    }

    let mut engine =
        ExecutionEngine::new(config.execution.engine).map_err(ExecutionRunError::Execution)?;
    let initial_cash = config.portfolio.initial_cash;
    let sizing = config.portfolio.sizing;
    let quantity_step = sizing.quantity_step();
    let commission_rate = config.portfolio.commission.rate();
    let fee_rate = config.execution.engine.fee_rate();
    let slippage_rate = config.execution.engine.slippage_rate();
    let mut ledger = match basis {
        SizingBasis::InitialCash => None,
        SizingBasis::LedgerCurrent => {
            Some(PortfolioLedger::new(config.portfolio).map_err(ExecutionRunError::Ledger)?)
        }
    };
    let mut orders = Vec::new();
    let mut fills = Vec::new();
    let mut rejections = Vec::new();
    let mut pending_exit: Option<Side> = None;

    for (index, (decision, candle)) in decisions.decisions.iter().zip(candles.iter()).enumerate() {
        let contiguous =
            index > 0 && candle.timestamp() - candles[index - 1].timestamp() == fill_secs as i64;
        let open_time = metadata
            .timestamp_convention
            .bar_start(candle.timestamp(), interval);
        if let Some(ledger) = &mut ledger {
            ledger
                .apply_funding(index, open_time, candle.open(), candle.volume())
                .map_err(ExecutionRunError::Ledger)?;
        }
        let batch = engine
            .advance_at(candle, contiguous, open_time)
            .map_err(ExecutionRunError::Execution)?;
        if let Some(ledger) = &mut ledger {
            for fill in &batch.fills {
                ledger.apply_fill(fill).map_err(ExecutionRunError::Ledger)?;
            }
        }
        collect(batch, &mut orders, &mut fills, &mut rejections);

        // The ledger marks after the bar's fills, so an entry decision sizes
        // from the same equity the coupled fold uses.
        let equity = match &mut ledger {
            Some(ledger) => {
                ledger
                    .mark(index, open_time, candle.close())
                    .map_err(ExecutionRunError::Ledger)?;
                ledger.state().equity
            }
            None => initial_cash,
        };
        let cash = ledger
            .as_ref()
            .map_or(initial_cash, |ledger| ledger.state().cash);
        let sizing_cap = super::policy::entry_notional_cap(
            sizing.max_notional(equity, config.portfolio.leverage),
            equity,
            config.portfolio.max_exposure,
        );
        let position = engine.position_view();
        let observed_exit = match decision.kind {
            DecisionKind::Exit(side) => Some(side),
            _ => None,
        };
        let kind = match gate_exit(
            &mut pending_exit,
            observed_exit,
            position.is_open(),
            position.bars_held,
            config.portfolio.min_holding_bars,
        ) {
            ExitGate::Observed => decision.kind,
            ExitGate::Exit(side) => DecisionKind::Exit(side),
            ExitGate::Hold => DecisionKind::Hold,
        };
        let risk = risk_budget(
            equity,
            config.portfolio.per_trade_risk,
            commission_rate,
            fee_rate,
            slippage_rate,
        );
        let (intent, quantity, rejection, step) = match kind {
            DecisionKind::Hold => (OrderIntent::Hold, None, None, None),
            DecisionKind::Enter(intent) => {
                let sized = super::policy::cap_entry_quantity(
                    ledger.as_ref().map_or_else(
                        || sizing.size(initial_cash, candle.close()),
                        |ledger| ledger.size_entry(candle.close()),
                    ),
                    RiskSizing {
                        equity,
                        close: candle.close(),
                        atr: decision.atr14,
                        stop: intent.stop,
                        per_trade_risk: config.portfolio.per_trade_risk,
                        slippage_rate,
                        fee_rate,
                        commission_rate,
                        step: quantity_step,
                    },
                );
                let max_notional = if intent.side == quantrule_backtest::side::Side::Long {
                    super::policy::reserve_entry_costs(sizing_cap, cash, commission_rate, fee_rate)
                } else {
                    sizing_cap
                };
                (
                    OrderIntent::Enter {
                        intent,
                        bar_index: decision.bar_index,
                        open_time: decision.open_time,
                        max_notional: Some(max_notional),
                    },
                    sized.quantity,
                    sized.rejection,
                    Some(quantity_step),
                )
            }
            DecisionKind::Exit(side) => (
                OrderIntent::Exit {
                    side,
                    bar_index: decision.bar_index,
                    open_time: decision.open_time,
                },
                None,
                None,
                None,
            ),
            DecisionKind::EnterBracket(intent) => {
                return Err(ExecutionRunError::UnsupportedBracket {
                    bar: decision.bar_index,
                    upper_price: intent.upper_price,
                    lower_price: intent.lower_price,
                });
            }
        };
        let batch = engine
            .submit_with_step_reason_and_risk(
                intent,
                quantity,
                rejection,
                decision.atr14,
                step,
                risk,
            )
            .map_err(ExecutionRunError::Execution)?;
        if let Some(ledger) = &mut ledger {
            for fill in &batch.fills {
                ledger.apply_fill(fill).map_err(ExecutionRunError::Ledger)?;
            }
        }
        collect(batch, &mut orders, &mut fills, &mut rejections);
    }
    let batch = engine.finish();
    collect(batch, &mut orders, &mut fills, &mut rejections);

    let mut final_orders: BTreeMap<u64, OrderRecord> = BTreeMap::new();
    for order in orders {
        final_orders.insert(order.order_id, order);
    }
    let final_orders: Vec<OrderRecord> = final_orders.into_values().collect();

    let root = request
        .out
        .map_or_else(
            || {
                request
                    .decisions
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from("."))
            },
            Path::to_path_buf,
        )
        .join("execution");
    let (sizing_basis, sizing_equity, max_notional) = match basis {
        SizingBasis::InitialCash => {
            let cap = super::policy::entry_notional_cap(
                sizing.max_notional(initial_cash, config.portfolio.leverage),
                initial_cash,
                config.portfolio.max_exposure,
            );
            ("initial_cash", Some(initial_cash), Some(cap))
        }
        SizingBasis::LedgerCurrent => ("ledger_current", None, None),
    };
    let meta = ExecutionArtifactMeta {
        data_version: &decisions.data_version,
        data_version_digest: request.data_version_digest,
        config_id: &config.config_hash,
        strategy_config_id: &decisions.config_id,
        period_from: decisions.period_from.as_deref(),
        period_to: decisions.period_to.as_deref(),
        fill_timeframe: fill_timeframe.code(),
        decision_bars: decisions.decisions.len(),
        bars: candles.len(),
        sizing,
        sizing_basis,
        sizing_equity,
        max_notional,
        fee_rate: config.execution.engine.fee_rate(),
        slippage_bps: config.execution.engine.slippage_bps(),
        max_exposure: config.portfolio.max_exposure,
        per_trade_risk: config.portfolio.per_trade_risk,
        min_holding_bars: config.portfolio.min_holding_bars,
    };
    write_bundle(&root, &final_orders, &fills, &rejections, &meta)?;

    let artifacts = vec![
        "orders.csv".to_owned(),
        "fills.csv".to_owned(),
        "rejections.csv".to_owned(),
        "summary.txt".to_owned(),
        "provenance.json".to_owned(),
    ];
    let value = json!({
        "bundle": root,
        "artifacts": artifacts,
    });
    let mut json = serde_json::to_vec(&value).map_err(ExecutionRunError::Json)?;
    json.push(b'\n');
    Ok(ExecutionOutcome {
        root,
        artifacts,
        json,
    })
}

fn collect(
    batch: ExecutionBatch,
    orders: &mut Vec<OrderRecord>,
    fills: &mut Vec<Fill>,
    rejections: &mut Vec<Rejection>,
) {
    orders.extend(batch.orders);
    fills.extend(batch.fills);
    rejections.extend(batch.rejections);
}

fn orders_csv(orders: &[OrderRecord]) -> String {
    let mut csv = String::from(
        "order_id,submitted_bar,submitted_time,side,quantity,reason,trigger_kind,trigger_price,state,filled_bar,filled_time,fill_id,rejection_reason\n",
    );
    for order in orders {
        let (trigger_kind, trigger_price) = match order.trigger {
            Trigger::Market => ("market", String::new()),
            Trigger::Stop { price } => ("stop", number(price)),
            Trigger::Target { price } => ("target", number(price)),
        };
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{},{},{},{},{},{},{}",
            order.order_id,
            order.submitted_bar,
            order.submitted_time,
            order_side(order.side),
            optional_number(order.quantity),
            fill_reason(order.reason),
            trigger_kind,
            trigger_price,
            order_state(order.state),
            optional_usize(order.filled_bar),
            optional_i64(order.filled_time),
            optional_u64(order.fill_id),
            order.rejection_reason.map_or("", reject_reason),
        );
    }
    csv
}

fn fills_csv(fills: &[Fill]) -> String {
    let mut csv =
        String::from("fill_id,side,quantity,reference_price,price,slippage,fee,bar,time,reason\n");
    for (id, fill) in fills.iter().enumerate() {
        let _ = writeln!(
            csv,
            "{id},{},{},{},{},{},{},{},{},{}",
            order_side(fill.side),
            number(fill.quantity),
            number(fill.reference_price),
            number(fill.price),
            number(fill.slippage),
            number(fill.fee),
            fill.bar,
            fill.time,
            fill_reason(fill.reason),
        );
    }
    csv
}

fn rejections_csv(rejections: &[Rejection]) -> String {
    let mut csv = String::from("order_id,bar,time,reason\n");
    for rejection in rejections {
        let _ = writeln!(
            csv,
            "{},{},{},{}",
            rejection.order_id,
            rejection.bar,
            rejection.time,
            reject_reason(rejection.reason),
        );
    }
    csv
}

/// The identity and configuration an execution bundle records.
pub struct ExecutionArtifactMeta<'a> {
    /// The input candle identity, as the config labels it.
    pub data_version: &'a str,
    /// The content identity of the input candles, when the caller knows it.
    pub data_version_digest: Option<&'a str>,
    /// The run configuration identity.
    pub config_id: &'a str,
    /// The strategy configuration identity.
    pub strategy_config_id: &'a str,
    /// The requested period start, as written.
    pub period_from: Option<&'a str>,
    /// The requested period end, as written.
    pub period_to: Option<&'a str>,
    /// The execution timeframe code.
    pub fill_timeframe: &'a str,
    /// The number of decision bars.
    pub decision_bars: usize,
    /// The number of candle bars.
    pub bars: usize,
    /// The sizing mode.
    pub sizing: quantrule_backtest::portfolio::SizingMode,
    /// How the sizing equity was selected.
    pub sizing_basis: &'a str,
    /// The fixed sizing equity, or `None` for the ledger's current equity.
    pub sizing_equity: Option<f64>,
    /// The fixed notional cap, or `None` for the ledger's dynamic cap.
    pub max_notional: Option<f64>,
    /// The execution fee rate.
    pub fee_rate: f64,
    /// The execution slippage in basis points.
    pub slippage_bps: f64,
    /// The portfolio's maximum exposure per entry.
    pub max_exposure: f64,
    /// The portfolio's per-trade risk budget.
    pub per_trade_risk: f64,
    /// The minimum bars an exit is delayed.
    pub min_holding_bars: u32,
}

/// Writes the execution bundle from the collected records.
///
/// # Errors
///
/// Returns [`ExecutionRunError::Bundle`] when the target is unavailable, and
/// [`ExecutionRunError::Json`] when an artifact cannot be encoded.
pub fn write_bundle(
    root: &Path,
    orders: &[OrderRecord],
    fills: &[Fill],
    rejections: &[Rejection],
    meta: &ExecutionArtifactMeta<'_>,
) -> Result<(), ExecutionRunError> {
    render_report::ensure_available(root).map_err(ExecutionRunError::Bundle)?;
    let summary = summary_bytes(meta, orders, fills, rejections);
    let provenance = provenance_bytes(meta)?;
    let artifacts = [
        ("orders.csv", orders_csv(orders).into_bytes()),
        ("fills.csv", fills_csv(fills).into_bytes()),
        ("rejections.csv", rejections_csv(rejections).into_bytes()),
        ("summary.txt", summary.into_bytes()),
    ];
    render_report::write_stage_bundle(root, &artifacts, &provenance, "fills.csv")
        .map_err(ExecutionRunError::Bundle)
}

fn summary_bytes(
    meta: &ExecutionArtifactMeta<'_>,
    orders: &[OrderRecord],
    fills: &[Fill],
    rejections: &[Rejection],
) -> String {
    let mut pending = 0;
    let mut filled = 0;
    let mut rejected = 0;
    for order in orders {
        match order.state {
            OrderState::Pending => pending += 1,
            OrderState::Filled => filled += 1,
            OrderState::Rejected => rejected += 1,
        }
    }
    let mut buys = 0;
    let mut sells = 0;
    let mut entry = 0;
    let mut exit = 0;
    let mut stop_loss = 0;
    let mut take_profit = 0;
    let mut fee = 0.0;
    let mut slippage = 0.0;
    for fill in fills {
        match fill.side {
            OrderSide::Buy => buys += 1,
            OrderSide::Sell => sells += 1,
        }
        match fill.reason {
            FillReason::Entry => entry += 1,
            FillReason::Exit => exit += 1,
            FillReason::StopLoss => stop_loss += 1,
            FillReason::TakeProfit => take_profit += 1,
        }
        fee += fill.fee;
        slippage += fill.slippage * fill.quantity;
    }
    let mut out = String::new();
    let _ = writeln!(out, "QuantRule execution run");
    let _ = writeln!(out, "data_version: {}", meta.data_version);
    let _ = writeln!(out, "execution_config_id: {}", meta.config_id);
    let _ = writeln!(out, "execution_timeframe: {}", meta.fill_timeframe);
    let _ = writeln!(out, "decision_bars: {}", meta.decision_bars);
    let _ = writeln!(out, "bars: {}", meta.bars);
    let _ = writeln!(out, "sizing: {}", sizing_label(meta.sizing));
    let _ = writeln!(out, "sizing_basis: {}", meta.sizing_basis);
    let _ = writeln!(out, "sizing_equity: {}", summary_number(meta.sizing_equity));
    let _ = writeln!(out, "max_notional: {}", summary_number(meta.max_notional));
    let _ = writeln!(
        out,
        "orders: pending={pending} filled={filled} rejected={rejected}"
    );
    let _ = writeln!(
        out,
        "fills: count={} buy={buys} sell={sells} entry={entry} exit={exit} stop_loss={stop_loss} take_profit={take_profit}",
        fills.len()
    );
    let _ = writeln!(out, "rejections: count={}", rejections.len());
    let _ = writeln!(
        out,
        "costs: fee={} slippage={}",
        number(fee),
        number(slippage)
    );
    out
}

fn sizing_label(sizing: quantrule_backtest::portfolio::SizingMode) -> &'static str {
    match sizing {
        quantrule_backtest::portfolio::SizingMode::FixedNotional { .. } => "fixed_notional",
        quantrule_backtest::portfolio::SizingMode::EquityFraction { .. } => "equity_fraction",
    }
}

fn provenance_bytes(meta: &ExecutionArtifactMeta<'_>) -> Result<Vec<u8>, ExecutionRunError> {
    let value = json!({
        "schema": "quantrule.stage-provenance/v1",
        "stage": "execution",
        "artifact": "fills",
        "data_version": meta.data_version,
        "data_version_digest": meta.data_version_digest,
        "config_id": meta.config_id,
        "code_commit": "unknown",
        "source_artifacts": [{
            "stage": "strategy",
            "artifact": "decisions",
            "schema": "quantrule.stage-provenance/v1",
            "data_version": meta.data_version,
            "config_id": meta.strategy_config_id,
        }],
        "seed": Value::Null,
        "period": {
            "from": meta.period_from,
            "to": meta.period_to,
        },
        "artifacts": ["orders.csv", "fills.csv", "rejections.csv", "summary.txt", "provenance.json"],
        "execution": {
            "fill_timeframe": meta.fill_timeframe,
            "fee_rate": meta.fee_rate,
            "slippage_bps": meta.slippage_bps,
            "sizing": sizing_label(meta.sizing),
            "sizing_basis": meta.sizing_basis,
            "sizing_equity": meta.sizing_equity,
            "max_notional": meta.max_notional,
            "max_exposure": meta.max_exposure,
            "per_trade_risk": meta.per_trade_risk,
            "min_holding_bars": meta.min_holding_bars,
            "policy_applied": true,
        },
    });
    let mut bytes = serde_json::to_vec(&value).map_err(ExecutionRunError::Json)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn summary_number(value: Option<f64>) -> String {
    value.map_or_else(|| "null".to_owned(), number)
}

fn order_side(side: OrderSide) -> &'static str {
    match side {
        OrderSide::Buy => "buy",
        OrderSide::Sell => "sell",
    }
}

fn fill_reason(reason: FillReason) -> &'static str {
    match reason {
        FillReason::Entry => "entry",
        FillReason::Exit => "exit",
        FillReason::StopLoss => "stop_loss",
        FillReason::TakeProfit => "take_profit",
    }
}

fn order_state(state: OrderState) -> &'static str {
    match state {
        OrderState::Pending => "pending",
        OrderState::Filled => "filled",
        OrderState::Rejected => "rejected",
    }
}

fn reject_reason(reason: RejectReason) -> &'static str {
    match reason {
        RejectReason::NoNextBar => "no_next_bar",
        RejectReason::NonContiguousBar => "non_contiguous_bar",
        RejectReason::NoPosition => "no_position",
        RejectReason::WrongExitSide => "wrong_exit_side",
        RejectReason::PositionAlreadyOpen => "position_already_open",
        RejectReason::ZeroVolume => "zero_volume",
        RejectReason::MissingAtr => "missing_atr",
        RejectReason::InvalidBracket => "invalid_bracket",
        RejectReason::UnsupportedEntryStyle => "unsupported_entry_style",
        RejectReason::ExpiredIntent => "expired_intent",
        RejectReason::SlippageLimit => "slippage_limit",
        RejectReason::MissingQuantity => "missing_quantity",
        RejectReason::Sizing(code) => code,
        RejectReason::NonPositiveQuantity => "non_positive_quantity",
        RejectReason::RiskLimit => "risk_limit",
        RejectReason::OcoCancelled => "oco_cancelled",
        RejectReason::AmbiguousTrigger => "ambiguous_trigger",
        RejectReason::BracketExpired => "bracket_expired",
    }
}

fn number(value: f64) -> String {
    value.to_string()
}

fn optional_number(value: Option<f64>) -> String {
    value.map_or_else(String::new, number)
}

fn optional_usize(value: Option<usize>) -> String {
    value.map_or_else(String::new, |value| value.to_string())
}

fn optional_u64(value: Option<u64>) -> String {
    value.map_or_else(String::new, |value| value.to_string())
}

fn optional_i64(value: Option<i64>) -> String {
    value.map_or_else(String::new, |value| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::{fill_reason, order_side, order_state, reject_reason};
    use quantrule_backtest::execution::{FillReason, OrderSide, OrderState, RejectReason};

    #[test]
    fn execution_codes_are_stable() {
        assert_eq!(order_side(OrderSide::Buy), "buy");
        assert_eq!(order_side(OrderSide::Sell), "sell");
        assert_eq!(fill_reason(FillReason::Entry), "entry");
        assert_eq!(fill_reason(FillReason::StopLoss), "stop_loss");
        assert_eq!(order_state(OrderState::Pending), "pending");
        assert_eq!(order_state(OrderState::Rejected), "rejected");
        assert_eq!(reject_reason(RejectReason::MissingAtr), "missing_atr");
        assert_eq!(
            reject_reason(RejectReason::PositionAlreadyOpen),
            "position_already_open"
        );
    }
}
