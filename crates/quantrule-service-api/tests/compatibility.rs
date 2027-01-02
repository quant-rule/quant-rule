//! Internal contract compatibility fixtures for manifests and bundles.

use quantrule_api::{ArtifactRef, Digest};
use quantrule_service_api::{ConfigBundle, ModelBundleManifest, RunManifest, StageManifest};
use serde_json::Value;

#[test]
fn current_run_manifest_v1_fixture_parses() {
    let raw = include_str!("fixtures/run-manifest-v1.json");
    let manifest = RunManifest::from_bytes(raw.as_bytes()).expect("manifest");
    assert_eq!(manifest.schema, "quantrule.run-manifest/v1");
    assert!(manifest.artifacts.is_empty());
}

#[test]
fn checked_in_stage_manifest_config_bundle_and_model_bundle_fixtures_parse() {
    let stage_raw = include_str!("fixtures/stage-manifest-v1.json");
    let stage = StageManifest::from_bytes(stage_raw.as_bytes()).expect("stage manifest");
    assert_eq!(stage.schema, "quantrule.stage-manifest/v1");
    assert!(!stage.evidence);
    assert_eq!(stage.artifacts.len(), 1);
    let round_trip = stage.to_bytes().expect("stage bytes");
    assert_eq!(
        StageManifest::from_bytes(&round_trip).expect("stage round trip"),
        stage
    );

    let config_raw = include_str!("fixtures/config-bundle-v1.json");
    let config: ConfigBundle = serde_json::from_str(config_raw).expect("config bundle");
    assert!(config.valid);
    assert!(config.config_hash.is_some());
    assert!(config.model_input_hash().is_ok());
    let unknown_config = config_raw.replace(
        "\"config_id\": \"cfg-1\"",
        "\"config_id\": \"cfg-1\", \"future_field\": true",
    );
    assert!(serde_json::from_str::<ConfigBundle>(&unknown_config).is_err());

    let model_raw = include_str!("fixtures/model-bundle-v2.json");
    let model: ModelBundleManifest = serde_json::from_str(model_raw).expect("model bundle");
    assert_eq!(model.schema, quantrule_service_api::MODEL_BUNDLE_SCHEMA);
    let encoded = serde_json::to_string(&model).expect("model bundle bytes");
    assert_eq!(
        serde_json::from_str::<ModelBundleManifest>(&encoded).expect("model bundle round trip"),
        model
    );
    let unknown_model = model_raw.replace(
        "\"schema\": \"quantrule.model-bundle/v2\"",
        "\"schema\": \"quantrule.model-bundle/v2\", \"future_field\": true",
    );
    assert!(serde_json::from_str::<ModelBundleManifest>(&unknown_model).is_err());
    let wrong_model = model_raw.replace("quantrule.model-bundle/v2", "quantrule.model-bundle/v1");
    let wrong_model: ModelBundleManifest =
        serde_json::from_str(&wrong_model).expect("schema is a plain field in the contract type");
    assert_ne!(
        wrong_model.schema,
        quantrule_service_api::MODEL_BUNDLE_SCHEMA
    );

    let wrong_config = include_str!("fixtures/config-bundle-v1.json")
        .replace("\"config_id\": \"cfg-1\"", "\"config_id\": \"\"");
    let _ = serde_json::from_str::<ConfigBundle>(&wrong_config).expect("empty id still parses");
    let unknown_stage = stage_raw.replace(
        "\"evidence\": false",
        "\"evidence\": false, \"future_field\": true",
    );
    assert!(StageManifest::from_bytes(unknown_stage.as_bytes()).is_err());
}

#[test]
fn canonical_digest_fixture_matches_the_documented_rule() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/canonical-digest-v1.json")).expect("fixture");
    let entries: Vec<(String, Digest)> = fixture["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|entry| {
            (
                entry["name"].as_str().expect("name").to_owned(),
                Digest::parse(entry["sha256"].as_str().expect("sha")).expect("digest"),
            )
        })
        .collect();
    let expected = Digest::parse(fixture["expected"].as_str().expect("expected")).expect("digest");
    assert_eq!(Digest::canonical(&entries), expected);
    let mut reversed = entries.clone();
    reversed.reverse();
    assert_eq!(Digest::canonical(&reversed), expected);
}

#[test]
fn incompatible_manifest_schema_and_unsorted_entries_are_refused() {
    let raw = include_str!("fixtures/run-manifest-v1.json");
    let changed = raw.replace("quantrule.run-manifest/v1", "quantrule.run-manifest/v2");
    assert!(RunManifest::from_bytes(changed.as_bytes()).is_err());
    let old = ArtifactRef {
        name: "a.json".to_owned(),
        bytes: 1,
        sha256: Digest::sha256(b"a"),
    };
    let later = ArtifactRef {
        name: "b.json".to_owned(),
        bytes: 1,
        sha256: Digest::sha256(b"b"),
    };
    let mut manifest = RunManifest::from_artifacts("run", &[old, later]).expect("manifest");
    manifest.artifacts.reverse();
    assert!(RunManifest::from_bytes(&manifest.to_bytes().expect("bytes")).is_err());
}

#[test]
fn additive_manifest_field_is_forward_compatible() {
    let raw = include_str!("fixtures/run-manifest-v1.json");
    let extended = raw.replace(
        "\"schema\":",
        "\"future_additive_field\": true, \"schema\":",
    );
    let manifest = RunManifest::from_bytes(extended.as_bytes()).expect("additive field");
    assert_eq!(manifest.schema, "quantrule.run-manifest/v1");
}
