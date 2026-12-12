//! A signal-mode v5 run executes the cited signal artifact.
//!
//! The fixture builds the same model bundle as the fold-mode test, then cites a
//! signal artifact with one market entry. The entry must reach the execution
//! stage; an all-hold artifact must not. This is the end-to-end proof that the
//! fold consumes rows rather than silently re-evaluating the pack.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use quantrule_api::Digest;
use quantrule_app::artifact::model_bundle::model_bundle_from;
use quantrule_app::config::{RUN_SCHEMA_V5, RunConfig};
use quantrule_app::pack::{ContentReference, MemoryReferences, ReferenceKind, canonical_json};
use quantrule_app::pipeline;
use quantrule_app::service::AppService;
use serde_json::{Value, json};

const DATA_JSON: &str = include_str!("fixtures/run-v5/data.json");
const MODEL_JSON: &str = include_str!("fixtures/run-v5/model.json");
const BARS: usize = 250;
const START: i64 = 1_704_067_200;

static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, PartialEq, Eq)]
enum SignalMode {
    Hold,
    Entry,
    Exit,
    Bracket,
}

struct Fixture {
    root: PathBuf,
    run: PathBuf,
    references: MemoryReferences,
}

impl Fixture {
    fn new(label: &str, mode: SignalMode) -> Self {
        let root = std::env::temp_dir().join(format!(
            "quantrule-run-v5-signal-{}-{label}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).expect("the fixture directory");
        fs::write(root.join("data.json"), DATA_JSON).expect("data.json");
        fs::write(root.join("model.json"), MODEL_JSON).expect("model.json");
        fs::write(root.join("candles.csv"), candles()).expect("candles.csv");

        let strategy = json!({
            "schema": "quantrule.pack/v1",
            "kind": "strategy",
            "version": "1.0.0",
            "name": "signal-replay",
            "owner": "operator",
            "payload": {
                "mode": "signal",
                "engine": "event_composite",
                "execution_timeframe": "5m",
                "context_timeframes": ["15m"],
                "universe": ["BTCUSD"],
                "event_window_bars": 1,
                "time_stop_bars": 0,
                "giveback_atr": null,
                "giveback_arm_atr": 0.0,
                "require_contiguous": true,
                "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5},
                "entry": [
                    {"kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 14,
                     "source": 19, "event_code": 28, "direction": 0, "contrarian": true}
                ],
                "exit": []
            }
        });
        let execution = json!({
            "schema": "quantrule.pack/v1",
            "kind": "execution",
            "version": "1.0.0",
            "name": "fills",
            "owner": "operator",
            "payload": {
                "fill_timeframe": "5m",
                "order_type": "market_next_open",
                "tie_break": "stop_first",
                "fee_rate": 0.0,
                "slippage_bps": 0.0,
                "commission": {"rate": 0.0, "base": "equity", "per": "operation"},
                "funding": {"rate": 0.0, "interval_hours": 8},
                "zero_volume": "reject",
                "end_of_data": "leave_open"
            }
        });
        let portfolio = json!({
            "schema": "quantrule.pack/v1",
            "kind": "portfolio",
            "version": "1.0.0",
            "name": "single",
            "owner": "operator",
            "payload": {
                "sizing": {"mode": "equity_fraction", "fraction": 0.05, "quantity_step": 0.0001},
                "risk": {"per_trade_risk": 0.01, "max_exposure": 1.0, "max_open_positions": 1},
                "drawdown": {"limit": 0.15, "action": "halt"},
                "rebalance": "none",
                "constraints": []
            }
        });

        let mut references = MemoryReferences::new();
        let strategy = references.insert(
            ReferenceKind::StrategyPack,
            canonical_json(&strategy).into_bytes(),
        );
        let execution = references.insert(
            ReferenceKind::ExecutionModel,
            canonical_json(&execution).into_bytes(),
        );
        let portfolio = references.insert(
            ReferenceKind::PortfolioPolicy,
            canonical_json(&portfolio).into_bytes(),
        );

        let model_artifact = Digest::canonical(&[(
            "model.json".to_owned(),
            Digest::sha256(MODEL_JSON.as_bytes()),
        )]);
        let model_reference = ContentReference {
            id: model_artifact.clone(),
            hash: model_artifact.clone(),
        };
        references.insert_at(
            ReferenceKind::ModelArtifact,
            model_reference.clone(),
            canonical_json(&json!({
                "schema": "quantrule.model-bundle/v1",
                "model_version": "model:price-core@2026-12-12",
                "data_version": "dukascopy-bid-btcusd-m1-2024-01-01_2024-12-31",
                "ladder": ["1m", "5m", "15m", "1h"],
                "artifacts": [{
                    "name": "model.json",
                    "bytes": MODEL_JSON.len(),
                    "sha256": Digest::sha256(MODEL_JSON.as_bytes())
                }]
            }))
            .into_bytes(),
        );

        let signal = references.insert(
            ReferenceKind::SignalArtifact,
            canonical_json(&signal_artifact(&strategy.hash, &model_artifact, mode)).into_bytes(),
        );

        let run = root.join("run.json");
        fs::write(
            &run,
            serde_json::to_vec_pretty(&json!({
                "schema": RUN_SCHEMA_V5,
                "name": "v5-signal-e2e",
                "model_id": "model:price-core@2026-12-12",
                "data": "data.json",
                "model": "model.json",
                "model_artifact": model_reference.to_value(),
                "strategy_pack": strategy.to_value(),
                "signal_artifact": signal.to_value(),
                "portfolio_policy": portfolio.to_value(),
                "execution_model": execution.to_value(),
                "account": {"initial_cash": 10000.0, "currency": "USD"},
                "output_root": "out"
            }))
            .expect("run.json"),
        )
        .expect("run.json");
        Self {
            root,
            run,
            references,
        }
    }

    fn load(&self) -> RunConfig {
        RunConfig::load_with(&self.run, &self.references).expect("the signal run loads")
    }

    fn model_bundle(&self, config: &RunConfig) -> PathBuf {
        let out = self.root.join("model");
        let run = pipeline::run_model(config).expect("the model run");
        model_bundle_from(config, &out, &run)
            .expect("the model bundle")
            .path
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn candles() -> String {
    let mut csv = String::from("Date,Open,High,Low,Close,Volume\n");
    for offset in 0..BARS {
        let hour = offset / 60;
        let minute = offset % 60;
        let open = 100.0 + offset as f64 * 0.01;
        csv.push_str(&format!(
            "2024-01-01 {hour:02}:{minute:02}:00+00:00,{open},{},{},{},10\n",
            open + 0.5,
            open - 0.5,
            open + 0.25
        ));
    }
    csv
}

fn signal_artifact(strategy: &Digest, model: &Digest, mode: SignalMode) -> Value {
    let rows: Vec<Value> = (0..BARS)
        .map(|bar| {
            if bar == 20 && matches!(mode, SignalMode::Entry | SignalMode::Exit) {
                json!({
                    "bar_index": bar,
                    "open_time": START + (bar as i64) * 300,
                    "available_bar_index": bar,
                    "action": "enter",
                    "side": "long",
                    "intent": {
                        "kind": "market_next_open",
                        "stop": {"kind": "atr_multiple", "multiple": 2.0},
                        "target": {"kind": "reward_to_risk", "multiple": 1.5},
                        "valid_until": null,
                        "max_slippage_bps": null
                    },
                    "reason": "entry",
                    "evidence": []
                })
            } else if bar == 20 && mode == SignalMode::Bracket {
                json!({
                    "bar_index": bar,
                    "open_time": START + (bar as i64) * 300,
                    "available_bar_index": bar,
                    "action": "bracket",
                    "side": null,
                    "intent": {
                        "kind": "bracket",
                        "upper_price": 100.5,
                        "lower_price": 99.5,
                        "stop": {"kind": "atr_multiple", "multiple": 2.0},
                        "target": {"kind": "reward_to_risk", "multiple": 1.5},
                        "valid_for_bars": 3,
                        "max_slippage_bps": null
                    },
                    "reason": "bracket_entry",
                    "evidence": []
                })
            } else if bar == 24 && mode == SignalMode::Exit {
                json!({
                    "bar_index": bar,
                    "open_time": START + (bar as i64) * 300,
                    "available_bar_index": bar,
                    "action": "exit",
                    "side": "long",
                    "intent": {"kind": "exit"},
                    "reason": "event_condition",
                    "evidence": []
                })
            } else {
                json!({
                    "bar_index": bar,
                    "open_time": START + (bar as i64) * 300,
                    "available_bar_index": bar,
                    "action": "hold",
                    "side": null,
                    "intent": null,
                    "reason": null,
                    "evidence": []
                })
            }
        })
        .collect();
    json!({
        "schema": "quantrule.signal-artifact/v1",
        "strategy_pack_id": strategy,
        "model_artifact_id": model,
        "data_version": "dukascopy-bid-btcusd-m1-2024-01-01_2024-12-31",
        "timeframe": "5m",
        "period": {"from": "2024-01-01", "to": "2024-12-31"},
        "rows": rows
    })
}

fn fill_rows(root: &Path) -> usize {
    let path = root.join("execution/fills.csv");
    fs::read_to_string(path)
        .expect("the fills artifact")
        .lines()
        .count()
        .saturating_sub(1)
}

fn run(fixture: &Fixture, label: &str) -> usize {
    let config = fixture.load();
    let strategy = config.strategy.clone().expect("the strategy");
    let strategy_id = config
        .v5
        .as_ref()
        .expect("v5")
        .references
        .strategy_pack
        .hash
        .to_string();
    let model = fixture.model_bundle(&config);
    let out = fixture.root.join(label);
    let outcome = AppService::run_backtest_from_model_resolved(
        &config,
        &strategy,
        &strategy_id,
        &model,
        Some(&out),
        None,
        None,
    )
    .expect("the signal fold");
    fill_rows(&outcome.root)
}

#[test]
fn a_signal_row_enters_the_fold() {
    let entry = Fixture::new("entry", SignalMode::Entry);
    let entry_fills = run(&entry, "entry-out");
    let hold = Fixture::new("hold", SignalMode::Hold);
    let hold_fills = run(&hold, "hold-out");
    assert!(entry_fills > 0, "the cited entry did not reach execution");
    assert_eq!(hold_fills, 0, "an all-hold artifact produced a fill");
}

#[test]
fn a_signal_bracket_row_reaches_execution() {
    let bracket = Fixture::new("bracket", SignalMode::Bracket);
    let bracket_fills = run(&bracket, "bracket-out");
    assert!(
        bracket_fills > 0,
        "the cited bracket did not reach execution"
    );
}

#[test]
fn a_signal_exit_row_closes_the_fold_position() {
    let exit = Fixture::new("exit", SignalMode::Exit);
    let exit_fills = run(&exit, "exit-out");
    assert!(
        exit_fills >= 2,
        "the cited entry and exit should both reach execution; got {exit_fills} fills"
    );
}
