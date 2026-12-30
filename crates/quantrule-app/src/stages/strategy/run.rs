//! The `strategy explain` and `strategy run` commands.
//!
//! The commands read a completed model bundle and a strategy configuration,
//! call the generic engine in `quantrule-backtest`, and render the decision. The
//! strategy stage does not read a candle, a fill, a position, cash, equity, or
//! P&L. The separate position argument is the strategy's own state supplied by
//! the runner, not a market reading.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use quantrule_backtest::intent::{
    BracketIntent, EntryStyle, StopSpec, StrategyPosition, TargetSpec, TradeIntent,
};
use quantrule_backtest::side::Side;
use quantrule_backtest::strategy::{Decision, EventStrategyInput, ExitReason};
use serde_json::{Value, json};

use super::artifacts::{self, DecisionCounts, StrategyArtifactMeta};
use super::bundle::{ModelBundle, StrategyBundleError};
use super::context::StrategyContextError;
use crate::artifact::render_report::{self, BundleWriteError};
use crate::config::{ConfigError, StrategyConfig};

/// One `strategy explain` request.
pub struct StrategyExplainRequest<'a> {
    /// The model bundle directory.
    pub model: &'a Path,
    /// The strategy configuration path.
    pub strategy: &'a Path,
    /// The zero-based execution bar.
    pub bar: usize,
    /// The strategy's own position state.
    pub position: StrategyPosition,
}

/// One `strategy run` request.
pub struct StrategyRunRequest<'a> {
    /// The model bundle directory.
    pub model: &'a Path,
    /// The strategy configuration path.
    pub strategy: &'a Path,
    /// The output root; the model bundle's parent when `None`.
    pub out: Option<&'a Path>,
    /// The content identity of the input candles, when the caller knows it.
    pub data_version_digest: Option<&'a str>,
}

/// One multi-model `strategy run` request.
pub struct StrategyModelsRequest<'a> {
    /// The model bundle directories; their outputs are merged fail-closed.
    pub models: &'a [PathBuf],
    /// The strategy configuration path.
    pub strategy: &'a Path,
    /// The output root; the first model bundle's parent when `None`.
    pub out: Option<&'a Path>,
    /// The content identity of the input candles, when the caller knows it.
    pub data_version_digest: Option<&'a str>,
}

/// The written decisions bundle.
pub struct StrategyOutcome {
    /// The bundle root.
    pub root: PathBuf,
    /// The artifact names under the root.
    pub artifacts: Vec<String>,
    /// The `--json` envelope.
    pub json: Vec<u8>,
}

/// The strategy command failed.
#[derive(Debug)]
pub enum StrategyRunError {
    /// The strategy file is invalid.
    Config(ConfigError),
    /// The model bundle is missing or invalid.
    Model(StrategyBundleError),
    /// The execution timeframe is not in the model bundle.
    MissingTimeframe {
        /// The requested timeframe in seconds.
        timeframe_secs: u64,
    },
    /// The requested bar is not in the model bundle.
    BarOutOfRange {
        /// The requested bar.
        bar: usize,
        /// The available bars.
        bars: usize,
    },
    /// The strategy's timeframes do not fit the published model.
    Context(StrategyContextError),
    /// The engine cannot produce a standalone decision sequence.
    UnsupportedEngine {
        /// The engine name.
        engine: &'static str,
        /// Why the engine needs execution feedback.
        reason: &'static str,
    },
    /// The bundle could not be written.
    Bundle(BundleWriteError),
    /// The decision record could not be encoded.
    Json(serde_json::Error),
    /// The writer failed.
    Output(io::Error),
}

impl fmt::Display for StrategyRunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(error) => error.fmt(formatter),
            Self::Model(error) => error.fmt(formatter),
            Self::MissingTimeframe { timeframe_secs } => write!(
                formatter,
                "the model does not publish the timeframe {timeframe_secs}s"
            ),
            Self::BarOutOfRange { bar, bars } => write!(
                formatter,
                "bar {bar} is outside the execution timeframe's {bars} published bars"
            ),
            Self::Context(error) => error.fmt(formatter),
            Self::UnsupportedEngine { engine, reason } => {
                write!(
                    formatter,
                    "strategy engine '{engine}' cannot run standalone: {reason}"
                )
            }
            Self::Bundle(error) => error.fmt(formatter),
            Self::Json(error) => write!(formatter, "cannot encode the decision record: {error}"),
            Self::Output(error) => write!(formatter, "cannot write output: {error}"),
        }
    }
}

impl std::error::Error for StrategyRunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(error) => Some(error),
            Self::Model(error) => Some(error),
            Self::Bundle(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Output(error) => Some(error),
            Self::Context(error) => Some(error),
            Self::MissingTimeframe { .. }
            | Self::BarOutOfRange { .. }
            | Self::UnsupportedEngine { .. } => None,
        }
    }
}

impl From<StrategyContextError> for StrategyRunError {
    fn from(error: StrategyContextError) -> Self {
        Self::Context(error)
    }
}

/// Prints one decision and its as-of evidence.
///
/// # Errors
///
/// Returns [`StrategyRunError`] when the strategy or model bundle is invalid,
/// the bar is absent, or the writer fails.
pub fn explain(request: &StrategyExplainRequest<'_>) -> Result<Value, StrategyRunError> {
    let (config, _) =
        crate::config::load_strategy(request.strategy).map_err(StrategyRunError::Config)?;
    let bundle = ModelBundle::load(request.model).map_err(StrategyRunError::Model)?;
    super::context::validate_context(&config, None, |timeframe| {
        bundle.contains_timeframe(timeframe)
    })?;
    super::context::validate_availability(&config, &bundle)?;
    let execution = u64::from(config.execution_timeframe.seconds());
    let bars = bundle
        .bars(execution)
        .ok_or(StrategyRunError::MissingTimeframe {
            timeframe_secs: execution,
        })?;
    let row =
        bundle
            .execution_bar(execution, request.bar)
            .ok_or(StrategyRunError::BarOutOfRange {
                bar: request.bar,
                bars: bars.len(),
            })?;
    let context: Vec<u64> = config
        .context_timeframes
        .iter()
        .map(|timeframe| u64::from(timeframe.seconds()))
        .collect();
    let input = bundle
        .input_with_claims(
            execution,
            request.bar,
            config.event_window_bars(),
            &context,
            &config.measurement_requests(),
        )
        .map_err(StrategyRunError::Model)?
        .ok_or(StrategyRunError::BarOutOfRange {
            bar: request.bar,
            bars: bars.len(),
        })?;
    let decision = config.decide(&input, request.position);
    Ok(decision_record(
        &config,
        &input,
        request.position,
        decision,
        row.atr,
    ))
}

/// Writes the decisions bundle for one model bundle and strategy configuration.
///
/// # Errors
///
/// Returns [`StrategyRunError`] when the strategy or model bundle is invalid,
/// the engine needs execution feedback, the output target is unavailable, or
/// the writer fails.
pub fn run(request: &StrategyRunRequest<'_>) -> Result<StrategyOutcome, StrategyRunError> {
    let (config, config_id) = load_run_strategy(request.strategy)?;
    let bundle = ModelBundle::load(request.model).map_err(StrategyRunError::Model)?;
    let default_root = request
        .model
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    run_bundle(
        &bundle,
        config,
        &config_id,
        request.out,
        request.data_version_digest,
        default_root,
    )
}

/// Writes the decisions bundle for one or more model bundles.
///
/// # Errors
///
/// Returns [`StrategyRunError`] when the strategy or model bundles are invalid,
/// the engine needs execution feedback, the output target is unavailable, or
/// the writer fails.
pub fn run_models(
    request: &StrategyModelsRequest<'_>,
) -> Result<StrategyOutcome, StrategyRunError> {
    let (config, config_id) = load_run_strategy(request.strategy)?;
    let paths: Vec<&Path> = request.models.iter().map(PathBuf::as_path).collect();
    let bundle = ModelBundle::load_many(&paths).map_err(StrategyRunError::Model)?;
    let default_root = request
        .models
        .first()
        .and_then(|model| model.parent())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    run_bundle(
        &bundle,
        config,
        &config_id,
        request.out,
        request.data_version_digest,
        default_root,
    )
}

fn load_run_strategy(strategy: &Path) -> Result<(StrategyConfig, String), StrategyRunError> {
    let (config, config_id) =
        crate::config::load_strategy(strategy).map_err(StrategyRunError::Config)?;
    if config.engine_name() == "compression_bracket" {
        return Err(StrategyRunError::UnsupportedEngine {
            engine: "compression_bracket",
            reason: "the bracket side is known only after a fill; use strategy explain for one decision",
        });
    }
    if config.giveback_atr().is_some() {
        return Err(StrategyRunError::UnsupportedEngine {
            engine: "event_composite",
            reason: "the giveback exit needs entry and excursion data; use the coupled run",
        });
    }
    Ok((config, config_id))
}

fn run_bundle(
    bundle: &ModelBundle,
    config: StrategyConfig,
    config_id: &str,
    out: Option<&Path>,
    data_version_digest: Option<&str>,
    default_root: PathBuf,
) -> Result<StrategyOutcome, StrategyRunError> {
    super::context::validate_context(&config, None, |timeframe| {
        bundle.contains_timeframe(timeframe)
    })?;
    super::context::validate_availability(&config, bundle)?;
    let execution = u64::from(config.execution_timeframe.seconds());
    let execution_interval = i64::try_from(execution).unwrap_or(i64::MAX);
    let timestamp_convention = bundle.timestamp_convention();
    let bars = bundle
        .bars(execution)
        .ok_or(StrategyRunError::MissingTimeframe {
            timeframe_secs: execution,
        })?;
    if bars.is_empty() {
        return Err(StrategyRunError::MissingTimeframe {
            timeframe_secs: execution,
        });
    }
    let context: Vec<u64> = config
        .context_timeframes
        .iter()
        .map(|timeframe| u64::from(timeframe.seconds()))
        .collect();
    let root = out.map_or(default_root, Path::to_path_buf).join("strategy");
    render_report::ensure_available(&root).map_err(StrategyRunError::Bundle)?;

    let mut position = StrategyPosition::flat();
    let mut records = Vec::with_capacity(bars.len());
    let mut counts = DecisionCounts::default();
    let mut first_open_time = None;
    let mut last_open_time = None;
    for row in bars {
        if position
            .entry_bar
            .is_some_and(|entry_bar| row.bar > entry_bar)
        {
            position.bars_held += 1;
        }
        let input = bundle
            .input_with_claims(
                execution,
                row.bar,
                config.event_window_bars(),
                &context,
                &config.measurement_requests(),
            )
            .map_err(StrategyRunError::Model)?
            .ok_or(StrategyRunError::BarOutOfRange {
                bar: row.bar,
                bars: bars.len(),
            })?;
        let decision = config.decide(&input, position);
        let record = decision_record(&config, &input, position, decision, row.atr);
        counts.observe(decision);
        records.push(record);
        first_open_time
            .get_or_insert(timestamp_convention.bar_start(row.timestamp, execution_interval));
        last_open_time = Some(timestamp_convention.bar_start(row.timestamp, execution_interval));
        match decision {
            Decision::Enter(entry) => {
                // The coupled execution fills at the next open. The stage
                // records that fill bar so bars_held matches the engine.
                position = StrategyPosition::opened(entry.side(), row.bar.saturating_add(1));
            }
            Decision::Exit(_) => position = StrategyPosition::flat(),
            Decision::EnterBracket(_) => {}
            Decision::Hold => {}
        }
    }

    let meta = StrategyArtifactMeta {
        data_version: &bundle.data_version,
        data_version_digest,
        model_config_id: &bundle.config_id,
        strategy_config_id: config_id,
        period_from: bundle.period_from.as_deref(),
        period_to: bundle.period_to.as_deref(),
        strategy_id: config.id.as_deref(),
        engine: config.engine_name(),
        execution_timeframe: config.execution_timeframe.code(),
        context_timeframes: config
            .context_timeframes
            .iter()
            .map(|timeframe| timeframe.code())
            .collect(),
    };
    let summary =
        artifacts::summary_bytes(&meta, bars.len(), first_open_time, last_open_time, &counts);
    let decisions = artifacts::decisions_ndjson(&records)?;
    let provenance = artifacts::provenance_bytes(&meta)?;
    let artifacts = [
        ("summary.txt", summary.into_bytes()),
        ("decisions.ndjson", decisions.into_bytes()),
    ];
    render_report::write_stage_bundle(&root, &artifacts, &provenance, "decisions.ndjson")
        .map_err(StrategyRunError::Bundle)?;

    let artifacts = vec![
        "decisions.ndjson".to_owned(),
        "summary.txt".to_owned(),
        "provenance.json".to_owned(),
    ];
    let value = json!({
        "bundle": root,
        "artifacts": artifacts,
    });
    let mut json = serde_json::to_vec(&value).map_err(StrategyRunError::Json)?;
    json.push(b'\n');
    Ok(StrategyOutcome {
        root,
        artifacts,
        json,
    })
}

/// Builds one strategy decision record for the bundle or the explain command.
#[must_use]
pub fn decision_record(
    config: &StrategyConfig,
    input: &EventStrategyInput,
    position: StrategyPosition,
    decision: Decision,
    atr14: Option<f64>,
) -> Value {
    decision_record_with_evidence(config, input, position, decision, atr14, None)
}

/// Builds one strategy decision record with optional condition-bar evidence.
///
/// The coupled runner uses this when a minimum-holding latch emits an exit at
/// a later eligible bar: the evidence captured on the condition bar is carried
/// unchanged instead of being recomputed against the eligible bar.
#[must_use]
pub fn decision_record_with_evidence(
    config: &StrategyConfig,
    input: &EventStrategyInput,
    position: StrategyPosition,
    decision: Decision,
    atr14: Option<f64>,
    evidence: Option<&[Value]>,
) -> Value {
    let side = StrategyConfig::decision_side(decision);
    // A latched exit is emitted at the first eligible bar, but the record keeps
    // the bar on which the strategy condition first became true. The eligible
    // bar is the availability bar; the execution order is built from it.
    let (condition_bar, condition_open_time) = match decision {
        Decision::Exit(exit) => (exit.bar.bar_index, exit.bar.open_time),
        Decision::Hold | Decision::Enter(_) | Decision::EnterBracket(_) => {
            (input.execution_bar_index, input.execution_open_time)
        }
    };
    let evidence = evidence.map_or_else(
        || super::evidence::decision_evidence(config, input, decision),
        <[Value]>::to_vec,
    );
    let mut record = json!({
        "schema": "quantrule.strategy-decision/v1",
        "timeframe_secs": input.execution_timeframe_secs,
        "bar_index": input.execution_bar_index,
        "open_time": input.execution_open_time,
        "available_bar_index": input.execution_bar_index,
        "position_before": position_label(position.side),
        "position_after": position_after(decision, side, position),
        "decision": decision_label(decision),
        "side": side.map(side_label),
        "reason": reason_label(decision),
        "intent": intent_value(decision),
        "atr14": atr14,
        "evidence": evidence,
    });
    // A latched exit is the only record whose condition bar differs from its
    // execution bar. Keeping the fields off ordinary records preserves the
    // decision artifact and its canonical digest.
    if (condition_bar != input.execution_bar_index
        || condition_open_time != input.execution_open_time)
        && let Some(object) = record.as_object_mut()
    {
        object.insert("condition_bar_index".to_owned(), json!(condition_bar));
        object.insert("condition_open_time".to_owned(), json!(condition_open_time));
    }
    record
}

fn position_after(
    decision: Decision,
    side: Option<Side>,
    position: StrategyPosition,
) -> &'static str {
    match decision {
        Decision::Enter(_) => side.map_or("flat", side_label),
        Decision::Exit(_) => "flat",
        Decision::EnterBracket(_) | Decision::Hold => position_label(position.side),
    }
}

fn decision_label(decision: Decision) -> &'static str {
    match decision {
        Decision::Hold => "hold",
        Decision::Enter(_) => "enter",
        Decision::EnterBracket(_) => "enter_bracket",
        Decision::Exit(_) => "exit",
    }
}

fn reason_label(decision: Decision) -> Option<&'static str> {
    match decision {
        Decision::Enter(_) => Some("entry"),
        Decision::EnterBracket(_) => Some("bracket_entry"),
        Decision::Exit(exit) => Some(exit_reason_label(exit.reason)),
        Decision::Hold => None,
    }
}

fn exit_reason_label(reason: ExitReason) -> &'static str {
    match reason {
        ExitReason::EventCondition => "event_condition",
        ExitReason::TimeStop => "time_stop",
        ExitReason::Giveback => "giveback",
    }
}

fn position_label(side: Option<Side>) -> &'static str {
    match side {
        None => "flat",
        Some(Side::Long) => "long",
        Some(Side::Short) => "short",
    }
}

fn side_label(side: Side) -> &'static str {
    match side {
        Side::Long => "long",
        Side::Short => "short",
    }
}

fn intent_value(decision: Decision) -> Value {
    match decision {
        Decision::Enter(entry) => trade_intent(entry.intent),
        Decision::EnterBracket(entry) => bracket_intent(entry.intent),
        Decision::Exit(exit) => json!({
            "kind": "exit",
            "reason": exit_reason_label(exit.reason),
        }),
        Decision::Hold => Value::Null,
    }
}

fn trade_intent(intent: TradeIntent) -> Value {
    json!({
        "kind": match intent.entry {
            EntryStyle::MarketNextOpen => "market_next_open",
            EntryStyle::Limit { .. } => "limit",
        },
        "entry": entry_style(intent.entry),
        "stop": stop_spec(intent.stop),
        "target": target_spec(intent.target),
        "valid_until": intent.valid_until,
        "max_slippage_bps": intent.max_slippage_bps,
    })
}

fn bracket_intent(intent: BracketIntent) -> Value {
    json!({
        "kind": "bracket",
        "upper_price": intent.upper_price,
        "lower_price": intent.lower_price,
        "stop": stop_spec(intent.stop),
        "target": target_spec(intent.target),
        "valid_for_bars": intent.valid_for_bars,
        "max_slippage_bps": intent.max_slippage_bps,
    })
}

fn entry_style(style: EntryStyle) -> Value {
    match style {
        EntryStyle::MarketNextOpen => json!({ "kind": "market_next_open" }),
        EntryStyle::Limit {
            price,
            valid_for_bars,
        } => json!({
            "kind": "limit",
            "price": price,
            "valid_for_bars": valid_for_bars,
        }),
    }
}

fn stop_spec(spec: StopSpec) -> Value {
    match spec {
        StopSpec::AtrMultiple { multiple } => json!({
            "kind": "atr_multiple",
            "multiple": multiple,
        }),
        StopSpec::Price { price } => json!({
            "kind": "price",
            "price": price,
        }),
    }
}

fn target_spec(spec: TargetSpec) -> Value {
    match spec {
        TargetSpec::RewardToRisk { multiple } => json!({
            "kind": "reward_to_risk",
            "multiple": multiple,
        }),
        TargetSpec::Price { price } => json!({
            "kind": "price",
            "price": price,
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::{Value, json};

    use super::{StrategyRunError, StrategyRunRequest, decision_record, position_label, run};
    use quantrule_backtest::intent::StrategyPosition;
    use quantrule_backtest::side::Side;
    use quantrule_backtest::strategy::{
        Decision, EventStrategyInput, Exit, ExitReason, StrategyInput,
    };

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/signal/model")
    }

    fn scratch_dir(label: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!(
                "strategy-run-{label}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
        fs::create_dir_all(&root).expect("the scratch directory is created");
        root
    }

    fn strategy_file(label: &str, extra: Value) -> (PathBuf, PathBuf) {
        let root = scratch_dir(label);
        let mut value = json!({
            "schema": "quantrule.strategy/v1",
            "id": format!("strategy:{label}@2026-12-12"),
            "engine": "event_composite",
            "execution_timeframe": "5m",
            "context_timeframes": [],
            "event_window_bars": 1,
            "time_stop_bars": 0,
            "require_contiguous": true,
            "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5},
            "entry": [{
                "kind": "event",
                "timeframe": "5m",
                "event_type": 3,
                "subtype": 1,
                "source": 4,
                "direction": 1
            }],
            "exit": []
        });
        for (key, field) in extra.as_object().expect("an object") {
            value[key] = field.clone();
        }
        let path = root.join("strategy.json");
        fs::write(&path, serde_json::to_vec(&value).expect("json"))
            .expect("the strategy is written");
        (root, path)
    }

    fn decisions(root: &Path) -> Vec<Value> {
        let text = fs::read_to_string(root.join("strategy/decisions.ndjson"))
            .expect("the decisions are written");
        text.lines()
            .map(|line| serde_json::from_str(line).expect("a decision record"))
            .collect()
    }

    #[test]
    fn position_labels_are_stable() {
        assert_eq!(position_label(None), "flat");
        assert_eq!(position_label(Some(Side::Long)), "long");
        assert_eq!(position_label(Some(Side::Short)), "short");
    }

    #[test]
    fn the_time_stop_counts_from_the_next_open_fill() {
        let (root, strategy) = strategy_file("time-stop", json!({"time_stop_bars": 1}));
        run(&StrategyRunRequest {
            model: &fixture(),
            strategy: &strategy,
            out: Some(&root),
            data_version_digest: None,
        })
        .expect("the strategy runs");
        let records = decisions(&root);
        let exits: Vec<&Value> = records
            .iter()
            .filter(|record| record["decision"] == "exit")
            .collect();
        assert_eq!(exits.len(), 1, "one time-stop exit is expected");
        assert_eq!(exits[0]["reason"], "time_stop");
        // The entry event is knowable at bar 1, the coupled execution fills at
        // the bar-2 open, and `time_stop_bars = 1` first exits at bar 3. The
        // pre-fix stage counted the fill bar as held and exited at bar 2.
        assert_eq!(exits[0]["bar_index"], 3);
    }

    #[test]
    fn a_latched_exit_keeps_the_condition_and_execution_bars() {
        let (root, path) = strategy_file("latched-exit", json!({}));
        let (config, _) = crate::config::load_strategy(&path).expect("the strategy config");
        let input = EventStrategyInput {
            execution_timeframe_secs: 300,
            execution_bar_index: 18,
            execution_open_time: 1_800,
            execution_contiguous: true,
            timeframes: Vec::new(),
        };
        let exit = Exit {
            side: Side::Long,
            bar: StrategyInput {
                timeframe_secs: 300,
                bar_index: 16,
                open_time: 1_600,
                progression_leg_direction: None,
                progression_stage_code: None,
                execution_contiguous: true,
            },
            reason: ExitReason::TimeStop,
        };
        let record = decision_record(
            &config,
            &input,
            StrategyPosition::opened(Side::Long, 15),
            Decision::Exit(exit),
            None,
        );
        assert_eq!(record["bar_index"], 18, "the execution bar was replaced");
        assert_eq!(
            record["open_time"], 1_800,
            "the execution time was replaced"
        );
        assert_eq!(
            record["available_bar_index"], 18,
            "the eligible bar was not recorded"
        );
        assert_eq!(
            record["condition_bar_index"], 16,
            "the original condition bar was lost"
        );
        assert_eq!(
            record["condition_open_time"], 1_600,
            "the original condition time was lost"
        );
        assert_eq!(record["reason"], "time_stop");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_giveback_config_is_refused_standalone() {
        let (root, strategy) = strategy_file(
            "giveback",
            json!({"time_stop_bars": 0, "giveback_atr": 1.0, "giveback_arm_atr": 0.5}),
        );
        let result = run(&StrategyRunRequest {
            model: &fixture(),
            strategy: &strategy,
            out: Some(&root),
            data_version_digest: None,
        });
        let Err(error) = result else {
            panic!("the stage cannot supply the excursion fields");
        };
        assert!(matches!(
            error,
            StrategyRunError::UnsupportedEngine {
                engine: "event_composite",
                ..
            }
        ));
        assert!(error.to_string().contains("giveback"));
        assert!(
            !root.join("strategy/decisions.ndjson").exists(),
            "a refused run writes no decisions"
        );
    }
}

#[cfg(test)]
mod latched_evidence_tests {
    use super::decision_record_with_evidence;
    use crate::config::StrategyConfig;
    use quantrule_backtest::intent::StrategyPosition;
    use quantrule_backtest::strategy::{Decision, EventStrategyInput, Exit, ExitReason, Side};
    use serde_json::json;

    #[test]
    fn a_latched_exit_keeps_the_condition_bar_evidence_unchanged() {
        let config: StrategyConfig = crate::config::parse_strategy(
            &json!({
                "schema": "quantrule.strategy/v1",
                "id": "strategy:latched@2026-12-30",
                "engine": "event_composite",
                "execution_timeframe": "5m",
                "context_timeframes": [],
                "event_window_bars": 1,
                "time_stop_bars": 0,
                "require_contiguous": true,
                "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
                "entry": [{"kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 1, "source": 4, "direction": 1}],
                "exit": [{"kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 1, "source": 4, "direction": -1}]
            }),
            "strategy.json",
        )
        .expect("strategy");
        let input = EventStrategyInput {
            execution_timeframe_secs: 300,
            execution_bar_index: 18,
            execution_open_time: 1_800,
            execution_contiguous: true,
            timeframes: Vec::new(),
        };
        let exit = Exit {
            side: Side::Long,
            bar: quantrule_backtest::strategy::StrategyInput {
                timeframe_secs: 300,
                bar_index: 16,
                open_time: 1_600,
                progression_leg_direction: None,
                progression_stage_code: None,
                execution_contiguous: true,
            },
            reason: ExitReason::EventCondition,
        };
        let evidence = vec![json!({
            "kind": "event",
            "timeframe_secs": 300,
            "bar_index": 16,
            "event_type": 3,
            "subtype": 1,
            "source": 4,
            "direction": -1
        })];
        let record = decision_record_with_evidence(
            &config,
            &input,
            StrategyPosition::opened(Side::Long, 15),
            Decision::Exit(exit),
            None,
            Some(&evidence),
        );
        assert_eq!(record["evidence"], json!(evidence));
        assert_eq!(record["bar_index"], 18);
        assert_eq!(record["condition_bar_index"], 16);
    }
}
