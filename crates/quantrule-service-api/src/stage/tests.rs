//! The stage contract unit tests.
//!
//! The cases cover identity derivation, record projections, manifest round
//! trips, and the worker payloads. They live beside the contract so a new case
//! does not consume the production file's line budget.

use super::*;

fn digest(seed: &[u8]) -> Digest {
    Digest::sha256(seed)
}

fn file(name: &str, seed: &[u8]) -> ArtifactRef {
    ArtifactRef {
        name: name.to_owned(),
        bytes: seed.len() as u64,
        sha256: digest(seed),
    }
}

fn provenance() -> StageProvenance {
    StageProvenance {
        data_version: digest(b"data"),
        config_hash: digest(b"config"),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: digest(b"image"),
    }
}

fn input() -> StageInput {
    StageInput::DataVersion {
        data_version: digest(b"data"),
    }
}

fn new_run() -> NewStageRun {
    NewStageRun::new(
        StageKind::Model,
        "cfg-1".to_owned(),
        input(),
        provenance(),
        "operator".to_owned(),
        "2026-11-17T00:00:00Z".to_owned(),
    )
}

fn record() -> StageRecord {
    StageRecord::queued(&new_run())
}

fn manifest() -> StageManifest {
    StageManifest::new(
        new_run().stage_run_id,
        StageKind::Model,
        "cfg-1".to_owned(),
        &provenance(),
        input(),
        vec![file("model.json", b"{}")],
    )
    .expect("the manifest")
}

#[test]
fn the_same_identity_derives_the_same_stage_id() {
    let first = new_run();
    let second = new_run();
    assert_eq!(first.stage_run_id, second.stage_run_id);
    assert!(first.has_derived_id());
}

#[test]
fn every_identity_input_changes_the_stage_id() {
    let base = new_run().stage_run_id;
    let with_provenance = |config_hash: Digest, model_version: &str, image_digest: Digest| {
        NewStageRun::new(
            StageKind::Model,
            "cfg-1".to_owned(),
            input(),
            StageProvenance {
                data_version: digest(b"data"),
                config_hash,
                model_version: model_version.to_owned(),
                image_digest,
            },
            "operator".to_owned(),
            "2026-11-17T00:00:00Z".to_owned(),
        )
    };
    assert_ne!(
        base,
        with_provenance(
            digest(b"other"),
            "model:price-core@2026-12-12",
            digest(b"image")
        )
        .stage_run_id
    );
    assert_ne!(
        base,
        with_provenance(digest(b"config"), "M2.0", digest(b"image")).stage_run_id
    );
    assert_ne!(
        base,
        with_provenance(
            digest(b"config"),
            "model:price-core@2026-12-12",
            digest(b"other")
        )
        .stage_run_id
    );
    assert_ne!(
        base,
        NewStageRun::new(
            StageKind::Model,
            "cfg-1".to_owned(),
            StageInput::DataVersion {
                data_version: digest(b"other"),
            },
            provenance(),
            "operator".to_owned(),
            "2026-11-17T00:00:00Z".to_owned(),
        )
        .stage_run_id
    );
    assert_ne!(
        base,
        NewStageRun::new(
            StageKind::Strategy,
            "cfg-1".to_owned(),
            StageInput::ModelArtifact {
                model_artifact_id: digest(b"model"),
            },
            provenance(),
            "operator".to_owned(),
            "2026-11-17T00:00:00Z".to_owned(),
        )
        .stage_run_id
    );
}

#[test]
fn a_stage_id_field_boundary_is_not_ambiguous() {
    let with = |model_version: &str| {
        derive_stage_run_id(
            StageKind::Model,
            &input(),
            &digest(b"config"),
            model_version,
            &digest(b"image"),
        )
    };
    assert_ne!(with("ab"), with("a\nb"));
}

#[test]
fn a_forged_stage_id_is_detected() {
    let mut run = new_run();
    run.stage_run_id = StageRunId(digest(b"forged"));
    assert!(!run.has_derived_id());
    let mut record = StageRecord::queued(&new_run());
    record.stage_run_id = StageRunId(digest(b"forged"));
    assert!(!record.has_derived_id());
}

#[test]
fn a_new_run_and_a_record_round_trip() {
    let run = new_run();
    let text = serde_json::to_string(&run).expect("encode");
    assert_eq!(
        serde_json::from_str::<NewStageRun>(&text).expect("decode"),
        run
    );
    let record = StageRecord::queued(&run);
    let text = serde_json::to_string(&record).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageRecord>(&text).expect("decode"),
        record
    );
    assert_eq!(record.state, StageState::Queued);
    assert_eq!(record.attempts, 0);
    assert_eq!(record.artifact, None);
    assert_eq!(record.error, None);
}

#[test]
fn the_record_projections_are_never_evidence() {
    let mut record = record();
    record.state = StageState::Succeeded;
    record.attempts = 1;
    record.artifact =
        Some(StageArtifact::from_files(vec![file("model.json", b"{}")]).expect("the artifact"));
    assert!(!record.summary().evidence);
    assert!(!record.detail().evidence);
    assert_eq!(
        record.summary().artifact_id,
        record
            .artifact
            .as_ref()
            .map(|artifact| artifact.artifact_id.clone())
    );
    assert_eq!(record.detail().artifact, record.artifact);
}

#[test]
fn a_record_is_not_a_run() {
    let text = serde_json::to_string(&record()).expect("encode");
    assert!(!text.contains("\"run_id\""));
    assert!(!text.contains("\"digest\""));
}

#[test]
fn a_manifest_round_trips_and_exposes_its_digest() {
    let manifest = manifest();
    let text = manifest.to_bytes().expect("bytes");
    let decoded = StageManifest::from_bytes(&text).expect("decode");
    assert_eq!(decoded, manifest);
    assert_eq!(decoded.computed_digest(), manifest.computed_digest());
    assert_eq!(
        decoded.computed_digest(),
        StageArtifact::digest(&manifest.artifacts)
    );
    assert_eq!(decoded.artifacts, vec![file("model.json", b"{}")]);
    assert!(!decoded.evidence);
    assert_eq!(decoded.schema, STAGE_MANIFEST_SCHEMA);
    assert!(StageManifest::key(&decoded.stage_run_id).starts_with("stages/"));
    assert_eq!(
        StageManifest::term_key(&decoded.stage_run_id, 2),
        format!("stages/{}/manifest-2.json", decoded.stage_run_id)
    );
    assert_eq!(
        StageManifest::keys(&decoded.stage_run_id, 2),
        vec![
            StageManifest::key(&decoded.stage_run_id),
            StageManifest::term_key(&decoded.stage_run_id, 1),
            StageManifest::term_key(&decoded.stage_run_id, 2),
        ]
    );
    assert!(StageManifest::blob_key(&digest(b"bytes")).starts_with("stages/blobs/"));
    assert!(!StageManifest::blob_key(&digest(b"bytes")).starts_with("evidence/artifacts/"));
    assert!(!StageManifest::blob_key(&digest(b"bytes")).starts_with("data/artifacts/"));
}

#[test]
fn the_manifest_sorts_its_artifacts() {
    let manifest = StageManifest::new(
        new_run().stage_run_id,
        StageKind::Model,
        "cfg-1".to_owned(),
        &provenance(),
        input(),
        vec![file("results.json", b"r"), file("events.ndjson", b"e")],
    )
    .expect("the manifest");
    assert_eq!(
        manifest
            .artifacts
            .iter()
            .map(|entry| entry.name.as_str())
            .collect::<Vec<_>>(),
        vec!["events.ndjson", "results.json"]
    );
    let reversed = StageManifest::new(
        new_run().stage_run_id,
        StageKind::Model,
        "cfg-1".to_owned(),
        &provenance(),
        input(),
        vec![file("events.ndjson", b"e"), file("results.json", b"r")],
    )
    .expect("the manifest");
    assert_eq!(manifest.computed_digest(), reversed.computed_digest());
}

#[test]
fn a_model_manifest_that_changes_its_dataset_is_refused() {
    let mut provenance = provenance();
    provenance.data_version = digest(b"other");
    let error = StageManifest::new(
        new_run().stage_run_id,
        StageKind::Model,
        "cfg-1".to_owned(),
        &provenance,
        input(),
        vec![file("model.json", b"{}")],
    )
    .expect_err("a model manifest with another dataset");
    assert!(error.to_string().contains("dataset"), "{error}");
}

#[test]
fn a_manifest_for_the_wrong_input_is_refused() {
    let error = StageManifest::new(
        new_run().stage_run_id,
        StageKind::Strategy,
        "cfg-1".to_owned(),
        &provenance(),
        input(),
        vec![file("model.json", b"{}")],
    )
    .expect_err("a strategy stage with a dataset input");
    assert!(error.to_string().contains("cannot consume"), "{error}");
}

#[test]
fn a_manifest_with_a_foreign_id_is_refused() {
    let error = StageManifest::new(
        StageRunId(digest(b"forged")),
        StageKind::Model,
        "cfg-1".to_owned(),
        &provenance(),
        input(),
        vec![file("model.json", b"{}")],
    )
    .expect_err("a forged stage id");
    assert!(error.to_string().contains("derives"), "{error}");
}

#[test]
fn a_manifest_rejects_a_wrong_schema_or_evidence_true() {
    let mut wrong = manifest();
    wrong.schema = "quantrule.stage-manifest/v2".to_owned();
    assert!(StageManifest::from_bytes(&serde_json::to_vec(&wrong).expect("bytes")).is_err());
    let mut evidence = manifest();
    evidence.evidence = true;
    let error = StageManifest::from_bytes(&serde_json::to_vec(&evidence).expect("bytes"))
        .expect_err("an evidence stage manifest");
    assert!(error.to_string().contains("never evidence"), "{error}");
}

#[test]
fn a_manifest_rejects_unsorted_entries_and_unknown_fields() {
    let mut unsorted = manifest();
    unsorted.artifacts = vec![file("results.json", b"r"), file("events.ndjson", b"e")];
    let text = serde_json::to_vec(&unsorted).expect("bytes");
    let error = StageManifest::from_bytes(&text).expect_err("an unsorted manifest");
    assert!(error.to_string().contains("sorted"), "{error}");

    let text = format!(
        "{{\"schema\":{schema:?},\"stage_run_id\":\"sha256:{d}\",\"kind\":\"model\",\
         \"data_version\":\"sha256:{d}\",\"config_id\":\"cfg\",\
         \"config_hash\":\"sha256:{d}\",\"model_version\":\"model:price-core@2026-12-12\",\
         \"image_digest\":\"sha256:{d}\",\
         \"input\":{{\"kind\":\"data_version\",\"data_version\":\"sha256:{d}\"}},\
         \"artifacts\":[],\"evidence\":false,\"path\":\"/tmp\"}}",
        schema = STAGE_MANIFEST_SCHEMA,
        d = "a".repeat(64)
    );
    assert!(StageManifest::from_bytes(text.as_bytes()).is_err());
}

#[test]
fn a_manifest_is_built_only_from_a_succeeded_record() {
    let record = record();
    assert!(StageManifest::from_record(&record).is_err());
    let mut record = record;
    record.state = StageState::Succeeded;
    assert!(StageManifest::from_record(&record).is_err(), "no artifact");
    record.artifact =
        Some(StageArtifact::from_files(vec![file("model.json", b"{}")]).expect("the artifact"));
    let manifest = StageManifest::from_record(&record).expect("the manifest");
    assert_eq!(manifest.stage_run_id, record.stage_run_id);
    assert_eq!(manifest.data_version, record.provenance.data_version);
}

#[test]
fn the_worker_payloads_round_trip() {
    let claim = StageClaim {
        stage_run_id: new_run().stage_run_id,
        redelivered: false,
        holder: "worker".to_owned(),
        continuation: None,
    };
    let text = serde_json::to_string(&claim).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageClaim>(&text).expect("decode"),
        claim
    );
    let computed = StageComputed {
        stage_run_id: new_run().stage_run_id,
        lease_term: 1,
        artifact: StageArtifact::from_files(vec![file("model.json", b"{}")]).expect("the artifact"),
    };
    let text = serde_json::to_string(&computed).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageComputed>(&text).expect("decode"),
        computed
    );
    let failed = StageFailed {
        stage_run_id: new_run().stage_run_id,
        lease_term: 1,
        error: "the model failed".to_owned(),
    };
    let text = serde_json::to_string(&failed).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageFailed>(&text).expect("decode"),
        failed
    );
    assert!(serde_json::from_str::<StageClaim>(
        "{\"stage_run_id\":\"sha256:0000000000000000000000000000000000000000000000000000000000000000\",\
         \"redelivered\":false,\"profile\":\"x\"}"
    )
    .is_err());
}

#[test]
fn a_claim_and_a_cancel_outcome_round_trip() {
    let outcome = StageClaimOutcome::Claimed(record());
    let text = serde_json::to_string(&outcome).expect("encode");
    assert!(text.contains("\"claimed\""));
    assert_eq!(
        serde_json::from_str::<StageClaimOutcome>(&text).expect("decode"),
        outcome
    );
    assert_eq!(
        serde_json::to_string(&StageCancelOutcome::Missing).expect("encode"),
        "\"missing\""
    );
    let cancelled = StageCancelOutcome::Cancelled(record());
    let text = serde_json::to_string(&cancelled).expect("encode");
    assert_eq!(
        serde_json::from_str::<StageCancelOutcome>(&text).expect("decode"),
        cancelled
    );
}
