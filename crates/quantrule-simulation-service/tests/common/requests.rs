//! Request and state helpers for the simulation route tests.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use quantrule_api::PROFILE_HEADER;
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_runtime::{Config, HealthRegistry};
use quantrule_simulation_service::{SimulationServices, SimulationState, router};
use tower::ServiceExt;

use super::store::MemoryStore;

/// Build a service state over one store and object store.
pub fn state(store: Arc<MemoryStore>, objects: Arc<MemoryObjects>) -> Arc<SimulationState> {
    Arc::new(SimulationState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        SimulationServices {
            store: Some(store),
            objects: Some(objects),
        },
    ))
}

/// Send one request through the service router.
pub async fn request(
    state: Arc<SimulationState>,
    method: &str,
    path: &str,
    profile: &str,
    body: Option<serde_json::Value>,
) -> (StatusCode, Vec<u8>) {
    let mut builder = Request::builder().method(method).uri(path);
    if !profile.is_empty() {
        builder = builder.header(PROFILE_HEADER, profile);
    }
    let body = match body {
        Some(value) => {
            builder = builder.header("content-type", "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    let response = router(state)
        .oneshot(builder.body(body).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body")
        .to_vec();
    (status, bytes)
}

/// Send one request and keep the response headers.
pub async fn request_full(
    state: Arc<SimulationState>,
    method: &str,
    path: &str,
    profile: &str,
    body: Option<serde_json::Value>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut builder = Request::builder().method(method).uri(path);
    if !profile.is_empty() {
        builder = builder.header(PROFILE_HEADER, profile);
    }
    let body = match body {
        Some(value) => {
            builder = builder.header("content-type", "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    let response = router(state)
        .oneshot(builder.body(body).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body")
        .to_vec();
    (status, headers, bytes)
}

/// Decode a JSON response body.
pub fn json(bytes: &[u8]) -> serde_json::Value {
    serde_json::from_slice(bytes).expect("json response")
}
