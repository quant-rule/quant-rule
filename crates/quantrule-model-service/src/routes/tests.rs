//! Route tests for the shared reference resolver.

use axum::http::StatusCode;
use quantrule_api::{Digest, ProfileId, RunArtifactReference};
use quantrule_app::pack::{ContentReference, ReferenceKind};
use quantrule_runtime::client::MemoryDataClient;
use quantrule_service_api::ConfigBundle;

use super::inputs::resolve_references;

fn bundle(id: Digest, hash: Digest) -> ConfigBundle {
    ConfigBundle {
        config_id: "cfg_v5".to_owned(),
        references: vec![RunArtifactReference {
            kind: ReferenceKind::StrategyPack,
            id,
            hash,
            pack: None,
        }],
        files: std::collections::BTreeMap::new(),
        valid: true,
        message: None,
        config_hash: None,
    }
}

#[tokio::test]
async fn a_pack_reference_is_resolved_from_the_data_service() {
    let data = MemoryDataClient::default();
    let profile = ProfileId::parse("default").expect("profile");
    let bytes = b"canonical pack".to_vec();
    let id = Digest::sha256(&bytes);
    data.add_pack_bytes(&profile, &id, bytes.clone());
    let resolved = resolve_references(&data, &profile, &bundle(id.clone(), id.clone()))
        .await
        .expect("the pack resolves");
    assert_eq!(
        resolved.get(
            ReferenceKind::StrategyPack,
            &ContentReference {
                id: id.clone(),
                hash: id
            }
        ),
        Some(bytes.as_slice())
    );
}

#[tokio::test]
async fn a_missing_pack_is_refused() {
    let data = MemoryDataClient::default();
    let profile = ProfileId::parse("default").expect("profile");
    let id = Digest::sha256(b"missing");
    let error = resolve_references(&data, &profile, &bundle(id.clone(), id))
        .await
        .expect_err("the pack is missing");
    assert_eq!(error.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_tampered_pack_is_refused() {
    let data = MemoryDataClient::default();
    let profile = ProfileId::parse("default").expect("profile");
    let id = Digest::sha256(b"expected");
    data.add_pack_bytes(&profile, &id, b"tampered".to_vec());
    let error = resolve_references(&data, &profile, &bundle(id.clone(), id))
        .await
        .expect_err("the bytes do not match");
    assert_eq!(error.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_full_compute_gate_returns_a_stable_busy_error() {
    use super::admit_compute;
    use crate::state::ModelState;
    use quantrule_api::{ErrorCode, VersionInfo};
    use quantrule_runtime::health::HealthRegistry;

    let state = ModelState {
        version: VersionInfo::current("test", None),
        health: HealthRegistry::new(),
        data: None,
        objects: None,
        compute_gate: std::sync::Arc::new(tokio::sync::Semaphore::new(1)),
    };
    let permit = admit_compute(&state).expect("the first request is admitted");
    let (status, payload) = admit_compute(&state).expect_err("the second request is busy");
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(payload.0.error.code, ErrorCode::ServiceUnavailable);
    drop(permit);
    let _again = admit_compute(&state).expect("capacity is released after the first finishes");
}
