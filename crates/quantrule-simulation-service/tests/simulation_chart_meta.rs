//! The continuous series, numbered SVG, timeframe, and meta evaluation.

mod common;
mod simulation_support;

use std::sync::Arc;

use axum::http::StatusCode;
use common::{MemoryObjects, MemoryStore, json, request, request_full, state, store_bundle};
use serde_json::json;
use simulation_support::{create, windows};

#[tokio::test]
async fn the_detail_windows_and_series_publish_the_bundle_timeframe() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;

    let (_, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}"),
        "default",
        None,
    )
    .await;
    assert_eq!(json(&body)["timeframe_secs"], 900);

    windows(Arc::clone(&service), "default", &id).await;
    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/windows"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let windows = json(&body);
    assert!(
        windows
            .as_array()
            .expect("windows")
            .iter()
            .all(|window| window["timeframe_secs"] == 900)
    );

    let (_, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/windows/0/series"),
        "default",
        None,
    )
    .await;
    let series = json(&body);
    assert_eq!(series["timeframe_secs"], 900);
    assert_eq!(series["window_bars"], 500);
    assert_eq!(series["candles"].as_array().expect("candles").len(), 600);
    assert_eq!(
        series["candles"]
            .as_array()
            .expect("candles")
            .iter()
            .filter(|candle| candle["markable"] == true)
            .count(),
        500
    );
    assert!(
        series["candles"]
            .as_array()
            .expect("candles")
            .iter()
            .any(|candle| candle["context"] == true)
    );
}

#[tokio::test]
async fn the_candles_are_a_display_slice_and_the_context_is_read_only() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/windows/0/series?candles=100&context_bars=50"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let series = json(&body);
    let candles = series["candles"].as_array().expect("candles");
    assert_eq!(
        candles
            .iter()
            .filter(|candle| candle["markable"] == true)
            .count(),
        100
    );
    assert!(
        candles
            .iter()
            .filter(|candle| candle["context"] == true)
            .all(|candle| candle["window_bar"].is_null() && candle["markable"] == false)
    );
    assert_eq!(series["context_bars"], 50);
    let first = candles
        .iter()
        .find(|candle| candle["markable"] == true)
        .expect("a marking candle");
    assert!(first["absolute_bar"].is_number());
    assert!(first["time"].is_string());
    assert!(first["window_bar"].is_number());

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/windows/0/series?candles=0"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(String::from_utf8_lossy(&body).contains("simulation.mark_invalid"));

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/windows/0/series?candles=9999&context_bars=0"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let series = json(&body);
    assert_eq!(
        series["candles"]
            .as_array()
            .expect("candles")
            .iter()
            .filter(|candle| candle["markable"] == true)
            .count(),
        500
    );
}

#[tokio::test]
async fn a_bar_shared_by_two_candle_views_keeps_its_published_values() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;

    let (_, short) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/windows/0/series?candles=100&context_bars=0"),
        "default",
        None,
    )
    .await;
    let (_, long) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/windows/0/series?candles=200&context_bars=0"),
        "default",
        None,
    )
    .await;
    let short = json(&short);
    let long = json(&long);
    let short_candles = short["candles"].as_array().expect("short candles");
    let long_candles = long["candles"].as_array().expect("long candles");
    let (short_index, long_index) = short_candles
        .iter()
        .enumerate()
        .find_map(|(short_index, candle)| {
            long_candles
                .iter()
                .position(|other| other["absolute_bar"] == candle["absolute_bar"])
                .map(|long_index| (short_index, long_index))
        })
        .expect("a shared bar");
    assert_eq!(
        short_candles[short_index]["open"],
        long_candles[long_index]["open"]
    );
    assert_eq!(
        short_candles[short_index]["high"],
        long_candles[long_index]["high"]
    );
    assert_eq!(
        short_candles[short_index]["low"],
        long_candles[long_index]["low"]
    );
    assert_eq!(
        short_candles[short_index]["close"],
        long_candles[long_index]["close"]
    );
    assert_eq!(
        short_candles[short_index]["time"],
        long_candles[long_index]["time"]
    );
    assert_eq!(short["ema_fast"][short_index], long["ema_fast"][long_index]);
    assert_eq!(
        short["panel"]["values"][short_index],
        long["panel"]["values"][long_index]
    );
}

#[tokio::test]
async fn the_numbered_svg_is_deterministic_profile_scoped_and_numbered() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;

    let path =
        format!("/simulation/runs/{id}/windows/0/chart.svg?candles=100&context_bars=10&origin=all");
    let (status, headers, first) =
        request_full(Arc::clone(&service), "GET", &path, "default", None).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&first)
    );
    assert_eq!(
        headers
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("image/svg+xml; charset=utf-8")
    );
    let first = String::from_utf8(first).expect("svg");
    assert!(first.starts_with("<?xml"));
    assert_eq!(first.matches("class=\"candle").count(), 120);
    assert_eq!(first.matches("data-absolute-bar=").count(), 120);
    assert!(first.contains("data-context=\"true\""));
    assert!(first.contains("data-bar=\""));

    let (_, _, second) = request_full(Arc::clone(&service), "GET", &path, "default", None).await;
    assert_eq!(first.as_bytes(), second.as_slice());

    let (status, _) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/windows/0/chart.svg"),
        "alpha",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_meta_route_labels_marks_and_reports_the_underpowered_path() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;

    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/marks"),
        "default",
        Some(json!({
            "chart": 0,
            "bar": 80,
            "action": "entry",
            "quality": "good",
            "side": "long",
            "note": "edge of the marking window"
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/meta?origin=human"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let meta = json(&body);
    assert_eq!(meta["origin"], "human");
    assert_eq!(meta["timeframe_secs"], 900);
    assert_eq!(meta["horizon_bars"], 20);
    assert_eq!(meta["min_cell"], 30);
    assert_eq!(meta["rows"].as_array().expect("rows").len(), 1);
    assert_eq!(meta["rows"][0]["ema_stack"], 1);
    assert_eq!(meta["rows"][0]["rsi_zone"], 0);
    assert_eq!(meta["rows"][0]["atr_bucket"], 1);
    assert!(meta["rows"][0]["return_50"].is_number());
    assert!(meta["rows"][0]["mfe_50"].is_number());
    assert!(meta["rows"][0]["mae_50"].is_number());
    assert!(meta["rows"][0]["window_bar"].is_number());
    assert!(meta["candidate"].is_null());
    assert!(meta["check"].is_null());
    assert!(meta["unmatched"].as_u64().is_some());
    assert!(meta["claim"].as_str().is_some());

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/meta?origin=oracle"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(String::from_utf8_lossy(&body).contains("simulation.mark_invalid"));
}

#[tokio::test]
async fn a_mark_at_the_last_marking_bar_still_has_a_complete_forward_path() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        "/simulation/runs",
        "default",
        Some(json!({
            "premise": "A fib level test needs a close back on the entry side",
            "bundle": fixture.digest.to_string(),
            "inputs": "EMA stack and RSI zone",
            "seed": 0,
            "criteria": "{\"window\":{\"window_bars\":200,\"candidate_zone\":[80,120]}}"
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );
    let id = json(&body)["sim_id"].as_str().expect("sim_id").to_owned();
    windows(Arc::clone(&service), "default", &id).await;

    let (_, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/windows"),
        "default",
        None,
    )
    .await;
    let windows = json(&body);
    let window = &windows.as_array().expect("windows")[0];
    let length = window["end"].as_u64().expect("end") - window["start"].as_u64().expect("start");
    let last = length - 1;

    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/marks"),
        "default",
        Some(json!({
            "chart": 0,
            "bar": last,
            "action": "entry",
            "quality": "good",
            "side": "long",
            "note": "last markable bar"
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/meta?origin=human"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let meta = json(&body);
    assert_eq!(meta["rows"].as_array().expect("rows").len(), 1);
    assert!(meta["rows"][0]["return_50"].is_number());
    assert!(meta["rows"][0]["mfe_50"].is_number());
    assert!(meta["rows"][0]["mae_50"].is_number());
}

#[tokio::test]
async fn the_meta_origin_selects_human_or_all_marks() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;

    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/oracle"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/meta?origin=human"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json(&body)["rows"].as_array().expect("rows").len(), 0);

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/meta?origin=all"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let meta = json(&body);
    assert_eq!(meta["origin"], "all");
    assert!(!meta["rows"].as_array().expect("rows").is_empty());
    assert!(meta["rows"][0]["bar"].is_number());
}
