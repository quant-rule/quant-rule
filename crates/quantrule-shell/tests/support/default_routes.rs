//! The default fixture routes.
//!
//! This module answers the command families that do not need their own
//! fixture module. It reads only the request and the mutable fixture state.

use serde_json::json;

use super::parity::parity_route;
use super::research;
use super::stage_fixture::stage_route;
use super::{
    FixtureState, Request, Response, canonical_digest, data_version, digest, image_digest, run_id,
};

mod routes;

pub(super) use routes::runs::run_detail;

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
    if matches!(path, "/health" | "/ready") && request.method == "GET" {
        if path == "/ready" && state.readiness_down {
            return Response::json(
                503,
                &json!({
                    "v": "quantrule.api/v1",
                    "service": "gateway",
                    "state": "down",
                    "services": [
                        { "name": "data", "state": "down", "detail": "connection refused" },
                    ],
                    "queue_depth": 0,
                    "workers": 0,
                    "image_digest": image_digest(),
                }),
            );
        }
        return Response::json(
            200,
            &json!({
                "v": "quantrule.api/v1",
                "service": "gateway",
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

    if path == "/model/elpm/report" && request.method == "GET" {
        let unavailable = request.query.get("bar").is_some_and(|bar| bar == "0");
        let data_version = request
            .query
            .get("data_version")
            .cloned()
            .unwrap_or_else(data_version);
        let timeframe = request
            .query
            .get("timeframe")
            .cloned()
            .unwrap_or_else(|| "5m".to_owned());
        let mut readings = Vec::new();
        for index in 0..70 {
            let mass = if unavailable {
                None
            } else if index == 0 {
                Some("0")
            } else {
                Some("500")
            };
            readings.push(json!({
                "name": format!("reading_{index}"),
                "mass_units": mass,
            }));
        }
        let mut out_of_range = Vec::new();
        for index in 0..10 {
            let mass = if unavailable {
                None
            } else if index == 9 {
                Some("25")
            } else {
                Some("0")
            };
            out_of_range.push(json!({
                "name": format!("out_of_range_{index}"),
                "mass_units": mass,
            }));
        }
        let distribution = if unavailable {
            Vec::new()
        } else {
            vec![json!({
                "side_code": 1,
                "leverage_scenario_id": "5x",
                "price_bin_index": -3,
                "pressure_mass_units": "5"
            })]
        };
        return Response::json(
            200,
            &json!({
                "schema": "quantrule.elpm-report/v1",
                "model_version": "model:liquidation-pressure@2026-12-20",
                "data_version": data_version,
                "timeframe": timeframe,
                "timeframe_secs": if timeframe == "1h" { 3600 } else { 300 },
                "as_of_bar_index": 2,
                "as_of_timestamp": 1704067500,
                "available": !unavailable,
                "unavailable_reason_code": if unavailable { Some(1) } else { None },
                "distribution_coverage_code": if unavailable { None } else { Some(2) },
                "reference_close": if unavailable { None } else { Some(100.0) },
                "window_start_bar_index": if unavailable { None } else { Some(0) },
                "window_end_bar_index": if unavailable { None } else { Some(2) },
                "lookback": 3,
                "grid": {
                    "k_min": -10,
                    "k_max": 10,
                    "anchor": 100.0,
                    "multiplier": 1.0025,
                    "price_scale": 10000,
                    "mass_scale": 100,
                    "boundary_count": 21,
                    "bin_count": 20,
                    "grid_hash": digest('9'),
                },
                "readings": readings,
                "out_of_range": out_of_range,
                "distribution": distribution,
                "distribution_schema": "quantrule.elpm-distribution/v1"
            }),
        );
    }
    if path == "/models" && request.method == "GET" {
        return Response::json(
            200,
            &json!({
                "schema": "quantrule.model-portfolio-view/v1",
                "registry_version": "2026-12-24.1",
                "models": [{
                    "line": "trend",
                    "area": "trend",
                    "executable": true,
                    "indicators": ["ema", "supertrend"],
                    "owned_events": ["signal.ema_pair_cross", "signal.supertrend_flip"],
                    "computation_inputs": ["close"],
                    "claims": [{
                        "claim_id": "CLM-0237",
                        "subject": "signal.supertrend_flip",
                        "kind": "event",
                        "claim_type": "direction",
                        "metric": "barrier_net",
                        "trust_grade": null,
                        "acceptance_status": "not_accepted",
                        "predictive_status": "pending",
                        "eligible": false,
                        "model_version": "model:trend@2026-12-17",
                        "owner_model": "trend",
                        "timeframes": ["1h"]
                    }],
                    "eligible_claims": 0,
                    "total_claims": 1
                }],
                "baselines": [{
                    "baseline_id": "MODEL-2026-12-24-01",
                    "tier": "model",
                    "run_id": "MODEL-2026-12-24-01",
                    "improvement_id": null,
                    "accepted_by": "Human",
                    "accepted_on": "2026-12-24",
                    "scope": "magnitude claim set",
                    "supersedes": "MODEL-2026-12-15-01",
                    "model_version": "model:price-core@2026-12-24",
                    "created_at": "2026-12-24T00:00:00Z"
                }]
            }),
        );
    }
    if let Some(config_id) = path.strip_prefix("/models/selection/")
        && request.method == "GET"
    {
        return Response::json(
            200,
            &json!({
                "schema": "quantrule.model-selection-view/v1",
                "config_id": config_id,
                "strategy_id": "strategy:trend-test@2026-12-17",
                "selection_digest": digest('f'),
                "selected_models": [{
                    "model_id": "model:trend@2026-12-17",
                    "owner_model": "trend",
                    "baseline_ref": "MODEL-TREND-TEST-01",
                    "executable": true,
                    "claim_ids": ["CLM-0237"],
                    "claims": [{
                        "claim_id": "CLM-0237",
                        "subject": "signal.supertrend_flip",
                        "kind": "event",
                        "claim_type": "direction",
                        "metric": "barrier_net",
                        "trust_grade": null,
                        "acceptance_status": "not_accepted",
                        "predictive_status": "pending",
                        "eligible": false,
                        "model_version": "model:trend@2026-12-17",
                        "owner_model": "trend",
                        "timeframes": ["1h"]
                    }],
                    "eligible_claims": 0,
                    "total_claims": 1
                }]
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

    if !matches!(path, "/profiles" | "/health" | "/ready" | "/version") {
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
    if let Some(response) = routes::catalog::route(state, request, path, &segments) {
        return response;
    }
    if let Some(response) = routes::runs::route(state, request, &segments) {
        return response;
    }
    if let Some(response) = routes::simulation::route(state, request, &segments) {
        return response;
    }

    Response::error(
        404,
        "test.unhandled",
        &format!("{} {} is not fixtured", request.method, path),
    )
}
