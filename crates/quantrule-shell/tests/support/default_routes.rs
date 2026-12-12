//! The default fixture routes.
//!
//! This module answers the command families that do not need their own
//! fixture module. It reads only the request and the mutable fixture state.

use serde_json::{Value, json};

use super::parity::parity_route;
use super::research;
use super::simulation_fixtures::{chart_svg, meta_body, series_body};
use super::stage_fixture::stage_route;
use super::{
    FixtureState, Request, Response, canonical_digest, config_hash, data_version, image_digest,
    run_id,
};

pub(super) fn handle(state: &mut FixtureState, request: &Request) -> Response {
    let path = request.path.as_str();
    let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();

    if let Some(response) = parity_route(state, request, &segments) {
        return response;
    }

    if path == "/auth/status" && request.method == "GET" {
        return Response::json(
            200,
            &json!({"mode":"accounts","registration":"open","mail_configured":true}),
        );
    }
    if path == "/auth/request" && request.method == "POST" {
        return Response::json(202, &json!({"requested": true}));
    }
    if path == "/auth/verify" && request.method == "POST" {
        return Response::json(
            200,
            &json!({
                "user": {
                    "user_id": "user-alice",
                    "email": "alice@quantrule.test",
                    "email_verified_at": "2026-12-04T00:00:00Z"
                },
                "profiles": [{
                    "profile_id": "default",
                    "name": "Default",
                    "datasets": 1,
                    "runs": 1,
                    "simulations": 1
                }],
                "default_profile": "default",
                "session_token": "qrs_fixture_session_0123456789abcdef"
            }),
        );
    }
    if path == "/auth/session" && request.method == "GET" {
        return Response::json(
            200,
            &json!({
                "user": {
                    "user_id": "user-alice",
                    "email": "alice@quantrule.test",
                    "email_verified_at": "2026-12-04T00:00:00Z"
                },
                "profiles": [{
                    "profile_id": "default",
                    "name": "Default",
                    "datasets": 1,
                    "runs": 1,
                    "simulations": 1
                }],
                "default_profile": "default",
                "session_token": null
            }),
        );
    }
    if path == "/auth/logout" && request.method == "POST" {
        return Response::bytes(204, "text/plain", Vec::new());
    }
    if path == "/account" && matches!(request.method.as_str(), "GET" | "PATCH") {
        return Response::json(
            200,
            &json!({
                "user": {
                    "user_id": "user-alice",
                    "email": "alice@quantrule.test",
                    "email_verified_at": "2026-12-04T00:00:00Z"
                },
                "preferences": {
                    "run_succeeded": true,
                    "run_failed": false,
                    "research_decided": true
                },
                "profiles": [{
                    "profile_id": "default",
                    "name": "Default",
                    "datasets": 1,
                    "runs": 1,
                    "simulations": 1
                }]
            }),
        );
    }
    if path == "/auth/sessions" && request.method == "GET" {
        return Response::json(
            200,
            &json!({"sessions": [
                {
                    "session_id": "session-browser",
                    "kind": "browser",
                    "label": null,
                    "created_at": "2026-12-04T00:00:00Z",
                    "last_used_at": "2026-12-04T02:00:00Z",
                    "expires_at": "2026-12-05T00:00:00Z",
                    "revoked_at": null
                },
                {
                    "session_id": "session-cli",
                    "kind": "cli",
                    "label": null,
                    "created_at": "2026-12-04T00:00:00Z",
                    "last_used_at": null,
                    "expires_at": "2027-01-03T00:00:00Z",
                    "revoked_at": null
                },
                {
                    "session_id": "session-agent",
                    "kind": "api",
                    "label": "agent-seed",
                    "created_at": "2026-12-04T00:00:00Z",
                    "last_used_at": "2026-12-04T01:00:00Z",
                    "expires_at": "2027-01-03T00:00:00Z",
                    "revoked_at": null
                }
            ]}),
        );
    }
    if path.starts_with("/auth/sessions/") && request.method == "DELETE" {
        return Response::bytes(204, "text/plain", Vec::new());
    }
    if path == "/auth/tokens" && request.method == "GET" {
        return Response::json(
            200,
            &json!({"sessions": [{
                "session_id": "session-agent",
                "kind": "api",
                "label": "agent-seed",
                "created_at": "2026-12-04T00:00:00Z",
                "last_used_at": "2026-12-04T01:00:00Z",
                "expires_at": "2027-01-03T00:00:00Z",
                "revoked_at": null
            }]}),
        );
    }
    if path == "/auth/tokens" && request.method == "POST" {
        return Response::json(
            201,
            &json!({
                "token": "qra_fixture_agent_0123456789abcdef",
                "session": {
                    "session_id": "session-parity-agent",
                    "kind": "api",
                    "label": "parity-agent",
                    "created_at": "2026-12-04T00:00:00Z",
                    "last_used_at": null,
                    "expires_at": "2027-03-04T00:00:00Z",
                    "revoked_at": null
                }
            }),
        );
    }
    if path.starts_with("/auth/tokens/") && request.method == "DELETE" {
        return Response::bytes(204, "text/plain", Vec::new());
    }
    if path == "/health" && request.method == "GET" {
        return Response::json(
            200,
            &json!({
                "v": "quantrule.api/v1",
                "state": "degraded",
                "services": [
                    { "name": "postgres", "state": "healthy", "detail": null },
                    { "name": "minio", "state": "degraded", "detail": "slow" },
                ],
                "queue_depth": 2,
                "workers": 1,
                "image_digest": image_digest(),
            }),
        );
    }
    if path == "/version" && request.method == "GET" {
        return Response::json(
            200,
            &json!({
                "product": "1.0.0",
                "api": "quantrule.api/v1",
                "image_digest": image_digest(),
                "contracts": [["api", "quantrule.api/v1"]],
                "client_contract": quantrule_api::client_contract_hash::CLIENT_CONTRACT_HASH,
            }),
        );
    }

    if path == "/programme" && request.method == "GET" {
        return Response::json(
            200,
            &json!({
                "schema": "quantrule.programme/v1",
                "programme_id": "PROGRAM-2026-11-04-04",
                "title": "V5 Model Program",
                "status": "closed",
                "premise": "a multi-day horizon may absorb cost",
                "economic_rationale": "cost is per trade",
                "tier": "model",
                "frozen": ["data", "strategy", "execution", "portfolio", "analytics"],
                "partitions": [
                    { "name": "model_dev", "from": "2018-01-01", "to": "2020-12-31", "use": "development" }
                ],
                "budget": { "max_parallel_cells": 1, "iteration_cap": 1, "holdout": "closed" },
                "cells": [
                    { "cell_id": "CELL-01", "hypothesis": "a trend continues", "family": "type 3", "primary": true }
                ],
                "charter": "docs/governance/2026-11-04/v5-program-charter.md",
                "adr": "docs/adr/2026-12-02/1415-programme-view.md",
                "links": {
                    "iterations_used": 1,
                    "runs": [
                        {
                            "improvement_id": "MODEL-2026-11-17-01",
                            "tier": "model",
                            "state": "submitted",
                            "decision": null,
                            "created_at": "2026-11-17T00:00:00Z",
                            "submitted_at": "2026-11-17T00:05:00Z",
                            "decided_at": null
                        }
                    ],
                    "baselines": [
                        {
                            "baseline_id": "MODEL-2026-11-04-04..05",
                            "tier": "model",
                            "run_id": "MODEL-2026-11-04-04..05",
                            "improvement_id": null,
                            "accepted_by": "Human",
                            "accepted_on": "2026-11-04",
                            "scope": "1m, 4 ATR over 20 bars",
                            "supersedes": null,
                            "created_at": "2026-11-04T00:00:00Z"
                        }
                    ]
                }
            }),
        );
    }

    if path == "/overview" && request.method == "GET" {
        return Response::json(
            200,
            &json!({
                "counts": {
                    "active_runs": 1,
                    "recent_results": 1,
                    "pending_decisions": 1,
                    "baselines": 1,
                    "datasets": 1
                },
                "active_runs": [{
                    "run_id": run_id(),
                    "status": "running",
                    "config_id": "cfg_abc",
                    "data_version": data_version(),
                    "submitted_at": "2026-11-17T00:00:00Z",
                    "elapsed_ms": null
                }],
                "recent_results": [{
                    "run_id": canonical_digest(),
                    "status": "succeeded",
                    "config_id": "cfg_abc",
                    "data_version": data_version(),
                    "submitted_at": "2026-11-16T00:00:00Z",
                    "elapsed_ms": 1200
                }],
                "pending_decisions": [{
                    "improvement_id": "MODEL-2026-11-17-01",
                    "tier": "model",
                    "state": "submitted",
                    "submitted_at": "2026-11-17T00:05:00Z"
                }],
                "baselines": [{
                    "baseline_id": "MODEL-2026-11-04-04..05",
                    "tier": "model",
                    "run_id": "MODEL-2026-11-04-04..05",
                    "improvement_id": null,
                    "accepted_by": "Human",
                    "accepted_on": "2026-11-04",
                    "scope": "1m, 4 ATR over 20 bars",
                    "supersedes": null,
                    "created_at": "2026-11-04T00:00:00Z"
                }],
                "latest_datasets": [{
                    "data_version": data_version(),
                    "name": "candles.csv",
                    "candles": 3,
                    "first_bar": 1_704_067_200,
                    "last_bar": 1_704_067_320,
                    "bytes": 96
                }]
            }),
        );
    }

    if path == "/operations" && request.method == "GET" {
        return Response::json(
            200,
            &json!({
                "stage_retention_days": 30,
                "stage_store": true,
                "last_cleanup": {
                    "completed_utc": "2026-11-30T00:00:00Z",
                    "stages_removed": 2,
                    "objects_removed": 3,
                    "error": null,
                },
            }),
        );
    }

    if !matches!(path, "/profiles" | "/health" | "/version") {
        let profile = request.header("x-quantrule-profile").unwrap_or("");
        if !state
            .profiles
            .iter()
            .any(|item| item["profile_id"].as_str() == Some(profile))
        {
            return Response::error(
                404,
                "profile.not_found",
                &format!("profile {profile} is unknown"),
            );
        }
    }

    if let Some(response) = super::artifact_fixture::route(request, &segments) {
        return response;
    }
    if let Some(response) = stage_route(request, &segments) {
        return response;
    }
    if let Some(response) = research::route(request, &segments) {
        return response;
    }

    match (request.method.as_str(), segments.as_slice()) {
        ("GET", ["profiles"]) => Response::json(200, &Value::Array(state.profiles.clone())),
        ("POST", ["profiles"]) => {
            let body = request.json();
            let id = body["profile_id"].as_str().unwrap_or("").to_owned();
            if let Some(existing) = state.profiles.iter().find(|item| item["profile_id"] == id) {
                return Response::json(200, existing);
            }
            state.next_profile += 1;
            let created = json!({
                "profile_id": id,
                "name": body["name"],
                "datasets": 0,
                "runs": 0,
                "simulations": 0,
            });
            state.profiles.push(created.clone());
            Response::json(201, &created)
        }
        ("GET", ["catalog", "datasets"]) => {
            Response::json(200, &json!([dataset_summary("candles.csv")]))
        }
        ("POST", ["catalog", "datasets"]) | ("POST", ["catalog", "datasets", "tolerant"]) => {
            let name = request
                .query
                .get("name")
                .cloned()
                .unwrap_or_else(|| String::from("upload.csv"));
            let mut record = json!({
                "summary": dataset_summary(&name),
                "object_key": format!("datasets/{}", quantrule_api::Digest::sha256(&request.body)),
                "sha256": data_version(),
                "quality": null,
                "created_at": "2026-11-14T00:00:00Z",
            });
            if path.ends_with("/tolerant") {
                record["quality"] = json!({
                    "rows_read": 8,
                    "accepted": 4,
                    "rejected": 4,
                    "duplicates": 1,
                    "out_of_order": 1,
                    "invalid": 2,
                    "skipped": [
                        { "line": 4, "reason": "duplicate" },
                        { "line": 5, "reason": "misaligned" },
                    ],
                });
            }
            Response::json(201, &record)
        }
        ("GET", ["catalog", "datasets", _]) => Response::json(
            200,
            &json!({
                "summary": dataset_summary("candles.csv"),
                "object_key": format!("datasets/{}", data_version()),
                "sha256": data_version(),
                "quality": null,
                "created_at": "2026-11-14T00:00:00Z",
            }),
        ),
        ("GET", ["catalog", "configs"]) => Response::json(
            200,
            &json!([
                {
                    "config_id": "cfg_abc",
                    "name": "run",
                    "origin": "repository",
                    "valid": true,
                    "message": null,
                    "config_hash": config_hash(),
                },
                {
                    "config_id": "cfg_bad",
                    "name": "broken",
                    "origin": "upload",
                    "valid": false,
                    "message": "portfolio.initial_cash must be positive",
                    "config_hash": null,
                }
            ]),
        ),
        ("GET", ["catalog", "configs", _]) => Response::json(200, &config_detail()),
        ("POST", ["catalog", "configs"]) => Response::json(
            200,
            &json!({
                "config_id": "cfg_abc",
                "name": "run",
                "origin": "upload",
                "valid": true,
                "message": null,
                "config_hash": config_hash(),
            }),
        ),
        ("POST", ["runs", id, "archive"]) => Response::json(
            200,
            &json!({
                "run_id": id,
                "status": "failed",
                "config_id": "cfg_abc",
                "data_version": data_version(),
                "submitted_at": "2026-11-13T12:00:00Z",
                "elapsed_ms": null,
                "archived_at": "2026-11-20T00:00:00Z",
            }),
        ),
        ("DELETE", ["runs", id]) if *id == format!("sha256:{}", "f".repeat(64)) => Response::error(
            409,
            "history.protected",
            "a succeeded run is evidence and cannot be erased",
        ),
        ("DELETE", ["runs", id]) => Response::json(200, &json!({ "record_id": id, "bytes": 0 })),
        ("GET", ["runs"]) => Response::json(
            200,
            &json!([{
                "run_id": run_id(),
                "status": "succeeded",
                "config_id": "cfg_abc",
                "data_version": data_version(),
                "submitted_at": "2026-11-13T12:00:00Z",
                "elapsed_ms": 1_200,
            }]),
        ),
        ("POST", ["runs"]) => Response::json(
            202,
            &json!({ "run_id": run_id(), "status": "queued", "created": true }),
        ),
        ("GET", ["runs", id]) if id.starts_with("sha256:9") => {
            Response::error(404, "run.not_found", "run is unknown")
        }
        ("GET", ["runs", _, "annotations"]) => Response::json(
            200,
            &json!({
                "run_id": run_id(),
                "versions": state.annotations,
            }),
        ),
        ("POST", ["runs", _, "annotations"]) => {
            let body = request.json();
            let row = json!({
                "run_id": run_id(),
                "version": state.annotations.len() + 1,
                "owner": "default",
                "note": body["note"],
                "tags": body["tags"],
                "created_at": "2026-12-02T00:00:00Z",
            });
            state.annotations.insert(0, row.clone());
            Response::json(201, &row)
        }
        ("GET", ["runs", _]) => {
            if state.watch_states.is_empty() {
                Response::json(200, &state.run_detail)
            } else {
                let next = state.watch_states.remove(0);
                Response::json(200, &next)
            }
        }
        ("POST", ["runs", _, "cancel"]) => {
            let mut detail = state.run_detail.clone();
            detail["status"] = json!("cancelled");
            Response::json(202, &detail)
        }
        ("GET", ["runs", _, "digest"]) => Response::json(
            200,
            &json!({ "run_id": run_id(), "digest": canonical_digest() }),
        ),
        ("GET", ["runs", _, "report"]) => Response::json(200, &run_report()),
        ("GET", ["runs", _, "analysis"]) => Response::json(200, &run_analysis_body()),
        ("GET", ["runs", _, "charts.zip"]) => {
            Response::bytes(200, "application/zip", super::chart_archive::charts_zip())
        }
        ("POST", ["runs", _, "email"]) => Response::json(
            200,
            &json!({
                "sent": true,
                "recipient": "operator@quantrule.test",
                "email_id": "email-1",
                "sent_at": "2026-12-06T12:00:00Z",
                "reason": null,
            }),
        ),
        ("GET", ["runs", _, "trades"]) => Response::json(200, &run_trades()),
        ("GET", ["runs", _, "equity"]) => Response::json(200, &run_equity()),
        ("GET", ["runs", _, "compare"]) => Response::json(200, &run_comparison()),
        ("GET", ["runs", _, "artifacts", ..]) => Response::bytes(
            200,
            "application/octet-stream",
            state.artifact_bytes.clone(),
        ),
        ("GET", ["inspect", "candles"]) => Response::json(200, &dataset_summary("candles.csv")),
        ("GET", ["inspect", "coverage"]) => Response::json(200, &coverage_report()),
        ("GET", ["inspect", "timeframes"]) => Response::json(
            200,
            &json!({
                "data_version": data_version(),
                "timeframes": [
                    { "timeframe": "1m", "bars": 3, "partial_buckets": 0, "first_bar": 1_704_067_200, "last_bar": 1_704_067_320 },
                    { "timeframe": "5m", "bars": 1, "partial_buckets": 1, "first_bar": 1_704_067_200, "last_bar": 1_704_067_200 },
                    { "timeframe": "15m", "bars": 0, "partial_buckets": 1, "first_bar": null, "last_bar": null },
                ],
            }),
        ),
        ("GET", ["inspect", "events"]) => Response::json(
            200,
            &json!({
                "data_version": data_version(),
                "timeframe": request.query.get("timeframe").cloned().unwrap_or_default(),
                "events": [
                    { "type": 1, "source": 2, "bar": 10 },
                    { "type": 2, "source": 3, "bar": 11 },
                ],
            }),
        ),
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
                "registry_version": "2026-12-12.1",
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
        _ => Response::error(
            404,
            "test.unhandled",
            &format!("{} {} is not fixtured", request.method, path),
        ),
    }
}

fn dataset_summary(name: &str) -> Value {
    json!({
        "data_version": data_version(),
        "name": name,
        "candles": 3,
        "first_bar": 1_704_067_200,
        "last_bar": 1_704_067_320,
        "bytes": 96,
    })
}

fn run_comparison() -> Value {
    json!({
        "candidate_run_id": run_id(),
        "baseline_run_id": run_id(),
        "candidate_status": "succeeded",
        "baseline_status": "succeeded",
        "available": true,
        "note": null,
        "rows": [
            { "metric": "total_return", "candidate": 0.02, "baseline": 0.01, "delta": 0.01, "direction": "higher" },
            { "metric": "max_drawdown", "candidate": 0.01, "baseline": 0.02, "delta": -0.01, "direction": "lower" }
        ]
    })
}

fn run_trades() -> Value {
    json!({
        "run_id": run_id(),
        "status": "succeeded",
        "available": true,
        "note": null,
        "total": 1,
        "limit": 100,
        "trades": [{
            "trade_id": 1,
            "side": "long",
            "quantity": 2.0,
            "entry_bar": 10,
            "entry_time": "2023-11-14T22:13:20Z",
            "entry_price": 100.0,
            "exit_bar": 20,
            "exit_time": "2023-11-14T22:28:20Z",
            "exit_price": 110.0,
            "gross_pnl": 20.0,
            "execution_fees": 1.0,
            "commission": 2.0,
            "funding": 0.5,
            "net_pnl": 16.5,
            "return_fraction": 0.00165,
            "hold_bars": 10,
            "exit_reason": "target"
        }]
    })
}

fn run_equity() -> Value {
    json!({
        "run_id": run_id(),
        "status": "succeeded",
        "available": true,
        "note": null,
        "points": [
            { "date": "2023-11-14T22:13:20Z", "cash": 9000.0, "position_value": 1000.0, "equity": 10000.0, "peak_equity": 10000.0, "drawdown": 0.0 },
            { "date": "2023-11-15T22:13:20Z", "cash": 9200.0, "position_value": 1100.0, "equity": 10300.0, "peak_equity": 10300.0, "drawdown": 0.0 }
        ]
    })
}

fn config_detail() -> Value {
    json!({
        "summary": {
            "config_id": "cfg_abc",
            "name": "run",
            "origin": "repository",
            "valid": true,
            "message": null,
            "config_hash": config_hash(),
        },
        "created_at": "2026-11-14T00:00:00Z",
        "run": { "schema": "quantrule.run/v4", "model_id": "model:price-core@2026-12-12" },
        "data": { "data_version": "test:v1", "source": { "kind": "csv" } },
        "model": { "schema": "quantrule.model/v4" },
        "execution": { "fee_rate": 0.0 },
        "portfolio": { "initial_cash": 10000.0 },
        "strategy": null,
        "references": []
    })
}

fn coverage_report() -> Value {
    json!({
        "data_version": data_version(),
        "first_bar": 1_704_067_200,
        "last_bar": 1_704_067_320,
        "timeframes": [
            { "timeframe": "1m", "bars": 3, "partial_buckets": 0, "gaps": 0, "missing": 0, "coverage_share": 1.0, "first_bar": 1_704_067_200, "last_bar": 1_704_067_320 }
        ],
        "partitions": [
            { "partition": "strategy_validation", "from": "2024-01-01", "to": "2024-12-31", "overlap_from": "2024-01-01T00:00:00Z", "overlap_to": "2024-01-02T00:00:00Z", "overlap_days": 1, "covered": true }
        ],
        "holdout_covered": false,
        "excluded_2023": false
    })
}

fn run_analysis_body() -> Value {
    serde_json::from_str(include_str!(
        "../../../../tests/fixtures/client-parity/analysis.json"
    ))
    .expect("the shared analysis fixture")
}

fn run_report() -> Value {
    json!({
        "run_id": run_id(),
        "status": "succeeded",
        "data_version": data_version(),
        "config_hash": config_hash(),
        "model_artifact_id": null,
        "digest": canonical_digest(),
        "available": true,
        "note": null,
        "metrics": {
            "initial_cash": 10_000.0,
            "final_equity": 10_200.0,
            "total_return": 0.02,
            "realized_pnl": 200.0,
            "unrealized_pnl": 0.0,
            "gross_pnl": 210.0,
            "net_pnl": 200.0,
            "execution_fees": 5.0,
            "commission": 5.0,
            "funding_paid": 0.0,
            "funding_received": 0.0,
            "max_drawdown": 0.01,
            "max_drawdown_duration_bars": 3,
            "trades": 2,
            "wins": 1,
            "losses": 1,
            "win_rate": 0.5,
            "profit_factor": 2.0,
            "average_trade": 100.0,
            "average_hold_bars": 4.0,
            "exposure": null,
            "halted": false,
            "monthly_returns": [
                { "year": 2026, "month": 12, "return_fraction": 0.02 }
            ]
        }
    })
}

pub(super) fn run_detail(artifact_digest: &str, artifact_bytes: u64) -> Value {
    json!({
        "run_id": run_id(),
        "status": "succeeded",
        "owner": "default",
        "config_id": "cfg_abc",
        "stages": [
            { "name": "data", "state": "done", "elapsed_ms": 1_200 },
            { "name": "model", "state": "done", "elapsed_ms": 2_400 },
            { "name": "backtest", "state": "done", "elapsed_ms": 3_600 },
            { "name": "evidence", "state": "done", "elapsed_ms": 120 },
        ],
        "provenance": {
            "data_version": data_version(),
            "config_hash": config_hash(),
            "model_version": "model:price-core@2026-12-12",
            "image_digest": image_digest(),
        },
        "artifacts": [
            { "name": "results.json", "bytes": artifact_bytes, "sha256": artifact_digest }
        ],
        "digest": canonical_digest(),
        "error": null,
    })
}
