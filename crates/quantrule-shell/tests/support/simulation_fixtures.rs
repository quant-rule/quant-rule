//! Simulation response fixtures shared by the shell's route handler.
//!
//! The bodies are presentation fixtures for the printed-output tests; they are
//! not a second contract. The generated registry and the client contract remain
//! authoritative.

use serde_json::{Value, json};

/// The continuous series the chart and table read.
pub(super) fn series_body() -> Value {
    serde_json::from_str(include_str!(
        "../../../../tests/fixtures/client-parity/simulation-candles.json"
    ))
    .expect("the shared candle fixture is JSON")
}

/// The canonical numbered SVG the chart command writes to a file.
pub(super) fn chart_svg() -> Vec<u8> {
    include_bytes!("../../../../tests/fixtures/client-parity/simulation-chart.svg").to_vec()
}

/// The indicator-at-marks meta fixture.
pub(super) fn meta_body() -> Value {
    json!({
        "sim_id": "sim-1",
        "timeframe_secs": 900,
        "horizon_bars": 20,
        "min_cell": 30,
        "origin": "human",
        "label_window": {"from": "2018-01-01T00:00:00Z", "to": "2019-12-31T23:59:59Z"},
        "check_window": {"from": "2020-01-01T00:00:00Z", "to": "2022-12-31T23:59:59Z"},
        "rows": [{
            "chart": "w001",
            "chart_index": 0,
            "window_bar": 0,
            "marked_time_utc": "2026-11-14T10:00:00Z",
            "bar": 10,
            "side": "long",
            "quality": "good",
            "return_50": 0.0125,
            "mfe_50": 1.5,
            "mae_50": 0.5,
            "ema_stack": "bull",
            "rsi_zone": "middle",
            "rsi": 55.0,
            "atr_ratio": 1.0,
            "adx": 22.0,
            "close_position": 0.7,
            "upper_wick": 0.2,
            "lower_wick": 0.1,
            "body_ratio": 0.7,
            "atr_bucket": "ge1"
        }],
        "unmatched": 0,
        "cells": [{
            "side": "long",
            "ema_stack": "bull",
            "atr_bucket": "ge1",
            "n": 1,
            "mean_return": 0.0125,
            "hit_rate": 1.0,
            "mean_mfe": 1.5,
            "mean_mae": 0.5
        }],
        "candidate": null,
        "check": null,
        "claim": "descriptive context screen; no edge claim; the evaluation never feeds the signal path"
    })
}
