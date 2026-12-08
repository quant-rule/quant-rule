//! Execute one claimed run and record its artifacts.
//!
//! The run row is the sequence: claim through evidence, read the config and
//! dataset through data, ask model for a bundle, run the staged strategy,
//! execution, and portfolio use case, write the artifact set to CAS, and record
//! the digest through evidence. The model is never recomputed and no candle,
//! reading, or artifact payload crosses the internal surface.
//!
//! A retryable failure holds the delivery and retries in place, so the broker's
//! redelivery flag is the only way a running run is reclaimed. The worker never
//! renders a label or accepts a client path.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use quantrule_api::{
    ArtifactRef, Digest, ProfileId, RunState, StageName, StageProgress, StageStatus,
};
use quantrule_app::config::RunConfig;
use quantrule_app::service::AppService;
use quantrule_app::stages::backtest_from_model::BacktestFromModelRequest;
use quantrule_service_api::{RunClaimOutcome, RunManifest};

use crate::backtest::Workspace;
use crate::backtest::model_input::{
    ModelRead, load_model_artifacts, load_promoted_model, verify_manifest,
};
use crate::backtest::resolve::{ReferenceRead, resolve_v5_references};
use crate::backtest::retry::{self, RetryDecision};
use quantrule_runtime::adapters::{ObjectStore, Queue};
use quantrule_runtime::client::{
    ClientError, DataClient, EvidenceClient, ModelClient, StageClient,
};
use quantrule_runtime::queue::{ROUTING_COMPUTED, ROUTING_DEAD, ROUTING_FAILED};

/// A worker failure with a human-readable message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerError(pub String);

impl std::fmt::Display for WorkerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for WorkerError {}

/// What one delivery did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessOutcome {
    /// The run's artifacts and canonical digest were recorded; evidence still
    /// has to verify and finalize it.
    Computed,
    /// The run failed terminally on this attempt.
    Failed,
    /// A retryable failure; hold the delivery for the delay and try again.
    Retry {
        /// How long to wait before the next attempt.
        delay: Duration,
        /// The term the same holder continues on the next attempt.
        term: u64,
    },
    /// The retry budget is spent; the run is failed and dead-lettered.
    Exhausted,
    /// There was nothing to do: missing, running, computed, or terminal.
    Skipped,
}

/// The stores a worker needs.
pub struct WorkerServices {
    /// The evidence lifecycle.
    pub evidence: Arc<dyn EvidenceClient>,
    /// The data service's internal reads.
    pub data: Arc<dyn DataClient>,
    /// The model service's bundle reference.
    pub model: Arc<dyn ModelClient>,
    /// The evidence stage lookup, for a promoted run.
    pub stages: Arc<dyn StageClient>,
    /// The object store.
    pub objects: Arc<dyn ObjectStore>,
    /// The control-plane queue.
    pub queue: Arc<dyn Queue>,
    /// The worker identity recorded in the run lease.
    pub holder: String,
    /// The worker build's image digest, when the process has one.
    pub image_digest: Option<Digest>,
}

/// Process one `run.requested` run id.
///
/// `continuation` is the term of this worker's own previous attempt when the
/// handler is retrying. The lease, not the broker's redelivery flag, decides a
/// claim: a live lease is never stolen, and an expired one is reclaimable.
///
/// # Errors
///
/// Returns [`WorkerError`] when a store or the object store is unavailable. A
/// stage failure is recorded or retried and returned as an outcome, not an
/// error, so the consumer can acknowledge it.
pub async fn process(
    run_id: String,
    continuation: Option<u64>,
    services: &WorkerServices,
) -> Result<ProcessOutcome, WorkerError> {
    let record = match services
        .evidence
        .claim(run_id.clone(), services.holder.clone(), continuation)
        .await
        .map_err(|error| WorkerError(error.to_string()))?
    {
        RunClaimOutcome::Claimed(record) => record,
        RunClaimOutcome::Terminal(_) | RunClaimOutcome::Missing => {
            return Ok(ProcessOutcome::Skipped);
        }
        RunClaimOutcome::Running(record) => {
            // A delivery after the worker wrote its artifacts must not execute
            // again. The recorded digest is what tells the two `running` states
            // apart; publishing again closes a lost publish.
            if record.digest.is_some() && !record.artifacts.is_empty() {
                publish(&services.queue, ROUTING_COMPUTED, &run_id).await?;
            }
            return Ok(ProcessOutcome::Skipped);
        }
        RunClaimOutcome::Exhausted(record) => {
            return exhaust(
                services,
                &run_id,
                record.lease_term,
                "the retry budget was exhausted",
                record.attempts,
                StageName::Backtest,
            )
            .await;
        }
    };
    if let Some(expected) = services.image_digest.as_ref()
        && record.image_digest != *expected
    {
        // The claim is already taken; do not execute a different build and do
        // not heartbeat the lease. The outbox re-arms the run after the lease
        // expires, so a worker with the recorded image can take it.
        tracing::warn!(
            %run_id,
            expected = %expected,
            recorded = %record.image_digest,
            "the worker image does not match the run; leaving it for a matching worker"
        );
        return Ok(ProcessOutcome::Skipped);
    }
    let attempts = record.attempts;
    let term = record.lease_term;
    let lease = LeaseHeartbeat::start(
        Arc::clone(&services.evidence),
        &run_id,
        &services.holder,
        term,
    );
    if stopped(&lease, services, &run_id).await? {
        return Ok(ProcessOutcome::Skipped);
    }

    let profile = ProfileId::parse(&record.owner)
        .map_err(|error| WorkerError(format!("the run owner is invalid: {error}")))?;
    let config = match services
        .data
        .config_bundle(profile.clone(), record.config_id.clone())
        .await
    {
        Ok(Some(config)) => config,
        Ok(None) => {
            return fail(
                services,
                &run_id,
                term,
                "the config is unknown",
                StageName::Data,
            )
            .await;
        }
        Err(error) => {
            return client_failure(services, &run_id, term, &error, attempts, StageName::Data)
                .await;
        }
    };
    if !config.valid {
        return fail(
            services,
            &run_id,
            term,
            config.message.as_deref().unwrap_or("the config is invalid"),
            StageName::Data,
        )
        .await;
    }
    let computed =
        match quantrule_app::config::fingerprint_bundle(&config.files, &config.references) {
            Ok(computed) => computed,
            Err(message) => {
                return fail(
                    services,
                    &run_id,
                    term,
                    &format!("the config bundle cannot be identified: {message}"),
                    StageName::Data,
                )
                .await;
            }
        };
    if config.config_hash.as_ref() != Some(&computed) {
        return fail(
            services,
            &run_id,
            term,
            "the config bundle bytes do not match the recorded hash",
            StageName::Data,
        )
        .await;
    }
    if config.config_hash.as_ref() != Some(&record.config_hash) {
        return fail(
            services,
            &run_id,
            term,
            "the config hash changed after submission",
            StageName::Data,
        )
        .await;
    }
    let expected_model_input = match config.model_input_hash() {
        Ok(hash) => hash,
        Err(message) => return fail(services, &run_id, term, &message, StageName::Data).await,
    };
    let dataset = match services
        .data
        .dataset_object(profile.clone(), record.data_version.to_string())
        .await
    {
        Ok(Some(dataset)) => dataset,
        Ok(None) => {
            return fail(
                services,
                &run_id,
                term,
                "the dataset is unknown",
                StageName::Data,
            )
            .await;
        }
        Err(error) => {
            return client_failure(services, &run_id, term, &error, attempts, StageName::Data)
                .await;
        }
    };
    let bytes = match services.objects.get(&dataset.object_key).await {
        Ok(bytes) => bytes,
        Err(error) => {
            return retry_or_exhaust(
                services,
                &run_id,
                term,
                &error.to_string(),
                attempts,
                StageName::Data,
            )
            .await;
        }
    };
    if Digest::sha256(&bytes) != record.data_version {
        return fail(
            services,
            &run_id,
            term,
            "the dataset bytes do not match",
            StageName::Data,
        )
        .await;
    }

    let workspace_config = config.clone();
    let workspace =
        match tokio::task::spawn_blocking(move || Workspace::create(&workspace_config, &bytes))
            .await
        {
            Ok(Ok(workspace)) => workspace,
            Ok(Err(error)) => {
                return retry_or_exhaust(
                    services,
                    &run_id,
                    term,
                    &error.to_string(),
                    attempts,
                    StageName::Backtest,
                )
                .await;
            }
            Err(error) => {
                return retry_or_exhaust(
                    services,
                    &run_id,
                    term,
                    &error.to_string(),
                    attempts,
                    StageName::Backtest,
                )
                .await;
            }
        };
    // The row is authoritative; a cancel before the model call writes nothing.
    if stopped(&lease, services, &run_id).await? {
        return Ok(ProcessOutcome::Skipped);
    }
    let material = if let Some(artifact_id) = record.model_artifact_id.as_ref() {
        match load_promoted_model(
            profile.clone(),
            artifact_id.clone(),
            &record,
            services,
            &workspace,
            &expected_model_input,
        )
        .await
        {
            Ok(material) => material,
            Err(ModelRead::Store(message)) => {
                return retry_or_exhaust(
                    services,
                    &run_id,
                    term,
                    &message,
                    attempts,
                    StageName::Model,
                )
                .await;
            }
            Err(ModelRead::Mismatch(message)) => {
                return fail(services, &run_id, term, &message, StageName::Model).await;
            }
        }
    } else {
        let manifest = match services
            .model
            .bundle(
                profile.clone(),
                record.data_version.clone(),
                record.config_id.clone(),
            )
            .await
        {
            Ok(manifest) => manifest,
            Err(error) => {
                return client_failure(services, &run_id, term, &error, attempts, StageName::Model)
                    .await;
            }
        };
        if let Err(message) = verify_manifest(&manifest, &record) {
            return fail(services, &run_id, term, &message, StageName::Model).await;
        }
        match load_model_artifacts(
            &services.objects,
            &manifest,
            &workspace,
            &expected_model_input,
        )
        .await
        {
            Ok(material) => material,
            Err(ModelRead::Store(message)) => {
                return retry_or_exhaust(
                    services,
                    &run_id,
                    term,
                    &message,
                    attempts,
                    StageName::Model,
                )
                .await;
            }
            Err(ModelRead::Mismatch(message)) => {
                return fail(services, &run_id, term, &message, StageName::Model).await;
            }
        }
    };
    let model_provenance = material.provenance;
    let model_artifacts = material.artifacts;

    let v5_references = match resolve_v5_references(
        &profile,
        &record,
        &config,
        &model_provenance,
        &model_artifacts,
        services.data.as_ref(),
    )
    .await
    {
        Ok(references) => references,
        Err(ReferenceRead::Store(message)) => {
            return retry_or_exhaust(services, &run_id, term, &message, attempts, StageName::Data)
                .await;
        }
        Err(ReferenceRead::Mismatch(message)) => {
            return fail(services, &run_id, term, &message, StageName::Data).await;
        }
    };

    // A cancel before the backtest must leave the materialized workspace unread.
    if stopped(&lease, services, &run_id).await? {
        return Ok(ProcessOutcome::Skipped);
    }
    let run_path = workspace.run_config();
    let model_path = workspace.model();
    let out = workspace.out();
    let outcome = if let Some(references) = v5_references {
        let mut resolved = match RunConfig::load_with(&run_path, &references) {
            Ok(config) => config,
            Err(error) => {
                return fail(services, &run_id, term, &error.to_string(), StageName::Data).await;
            }
        };
        // The materialized data.json points at candles.csv, so its fingerprint
        // is not the catalog identity the run row recorded. Preserve the
        // catalog hash through every artifact and fail on a mismatch.
        resolved.config_hash = record.config_hash.to_string();
        let Some(strategy) = resolved.strategy.clone() else {
            return fail(
                services,
                &run_id,
                term,
                "the v5 run has no strategy",
                StageName::Data,
            )
            .await;
        };
        let strategy_id = resolved
            .v5
            .as_ref()
            .map(|v5| v5.references.strategy_pack.hash.to_string())
            .unwrap_or_else(|| "strategy".to_owned());
        let data_version_digest = record.data_version.to_string();
        tokio::task::spawn_blocking(move || {
            AppService::run_backtest_from_model_resolved(
                &resolved,
                &strategy,
                &strategy_id,
                &model_path,
                Some(&out),
                Some(&data_version_digest),
                Some(model_provenance.as_slice()),
            )
        })
        .await
    } else {
        let strategy_path = workspace.strategy();
        let config_hash = record.config_hash.to_string();
        let data_version_digest = record.data_version.to_string();
        tokio::task::spawn_blocking(move || {
            AppService::run_backtest_from_model(&BacktestFromModelRequest {
                config: &run_path,
                strategy: &strategy_path,
                model: &model_path,
                out: Some(&out),
                config_hash: Some(&config_hash),
                data_version_digest: Some(&data_version_digest),
                model_reference: Some(model_provenance.as_slice()),
            })
        })
        .await
    };
    let outcome = match outcome {
        Ok(Ok(outcome)) => outcome,
        Ok(Err(error)) => {
            return retry_or_exhaust(
                services,
                &run_id,
                term,
                &error.to_string(),
                attempts,
                StageName::Backtest,
            )
            .await;
        }
        Err(error) => {
            return retry_or_exhaust(
                services,
                &run_id,
                term,
                &error.to_string(),
                attempts,
                StageName::Backtest,
            )
            .await;
        }
    };
    // The run row's catalog hash is the artifact identity. A rewrite that
    // changes the workspace data source must not leak a different hash into a
    // stage provenance, or a verifier compares two configurations the catalog
    // never recorded.
    if let Err(message) =
        verify_artifact_identity(&outcome.root, &record.config_hash, &expected_model_input)
    {
        return fail(services, &run_id, term, &message, StageName::Backtest).await;
    }
    // A cancel after the backtest must leave no bundle. Check before the first
    // CAS write, not after the upload.
    if stopped(&lease, services, &run_id).await? {
        return Ok(ProcessOutcome::Skipped);
    }
    let artifacts = match publish_artifacts(&services.objects, &outcome.root).await {
        Ok(artifacts) => match merge_model_artifacts(artifacts, model_artifacts) {
            Ok(artifacts) => artifacts,
            Err(message) => {
                return fail(services, &run_id, term, &message, StageName::Backtest).await;
            }
        },
        Err(error) => {
            return retry_or_exhaust(
                services,
                &run_id,
                term,
                &error.to_string(),
                attempts,
                StageName::Backtest,
            )
            .await;
        }
    };
    // The upload may outlast the lease. Check once more before the shared
    // manifest write; the blobs are content-addressed and safe, but a stale
    // worker must not publish the run prefix or call computed.
    if stopped(&lease, services, &run_id).await? {
        return Ok(ProcessOutcome::Skipped);
    }
    let run_manifest = RunManifest::from_artifacts(&run_id, &artifacts);
    let manifest_bytes = run_manifest
        .to_bytes()
        .map_err(|error| WorkerError(error.to_string()))?;
    if let Err(error) = services
        .objects
        .put(&RunManifest::term_key(&run_id, term), manifest_bytes)
        .await
    {
        return retry_or_exhaust(
            services,
            &run_id,
            term,
            &error.to_string(),
            attempts,
            StageName::Backtest,
        )
        .await;
    }
    // The manifest is the visible publish point. A cancel, a missing row, or a
    // lost lease after this write must not leave it behind.
    if stopped(&lease, services, &run_id).await? {
        remove_run_manifest(&services.objects, &run_id, term).await;
        return Ok(ProcessOutcome::Skipped);
    }
    let record = match services
        .evidence
        .computed(
            run_id.clone(),
            term,
            run_manifest.digest.clone(),
            run_manifest.refs(),
            computed_stages(),
        )
        .await
    {
        Ok(record) => record,
        Err(error) => match services.evidence.get_run(run_id.clone()).await {
            Ok(Some(current))
                if current.status == RunState::Running
                    && current.digest.as_ref() == Some(&run_manifest.digest) =>
            {
                // The write landed and only the response was lost. Keep the
                // manifest and publish the notification.
                current
            }
            Ok(Some(current))
                if current.status == RunState::Running && current.lease_term == term =>
            {
                // A transient evidence failure. Keep the manifest; the retry
                // rewrites the same term key and calls computed again.
                return Err(WorkerError(error.to_string()));
            }
            _ => {
                // Cancelled, failed, erased, or fenced: no succeeded row owns
                // this manifest.
                remove_run_manifest(&services.objects, &run_id, term).await;
                return Ok(ProcessOutcome::Skipped);
            }
        },
    };
    if record.status != RunState::Running || record.lease_term != term {
        // A run that already succeeded keeps its manifest for readers. Every
        // other terminal state must not expose a publish edge we own.
        if record.status != RunState::Succeeded {
            remove_run_manifest(&services.objects, &run_id, term).await;
        }
        return Ok(ProcessOutcome::Skipped);
    }
    publish(&services.queue, ROUTING_COMPUTED, &run_id).await?;
    Ok(ProcessOutcome::Computed)
}

/// A run's claim lease, renewed from a control-plane task.
///
/// The guard aborts the heartbeat when the attempt returns. A heartbeat that
/// evidence rejects as stale sets `lost`, so the worker stops before its next
/// CAS or lifecycle write.
struct LeaseHeartbeat {
    handle: tokio::task::JoinHandle<()>,
    lost: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl LeaseHeartbeat {
    fn start(evidence: Arc<dyn EvidenceClient>, run_id: &str, holder: &str, term: u64) -> Self {
        let lost = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = std::sync::Arc::clone(&lost);
        let run_id = run_id.to_owned();
        let holder = holder.to_owned();
        let handle = tokio::spawn(async move {
            let interval = Duration::from_secs(quantrule_service_api::RUN_LEASE_RENEW_SECONDS);
            loop {
                tokio::time::sleep(interval).await;
                match evidence
                    .heartbeat(run_id.clone(), holder.clone(), term)
                    .await
                {
                    Ok(_) => {}
                    Err(ClientError::Status { status: 409, .. }) => {
                        flag.store(true, std::sync::atomic::Ordering::SeqCst);
                        break;
                    }
                    Err(error) => {
                        tracing::warn!(run_id = %run_id, %error, "the run lease heartbeat will retry");
                    }
                }
            }
        });
        Self { handle, lost }
    }

    fn lost(&self) -> bool {
        self.lost.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Drop for LeaseHeartbeat {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

/// Whether the worker must stop: the lease was lost, or the run was cancelled.
async fn stopped(
    lease: &LeaseHeartbeat,
    services: &WorkerServices,
    run_id: &str,
) -> Result<bool, WorkerError> {
    if lease.lost() {
        return Ok(true);
    }
    Ok(services
        .evidence
        .get_run(run_id.to_owned())
        .await
        .map_err(|error| WorkerError(error.to_string()))?
        .is_none_or(|record| record.status == RunState::Cancelled))
}

/// Whether a client failure will not improve with a retry.
///
/// The failure map makes a missing or invalid input terminal and an unreachable
/// or overloaded service retryable. A malformed internal response is a contract
/// defect, so retrying it cannot succeed either.
pub(super) fn terminal(error: &ClientError) -> bool {
    match error {
        ClientError::Status { status, .. } => {
            (400..500).contains(status) && *status != 408 && *status != 429
        }
        ClientError::InvalidResponse { .. }
        | ClientError::InvalidBase { .. }
        | ClientError::Unconfigured { .. }
        | ClientError::Interrupted { .. } => true,
        ClientError::Unreachable { .. } | ClientError::Timeout { .. } => false,
    }
}

async fn client_failure(
    services: &WorkerServices,
    run_id: &str,
    term: u64,
    error: &ClientError,
    attempts: u32,
    stage: StageName,
) -> Result<ProcessOutcome, WorkerError> {
    if terminal(error) {
        fail(services, run_id, term, &error.to_string(), stage).await
    } else {
        retry_or_exhaust(services, run_id, term, &error.to_string(), attempts, stage).await
    }
}

/// Verify every stage provenance names its owning configuration identity.
///
/// The materialized workspace rewrites the data source path, so the hash of
/// the bytes on disk differs from the catalog hash. The worker overrides the
/// loaded identity; this guard fails the run if any artifact still carries the
/// rewritten hash. The strategy provenance names the model input, not the run
/// configuration, because the strategy reads the model artifact.
fn verify_artifact_identity(
    root: &Path,
    expected_run: &Digest,
    expected_model: &Digest,
) -> Result<(), String> {
    let expected_run = expected_run.to_string();
    let expected_model = expected_model.to_string();
    for relative in [
        "provenance.json",
        "strategy/provenance.json",
        "execution/provenance.json",
        "portfolio/provenance.json",
    ] {
        let path = root.join(relative);
        let Ok(text) = std::fs::read_to_string(&path) else {
            // A staged model bundle may not carry the model provenance in the
            // local run root; the run and the three downstream stages do.
            continue;
        };
        let value: serde_json::Value = serde_json::from_str(&text)
            .map_err(|error| format!("{relative} is not JSON: {error}"))?;
        if relative == "strategy/provenance.json" {
            // The strategy's own config id is the strategy file identity; the
            // source model artifact is named by the model-input identity.
            let source = value
                .get("source_artifacts")
                .and_then(serde_json::Value::as_array)
                .and_then(|sources| sources.first())
                .and_then(|source| source.get("config_id"))
                .and_then(serde_json::Value::as_str);
            if source != Some(expected_model.as_str()) {
                return Err(format!(
                    "{relative} names the model config {} not the model artifact's {expected_model}",
                    source.unwrap_or("<missing>")
                ));
            }
            continue;
        }
        let config_id = value
            .get("config_id")
            .or_else(|| value.get("config_hash"))
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("{relative} has no config identity"))?;
        if config_id != expected_run {
            return Err(format!(
                "{relative} names config {config_id}, not the run record's {expected_run}"
            ));
        }
    }
    Ok(())
}

async fn retry_or_exhaust(
    services: &WorkerServices,
    run_id: &str,
    term: u64,
    message: &str,
    attempts: u32,
    stage: StageName,
) -> Result<ProcessOutcome, WorkerError> {
    match retry::decide(attempts) {
        RetryDecision::Retry(delay) => Ok(ProcessOutcome::Retry { delay, term }),
        RetryDecision::DeadLetter => {
            exhaust(services, run_id, term, message, attempts, stage).await
        }
    }
}

async fn exhaust(
    services: &WorkerServices,
    run_id: &str,
    term: u64,
    message: &str,
    _attempts: u32,
    stage: StageName,
) -> Result<ProcessOutcome, WorkerError> {
    let record = services
        .evidence
        .failed(
            run_id.to_owned(),
            term,
            message.to_owned(),
            failed_stages(stage),
        )
        .await
        .map_err(|error| WorkerError(error.to_string()))?;
    if record.status != RunState::Failed || record.lease_term != term {
        return Ok(ProcessOutcome::Skipped);
    }
    remove_run_manifest(&services.objects, run_id, term).await;
    publish(&services.queue, ROUTING_DEAD, run_id).await?;
    Ok(ProcessOutcome::Exhausted)
}

async fn fail(
    services: &WorkerServices,
    run_id: &str,
    term: u64,
    message: &str,
    stage: StageName,
) -> Result<ProcessOutcome, WorkerError> {
    let record = services
        .evidence
        .failed(
            run_id.to_owned(),
            term,
            message.to_owned(),
            failed_stages(stage),
        )
        .await
        .map_err(|error| WorkerError(error.to_string()))?;
    if record.status != RunState::Failed || record.lease_term != term {
        return Ok(ProcessOutcome::Skipped);
    }
    remove_run_manifest(&services.objects, run_id, term).await;
    publish(&services.queue, ROUTING_FAILED, run_id).await?;
    Ok(ProcessOutcome::Failed)
}

/// Remove the manifest a non-succeeded attempt published.
///
/// The blobs are content-addressed and may remain; the manifest is the visible
/// publish point, so no non-succeeded run may leave one behind. Only this
/// attempt's term key is removed: a later attempt owns its own key.
async fn remove_run_manifest(objects: &Arc<dyn ObjectStore>, run_id: &str, term: u64) {
    if let Err(error) = objects.delete(&RunManifest::term_key(run_id, term)).await {
        tracing::warn!(%run_id, %error, "the run manifest was not removed");
    }
}

async fn publish(
    queue: &Arc<dyn Queue>,
    routing_key: &str,
    run_id: &str,
) -> Result<(), WorkerError> {
    queue
        .publish(
            routing_key,
            serde_json::to_vec(&serde_json::json!({ "run_id": run_id }))
                .map_err(|error| WorkerError(error.to_string()))?,
        )
        .await
        .map_err(|error| WorkerError(error.to_string()))
}

/// Merge the pre-uploaded model references with the local stage artifacts.
///
/// The run directory carries only the model provenance; the rest of the model
/// bundle is referenced by its content address. A name present in both sets
/// must name the same bytes.
fn merge_model_artifacts(
    mut local: Vec<ArtifactRef>,
    model: Vec<ArtifactRef>,
) -> Result<Vec<ArtifactRef>, String> {
    for reference in model {
        let name = format!("model/{}", reference.name);
        match local.iter().find(|artifact| artifact.name == name) {
            Some(existing) if existing.sha256 != reference.sha256 => {
                return Err(format!(
                    "the run artifact {name} disagrees with the model bundle"
                ));
            }
            Some(_) => {}
            None => local.push(ArtifactRef {
                name,
                bytes: reference.bytes,
                sha256: reference.sha256,
            }),
        }
    }
    local.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(local)
}

/// Publish one run bundle without holding it in memory.
///
/// The walk collects names and paths only, then reads, hashes, and uploads one
/// file at a time. The blob key is content-addressed, so a retry reuses a blob
/// that is already present. Uploads are sequential by construction, which is
/// the interim memory guard: peak publishing memory is one file, not the whole
/// bundle, until the object-store adapter supports multipart streaming.
pub async fn publish_artifacts(
    objects: &Arc<dyn ObjectStore>,
    root: &Path,
) -> Result<Vec<ArtifactRef>, WorkerError> {
    let mut files = Vec::new();
    walk_paths(root, root, &mut files)?;
    files.sort_by(|left, right| left.0.cmp(&right.0));
    let mut artifacts = Vec::with_capacity(files.len());
    for (name, path) in files {
        let bytes =
            std::fs::read(&path).map_err(|error| WorkerError(format!("read {name}: {error}")))?;
        let size = bytes.len() as u64;
        let sha256 = Digest::sha256(&bytes);
        let key = RunManifest::blob_key(&sha256);
        let present = objects
            .exists(&key)
            .await
            .map_err(|error| WorkerError(error.to_string()))?;
        if !present {
            objects
                .put(&key, bytes)
                .await
                .map_err(|error| WorkerError(error.to_string()))?;
        }
        artifacts.push(ArtifactRef {
            name,
            bytes: size,
            sha256,
        });
    }
    Ok(artifacts)
}

fn walk_paths(
    root: &Path,
    directory: &Path,
    files: &mut Vec<(String, PathBuf)>,
) -> Result<(), WorkerError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(directory)
        .map_err(|error| WorkerError(format!("read the artifact bundle: {error}")))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(|error| WorkerError(format!("read the artifact bundle: {error}")))?;
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk_paths(root, &path, files)?;
        } else if path.is_file() {
            let name = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            files.push((name, path));
        }
    }
    Ok(())
}

fn computed_stages() -> Vec<StageProgress> {
    [
        StageName::Data,
        StageName::Model,
        StageName::Backtest,
        StageName::Evidence,
    ]
    .into_iter()
    .map(|name| StageProgress {
        name,
        state: if name == StageName::Evidence {
            StageStatus::Pending
        } else {
            StageStatus::Done
        },
        elapsed_ms: None,
    })
    .collect()
}

fn failed_stages(failed: StageName) -> Vec<StageProgress> {
    [
        StageName::Data,
        StageName::Model,
        StageName::Backtest,
        StageName::Evidence,
    ]
    .into_iter()
    .map(|name| StageProgress {
        name,
        state: if name == failed {
            StageStatus::Failed
        } else {
            StageStatus::Pending
        },
        elapsed_ms: None,
    })
    .collect()
}
