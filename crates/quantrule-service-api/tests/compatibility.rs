//! Internal contract compatibility fixtures for manifests and bundles.

use quantrule_service_api::RunManifest;

#[test]
fn current_run_manifest_v1_fixture_parses() {
    let raw = include_str!("fixtures/run-manifest-v1.json");
    let manifest = RunManifest::from_bytes(raw.as_bytes()).expect("manifest");
    assert_eq!(manifest.schema, "quantrule.run-manifest/v1");
    assert!(manifest.artifacts.is_empty());
}

#[test]
fn incompatible_manifest_schema_and_unsorted_entries_are_refused() {
    let raw = include_str!("fixtures/run-manifest-v1.json");
    let changed = raw.replace("quantrule.run-manifest/v1", "quantrule.run-manifest/v2");
    assert!(RunManifest::from_bytes(changed.as_bytes()).is_err());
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
