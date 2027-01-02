//! The model compute route over a catalogued dataset and config.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{body_bytes, seed, state};
use quantrule_api::{Digest, ModelObject, PROFILE_HEADER};
use quantrule_model_service::router;
use quantrule_runtime::adapters::ObjectStore;
use std::sync::Arc;
use tower::ServiceExt;

/// The coupled gateway route at `fffb33c3` produced this object for the same
/// fixture. It is the regression oracle for the move: every reading and event
/// value must stay byte-identical.
///
/// The oracle was regenerated for the audit closure: `by_subtype.signal` now
/// carries the 24 registry bins so subtypes 6–9 and 24 are no longer counted as
/// `other` (`AUD-2026-11-29-45`). That deliberate schema change moves the object
/// from 66,022 to 66,867 bytes; every other field is unchanged. The 2026-12-12
/// audit remediation adds `core_total`, `extended_total`, `extended_by_type`,
/// and `extended_by_source` to the report event block, moving the object to
/// 67,583 bytes without changing a reading or event value. The `2.0.1` through
/// `2.0.7`, `2.2.0`, `2.2.1`, `2.3.0`, `2.4.0`, `2.4.1`, `2.5.0`, `2.5.1`,
/// `2.5.2`/`2.6.0`/`2.7.0`/`2.8.0` version strings move the hash without changing the bytes or any
/// reading/event/report value. The 2026-12-24 audit remediation deliberately
/// corrects model readings and events (AUD-2026-12-23-11/12/13/23/24/25/27),
/// moving this oracle to 67,593 bytes and updating the hash. The 2026-12-24
/// model-edition/registry freeze advances the model identity to
/// `model:price-core@2026-12-24` / registry `2026-12-24.1`, moving the hash again
/// without changing the reading or event values. The 2026-12-25 audit
/// corrections and model-edition/registry freeze advance the identity to
/// `model:price-core@2026-12-25` / registry `2026-12-25.1`, moving the hash to
/// the 2026-12-28 diagnostic `balance_price` edition advanced the identity to
/// `model:price-core@2026-12-28` / registry `2026-12-28.1`. The 2026-12-29
/// derived-construct edition advances the identity to
/// `model:price-core@2026-12-29` / registry `2026-12-29.1` and changes the
/// extended reading surface; the 2026-12-30 range-aware profile and multi-leg
/// Fibonacci edition and registry `2026-12-29.2` moved the oracle; the
/// 2026-12-31 remediation edition and registry `2026-12-30.1` moved it again;
/// the 2027-01-01 final remediation edition and registry `2026-12-31.1` moved
/// it; the 2027-01-02 verification remediation edition and registry
/// `2027-01-01.1` moved it again; the 2027-01-03 event-boundary correction
/// edition and registry `2027-01-02.1` moved it again; the 2027-01-04 CMF
/// cross-direction and measured-move identity correction edition and registry
/// `2027-01-03.1` moved it again; the 2027-01-05 value-area re-entry and
/// Ichimoku/Bollinger primary/reference correction edition and registry
/// `2027-01-04.1` moved it again; the liquidity/ELPM unification registry
/// `2027-01-06.1` moved only the registry-version key segment; the 2027-01-07
/// Chaikin and pivot-rejection correction edition and registry `2027-01-07.1`
/// move the oracle again because the readings, events, identity, and key
/// segment change; the earlier `1.6.0`–`2.0.4` oracle hashes are recorded in
/// Git history.
const BASELINE_SHA256: &str =
    "sha256:1a11d3bf337759ae6d583437966880fdb8e79f672728bf70ef7e078f9c9ac758";
const BASELINE_BYTES: u64 = 67_624;

async fn compute(
    state: Arc<quantrule_model_service::ModelState>,
    payload: serde_json::Value,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::post("/model/compute")
                .header(PROFILE_HEADER, "default")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .expect("request"),
        )
        .await
        .expect("response")
}

#[tokio::test]
async fn the_full_ladder_is_stored_and_reused() {
    let seed = seed().await;
    let state = state(&seed);
    let payload = serde_json::json!({
        "data_version": seed.data_version,
        "config_id": "cfg_valid",
    });
    let response = compute(Arc::clone(&state), payload.clone()).await;
    assert_eq!(response.status(), StatusCode::OK);
    let object: ModelObject =
        serde_json::from_slice(&body_bytes(response).await).expect("model object");
    assert_eq!(
        object.timeframes,
        vec![
            "1m".to_owned(),
            "5m".to_owned(),
            "15m".to_owned(),
            "1h".to_owned()
        ]
    );
    assert_eq!(object.data_version, seed.data_version);
    assert_eq!(object.model_version, "model:price-core@2027-01-07");
    assert_eq!(
        object.object_key,
        format!(
            "model/c39ffbe3a18015ef81c33173615167b1ca7d8aeddf31df589f670868ac496d71/\
             ec654fac9599f62e79e2706abef23dfb7c07c08185aa86db4d8695f0b718d1b3/\
             2027-01-07.1/{}/no-image/1m-5m-15m-1h.json",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert_eq!(object.sha256.to_string(), BASELINE_SHA256);
    assert_eq!(object.bytes, BASELINE_BYTES);
    let stored = state
        .objects
        .as_ref()
        .expect("objects")
        .get(&object.object_key)
        .await
        .expect("stored");
    assert_eq!(stored.len() as u64, object.bytes);
    assert_eq!(object.sha256, Digest::sha256(&stored));
    assert_eq!(Digest::sha256(&stored).to_string(), BASELINE_SHA256);
    let text = String::from_utf8(stored).expect("utf8");
    assert!(text.contains("\"flat_report\""), "{text}");

    let again = compute(state, payload).await;
    assert_eq!(again.status(), StatusCode::OK);
    let again: ModelObject = serde_json::from_slice(&body_bytes(again).await).expect("again");
    assert_eq!(again.object_key, object.object_key);
    assert_eq!(again.sha256, object.sha256);
}

#[tokio::test]
async fn a_preseeded_key_with_older_bytes_is_repaired_to_the_response_hash() {
    let seed = seed().await;
    let state = state(&seed);
    let payload = serde_json::json!({
        "data_version": seed.data_version,
        "config_id": "cfg_valid",
    });
    let first = compute(Arc::clone(&state), payload.clone()).await;
    assert_eq!(first.status(), StatusCode::OK);
    let first: ModelObject =
        serde_json::from_slice(&body_bytes(first).await).expect("first model object");
    let objects = seed.objects.clone();
    objects
        .put(&first.object_key, b"older engine bytes".to_vec())
        .await
        .expect("preseeded object");

    let second = compute(state, payload).await;
    assert_eq!(second.status(), StatusCode::OK);
    let second: ModelObject =
        serde_json::from_slice(&body_bytes(second).await).expect("second model object");
    assert_eq!(second.object_key, first.object_key);
    assert_eq!(second.sha256, first.sha256);
    let stored = objects
        .get(&second.object_key)
        .await
        .expect("repaired object");
    assert_eq!(Digest::sha256(&stored), second.sha256);
    assert_eq!(stored.len() as u64, second.bytes);
    assert_ne!(stored.as_slice(), b"older engine bytes");
}

#[tokio::test]
async fn the_api_versioned_path_answers_the_same_object() {
    let seed = seed().await;
    let state = state(&seed);
    let payload = serde_json::json!({
        "data_version": seed.data_version,
        "config_id": "cfg_valid",
    });
    let response = router(state)
        .oneshot(
            Request::post("/api/v1/model/compute")
                .header(PROFILE_HEADER, "default")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let object: ModelObject =
        serde_json::from_slice(&body_bytes(response).await).expect("model object");
    assert_eq!(object.sha256.to_string(), BASELINE_SHA256);
}

#[tokio::test]
async fn a_single_timeframe_shard_has_its_own_object() {
    let seed = seed().await;
    let state = state(&seed);
    let response = compute(
        state,
        serde_json::json!({
            "data_version": seed.data_version,
            "config_id": "cfg_valid",
            "timeframes": ["5m"],
        }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let object: ModelObject =
        serde_json::from_slice(&body_bytes(response).await).expect("model object");
    assert_eq!(object.timeframes, vec!["5m".to_owned()]);
    assert!(
        object.object_key.ends_with("5m.json"),
        "{}",
        object.object_key
    );
}

#[tokio::test]
async fn an_unknown_timeframe_is_rejected() {
    let seed = seed().await;
    let state = state(&seed);
    let response = compute(
        state,
        serde_json::json!({
            "data_version": seed.data_version,
            "config_id": "cfg_valid",
            "timeframes": ["7m"],
        }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("config.invalid"), "{text}");
}

#[tokio::test]
async fn an_invalid_config_creates_no_object() {
    let seed = seed().await;
    let state = state(&seed);
    let response = compute(
        state,
        serde_json::json!({
            "data_version": seed.data_version,
            "config_id": "cfg_invalid",
        }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("config.invalid"), "{text}");
}

#[tokio::test]
async fn an_unknown_dataset_is_not_found() {
    let seed = seed().await;
    let state = state(&seed);
    let response = compute(
        state,
        serde_json::json!({
            "data_version": Digest::sha256(b"missing"),
            "config_id": "cfg_valid",
        }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("dataset.not_found"), "{text}");
}

#[tokio::test]
async fn the_injected_profile_header_is_required() {
    let seed = seed().await;
    let response = router(state(&seed))
        .oneshot(
            Request::post("/model/compute")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "data_version": seed.data_version,
                        "config_id": "cfg_valid",
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("profile.not_found"), "{text}");
}
