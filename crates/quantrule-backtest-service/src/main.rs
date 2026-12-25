//! The backtest worker binary.
//!
//! It consumes the generated `runs.backtest.<generation>` queue
//! (`run.requested` and `run.cancelled`), loads the
//! dataset and config from `qr-data`, obtains the model bundle from `qr-model`,
//! runs strategy, execution, and portfolio from that bundle, writes the
//! artifacts to CAS, records the computed digest through `qr-evidence`, and
//! publishes `run.computed` or `run.failed`. Evidence finalizes the run. A
//! retryable failure holds the delivery, waits, and retries in place. It serves
//! no HTTP and owns no database schema.
//!
//! The same process also consumes the generated `stages.worker.<generation>`
//! queue (`stage.requested` and `stage.cancelled`) through the diagnostic stage
//! worker. The run consumer is registered first, so a stage cannot delay an
//! evidence run. The model, strategy, and portfolio executors are wired here; a
//! stage never writes a run row, a canonical digest, or an evidence record.
//!
//! The worker uses RabbitMQ for the control-plane queue and S3 for artifact
//! bytes.

#![forbid(unsafe_code)]

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::get;
use quantrule_api::{HealthReport, StageKind};
use quantrule_backtest_service::backtest::{ProcessOutcome, WorkerServices, process};
use quantrule_backtest_service::stage::{
    ModelStageExecutor, PortfolioStageExecutor, StageDispatch, StageProcessOutcome,
    StageWorkerServices, StrategyStageExecutor, process_stage,
};
use quantrule_runtime::adapters::{Message, MessageHandler, ObjectStore, Queue, QueueError};
use quantrule_runtime::backends::{ControlQueue, Objects};
use quantrule_runtime::client::{
    DataClient, EvidenceClient, HttpServiceClient, ModelClient, Service, StageClient,
};
use quantrule_runtime::metrics::{self, Metrics};
use quantrule_runtime::queue::{
    self, QueueKind, ROUTING_CANCELLED, ROUTING_REQUESTED, ROUTING_STAGE_CANCELLED,
    ROUTING_STAGE_REQUESTED,
};
use quantrule_runtime::{
    Config, Drain, HealthRegistry, RuntimeError, Shutdown, client_config_error, logging, reconnect,
    watch_signal,
};

#[tokio::main]
async fn main() -> Result<(), RuntimeError> {
    let config = Config::from_env()?;
    logging::init("backtest", config.image_digest.as_ref())?;
    if let Err(error) = quantrule_runtime::temp::sweep_stale_directories(
        &std::env::temp_dir(),
        "quantrule-stage-model-",
        // A stage compute is bounded by the 900-second model deadline; one hour
        // is safely older than any live attempt.
        Duration::from_secs(3_600),
        SystemTime::now(),
    ) {
        tracing::warn!(%error, "the stale stage staging sweep failed");
    }
    if let Err(error) = sweep_stale_worker_workspaces(&std::env::temp_dir(), SystemTime::now()) {
        tracing::warn!(%error, "the stale worker workspace sweep failed");
    }

    // The worker serves no public HTTP API. The internal listener carries
    // `/metrics`, `/health` and `/ready`, and it is disabled unless
    // QR_METRICS_BIND is set.
    let (trigger, mut shutdown) = Shutdown::channel();
    let metrics = Metrics::new(
        "backtest",
        env!("CARGO_PKG_VERSION"),
        config.image_digest.as_ref().map(ToString::to_string),
    );
    let drain = Drain::new(
        shutdown.clone(),
        Some(metrics.clone()),
        config.drain_timeout_http,
    );
    std::mem::drop(drain.spawn_watch());
    metrics.set_workers(u64::from(config.backtest_concurrency));

    let objects_backend = Objects::open(&config).await?;
    let objects: Arc<dyn ObjectStore> = Arc::new(objects_backend.clone());
    let queue = Arc::new(ControlQueue::open(&config).await?);
    let names = queue.names().clone();

    let data_http = HttpServiceClient::from_env(Service::Data)
        .map_err(client_config_error)?
        .with_retry(metrics.clone(), shutdown.clone());
    let model_http = HttpServiceClient::from_env(Service::Model)
        .map_err(client_config_error)?
        .with_retry(metrics.clone(), shutdown.clone());
    let evidence_http = HttpServiceClient::from_env(Service::Evidence)
        .map_err(client_config_error)?
        .with_retry(metrics.clone(), shutdown.clone());

    let mut health = HealthRegistry::named("backtest")
        .with_metrics(metrics.clone())
        .with_shutdown(shutdown.clone());
    health.register("object-store", {
        let backend = objects_backend;
        move || {
            let backend = backend.clone();
            async move { backend.check().await.map_err(|error| error.to_string()) }
        }
    });
    health.register("queue", {
        let queue = Arc::clone(&queue);
        move || {
            let queue = Arc::clone(&queue);
            async move { queue.check().await.map_err(|error| error.to_string()) }
        }
    });
    register_health(
        &mut health,
        data_http.clone(),
        model_http.clone(),
        evidence_http.clone(),
    );
    let internal = metrics::router(metrics.clone()).merge(
        axum::Router::new()
            .route("/health", get(internal_health))
            .route("/ready", get(internal_ready))
            .with_state(InternalHealth {
                health: health.clone(),
                digest: config.image_digest.clone(),
            }),
    );
    metrics::start_router(&config, internal).await?;

    let data: Arc<dyn DataClient> = Arc::new(data_http);
    let model: Arc<dyn ModelClient> = Arc::new(model_http);
    let evidence: Arc<dyn EvidenceClient> = Arc::new(evidence_http.clone());
    let stage_evidence: Arc<dyn StageClient> = Arc::new(evidence_http);
    let publish: Arc<dyn Queue> = queue.clone();
    let stage_publish: Arc<dyn Queue> = queue.clone();
    let stage_objects: Arc<dyn ObjectStore> = Arc::clone(&objects);
    let stage_model: Arc<dyn ModelClient> = Arc::clone(&model);
    let stage_data: Arc<dyn DataClient> = Arc::clone(&data);
    let stage_strategy_evidence: Arc<dyn StageClient> = Arc::clone(&stage_evidence);
    let stage_portfolio_evidence: Arc<dyn StageClient> = Arc::clone(&stage_evidence);
    let stage_portfolio_data: Arc<dyn DataClient> = Arc::clone(&data);
    let stage_portfolio_objects: Arc<dyn ObjectStore> = Arc::clone(&stage_objects);
    let holder = worker_holder();
    tracing::info!(%holder, "backtest worker identity");
    let services = Arc::new(WorkerServices {
        evidence,
        data,
        model,
        stages: Arc::clone(&stage_evidence),
        objects,
        queue: publish,
        holder,
        image_digest: config.image_digest.clone(),
    });
    let stage_services = Arc::new(StageWorkerServices {
        evidence: stage_evidence,
        objects: Arc::clone(&stage_objects),
        queue: stage_publish,
        holder: worker_holder(),
        image_digest: config.image_digest.clone(),
    });
    let dispatch = Arc::new(
        StageDispatch::new()
            .with(
                StageKind::Model,
                Arc::new(ModelStageExecutor::new(
                    stage_model,
                    Arc::clone(&stage_objects),
                )),
            )
            .with(
                StageKind::Strategy,
                Arc::new(StrategyStageExecutor::new(
                    stage_strategy_evidence,
                    stage_data,
                    Arc::clone(&stage_objects),
                )),
            )
            .with(
                StageKind::Portfolio,
                Arc::new(PortfolioStageExecutor::new(
                    stage_portfolio_evidence,
                    stage_portfolio_data,
                    stage_portfolio_objects,
                )),
            ),
    );

    let run_queue = names.name(QueueKind::Backtest).to_owned();
    let stage_name = names.name(QueueKind::Stage).to_owned();
    let mut consumers = tokio::task::JoinSet::new();
    for _ in 0..config.backtest_concurrency {
        let queue = Arc::clone(&queue);
        let handler = make_run_handler(Arc::clone(&services), metrics.clone());
        let queue_name = run_queue.clone();
        let shutdown = shutdown.clone();
        let metrics = metrics.clone();
        consumers.spawn(async move {
            reconnect::consume(
                queue,
                queue_name,
                handler,
                shutdown,
                "backtest",
                "run",
                Some(metrics),
            )
            .await
        });
    }
    let stage_queue = Arc::clone(&queue);
    let stage_handler = make_stage_handler(
        Arc::clone(&stage_services),
        Arc::clone(&dispatch),
        metrics.clone(),
    );
    let shutdown_for_stage = shutdown.clone();
    let metrics_for_stage = metrics.clone();
    let stage_queue_name = stage_name.clone();
    consumers.spawn(async move {
        reconnect::consume(
            stage_queue,
            stage_queue_name,
            stage_handler,
            shutdown_for_stage,
            "backtest",
            "stage",
            Some(metrics_for_stage),
        )
        .await
    });
    let depth = watch_queue_depth(
        Arc::clone(&queue),
        run_queue.clone(),
        stage_name.clone(),
        metrics.clone(),
        shutdown.clone(),
    );

    tracing::info!(
        runs = config.backtest_concurrency,
        queue = %run_queue,
        stage_queue = %stage_name,
        "backtest worker consuming the generated run and stage queues"
    );
    std::mem::drop(watch_signal(trigger.clone()));
    let mut failure = None;
    tokio::select! {
        _ = shutdown.wait() => {}
        result = consumers.join_next() => {
            failure = match result {
                Some(Ok(Ok(()))) => None,
                Some(Ok(Err(error))) => Some(RuntimeError::Queue(error.to_string())),
                Some(Err(error)) => Some(RuntimeError::Queue(format!(
                    "a consumer task failed: {error}"
                ))),
                None => None,
            };
            trigger.trigger();
        }
    }

    // Stop claiming at the signal and let the in-flight run or stage finish up
    // to the worker deadline. At the deadline the tasks are dropped: the run
    // keeps its lease and is recovered by lease expiry, never marked failed.
    if quantrule_backtest_service::drain::drain_consumers(&mut consumers, config.drain_timeout_work)
        .await
        == quantrule_backtest_service::drain::DrainOutcome::DeadlineExceeded
    {
        tracing::warn!("drain.deadline_exceeded");
    }
    depth.abort();
    failure.map_or(Ok(()), Err)
}

/// What the internal `/health` and `/ready` routes need.
#[derive(Clone)]
struct InternalHealth {
    health: HealthRegistry,
    digest: Option<quantrule_api::Digest>,
}

async fn internal_health(State(state): State<InternalHealth>) -> Json<HealthReport> {
    Json(state.health.report(state.digest.clone()).await)
}

async fn internal_ready(State(state): State<InternalHealth>) -> (StatusCode, Json<HealthReport>) {
    let digest = state.digest.clone();
    let (ready, report) = state.health.readiness(digest).await;
    let status = if ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(report))
}

/// Register the request-time upstream probes.
///
/// The worker loads data, obtains a model bundle, and records the digest
/// through evidence; all three belong in the readiness registry with the object
/// store and the queue.
fn register_health(
    health: &mut HealthRegistry,
    data: HttpServiceClient,
    model: HttpServiceClient,
    evidence: HttpServiceClient,
) {
    quantrule_runtime::health::register_upstream(health, "data", data, Service::Data);
    quantrule_runtime::health::register_upstream(health, "model", model, Service::Model);
    quantrule_runtime::health::register_upstream(health, "evidence", evidence, Service::Evidence);
}

/// Poll the run and stage queue depths for the internal gauges.
fn watch_queue_depth(
    queue: Arc<ControlQueue>,
    run: String,
    stage: String,
    metrics: Metrics,
    shutdown: Shutdown,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            for (label, name) in [("run", &run), ("stage", &stage)] {
                match queue.depth(name).await {
                    Ok(depth) => metrics.set_queue_depth(label, depth),
                    Err(error) => {
                        tracing::debug!(%error, queue = %name, "the queue depth is unavailable")
                    }
                }
            }
            let mut drain = shutdown.clone();
            tokio::select! {
                biased;
                () = drain.wait() => return,
                () = tokio::time::sleep(std::time::Duration::from_secs(10)) => {}
            }
        }
    })
}

fn make_run_handler(services: Arc<WorkerServices>, metrics: Metrics) -> MessageHandler {
    Arc::new(move |message: Message| {
        let services = Arc::clone(&services);
        let metrics = metrics.clone();
        Box::pin(async move {
            let Some(run_id) = queue::decode_for(&message.routing_key, &message.payload)
                .ok()
                .and_then(|envelope| envelope.field_str("run_id").map(str::to_owned))
            else {
                tracing::error!(
                    routing_key = %message.routing_key,
                    "a control message is not a valid queue envelope with a run_id; acknowledging"
                );
                return Ok(());
            };
            if message.routing_key == ROUTING_CANCELLED {
                // Evidence already wrote the flag. The message is an
                // observation; the worker checks the flag at its own boundaries.
                tracing::info!(run_id = %run_id, "cancellation observed");
                return Ok(());
            }
            if message.routing_key != ROUTING_REQUESTED {
                tracing::warn!(
                    routing_key = %message.routing_key,
                    "the backtest queue received an unexpected key; acknowledging"
                );
                return Ok(());
            }
            let mut continuation = None;
            loop {
                match process(run_id.clone(), continuation, &services).await {
                    Ok(ProcessOutcome::Retry { delay, term }) => {
                        metrics.record_run("retry");
                        tracing::warn!(run_id = %run_id, ?delay, term, "retrying the run");
                        tokio::time::sleep(delay).await;
                        continuation = Some(term);
                    }
                    Ok(outcome) => {
                        metrics.record_run(run_outcome(outcome));
                        tracing::info!(run_id = %run_id, outcome = ?outcome, "run processed");
                        return Ok(());
                    }
                    Err(error) => {
                        tracing::error!(run_id = %run_id, error = %error, "run processing failed");
                        return Err(QueueError(error.to_string()));
                    }
                }
            }
        })
    })
}

fn make_stage_handler(
    services: Arc<StageWorkerServices>,
    dispatch: Arc<StageDispatch>,
    metrics: Metrics,
) -> MessageHandler {
    Arc::new(move |message: Message| {
        let services = Arc::clone(&services);
        let dispatch = Arc::clone(&dispatch);
        let metrics = metrics.clone();
        Box::pin(async move {
            let Some(stage_run_id) = queue::decode_for(&message.routing_key, &message.payload)
                .ok()
                .and_then(|envelope| envelope.field_str("stage_run_id").map(str::to_owned))
            else {
                tracing::error!(
                    routing_key = %message.routing_key,
                    "a stage control message is not a valid queue envelope with a stage_run_id; acknowledging"
                );
                return Ok(());
            };
            if message.routing_key == ROUTING_STAGE_CANCELLED {
                // Evidence already wrote the flag. The message is an
                // observation; the worker checks the row at its boundaries.
                tracing::info!(stage_run_id = %stage_run_id, "stage cancellation observed");
                return Ok(());
            }
            if message.routing_key != ROUTING_STAGE_REQUESTED {
                tracing::warn!(
                    routing_key = %message.routing_key,
                    "the stage queue received an unexpected key; acknowledging"
                );
                return Ok(());
            }
            let mut redelivered = message.redelivered;
            let mut continuation = None;
            loop {
                match process_stage(
                    stage_run_id.clone(),
                    continuation,
                    redelivered,
                    &services,
                    &dispatch,
                )
                .await
                {
                    Ok(StageProcessOutcome::Retry { delay, term }) => {
                        metrics.record_stage("retry");
                        tracing::warn!(stage_run_id = %stage_run_id, ?delay, "retrying the stage");
                        tokio::time::sleep(delay).await;
                        redelivered = true;
                        continuation = Some(term);
                    }
                    Ok(outcome) => {
                        metrics.record_stage(stage_outcome(outcome));
                        tracing::info!(stage_run_id = %stage_run_id, outcome = ?outcome, "stage processed");
                        return Ok(());
                    }
                    Err(error) => {
                        tracing::error!(stage_run_id = %stage_run_id, error = %error, "stage processing failed");
                        return Err(QueueError(error.to_string()));
                    }
                }
            }
        })
    })
}

fn run_outcome(outcome: ProcessOutcome) -> &'static str {
    match outcome {
        ProcessOutcome::Computed => "computed",
        ProcessOutcome::Failed => "failed",
        ProcessOutcome::Retry { .. } => "retry",
        ProcessOutcome::Exhausted => "exhausted",
        ProcessOutcome::Skipped => "skipped",
    }
}

fn stage_outcome(outcome: StageProcessOutcome) -> &'static str {
    match outcome {
        StageProcessOutcome::Computed => "computed",
        StageProcessOutcome::Failed => "failed",
        StageProcessOutcome::Retry { .. } => "retry",
        StageProcessOutcome::Exhausted => "exhausted",
        StageProcessOutcome::Skipped => "skipped",
    }
}

/// The prefix of a worker's private temporary workspace.
const WORKER_WORKSPACE_PREFIX: &str = "quantrule-worker-";

/// The age after which an abandoned worker workspace is swept at startup.
///
/// A live worker attempt is bounded by the 900-second model deadline; one hour
/// is safely older than any live workspace. A SIGKILL leaves the directory
/// behind, and the next worker start reclaims it.
const WORKER_WORKSPACE_STALE_AGE: Duration = Duration::from_secs(3_600);

/// Reclaim stale `quantrule-worker-*` directories left by a killed worker.
fn sweep_stale_worker_workspaces(
    root: &std::path::Path,
    now: SystemTime,
) -> std::io::Result<usize> {
    quantrule_runtime::temp::sweep_stale_directories(
        root,
        WORKER_WORKSPACE_PREFIX,
        WORKER_WORKSPACE_STALE_AGE,
        now,
    )
}

/// The worker identity recorded in a run lease.
///
/// `QR_WORKER_ID` names the process explicitly. The fallback keeps the field
/// populated for a single-host stack; the term, not the holder, is the fence.
fn worker_holder() -> String {
    std::env::var("QR_WORKER_ID")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| format!("backtest-{}", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_startup_sweep_removes_stale_worker_workspaces_and_keeps_live_ones() {
        let root = quantrule_runtime::temp::private_directory(
            &std::env::temp_dir(),
            "qr-backtest-sweep-test",
        )
        .expect("the test root");
        let old = root.join("quantrule-worker-old");
        let live = root.join("quantrule-worker-live");
        std::fs::create_dir_all(&old).expect("the old workspace");
        std::fs::create_dir_all(&live).expect("the live workspace");
        let now = SystemTime::now();
        let old_file = std::fs::File::open(&old).expect("the old workspace opens");
        old_file
            .set_modified(now - Duration::from_secs(7_200))
            .expect("the old workspace mtime");
        let live_file = std::fs::File::open(&live).expect("the live workspace opens");
        live_file
            .set_modified(now)
            .expect("the live workspace mtime");
        let removed = sweep_stale_worker_workspaces(&root, now).expect("the startup sweep");
        assert_eq!(removed, 1);
        assert!(!old.exists(), "a stale worker workspace was not removed");
        assert!(live.exists(), "a live worker workspace was removed");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn a_down_worker_dependency_makes_ready_return_503() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
        let address = listener.local_addr().expect("address");
        drop(listener);
        let base = format!("http://{address}");
        let client = |service: Service| HttpServiceClient::new(service, &base).expect("client");

        let mut health = HealthRegistry::named("backtest");
        register_health(
            &mut health,
            client(Service::Data),
            client(Service::Model),
            client(Service::Evidence),
        );
        let (status, Json(report)) = internal_ready(State(InternalHealth {
            health,
            digest: None,
        }))
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(report.state, quantrule_api::ServiceState::Down);
        assert_eq!(
            report
                .services
                .iter()
                .map(|service| service.name.as_str())
                .collect::<Vec<_>>(),
            ["data", "model", "evidence"]
        );
    }
}
