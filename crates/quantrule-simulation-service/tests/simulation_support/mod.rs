//! Shared simulation test helpers.
//!
//! The module is compiled into more than one test binary; each binary uses a
//! subset, so the unused-helper warning is not a defect here.
#![allow(dead_code)]

use std::sync::Arc;

use crate::common::{Fixture, json, request};
use axum::http::StatusCode;
use serde_json::json;

pub fn create_body(fixture: &Fixture) -> serde_json::Value {
    json!({
        "premise": "A fib level test needs a close back on the entry side",
        "bundle": fixture.digest.to_string(),
        "inputs": "EMA stack and RSI zone",
        "seed": 0,
        "criteria": "min_events=30; mean net > 0; hit rate > 0.5"
    })
}

pub async fn create(
    state: Arc<quantrule_simulation_service::SimulationState>,
    profile: &str,
    fixture: &Fixture,
) -> String {
    let (status, body) = request(
        state,
        "POST",
        "/simulation/runs",
        profile,
        Some(create_body(fixture)),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );
    json(&body)["sim_id"].as_str().expect("sim_id").to_owned()
}

pub async fn windows(
    state: Arc<quantrule_simulation_service::SimulationState>,
    profile: &str,
    id: &str,
) {
    let (status, body) = request(
        state,
        "POST",
        &format!("/simulation/runs/{id}/windows"),
        profile,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
}
