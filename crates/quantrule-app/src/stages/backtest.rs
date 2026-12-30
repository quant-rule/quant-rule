//! The `backtest run` command: the coupled stage runner.
//!
//! The command computes the model, then interleaves the strategy, execution,
//! and portfolio engines so the strategy sees the position execution actually
//! holds. It writes the same stage bundles as the standalone commands and a
//! manifest that names every artifact. It adds no domain logic of its own.

mod error;
mod feed;
mod manifest;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use quantrule_backtest::execution::{ExecutionEngine, Fill, OrderIntent, OrderRecord, Rejection};
use quantrule_backtest::portfolio::PortfolioLedger;
use quantrule_backtest::strategy::Decision;
use serde_json::json;

use crate::artifact::model_bundle::model_bundle_from;
use crate::artifact::render_report;
use crate::artifact::write::write_atomic;
use crate::config::{RunConfig, StrategyConfig};
use crate::pipeline;
use crate::signal::artifact::SignalRow;
use crate::stages::execution::policy::{
    RiskSizing, cap_entry_quantity, entry_notional_cap, gate_decision, reserve_entry_costs,
    risk_budget,
};
use crate::stages::execution::{ExecutionArtifactMeta, write_bundle as write_execution};
use crate::stages::portfolio;
use crate::stages::signal_replay;
use crate::stages::strategy::{
    DecisionCounts, ModelBundle, StrategyArtifactMeta, artifacts, decision_evidence,
    decision_record_with_evidence, validate_availability, validate_context,
};

pub use self::error::BacktestRunError;
pub(super) use self::feed::BundleFeed;
use self::feed::{BacktestFeed, RunFeed};
use self::manifest::{backtest_provenance_bytes, manifest_bytes, stage_info};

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
    let bundle = ModelBundle::load(&root.join("model"))
        .map_err(|error| BacktestRunError::Model(error.to_string()))?;
    validate_availability(&strategy_config, &bundle).map_err(BacktestRunError::Context)?;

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
    let mut pending_exit_evidence: Option<Vec<serde_json::Value>> = None;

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
        let open_time = timestamp_convention.bar_start(candle.timestamp(), execution_interval);
        first_open_time.get_or_insert(open_time);
        last_open_time = Some(open_time);

        ledger
            .apply_funding(bar, open_time, candle.open(), candle.volume())
            .map_err(BacktestRunError::Ledger)?;
        let batch = engine
            .advance_at(&candle, contiguous, open_time)
            .map_err(BacktestRunError::Execution)?;
        for fill in &batch.fills {
            ledger.apply_fill(fill).map_err(BacktestRunError::Ledger)?;
        }
        collect(batch, &mut orders, &mut fills, &mut rejections);
        ledger
            .mark(bar, open_time, candle.close())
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
            Some(rows) => {
                signal_replay::decision(rows, position, bar, open_time, execution, position_state)
                    .map_err(BacktestRunError::SignalReplay)?
            }
            None => strategy_config.decide(&input, position_state),
        };
        let observed_is_exit = matches!(observed, Decision::Exit(_));
        let observed_evidence =
            observed_is_exit.then(|| decision_evidence(strategy_config, &input, observed));
        let decision = gate_decision(
            &mut pending_exit,
            observed,
            position_state,
            config.portfolio.min_holding_bars,
        );
        let latched_evidence = if let Decision::Exit(exit) = decision {
            if exit.bar.bar_index != input.execution_bar_index {
                pending_exit_evidence.take()
            } else {
                pending_exit_evidence = None;
                None
            }
        } else {
            if matches!(decision, Decision::Hold) && observed_is_exit && pending_exit.is_some() {
                pending_exit_evidence = observed_evidence;
            } else if pending_exit.is_none() {
                pending_exit_evidence = None;
            }
            None
        };
        let atr14 = feed.atr(position);
        let record = decision_record_with_evidence(
            strategy_config,
            &input,
            position_state,
            decision,
            atr14,
            latched_evidence.as_deref(),
        );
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
                        open_time,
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
                        open_time,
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
                    open_time,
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

#[cfg(test)]
mod tests {
    use super::{BacktestFeed, RunFeed};
    use crate::fingerprint::fnv1a;
    use quantrule_backtest::strategy::{ClaimMeta, ClaimRequest};
    use quantrule_data::{Candle, TimestampConvention};
    use quantrule_model::input::{MarketStateConfig, TimeframeInput};
    use quantrule_model::run::ModelRun;

    static RVOL_CLAIM: ClaimMeta = ClaimMeta {
        claim_id: "CLM-0038",
        subject: "rvol",
        kind: "indicator",
        claim_type: "magnitude",
        eligible: true,
        trust_grade: Some("B"),
        acceptance_status: "accepted",
        predictive_status: "pass",
        source_column: Some("rvol_fast"),
        units: Some("ratio"),
        timeframes: &["5m"],
        horizon_bars: Some(20),
        model_version: "model:price-core@2026-12-25",
        source_version: "test",
        definition_sha256: "test",
        owner_model: "participation",
    };

    #[test]
    fn coupled_feed_projects_an_unavailable_measurement_as_none() {
        let candles: Vec<Candle> = (0..8)
            .map(|index| {
                Candle::new(
                    index,
                    200 + index as i64 * 300,
                    100.0,
                    101.0,
                    99.0,
                    100.0,
                    Some(1.0),
                )
                .expect("candle")
            })
            .collect();
        let run = ModelRun::compute(
            &[TimeframeInput::new(300, &candles)],
            &MarketStateConfig::default(),
        );
        let timeframe = run.timeframe(300).expect("execution timeframe");
        let feed = RunFeed {
            run: &run,
            timeframe,
            execution: 300,
            timestamp_convention: TimestampConvention::Open,
        };
        let input = feed
            .input(
                0,
                5,
                &[],
                &[ClaimRequest {
                    claim: &RVOL_CLAIM,
                    timeframe_secs: 300,
                }],
            )
            .expect("the coupled feed accepts an unavailable known column")
            .expect("the bar exists");
        let view = input.timeframe(300).expect("execution view");
        assert_eq!(view.measurements.len(), 1);
        assert_eq!(view.measurements[0].claim_id, "CLM-0038");
        assert_eq!(view.measurements[0].value, None);
    }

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
