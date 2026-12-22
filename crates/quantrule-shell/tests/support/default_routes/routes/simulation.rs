//! Simulation run, mark, review, check, and exit-lab fixtures.

use serde_json::{Value, json};

use crate::support::simulation_fixtures::{chart_svg, meta_body, series_body};
use crate::support::{FixtureState, Request, Response, config_hash, data_version, image_digest};

pub(crate) fn route(
    state: &mut FixtureState,
    request: &Request,
    segments: &[&str],
) -> Option<Response> {
    let response = match (request.method.as_str(), segments) {
        ("GET", ["simulation", "runs"]) => Response::json(
            200,
            &json!([
                {
                    "sim_id": "sim-2",
                    "premise": "second",
                    "status": "marking",
                    "windows": 4,
                    "marks": 2,
                    "bundle": image_digest(),
                    "marked_windows": 2,
                },
                {
                    "sim_id": "sim-1",
                    "premise": "first",
                    "status": "draft",
                    "windows": 3,
                    "marks": 0,
                    "bundle": image_digest(),
                    "marked_windows": 0,
                }
            ]),
        ),
        ("POST", ["simulation", "runs"]) => Response::json(201, &json!({ "sim_id": "sim-3" })),
        ("GET", ["simulation", "runs", _]) => Response::json(
            200,
            &json!({
                "sim_id": "sim-1",
                "premise": "first",
                "status": "draft",
                "bundle": image_digest(),
                "inputs": "context inputs",
                "inputs_digest": config_hash(),
                "seed": 7,
                "criteria": "min_events=30",
                "data_version": data_version(),
                "model_version": "model:price-core@2026-12-12",
                "registry_version": "2026-12-12.2",
                "partition": "strategy_dev",
                "timeframe_secs": 900,
                "counts": {
                    "windows": 3,
                    "marked_windows": 0,
                    "human_marks": 0,
                    "oracle_marks": 0,
                },
                "decision": null,
                "created_at": "2026-11-14T10:00:00Z",
            }),
        ),
        ("POST", ["simulation", "runs", _, "windows"]) => Response::json(
            200,
            &json!([
                { "index": 0, "start": 0, "end": 120, "timeframe_secs": 900 },
                { "index": 1, "start": 121, "end": 240, "timeframe_secs": 900 },
            ]),
        ),
        ("GET", ["simulation", "runs", _, "windows", _, "series"]) => {
            Response::json(200, &series_body())
        }
        ("GET", ["simulation", "runs", _, "windows", _, "chart.svg"]) => {
            Response::bytes(200, "image/svg+xml; charset=utf-8", chart_svg())
        }
        ("GET", ["simulation", "runs", _, "review.pdf"]) => Response::pdf(
            quantrule_api::SIMULATION_REVIEW_DOCUMENT_SCHEMA,
            "simulation-review.pdf",
            crate::support::fixture_pdf(),
        ),
        ("GET", ["simulation", "runs", _, "email", "preview"]) => Response::json(
            200,
            &json!({
                "document_kind": "simulation_review",
                "source_id": "sim-1",
                "baseline_id": null,
                "recipient": "operator@quantrule.test",
                "subject": "QuantRule simulation review sim-1",
                "body_text": "Simulation review fixture body.",
                "message_bytes": 2048,
                "attachments": [{
                    "name": "simulation-review.pdf",
                    "kind": "simulation_review_pdf",
                    "content_type": "application/pdf",
                    "bytes": 1024,
                    "sha256": image_digest(),
                    "included": true,
                    "reason": null,
                }],
                "already_sent": false,
            }),
        ),
        ("POST", ["simulation", "runs", _, "email"]) => Response::json(
            200,
            &json!({
                "sent": true,
                "recipient": "operator@quantrule.test",
                "email_id": "email-sim-1",
                "sent_at": "2026-12-06T12:00:00Z",
                "reason": null,
                "message_bytes": 2048,
                "attachments": [{
                    "name": "simulation-review.pdf",
                    "kind": "simulation_review_pdf",
                    "content_type": "application/pdf",
                    "bytes": 1024,
                    "sha256": image_digest(),
                    "included": true,
                    "reason": null,
                }],
            }),
        ),
        ("GET", ["simulation", "runs", _, "meta"]) => Response::json(200, &meta_body()),
        ("DELETE", ["simulation", "runs", _, "marks", _]) => {
            Response::bytes(204, "application/json", Vec::new())
        }
        ("DELETE", ["simulation", "runs", id]) => Response::json(200, &json!({ "sim_id": id })),
        ("POST", ["simulation", "runs", _, "marks"]) => {
            let body = request.json();
            let mark_id = format!("mark-{}", state.marks.len() + 1);
            let mut mark = body;
            mark["mark_id"] = json!(mark_id);
            mark["marked_time_utc"] = json!("2026-11-14T10:00:00Z");
            mark["origin"] = json!("human");
            state.marks.push(mark);
            Response::json(201, &json!({ "mark_id": mark_id }))
        }
        ("GET", ["simulation", "runs", _, "marks"]) => {
            let origin = request.query.get("origin");
            let marks: Vec<Value> = state
                .marks
                .iter()
                .filter(|mark| {
                    origin.is_none_or(|origin| mark["origin"].as_str() == Some(origin.as_str()))
                })
                .cloned()
                .collect();
            Response::json(200, &json!({ "sim_id": "sim-1", "marks": marks }))
        }
        ("POST", ["simulation", "runs", _, "oracle"]) => Response::json(
            200,
            &json!({
                "sim_id": "sim-1",
                "marks": [
                    {
                        "mark_id": "oracle-1",
                        "chart": "w1",
                        "bar": 12,
                        "marked_time_utc": "2026-11-14T10:00:00Z",
                        "action": "entry",
                        "quality": "good",
                        "side": "long",
                        "origin": "oracle",
                        "note": ""
                    }
                ],
            }),
        ),
        ("GET", ["simulation", "runs", _, "review"]) => Response::json(
            200,
            &json!({
                "sim_id": "sim-1",
                "cells": [
                    {"human": "good", "oracle": "good", "pairs": []},
                    {"human": "good", "oracle": "bad", "pairs": []},
                    {"human": "good", "oracle": "neutral", "pairs": []},
                    {"human": "bad", "oracle": "good", "pairs": []},
                    {"human": "bad", "oracle": "bad", "pairs": []},
                    {"human": "bad", "oracle": "neutral", "pairs": []},
                    {"human": "neutral", "oracle": "good", "pairs": []},
                    {"human": "neutral", "oracle": "bad", "pairs": []},
                    {"human": "neutral", "oracle": "neutral", "pairs": []}
                ],
                "matched": [],
                "agreed": [],
                "disagreed": [],
                "human_only": [],
                "oracle_only": [],
                "windows": []
            }),
        ),
        ("GET", ["simulation", "runs", _, "check"]) => Response::json(
            200,
            &json!({
                "sim_id": "sim-1",
                "event": "signal.ema_pair_cross",
                "event_code": 149,
                "from": "2018-01-01",
                "to": "2022-12-31",
                "cost_bps": 6.0,
                "control_mode": "event",
                "events": 31,
                "mean_net": 0.01,
                "hit_rate": 0.6,
                "control": 60,
                "control_mean_net": 0.0,
                "control_hit_rate": 0.5,
                "positive_half_years": 3,
                "passed": true,
                "failures": [],
                "verdict": "survives",
                "sides": [{ "side": "long", "verdict": "survives", "filter": { "atr_bucket": "ge1" } }],
            }),
        ),
        ("POST", ["simulation", "runs", _, "exit-lab"]) => Response::json(
            200,
            &json!({
                "sim_id": "sim-1",
                "horizon_bars": 60,
                "cost_bps": 6.0,
                "label_window": { "from": "2024-01-01T00:00:00Z", "to": "2024-01-02T00:00:00Z" },
                "check_window": { "from": "2024-01-03T00:00:00Z", "to": "2024-01-04T00:00:00Z" },
                "label_entries": 2,
                "check_entries": 3,
                "label_table": [
                    {
                        "set": "label",
                        "side": "long",
                        "rule": "fixed_2r",
                        "n": 2,
                        "mean_return": 0.0123,
                        "hit_rate": 0.5,
                        "mean_captured": 0.4,
                    }
                ],
                "check_table": [
                    {
                        "set": "check",
                        "side": "short",
                        "rule": "time",
                        "n": 3,
                        "mean_return": -0.004,
                        "hit_rate": 0.3333,
                        "mean_captured": null,
                    }
                ],
                "claim": "descriptive exit comparison; no edge claim",
            }),
        ),
        ("POST", ["simulation", "runs", _, "check"]) => Response::json(
            200,
            &json!({
                "sim_id": "sim-1",
                "event": "signal.ema_pair_cross",
                "event_code": 149,
                "from": "2018-01-01",
                "to": "2022-12-31",
                "cost_bps": 6.0,
                "control_mode": "event",
                "events": 31,
                "mean_net": 0.01,
                "hit_rate": 0.6,
                "control": 60,
                "control_mean_net": 0.0,
                "control_hit_rate": 0.5,
                "positive_half_years": 3,
                "passed": true,
                "failures": [],
                "verdict": "survives",
                "sides": [{ "side": "long", "verdict": "survives", "filter": { "atr_bucket": "ge1" } }],
            }),
        ),
        ("POST", ["simulation", "runs", _, "decision"]) => {
            let body = request.json();
            Response::json(
                201,
                &json!({
                    "sim_id": "sim-1",
                    "decision": body["decision"],
                    "note": body["note"],
                }),
            )
        }
        _ => return None,
    };
    Some(response)
}
