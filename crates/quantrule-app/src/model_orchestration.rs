//! Multi-model fan-out/fan-in plan and deterministic publication gate.
//!
//! Models are artifacts/configurations, not services. The plan is pure: it
//! orders jobs, partitions them across a bounded number of workers, and refuses
//! publication when any required model is incomplete. Queue payloads carry
//! references only, never readings, events, claims, or evidence values.

use std::collections::BTreeMap;

use quantrule_api::Digest;
use serde_json::{Value, json};

/// One model job in a multi-model run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelJob {
    /// Stable job identity.
    pub job_id: String,
    /// Model identity.
    pub model_id: String,
    /// Whether the model is required for publication.
    pub required: bool,
    /// Content references only (no readings/claims/evidence values).
    pub inputs: BTreeMap<String, String>,
}

/// One completed or failed model job result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelJobResult {
    /// Job identity.
    pub job_id: String,
    /// Model identity.
    pub model_id: String,
    /// Content-addressed artifact reference when succeeded.
    pub artifact: Option<String>,
    /// Error message when failed.
    pub error: Option<String>,
    /// Content-addressed cache key.
    pub cache_key: Option<String>,
}

/// A published multi-model strategy input reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishedSelection {
    /// Canonical selection digest over ordered model artifact references.
    pub digest: Digest,
    /// Ordered model artifact references (model identity, artifact reference).
    pub lineage: Vec<(String, String)>,
}

/// Why the orchestration plan could not be built or published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrchestrationError {
    /// No model was selected.
    EmptySelection,
    /// A selected model is not executable.
    PlannedModel(String),
    /// A required model failed or is missing, so nothing is published.
    IncompleteRequiredSet(Vec<String>),
    /// A queue/control payload carried a forbidden value field.
    NonReferencePayload(String),
    /// A worker count of zero was requested.
    ZeroWorkers,
}

impl std::fmt::Display for OrchestrationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptySelection => {
                formatter.write_str("a multi-model run needs at least one model")
            }
            Self::PlannedModel(model) => {
                write!(
                    formatter,
                    "model {model} has no executable artifact contract"
                )
            }
            Self::IncompleteRequiredSet(missing) => write!(
                formatter,
                "required model jobs are incomplete; nothing published: {}",
                missing.join(", ")
            ),
            Self::NonReferencePayload(field) => {
                write!(
                    formatter,
                    "control payload must carry references only: {field}"
                )
            }
            Self::ZeroWorkers => formatter.write_str("at least one worker is required"),
        }
    }
}

impl std::error::Error for OrchestrationError {}

/// Builds a plan for real or synthetic model jobs, preserving selection order.
///
/// # Errors
///
/// Returns [`OrchestrationError`] for an empty selection, a planned model, or a
/// zero worker count.
pub fn plan_for_models(
    selected: &[&str],
    workers: usize,
) -> Result<Vec<Vec<ModelJob>>, OrchestrationError> {
    if selected.is_empty() {
        return Err(OrchestrationError::EmptySelection);
    }
    if workers == 0 {
        return Err(OrchestrationError::ZeroWorkers);
    }
    let mut jobs = Vec::with_capacity(selected.len());
    for model in selected {
        if !quantrule_model::portfolio::is_executable_model(model) {
            return Err(OrchestrationError::PlannedModel((*model).to_owned()));
        }
        let mut inputs = BTreeMap::new();
        inputs.insert("model".to_owned(), format!("model:{model}@2026-12-17"));
        inputs.insert("artifact_kind".to_owned(), "model".to_owned());
        jobs.push(ModelJob {
            job_id: format!("model-{model}"),
            model_id: format!("model:{model}@2026-12-17"),
            required: true,
            inputs,
        });
    }
    Ok(partition_jobs(&jobs, workers))
}

/// Deterministically partitions ordered jobs across bounded workers.
#[must_use]
pub fn partition_jobs(jobs: &[ModelJob], workers: usize) -> Vec<Vec<ModelJob>> {
    let workers = workers.max(1);
    let mut batches = vec![Vec::new(); workers];
    for (index, job) in jobs.iter().enumerate() {
        batches[index % workers].push(job.clone());
    }
    batches
}

/// Builds 15 synthetic job manifests for orchestration tests only.
///
/// The synthetic jobs test bounded fan-out and deterministic fan-in; they do
/// not claim that 15 real domain models are implemented.
#[must_use]
pub fn synthetic_jobs(count: usize) -> Vec<ModelJob> {
    (0..count)
        .map(|index| ModelJob {
            job_id: format!("synthetic-model-job-{index:02}"),
            model_id: format!("synthetic:model-{index:02}@2026-12-17"),
            required: true,
            inputs: BTreeMap::from([(
                "artifact_kind".to_owned(),
                "synthetic_reference".to_owned(),
            )]),
        })
        .collect()
}

/// Deterministically folds model results; publishes only when every required
/// job succeeded.
///
/// # Errors
///
/// Returns [`OrchestrationError::IncompleteRequiredSet`] when a required job
/// failed or is missing.
pub fn fan_in(
    jobs: &[ModelJob],
    results: &[ModelJobResult],
) -> Result<PublishedSelection, OrchestrationError> {
    let by_job: BTreeMap<&str, &ModelJobResult> = results
        .iter()
        .map(|result| (result.job_id.as_str(), result))
        .collect();
    let mut missing = Vec::new();
    let mut lineage = Vec::new();
    for job in jobs {
        match by_job.get(job.job_id.as_str()) {
            Some(result)
                if result.error.is_none()
                    && result.artifact.is_some()
                    && result.model_id == job.model_id =>
            {
                if let Some(artifact) = &result.artifact {
                    lineage.push((job.model_id.clone(), artifact.clone()));
                }
            }
            _ if job.required => missing.push(job.job_id.clone()),
            _ => {}
        }
    }
    if !missing.is_empty() {
        return Err(OrchestrationError::IncompleteRequiredSet(missing));
    }
    lineage.sort();
    let digest = Digest::sha256(
        serde_json::to_string(&lineage)
            .unwrap_or_default()
            .as_bytes(),
    );
    Ok(PublishedSelection { digest, lineage })
}

/// Verifies a control-plane payload names references only.
///
/// # Errors
///
/// Returns [`OrchestrationError::NonReferencePayload`] when a reading, event,
/// claim, or evidence value field is present.
pub fn validate_reference_payload(payload: &Value) -> Result<(), OrchestrationError> {
    let Some(object) = payload.as_object() else {
        return Err(OrchestrationError::NonReferencePayload(
            "payload must be an object".to_owned(),
        ));
    };
    for key in object.keys() {
        let lower = key.to_ascii_lowercase();
        if [
            "reading",
            "event_value",
            "claim_value",
            "evidence_value",
            "model_value",
            "values",
            "rows",
            "series",
        ]
        .iter()
        .any(|forbidden| lower.contains(forbidden))
        {
            return Err(OrchestrationError::NonReferencePayload(key.clone()));
        }
    }
    Ok(())
}

/// The reference-only control message for one model job.
///
/// # Errors
///
/// Returns [`OrchestrationError::NonReferencePayload`] if the rendered reference
/// payload ever fails its guard.
pub fn job_message(job: &ModelJob) -> Result<Value, OrchestrationError> {
    let payload = json!({
        "schema": "quantrule.model-job/v1",
        "job_id": job.job_id,
        "model_id": job.model_id,
        "inputs": job.inputs,
    });
    validate_reference_payload(&payload)?;
    Ok(payload)
}

/// Scale-invariant expected digest for one set of results, independent of worker
/// scheduling.
#[must_use]
pub fn scale_invariant_digest(jobs: &[ModelJob], results: &[ModelJobResult]) -> Option<Digest> {
    fan_in(jobs, results).ok().map(|published| published.digest)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{
        ModelJob, ModelJobResult, OrchestrationError, fan_in, job_message, partition_jobs,
        plan_for_models, scale_invariant_digest, synthetic_jobs, validate_reference_payload,
    };
    use serde_json::json;

    fn result(job: &ModelJob, artifact: &str) -> ModelJobResult {
        ModelJobResult {
            job_id: job.job_id.clone(),
            model_id: job.model_id.clone(),
            artifact: Some(artifact.to_owned()),
            error: None,
            cache_key: Some(format!("cache-{}", job.model_id)),
        }
    }

    #[test]
    fn scenario_a_one_required_model_failure_blocks_publication() {
        let batches = plan_for_models(&["trend", "volatility"], 2).expect("plan");
        let jobs: Vec<ModelJob> = batches.into_iter().flatten().collect();
        let results = vec![
            result(&jobs[0], "sha256:trend"),
            ModelJobResult {
                job_id: jobs[1].job_id.clone(),
                model_id: jobs[1].model_id.clone(),
                artifact: None,
                error: Some("model failed".to_owned()),
                cache_key: None,
            },
        ];
        let error = fan_in(&jobs, &results).expect_err("no partial publication");
        assert!(matches!(
            error,
            OrchestrationError::IncompleteRequiredSet(_)
        ));
    }

    #[test]
    fn synthetic_fifteen_jobs_orchestrate_without_claiming_real_models() {
        let jobs = synthetic_jobs(15);
        assert_eq!(jobs.len(), 15);
        let batches = partition_jobs(&jobs, 4);
        assert_eq!(batches.iter().map(Vec::len).sum::<usize>(), 15);
        assert_eq!(batches.len(), 4);
        let results: Vec<ModelJobResult> = jobs
            .iter()
            .map(|job| result(job, &format!("sha256:{}", job.job_id)))
            .collect();
        let published = fan_in(&jobs, &results).expect("all complete");
        assert_eq!(published.lineage.len(), 15);
        assert!(jobs.iter().all(|job| !job.model_id.starts_with("model:")));
    }

    #[test]
    fn all_sixteen_real_domain_models_plan_and_fold_deterministically() {
        let lines = [
            "trend",
            "momentum",
            "volatility",
            "risk",
            "volume",
            "participation",
            "flow",
            "liquidity",
            "price-action",
            "structure",
            "progression",
            "path",
            "cross-asset",
            "session",
            "calendar",
            "liquidation-pressure",
        ];
        let batches = plan_for_models(&lines, 4).expect("all real models plan");
        assert_eq!(batches.len(), 4);
        let jobs: Vec<ModelJob> = batches.into_iter().flatten().collect();
        assert_eq!(jobs.len(), 16);
        assert!(jobs.iter().all(|job| job.model_id.starts_with("model:")));
        let results: Vec<ModelJobResult> = jobs
            .iter()
            .map(|job| result(job, &format!("sha256:{}", job.model_id)))
            .collect();
        let published = fan_in(&jobs, &results).expect("all real models complete");
        assert_eq!(published.lineage.len(), 16);
        let one = scale_invariant_digest(&jobs, &results).expect("digest");
        let five: Vec<ModelJob> = partition_jobs(&jobs, 5).into_iter().flatten().collect();
        assert_eq!(
            one,
            scale_invariant_digest(&five, &results).expect("five-worker digest")
        );
        let reversed: Vec<ModelJobResult> = results.into_iter().rev().collect();
        assert_eq!(
            one,
            scale_invariant_digest(&jobs, &reversed).expect("reverse-order digest")
        );
    }

    #[test]
    fn scale_invariance_holds_across_worker_counts() {
        let jobs = synthetic_jobs(15);
        let results: Vec<ModelJobResult> = jobs
            .iter()
            .map(|job| result(job, &format!("sha256:{}", job.job_id)))
            .collect();
        let digest_one = scale_invariant_digest(&jobs, &results).expect("digest");
        let batches = partition_jobs(&jobs, 5);
        let flattened: Vec<ModelJob> = batches.into_iter().flatten().collect();
        let digest_five = scale_invariant_digest(&flattened, &results).expect("digest");
        assert_eq!(digest_one, digest_five);
        let reversed: Vec<ModelJobResult> = results.iter().rev().cloned().collect();
        assert_eq!(
            digest_one,
            scale_invariant_digest(&jobs, &reversed).expect("order independent digest")
        );
    }

    #[test]
    fn control_messages_carry_references_only() {
        let jobs = synthetic_jobs(1);
        let message = job_message(&jobs[0]).expect("reference message");
        assert!(validate_reference_payload(&message).is_ok());
        assert!(validate_reference_payload(&json!({"model_value": 1.0})).is_err());
        assert!(validate_reference_payload(&json!({"claim_value": "accepted"})).is_err());
    }

    #[test]
    fn every_model_line_plans_but_an_unknown_line_is_rejected() {
        let cross = plan_for_models(&["cross-asset"], 1).expect("cross-asset plan");
        assert_eq!(cross[0][0].model_id, "model:cross-asset@2026-12-17");
        let error = plan_for_models(&["not-a-domain"], 1).expect_err("unknown model");
        assert_eq!(
            error,
            OrchestrationError::PlannedModel("not-a-domain".to_owned())
        );
        let mut job = ModelJob {
            job_id: "x".to_owned(),
            model_id: "m".to_owned(),
            required: true,
            inputs: BTreeMap::new(),
        };
        job.inputs
            .insert("artifact_kind".to_owned(), "model".to_owned());
        assert!(job_message(&job).is_ok());
    }
}
