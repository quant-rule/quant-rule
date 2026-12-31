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

use std::sync::Arc;

use quantrule_api::{Digest, ProfileId, RunState, StageName};
use quantrule_app::config::RunConfig;
use quantrule_app::service::AppService;
use quantrule_app::stages::backtest_from_model::{
    BacktestFromModelRequest, BacktestFromModelsRequest,
};
use quantrule_service_api::{RunClaimOutcome, RunManifest};

use crate::backtest::Workspace;
use crate::backtest::model_input::{
    ExpectedModelInput, ModelRead, load_model_artifacts, load_promoted_model,
    verify_single_model_manifest,
};
use crate::backtest::resolve::{ReferenceRead, resolve_v5_references};
use crate::backtest::worker::multi::{MultiModelRun, MultiRead};
use quantrule_runtime::client::ClientError;
use quantrule_runtime::queue::ROUTING_COMPUTED;

mod artifacts;
mod failure;
mod lease;
mod multi;
mod types;

pub use artifacts::publish_artifacts;
use artifacts::{
    computed_stages, merge_model_artifacts, publish, remove_run_manifest, verify_artifact_identity,
};
use failure::{client_failure, exhaust, fail, retry_or_exhaust};
use lease::{LeaseHeartbeat, stopped};
pub use types::{ProcessOutcome, WorkerError, WorkerServices};

enum MultiModelRunOrSingle {
    Single(crate::backtest::model_input::ModelMaterial),
    Multi(Box<MultiModelRun>),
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
    let expected_model_input = match ExpectedModelInput::from_bundle(&config) {
        Ok(expected) => expected,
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

    let selection = match quantrule_app::config::bundle_model_selection(&config.files) {
        Ok(selection) => selection,
        Err(message) => {
            return fail(services, &run_id, term, &message, StageName::Model).await;
        }
    };
    let multi_selection = selection
        .as_ref()
        .filter(|selection| selection.models.len() > 1);
    if multi_selection.is_some() && record.model_artifact_id.is_some() {
        return fail(
            services,
            &run_id,
            term,
            "a promoted single-model artifact cannot seed a multi-model run",
            StageName::Model,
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
    let prepared = if let Some(selection) = multi_selection {
        match multi::prepare(
            services,
            &record,
            &workspace,
            &expected_model_input,
            selection,
        )
        .await
        {
            Ok(run) => MultiModelRunOrSingle::Multi(Box::new(run)),
            Err(MultiRead::Client(error)) => {
                return client_failure(services, &run_id, term, &error, attempts, StageName::Model)
                    .await;
            }
            Err(MultiRead::Store(message)) => {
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
            Err(MultiRead::Mismatch(message)) => {
                return fail(services, &run_id, term, &message, StageName::Model).await;
            }
        }
    } else if let Some(artifact_id) = record.model_artifact_id.as_ref() {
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
            Ok(material) => MultiModelRunOrSingle::Single(material),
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
        if let Err(message) = verify_single_model_manifest(&manifest, &record) {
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
            Ok(material) => MultiModelRunOrSingle::Single(material),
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
    let (model_provenance, model_artifacts, multi_run) = match prepared {
        MultiModelRunOrSingle::Single(material) => (material.provenance, material.artifacts, None),
        MultiModelRunOrSingle::Multi(run) => (
            run.primary_provenance.clone(),
            run.primary_artifacts.clone(),
            Some(run),
        ),
    };

    let v5_references = if multi_run.is_some() {
        None
    } else {
        match resolve_v5_references(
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
                return retry_or_exhaust(
                    services,
                    &run_id,
                    term,
                    &message,
                    attempts,
                    StageName::Data,
                )
                .await;
            }
            Err(ReferenceRead::Mismatch(message)) => {
                return fail(services, &run_id, term, &message, StageName::Data).await;
            }
        }
    };

    // A cancel before the backtest must leave the materialized workspace unread.
    if stopped(&lease, services, &run_id).await? {
        return Ok(ProcessOutcome::Skipped);
    }
    let computed_selection = multi_run.as_ref().map(|run| run.selection.clone());
    let run_path = workspace.run_config();
    let model_path = workspace.model();
    let out = workspace.out();
    let outcome = if let Some(run) = multi_run.as_ref() {
        let models = run.model_dirs.clone();
        let selection = run.selection_bytes.clone();
        let reference = run.primary_provenance.clone();
        let strategy_path = workspace.strategy();
        let config_hash = record.config_hash.to_string();
        let data_version_digest = record.data_version.to_string();
        let out = out.clone();
        let run_path = run_path.clone();
        tokio::task::spawn_blocking(move || {
            AppService::run_backtest_from_models(&BacktestFromModelsRequest {
                config: &run_path,
                strategy: &strategy_path,
                models: &models,
                selection: Some(&selection),
                out: Some(&out),
                config_hash: Some(&config_hash),
                data_version_digest: Some(&data_version_digest),
                model_reference: Some(&reference),
            })
        })
        .await
    } else if let Some(references) = v5_references {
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
    if let Err(message) = verify_artifact_identity(
        &outcome.root,
        &record.config_hash,
        &expected_model_input.digest,
    ) {
        return fail(services, &run_id, term, &message, StageName::Backtest).await;
    }
    // A cancel after the backtest must leave no bundle. Check before the first
    // CAS write, not after the upload.
    if stopped(&lease, services, &run_id).await? {
        return Ok(ProcessOutcome::Skipped);
    }
    let artifacts = match publish_artifacts(&services.objects, &outcome.root).await {
        Ok(artifacts) => {
            let merged = match multi_run {
                Some(run) => {
                    multi::merge_artifacts(artifacts, run.primary_artifacts, run.extra_artifacts)
                }
                None => merge_model_artifacts(artifacts, model_artifacts),
            };
            match merged {
                Ok(artifacts) => artifacts,
                Err(message) => {
                    return fail(services, &run_id, term, &message, StageName::Backtest).await;
                }
            }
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
    // The upload may outlast the lease. Check once more before the shared
    // manifest write; the blobs are content-addressed and safe, but a stale
    // worker must not publish the run prefix or call computed.
    if stopped(&lease, services, &run_id).await? {
        return Ok(ProcessOutcome::Skipped);
    }
    let run_manifest = match RunManifest::from_artifacts(&run_id, &artifacts) {
        Ok(manifest) => manifest,
        Err(error) => {
            return fail(
                services,
                &run_id,
                term,
                &error.to_string(),
                StageName::Backtest,
            )
            .await;
        }
    };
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
        .computed_with_selection(
            run_id.clone(),
            term,
            run_manifest.digest.clone(),
            run_manifest.refs(),
            computed_stages(),
            computed_selection,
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
