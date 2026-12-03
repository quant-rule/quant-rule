use super::*;
use crate::runs::{MemoryRuns, RunStore};
use crate::stage::MemoryStages;
use quantrule_api::RunId;
use quantrule_runtime::client::{DataClient, MemoryDataClient};

fn profile() -> ProfileId {
    ProfileId::parse("test").expect("the test profile")
}

fn data_version() -> Digest {
    Digest::sha256(b"the test dataset")
}

fn run_id() -> RunId {
    RunId(Digest::sha256(b"the test run"))
}

fn new_run() -> NewRun {
    NewRun {
        run_id: run_id(),
        config_id: "cfg_test".to_owned(),
        data_version: data_version(),
        config_hash: Digest::sha256(b"the test config"),
        model_version: "M1.3".to_owned(),
        image_digest: Digest::sha256(b"the test image"),
        model_artifact_id: None,
        lineage: Vec::new(),
        owner: profile().as_str().to_owned(),
        submitted_at: "2026-11-30T00:00:00Z".to_owned(),
    }
}

#[tokio::test]
async fn an_existing_run_keeps_its_references() {
    let profile = profile();
    let version = data_version();
    let runs = MemoryRuns::default();
    let data = MemoryDataClient::default();
    let stages = MemoryStages::default();
    let run_id = run_id().to_string();
    let reference_id = format!("run:{run_id}");
    runs.submit(profile.clone(), new_run())
        .await
        .expect("the run submission");
    data.register_dataset_reference(
        profile.clone(),
        version.clone(),
        reference_id.clone(),
        DatasetReferenceKind::Run,
    )
    .await
    .expect("the dataset reference");

    release_unowned_run(UnownedRunReferences {
        runs: &runs,
        data: &data,
        stages: Some(&stages),
        releases: None,
        profile: &profile,
        run_id: &run_id,
        data_version: &version,
        stage_artifacts: &[],
        signal_artifacts: &[],
    })
    .await;

    assert_eq!(
        data.reference_ids(&profile, &version.to_string()),
        vec![reference_id],
        "a live run lost its dataset reference"
    );
}

#[tokio::test]
async fn an_absent_run_releases_its_references() {
    let profile = profile();
    let version = data_version();
    let runs = MemoryRuns::default();
    let data = MemoryDataClient::default();
    let stages = MemoryStages::default();
    let run_id = run_id().to_string();
    let reference_id = format!("run:{run_id}");
    data.register_dataset_reference(
        profile.clone(),
        version.clone(),
        reference_id,
        DatasetReferenceKind::Run,
    )
    .await
    .expect("the dataset reference");

    release_unowned_run(UnownedRunReferences {
        runs: &runs,
        data: &data,
        stages: Some(&stages),
        releases: None,
        profile: &profile,
        run_id: &run_id,
        data_version: &version,
        stage_artifacts: &[],
        signal_artifacts: &[],
    })
    .await;

    assert!(
        data.reference_ids(&profile, &version.to_string())
            .is_empty(),
        "an absent run kept its dataset reference"
    );
}
