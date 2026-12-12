//! The portfolio stage executor over a published decisions bundle.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use quantrule_api::{
    Digest, ProfileId, StageArtifact, StageInput, StageKind, StageProvenance, StageState,
};
use quantrule_backtest_service::stage::{PortfolioStageExecutor, StageExecutor};
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::client::{MemoryStageClient, StageClient};
use quantrule_service_api::{ConfigBundle, NewStageRun, StageManifest, StageRecord};

use crate::support::{Fixture, NoGetObjects, fixture};

fn profile() -> ProfileId {
    ProfileId::parse("default").expect("profile")
}

fn digest(seed: &[u8]) -> Digest {
    Digest::sha256(seed)
}

fn decisions(fixture: &Fixture, side: &str, second_entry: bool) -> Vec<u8> {
    let mut text = String::new();
    for bar in 0..250 {
        let open_time = 1_704_067_200 + bar * 60;
        let decision = if bar == 0 || (second_entry && bar == 40) {
            let intent = "{\"kind\":\"market_next_open\",\"entry\":{\"kind\":\"market_next_open\"},\"stop\":{\"kind\":\"atr_multiple\",\"multiple\":4.0},\"target\":{\"kind\":\"reward_to_risk\",\"multiple\":0.25},\"valid_until\":null,\"max_slippage_bps\":null}";
            format!(
                "{{\"schema\":\"quantrule.strategy-decision/v1\",\"timeframe_secs\":60,\"bar_index\":{bar},\"open_time\":{open_time},\"available_bar_index\":{bar},\"position_before\":\"flat\",\"position_after\":\"{side}\",\"decision\":\"enter\",\"side\":\"{side}\",\"reason\":\"entry\",\"intent\":{intent},\"atr14\":1.0,\"evidence\":[]}}\n"
            )
        } else if bar == 20 {
            format!(
                "{{\"schema\":\"quantrule.strategy-decision/v1\",\"timeframe_secs\":60,\"bar_index\":{bar},\"open_time\":{open_time},\"available_bar_index\":{bar},\"position_before\":\"{side}\",\"position_after\":\"flat\",\"decision\":\"exit\",\"side\":\"{side}\",\"reason\":\"event_condition\",\"intent\":{{\"kind\":\"exit\",\"reason\":\"event_condition\"}},\"atr14\":1.0,\"evidence\":[]}}\n"
            )
        } else {
            format!(
                "{{\"schema\":\"quantrule.strategy-decision/v1\",\"timeframe_secs\":60,\"bar_index\":{bar},\"open_time\":{open_time},\"available_bar_index\":{bar},\"position_before\":\"flat\",\"position_after\":\"flat\",\"decision\":\"hold\",\"side\":null,\"reason\":null,\"intent\":null,\"atr14\":1.0,\"evidence\":[]}}\n"
            )
        };
        text.push_str(&decision);
    }
    let _ = fixture;
    text.into_bytes()
}

fn decisions_with_price_stop(fixture: &Fixture) -> Vec<u8> {
    let mut text = String::new();
    for bar in 0..250 {
        let open_time = 1_704_067_200 + bar * 60;
        let decision = if bar == 0 {
            let intent = "{\"kind\":\"market_next_open\",\"entry\":{\"kind\":\"market_next_open\"},\"stop\":{\"kind\":\"price\",\"price\":95.0},\"target\":{\"kind\":\"reward_to_risk\",\"multiple\":0.25},\"valid_until\":null,\"max_slippage_bps\":null}";
            format!(
                "{{\"schema\":\"quantrule.strategy-decision/v1\",\"timeframe_secs\":60,\"bar_index\":{bar},\"open_time\":{open_time},\"available_bar_index\":{bar},\"position_before\":\"flat\",\"position_after\":\"long\",\"decision\":\"enter\",\"side\":\"long\",\"reason\":\"entry\",\"intent\":{intent},\"atr14\":1.0,\"evidence\":[]}}\n"
            )
        } else {
            format!(
                "{{\"schema\":\"quantrule.strategy-decision/v1\",\"timeframe_secs\":60,\"bar_index\":{bar},\"open_time\":{open_time},\"available_bar_index\":{bar},\"position_before\":\"flat\",\"position_after\":\"flat\",\"decision\":\"hold\",\"side\":null,\"reason\":null,\"intent\":null,\"atr14\":1.0,\"evidence\":[]}}\n"
            )
        };
        text.push_str(&decision);
    }
    let _ = fixture;
    text.into_bytes()
}

fn strategy_provenance(fixture: &Fixture) -> Vec<u8> {
    format!(
        "{{\"schema\":\"quantrule.stage-provenance/v1\",\"stage\":\"strategy\",\"artifact\":\"decisions\",\"data_version\":\"{}\",\"config_id\":\"{}\"}}\n",
        fixture.data_version, fixture.config_hash
    )
    .into_bytes()
}

async fn strategy_stage(fixture: &Fixture, decisions: Vec<u8>) -> (MemoryStageClient, StageRecord) {
    let evidence = MemoryStageClient::default();
    let provenance = StageProvenance {
        data_version: fixture.data_version.clone(),
        config_hash: fixture.config_hash.clone(),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: digest(b"image"),
    };
    let run = NewStageRun::new(
        StageKind::Strategy,
        fixture.config_id.clone(),
        StageInput::ModelArtifact {
            model_artifact_id: digest(b"frozen-model"),
        },
        provenance.clone(),
        "default".to_owned(),
        "2026-11-17T00:00:00Z".to_owned(),
    );
    let stage_run_id = run.stage_run_id.clone();
    let record = evidence.submit(&profile(), run).await.expect("submit");
    let record = match evidence
        .claim_stage(
            record.stage_run_id.to_string(),
            "portfolio-test".to_owned(),
            None,
            false,
        )
        .await
        .expect("claim")
    {
        quantrule_service_api::StageClaimOutcome::Claimed(record) => record,
        other => panic!("the strategy stage was not claimed: {other:?}"),
    };
    let files = vec![
        ("decisions.ndjson".to_owned(), decisions),
        (
            "summary.txt".to_owned(),
            b"QuantRule strategy run\n".to_vec(),
        ),
        ("provenance.json".to_owned(), strategy_provenance(fixture)),
    ];
    let artifact = StageArtifact::from_files(
        files
            .iter()
            .map(|(name, bytes)| quantrule_api::ArtifactRef {
                name: name.clone(),
                bytes: bytes.len() as u64,
                sha256: Digest::sha256(bytes),
            })
            .collect(),
    )
    .expect("artifact");
    for (name, bytes) in &files {
        let file = artifact
            .files
            .iter()
            .find(|file| file.name == *name)
            .expect("file");
        fixture
            .objects
            .put(&StageManifest::blob_key(&file.sha256), bytes.clone())
            .await
            .expect("blob");
    }
    let manifest = StageManifest::new(
        stage_run_id.clone(),
        StageKind::Strategy,
        fixture.config_id.clone(),
        &provenance,
        StageInput::ModelArtifact {
            model_artifact_id: digest(b"frozen-model"),
        },
        artifact.files.clone(),
    )
    .expect("manifest");
    fixture
        .objects
        .put(
            &StageManifest::term_key(&stage_run_id, record.lease_term),
            manifest.to_bytes().expect("manifest bytes"),
        )
        .await
        .expect("manifest");
    let record = evidence
        .stage_computed(stage_run_id.to_string(), record.lease_term, artifact)
        .await
        .expect("complete");
    (evidence, record)
}

fn config_bundle(
    fixture: &Fixture,
    config_id: &str,
    seed: &[u8],
    with_strategy: bool,
    tight_drawdown: bool,
) -> ConfigBundle {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/config/valid-v4");
    let mut files = BTreeMap::new();
    for name in [
        "run.json",
        "data.json",
        "model.json",
        "execution.json",
        "portfolio.json",
        "strategy.json",
    ] {
        files.insert(
            name.to_owned(),
            std::fs::read_to_string(source.join(name)).expect("the config file"),
        );
    }
    let mut run: serde_json::Value =
        serde_json::from_str(files.get("run.json").expect("run.json")).expect("run JSON");
    if !with_strategy {
        run["schema"] = serde_json::json!("quantrule.run/v3");
        run.as_object_mut().expect("run object").remove("strategy");
        files.remove("strategy.json");
    }
    files.insert("run.json".to_owned(), run.to_string());
    let mut data: serde_json::Value =
        serde_json::from_str(files.get("data.json").expect("data.json")).expect("data JSON");
    data["data_version"] = serde_json::json!(fixture.data_version.to_string());
    files.insert("data.json".to_owned(), data.to_string());
    if tight_drawdown {
        let mut portfolio: serde_json::Value =
            serde_json::from_str(files.get("portfolio.json").expect("portfolio.json"))
                .expect("portfolio JSON");
        portfolio["max_drawdown"] = serde_json::json!({"limit": 0.0005, "action": "halt"});
        files.insert("portfolio.json".to_owned(), portfolio.to_string());
    }
    ConfigBundle {
        config_id: config_id.to_owned(),
        references: Vec::new(),
        files,
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(seed)),
    }
}

async fn portfolio_record(
    upstream: &StageRecord,
    config_id: &str,
    config_hash: &Digest,
) -> StageRecord {
    let run = NewStageRun::new(
        StageKind::Portfolio,
        config_id.to_owned(),
        StageInput::DecisionsArtifact {
            decisions_artifact_id: upstream
                .artifact
                .as_ref()
                .expect("the upstream artifact")
                .artifact_id
                .clone(),
        },
        StageProvenance {
            data_version: upstream.provenance.data_version.clone(),
            config_hash: config_hash.clone(),
            model_version: upstream.provenance.model_version.clone(),
            image_digest: digest(b"image"),
        },
        "default".to_owned(),
        "2026-11-17T00:00:01Z".to_owned(),
    );
    let mut record = StageRecord::queued(&run);
    record.state = StageState::Running;
    record.attempts = 1;
    record
}

/// Rewrite one portfolio field on an otherwise valid config bundle.
fn with_portfolio(
    mut config: ConfigBundle,
    edit: impl FnOnce(&mut serde_json::Value),
) -> ConfigBundle {
    let mut portfolio: serde_json::Value =
        serde_json::from_str(config.files.get("portfolio.json").expect("portfolio.json"))
            .expect("portfolio JSON");
    edit(&mut portfolio);
    config
        .files
        .insert("portfolio.json".to_owned(), portfolio.to_string());
    config
}

/// Decisions with an entry at bar 0 and exits at the named bars.
fn decisions_with_exits(fixture: &Fixture, exits: &[usize]) -> Vec<u8> {
    let mut text = String::new();
    for bar in 0..250 {
        let open_time = 1_704_067_200 + bar * 60;
        let decision = if bar == 0 {
            let intent = "{\"kind\":\"market_next_open\",\"entry\":{\"kind\":\"market_next_open\"},\"stop\":{\"kind\":\"atr_multiple\",\"multiple\":4.0},\"target\":{\"kind\":\"reward_to_risk\",\"multiple\":0.25},\"valid_until\":null,\"max_slippage_bps\":null}";
            format!(
                "{{\"schema\":\"quantrule.strategy-decision/v1\",\"timeframe_secs\":60,\"bar_index\":{bar},\"open_time\":{open_time},\"available_bar_index\":{bar},\"position_before\":\"flat\",\"position_after\":\"long\",\"decision\":\"enter\",\"side\":\"long\",\"reason\":\"entry\",\"intent\":{intent},\"atr14\":1.0,\"evidence\":[]}}\n"
            )
        } else if exits.contains(&bar) {
            format!(
                "{{\"schema\":\"quantrule.strategy-decision/v1\",\"timeframe_secs\":60,\"bar_index\":{bar},\"open_time\":{open_time},\"available_bar_index\":{bar},\"position_before\":\"long\",\"position_after\":\"flat\",\"decision\":\"exit\",\"side\":\"long\",\"reason\":\"event_condition\",\"intent\":{{\"kind\":\"exit\",\"reason\":\"event_condition\"}},\"atr14\":1.0,\"evidence\":[]}}\n"
            )
        } else {
            format!(
                "{{\"schema\":\"quantrule.strategy-decision/v1\",\"timeframe_secs\":60,\"bar_index\":{bar},\"open_time\":{open_time},\"available_bar_index\":{bar},\"position_before\":\"flat\",\"position_after\":\"flat\",\"decision\":\"hold\",\"side\":null,\"reason\":null,\"intent\":null,\"atr14\":1.0,\"evidence\":[]}}\n"
            )
        };
        text.push_str(&decision);
    }
    let _ = fixture;
    text.into_bytes()
}

fn fills(output: &quantrule_backtest_service::stage::StageOutput) -> Vec<Vec<String>> {
    let csv = output
        .files
        .iter()
        .find(|file| file.name == "execution/fills.csv")
        .expect("fills.csv");
    String::from_utf8_lossy(&csv.data().expect("stage file"))
        .lines()
        .skip(1)
        .filter(|line| !line.is_empty())
        .map(|line| line.split(',').map(str::to_owned).collect())
        .collect()
}

fn executor(evidence: MemoryStageClient, fixture: &Fixture) -> PortfolioStageExecutor {
    PortfolioStageExecutor::new(
        Arc::new(evidence),
        Arc::clone(&fixture.services.data),
        Arc::new(fixture.objects.clone()),
    )
}

fn streaming_executor(evidence: MemoryStageClient, fixture: &Fixture) -> PortfolioStageExecutor {
    PortfolioStageExecutor::new(
        Arc::new(evidence),
        Arc::clone(&fixture.services.data),
        Arc::new(NoGetObjects::new(&fixture.objects)),
    )
}

#[tokio::test]
async fn the_portfolio_stage_streams_the_decisions_bundle() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "long", false)).await;
    let config = config_bundle(&fixture, "cfg_portfolio", b"portfolio", true, false);
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_portfolio", &config_hash).await;
    streaming_executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("the streamed portfolio stage");
}

#[tokio::test]
async fn the_portfolio_stage_publishes_execution_and_portfolio_bundles() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "long", false)).await;
    let config = config_bundle(&fixture, "cfg_portfolio", b"portfolio", true, false);
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_portfolio", &config_hash).await;
    let executor = executor(evidence, &fixture);

    let first = executor.execute(&record).await.expect("portfolio stage");
    let names: Vec<&str> = first.files.iter().map(|file| file.name.as_str()).collect();
    for required in [
        "execution/orders.csv",
        "execution/fills.csv",
        "execution/rejections.csv",
        "execution/summary.txt",
        "execution/provenance.json",
        "portfolio/trades.csv",
        "portfolio/equity.csv",
        "portfolio/funding.csv",
        "portfolio/risk_events.csv",
        "portfolio/metrics.json",
        "portfolio/summary.txt",
        "portfolio/provenance.json",
    ] {
        assert!(names.contains(&required), "missing {required}");
    }
    assert!(
        names
            .iter()
            .all(|name| name.starts_with("execution/") || name.starts_with("portfolio/")),
        "an unprefixed artifact leaked: {names:?}"
    );

    let metrics = first
        .files
        .iter()
        .find(|file| file.name == "portfolio/metrics.json")
        .expect("metrics");
    let metrics: serde_json::Value =
        serde_json::from_slice(&metrics.data().expect("stage file")).expect("metrics JSON");
    let initial = metrics["initial_cash"].as_f64().expect("initial cash");
    let final_equity = metrics["final_equity"].as_f64().expect("final equity");
    let net = metrics["net_pnl"].as_f64().expect("net pnl");
    assert!(
        (final_equity - (initial + net)).abs() <= 1e-9,
        "final_equity {final_equity} != initial_cash {initial} + net_pnl {net}"
    );
    assert!(metrics["execution_fees"].as_f64().is_some());
    assert!(metrics["funding_paid"].as_f64().is_some());
    assert!(metrics["funding_received"].as_f64().is_some());

    for name in ["execution/provenance.json", "portfolio/provenance.json"] {
        let provenance = first
            .files
            .iter()
            .find(|file| file.name == name)
            .unwrap_or_else(|| panic!("missing {name}"));
        let provenance: serde_json::Value =
            serde_json::from_slice(&provenance.data().expect("stage file"))
                .expect("provenance JSON");
        assert_eq!(
            provenance["config_id"].as_str(),
            Some(config_hash.to_string().as_str()),
            "{name} names another config"
        );
        assert_eq!(
            provenance["data_version_digest"].as_str(),
            Some(fixture.data_version.to_string().as_str()),
            "{name} has no candle digest"
        );
    }

    let execution_summary = first
        .files
        .iter()
        .find(|file| file.name == "execution/summary.txt")
        .expect("execution summary");
    let execution_summary =
        String::from_utf8(execution_summary.data().expect("stage file")).expect("stage file UTF-8");
    assert!(execution_summary.contains("costs: fee="));
    assert!(execution_summary.contains("slippage="));

    let second = executor
        .execute(&record)
        .await
        .expect("second portfolio stage");
    assert_eq!(first, second, "the portfolio stage is deterministic");
}

#[tokio::test]
async fn the_portfolio_stage_applies_the_exposure_cap_and_records_it() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "long", false)).await;
    let config = with_portfolio(
        config_bundle(&fixture, "cfg_exposure", b"exposure", true, false),
        |portfolio| {
            portfolio["sizing"] = serde_json::json!({"mode":"fixed_notional","notional":10_000.0,"quantity_step":0.0001});
            portfolio["max_exposure"] = serde_json::json!(0.5);
            portfolio["commission"] =
                serde_json::json!({"rate":0.0,"base":"equity","per":"operation"});
        },
    );
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_exposure", &config_hash).await;
    let output = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("portfolio stage");

    let rows = fills(&output);
    assert!(!rows.is_empty(), "the stage must enter");
    // fills.csv: fill_id,side,quantity,reference_price,price,slippage,fee,bar,time,reason
    let price: f64 = rows[0][4].parse().expect("fill price");
    let quantity: f64 = rows[0][2].parse().expect("fill quantity");
    assert!(
        price * quantity <= 0.5 * 10_000.0 + 1e-9,
        "notional {} exceeds half the account",
        price * quantity
    );

    let provenance = output
        .files
        .iter()
        .find(|file| file.name == "execution/provenance.json")
        .expect("execution provenance");
    let provenance: serde_json::Value =
        serde_json::from_slice(&provenance.data().expect("stage file")).expect("provenance JSON");
    assert_eq!(provenance["execution"]["max_exposure"], 0.5);
    assert_eq!(provenance["execution"]["policy_applied"], true);
    assert_eq!(provenance["execution"]["min_holding_bars"], 0);
}

/// A temporary directory that removes itself.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(label: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self(std::env::temp_dir().join(format!(
            "quantrule-portfolio-parity-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn the_stage_and_the_coupled_fold_use_the_same_entry_policy() {
    use quantrule_app::service::AppService;
    use quantrule_app::stages::backtest_from_model::BacktestFromModelRequest;

    let fixture = fixture().await;
    let config = with_portfolio(
        config_bundle(&fixture, "cfg_parity", b"parity", true, false),
        |portfolio| {
            portfolio["sizing"] = serde_json::json!({
                "mode":"fixed_notional","notional":10_000.0,"quantity_step":0.0001
            });
            portfolio["max_exposure"] = serde_json::json!(0.5);
            portfolio["per_trade_risk"] = serde_json::json!(0.01);
            portfolio["min_holding_bars"] = serde_json::json!(5);
            portfolio["commission"] = serde_json::json!({
                "rate":0.0,"base":"equity","per":"operation"
            });
        },
    );
    let mut strategy: serde_json::Value =
        serde_json::from_str(config.files.get("strategy.json").expect("strategy.json"))
            .expect("strategy JSON");
    // The fixture publishes level.test as a signal and the three-soldiers
    // pattern as context. The signal chooses the side; the context filters it.
    strategy["entry"] = serde_json::json!([
        {
            "kind": "event",
            "timeframe": "1m",
            "event_type": 1,
            "subtype": 1,
            "source": 1,
            "event_code": 1,
            "direction": 1,
            "contrarian": false
        },
        {
            "kind": "event",
            "timeframe": "1m",
            "event_type": 3,
            "subtype": 10,
            "source": 38,
            "event_code": 115,
            "direction": 0,
            "contrarian": false
        }
    ]);
    // The minimum holding is five bars, while the time stop is two. The
    // coupled fold must latch the early exit and the stage must execute the
    // same decision record, including the original condition bar.
    strategy["time_stop_bars"] = serde_json::json!(2);
    let mut config = config;
    config
        .files
        .insert("strategy.json".to_owned(), strategy.to_string());
    let config_hash = config.config_hash.clone().expect("hash");
    let config_hash_text = config_hash.to_string();
    let data_version_text = fixture.data_version.to_string();
    fixture.data.add_config(&profile(), config.clone());
    let dataset = crate::support::csv();
    let workspace = quantrule_backtest_service::backtest::Workspace::create(&config, &dataset)
        .expect("the config workspace");
    let scratch = Scratch::new("parity");
    let model = scratch.0.join("model");
    std::fs::create_dir_all(&model).expect("the model directory");
    for artifact in &fixture.manifest.artifacts {
        let bytes = fixture
            .objects
            .get(&format!("model/bundle/{}", artifact.name))
            .await
            .expect("the model artifact");
        std::fs::write(model.join(&artifact.name), bytes).expect("the model artifact");
    }
    let coupled_out = scratch.0.join("coupled");
    let coupled = AppService::run_backtest_from_model(&BacktestFromModelRequest {
        config: &workspace.run_config(),
        strategy: &workspace.strategy(),
        model: &model,
        out: Some(&coupled_out),
        config_hash: Some(&config_hash_text),
        data_version_digest: Some(&data_version_text),
        model_reference: None,
    })
    .expect("the coupled fold");
    let decisions = std::fs::read(coupled.root.join("strategy/decisions.ndjson"))
        .expect("the coupled decisions");
    let records: Vec<serde_json::Value> = String::from_utf8_lossy(&decisions)
        .lines()
        .map(|line| serde_json::from_str(line).expect("a coupled decision"))
        .collect();
    assert!(
        records.iter().any(|record| {
            record["decision"] == "exit"
                && record["condition_bar_index"]
                    .as_u64()
                    .is_some_and(|condition| {
                        record["bar_index"]
                            .as_u64()
                            .is_some_and(|execution| condition < execution)
                    })
        }),
        "the coupled fold did not latch an early exit"
    );
    let (evidence, upstream) = strategy_stage(&fixture, decisions).await;
    let record = portfolio_record(&upstream, "cfg_parity", &config_hash).await;
    let stage = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("the portfolio stage");

    let read = |output: &quantrule_backtest_service::stage::StageOutput, name: &str| {
        output
            .files
            .iter()
            .find(|file| file.name == name)
            .map(|file| file.data().expect("stage file"))
            .expect(name)
    };
    let coupled_fills =
        std::fs::read(coupled.root.join("execution/fills.csv")).expect("coupled fills");
    let stage_fills = read(&stage, "execution/fills.csv");
    assert!(
        String::from_utf8_lossy(&stage_fills).lines().count() > 1,
        "the comparison exercised no fill"
    );
    assert_eq!(
        coupled_fills, stage_fills,
        "the stage and coupled execution fills differ"
    );
    let coupled_metrics =
        std::fs::read(coupled.root.join("portfolio/metrics.json")).expect("coupled metrics");
    let stage_metrics = read(&stage, "portfolio/metrics.json");
    assert_eq!(
        coupled_metrics, stage_metrics,
        "the stage and coupled portfolio metrics differ"
    );
}

#[tokio::test]
async fn the_portfolio_stage_applies_the_per_trade_risk_cap() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "long", false)).await;
    let config = with_portfolio(
        config_bundle(&fixture, "cfg_risk", b"risk", true, false),
        |portfolio| {
            portfolio["sizing"] = serde_json::json!({
                "mode":"fixed_notional","notional":10_000.0,"quantity_step":0.0001
            });
            portfolio["per_trade_risk"] = serde_json::json!(0.01);
            portfolio["commission"] = serde_json::json!({
                "rate":0.0,"base":"equity","per":"operation"
            });
        },
    );
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_risk", &config_hash).await;
    let output = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("portfolio stage");
    let rows = fills(&output);
    let quantity: f64 = rows[0][2].parse().expect("fill quantity");
    // The entry's stop is 4 x ATR(1.0); a 1% risk budget caps it near 25 units.
    assert!(
        quantity <= 25.0 + 1e-9,
        "the per-trade risk cap did not apply: {quantity}"
    );
}

#[tokio::test]
async fn the_portfolio_stage_waits_for_the_minimum_holding() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions_with_exits(&fixture, &[1])).await;
    let config = with_portfolio(
        config_bundle(&fixture, "cfg_hold", b"hold", true, false),
        |portfolio| {
            portfolio["commission"] =
                serde_json::json!({"rate":0.0,"base":"equity","per":"operation"});
            portfolio["min_holding_bars"] = serde_json::json!(3);
        },
    );
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_hold", &config_hash).await;
    let output = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("portfolio stage");

    // The bar-1 exit is inside the three-bar window and is latched; it fills
    // at the first eligible bar-5 open.
    let trades = output
        .files
        .iter()
        .find(|file| file.name == "portfolio/trades.csv")
        .expect("trades.csv");
    let trades = String::from_utf8(trades.data().expect("stage file")).expect("stage file UTF-8");
    assert_eq!(trades.lines().count(), 2, "one trade expected: {trades}");
    let row: Vec<&str> = trades
        .lines()
        .nth(1)
        .expect("trade row")
        .split(',')
        .collect();
    assert_eq!(row[3], "1", "entry bar");
    assert_eq!(row[6], "5", "exit bar");
}

#[tokio::test]
async fn a_full_notional_entry_reserves_its_costs_and_does_not_exhaust() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "long", false)).await;
    let config = config_bundle(&fixture, "cfg_all_in", b"all-in", true, false);
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_all_in", &config_hash).await;
    let output = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("a full-notional entry must not exhaust the account");

    let rows = fills(&output);
    let price: f64 = rows[0][4].parse().expect("fill price");
    let quantity: f64 = rows[0][2].parse().expect("fill quantity");
    let notional = price * quantity;
    assert!(
        notional < 10_000.0,
        "the entry reserved no room for its costs: {notional}"
    );
    let equity = output
        .files
        .iter()
        .find(|file| file.name == "portfolio/equity.csv")
        .expect("equity.csv");
    let equity = String::from_utf8(equity.data().expect("stage file")).expect("stage file UTF-8");
    let row: Vec<&str> = equity
        .lines()
        .nth(1)
        .expect("equity row")
        .split(',')
        .collect();
    let cash: f64 = row[1].parse().expect("cash");
    assert!(cash >= 0.0, "cash went negative: {cash}");
}

#[tokio::test]
async fn a_price_stop_is_rejected_under_the_per_trade_risk_cap() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions_with_price_stop(&fixture)).await;
    let config = with_portfolio(
        config_bundle(&fixture, "cfg_price_risk", b"price-risk", true, false),
        |portfolio| {
            portfolio["per_trade_risk"] = serde_json::json!(0.01);
            portfolio["commission"] = serde_json::json!({
                "rate":0.0,"base":"equity","per":"operation"
            });
        },
    );
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_price_risk", &config_hash).await;
    let output = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("portfolio stage");

    let rejections = output
        .files
        .iter()
        .find(|file| file.name == "execution/rejections.csv")
        .expect("rejections.csv");
    let text = String::from_utf8(rejections.data().expect("stage file")).expect("stage file UTF-8");
    assert!(
        text.contains("unbounded_price_stop"),
        "the price stop was not rejected: {text}"
    );
    let fills = output
        .files
        .iter()
        .find(|file| file.name == "execution/fills.csv")
        .expect("fills.csv");
    assert_eq!(
        String::from_utf8_lossy(&fills.data().expect("stage file"))
            .lines()
            .count(),
        1,
        "a rejected price stop opened a position"
    );
}

#[tokio::test]
async fn a_below_one_step_sizing_rejection_keeps_its_code() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "long", false)).await;
    let config = with_portfolio(
        config_bundle(&fixture, "cfg_step", b"step", true, false),
        |portfolio| {
            portfolio["sizing"] =
                serde_json::json!({"mode":"fixed_notional","notional":0.001,"quantity_step":1.0});
        },
    );
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_step", &config_hash).await;
    let output = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("portfolio stage");
    let rejections = output
        .files
        .iter()
        .find(|file| file.name == "execution/rejections.csv")
        .expect("rejections.csv");
    let rejections =
        String::from_utf8(rejections.data().expect("stage file")).expect("stage file UTF-8");
    assert!(
        rejections.contains("below_one_step"),
        "the typed sizing reason is missing: {rejections}"
    );
}

#[tokio::test]
async fn a_config_without_a_strategy_file_still_runs_the_portfolio_stage() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "long", false)).await;
    let config = config_bundle(&fixture, "cfg_no_strategy", b"no-strategy", false, false);
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_no_strategy", &config_hash).await;
    let output = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("portfolio stage without a strategy file");
    assert!(
        output
            .files
            .iter()
            .any(|file| file.name == "portfolio/metrics.json")
    );
}

#[tokio::test]
async fn a_drawdown_halt_publishes_a_risk_event() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "short", false)).await;
    let config = config_bundle(&fixture, "cfg_halt", b"halt", true, true);
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_halt", &config_hash).await;
    let output = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect("portfolio stage");

    let metrics = output
        .files
        .iter()
        .find(|file| file.name == "portfolio/metrics.json")
        .expect("metrics");
    let metrics: serde_json::Value =
        serde_json::from_slice(&metrics.data().expect("stage file")).expect("metrics JSON");
    assert_eq!(metrics["halted"], true);
    assert!(metrics["max_drawdown"].as_f64().unwrap_or(0.0) >= 0.0005);

    let risk = output
        .files
        .iter()
        .find(|file| file.name == "portfolio/risk_events.csv")
        .expect("risk events");
    let risk = String::from_utf8(risk.data().expect("stage file")).expect("stage file UTF-8");
    assert_eq!(
        risk.lines().count(),
        2,
        "one risk event row expected: {risk}"
    );
}

#[tokio::test]
async fn a_model_version_mismatch_fails_the_portfolio_stage() {
    let fixture = fixture().await;
    let (evidence, upstream) = strategy_stage(&fixture, decisions(&fixture, "long", false)).await;
    let config = config_bundle(&fixture, "cfg_portfolio", b"portfolio", true, false);
    let config_hash = config.config_hash.clone().expect("hash");
    fixture.data.add_config(&profile(), config);
    let mut record = portfolio_record(&upstream, "cfg_portfolio", &config_hash).await;
    record.provenance.model_version = "M9.9".to_owned();
    let error = executor(evidence, &fixture)
        .execute(&record)
        .await
        .expect_err("model mismatch");
    assert!(error.to_string().contains("model version"), "{error}");
}

#[tokio::test]
async fn a_missing_or_corrupt_decisions_blob_fails_the_portfolio_stage() {
    let missing_fixture = fixture().await;
    let (evidence, upstream) =
        strategy_stage(&missing_fixture, decisions(&missing_fixture, "long", false)).await;
    let config = config_bundle(&missing_fixture, "cfg_portfolio", b"portfolio", true, false);
    let config_hash = config.config_hash.clone().expect("hash");
    missing_fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_portfolio", &config_hash).await;
    let decisions_file = upstream
        .artifact
        .as_ref()
        .expect("artifact")
        .files
        .iter()
        .find(|file| file.name == "decisions.ndjson")
        .expect("decisions");
    missing_fixture
        .objects
        .delete(&StageManifest::blob_key(&decisions_file.sha256))
        .await
        .expect("delete");
    let error = executor(evidence, &missing_fixture)
        .execute(&record)
        .await
        .expect_err("missing blob");
    assert!(error.to_string().contains("missing"), "{error}");

    let corrupt_fixture = fixture().await;
    let (evidence, upstream) =
        strategy_stage(&corrupt_fixture, decisions(&corrupt_fixture, "long", false)).await;
    let config = config_bundle(&corrupt_fixture, "cfg_portfolio", b"portfolio", true, false);
    let config_hash = config.config_hash.clone().expect("hash");
    corrupt_fixture.data.add_config(&profile(), config);
    let record = portfolio_record(&upstream, "cfg_portfolio", &config_hash).await;
    let decisions_file = upstream
        .artifact
        .as_ref()
        .expect("artifact")
        .files
        .iter()
        .find(|file| file.name == "decisions.ndjson")
        .expect("decisions");
    corrupt_fixture
        .objects
        .put(
            &StageManifest::blob_key(&decisions_file.sha256),
            b"corrupt".to_vec(),
        )
        .await
        .expect("overwrite");
    let error = executor(evidence, &corrupt_fixture)
        .execute(&record)
        .await
        .expect_err("corrupt blob");
    assert!(
        error.to_string().contains("does not match its manifest"),
        "{error}"
    );
}
