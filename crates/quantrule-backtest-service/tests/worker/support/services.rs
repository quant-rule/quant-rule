//! Worker-service builders for the backtest worker tests.

use std::sync::{Arc, Mutex};

use quantrule_api::{Digest, ProfileId};
use quantrule_backtest_service::backtest::WorkerServices;
use quantrule_runtime::client::{DataClient, EvidenceClient, MemoryEvidence, ModelClient};
use quantrule_service_api::{NewRun, derive_run_id as derive};

use super::fakes::{ManifestFails, PutFails, StopAfter};
use super::fixtures::Fixture;

pub fn services_with_manifest_failure(fixture: &Fixture) -> WorkerServices {
    WorkerServices {
        evidence: Arc::clone(&fixture.services.evidence),
        data: Arc::clone(&fixture.services.data),
        model: Arc::clone(&fixture.services.model),
        stages: Arc::clone(&fixture.services.stages),
        objects: Arc::new(ManifestFails {
            inner: fixture.objects.clone(),
        }),
        queue: Arc::clone(&fixture.services.queue),
        holder: "test-worker".to_owned(),
        image_digest: None,
    }
}

pub fn services_with_put_failure(fixture: &Fixture) -> WorkerServices {
    WorkerServices {
        evidence: Arc::clone(&fixture.services.evidence),
        data: Arc::clone(&fixture.services.data),
        model: Arc::clone(&fixture.services.model),
        stages: Arc::clone(&fixture.services.stages),
        objects: Arc::new(PutFails {
            inner: fixture.objects.clone(),
        }),
        queue: Arc::clone(&fixture.services.queue),
        holder: "test-worker".to_owned(),
        image_digest: None,
    }
}

pub async fn submit_with(
    runs: &MemoryEvidence,
    data_version: Digest,
    config_id: String,
    config_hash: Digest,
    suffix: &str,
) -> String {
    let profile = ProfileId::parse("default").expect("profile");
    let image = Digest::sha256(suffix.as_bytes());
    let run_id = derive(
        &data_version,
        &config_hash,
        "model:price-core@2026-12-12",
        &image,
    );
    runs.submit(
        &profile,
        NewRun {
            run_id,
            lineage: Vec::new(),
            config_id,
            data_version,
            config_hash,
            model_version: "model:price-core@2026-12-12".to_owned(),
            image_digest: image,
            model_artifact_id: None,
            owner: "default".to_owned(),
            submitted_at: "2026-11-13T00:00:00Z".to_owned(),
        },
    )
    .await
    .expect("submit")
    .run_id
    .to_string()
}

pub fn services_with_stop_after(fixture: &Fixture, allowed: usize) -> WorkerServices {
    WorkerServices {
        evidence: Arc::clone(&fixture.services.evidence),
        data: Arc::clone(&fixture.services.data),
        model: Arc::clone(&fixture.services.model),
        stages: Arc::clone(&fixture.services.stages),
        objects: Arc::new(StopAfter {
            inner: fixture.objects.clone(),
            allowed,
            puts: Arc::new(Mutex::new(0)),
        }),
        queue: Arc::clone(&fixture.services.queue),
        holder: "test-worker".to_owned(),
        image_digest: None,
    }
}

pub fn services_with(
    fixture: &Fixture,
    evidence: Arc<dyn EvidenceClient>,
    data: Arc<dyn DataClient>,
    model: Arc<dyn ModelClient>,
) -> WorkerServices {
    WorkerServices {
        evidence,
        data,
        model,
        stages: Arc::clone(&fixture.services.stages),
        objects: Arc::clone(&fixture.services.objects),
        queue: Arc::clone(&fixture.services.queue),
        holder: "test-worker".to_owned(),
        image_digest: None,
    }
}
