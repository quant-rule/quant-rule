//! Run lifecycle, report, analysis, and artifact fixtures.

use serde_json::{Value, json};

use crate::support::{
    FixtureState, Request, Response, canonical_digest, config_hash, data_version, image_digest,
    run_id,
};

pub(crate) fn route(
    state: &mut FixtureState,
    request: &Request,
    segments: &[&str],
) -> Option<Response> {
    let response = match (request.method.as_str(), segments) {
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
        ("GET", ["runs", _, "report.pdf"]) => Response::pdf(
            quantrule_api::RUN_REPORT_DOCUMENT_SCHEMA,
            "run-report.pdf",
            crate::support::fixture_pdf(),
        ),
        ("GET", ["runs", _, "email", "preview"]) => Response::json(
            200,
            &json!({
                "document_kind": "run_report",
                "source_id": run_id(),
                "baseline_id": null,
                "recipient": "operator@quantrule.test",
                "subject": format!("QuantRule run {} succeeded", run_id()),
                "body_text": "QuantRule run fixture body.",
                "message_bytes": 2048,
                "attachments": [{
                    "name": "run-report.pdf",
                    "kind": "run_report_pdf",
                    "content_type": "application/pdf",
                    "bytes": 1024,
                    "sha256": canonical_digest(),
                    "included": true,
                    "reason": null,
                }],
                "already_sent": false,
            }),
        ),
        ("GET", ["runs", _, "analysis"]) => Response::json(200, &run_analysis_body()),
        ("GET", ["runs", _, "charts.zip"]) => Response::bytes(
            200,
            "application/zip",
            crate::support::chart_archive::charts_zip(),
        ),
        ("POST", ["runs", _, "email"]) => Response::json(
            200,
            &json!({
                "sent": true,
                "recipient": "operator@quantrule.test",
                "email_id": "email-1",
                "sent_at": "2026-12-06T12:00:00Z",
                "reason": null,
                "message_bytes": 2048,
                "attachments": [{
                    "name": "run-report.pdf",
                    "kind": "run_report_pdf",
                    "content_type": "application/pdf",
                    "bytes": 1024,
                    "sha256": canonical_digest(),
                    "included": true,
                    "reason": null,
                }],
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
        _ => return None,
    };
    Some(response)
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

fn run_analysis_body() -> Value {
    serde_json::from_str(include_str!(
        "../../../../../../tests/fixtures/client-parity/analysis.json"
    ))
    .expect("the shared analysis fixture")
}

fn run_report() -> Value {
    serde_json::from_str(include_str!(
        "../../../../../../tests/fixtures/report-export/report.json"
    ))
    .expect("the shared report fixture")
}

pub(crate) fn run_detail(artifact_digest: &str, artifact_bytes: u64) -> Value {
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
