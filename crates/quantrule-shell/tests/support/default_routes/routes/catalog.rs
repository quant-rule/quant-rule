//! Profile, catalog, and inspection fixtures.

use serde_json::{Value, json};

use crate::support::{FixtureState, Request, Response, config_hash, data_version};

pub(crate) fn route(
    state: &mut FixtureState,
    request: &Request,
    path: &str,
    segments: &[&str],
) -> Option<Response> {
    let response = match (request.method.as_str(), segments) {
        ("GET", ["profiles"]) => Response::json(200, &Value::Array(state.profiles.clone())),
        ("POST", ["profiles"]) => {
            let body = request.json();
            let id = body["profile_id"].as_str().unwrap_or("").to_owned();
            if let Some(existing) = state.profiles.iter().find(|item| item["profile_id"] == id) {
                return Some(Response::json(200, existing));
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
            let mut rows = Vec::with_capacity(state.dataset_count);
            for index in 0..state.dataset_count {
                let name = if index == 0 {
                    "candles.csv".to_owned()
                } else {
                    format!("candles-{index}.csv")
                };
                let mut row = dataset_summary(&name);
                if index > 0 {
                    row["data_version"] = json!(format!("sha256:{index:064x}"));
                }
                rows.push(row);
            }
            Response::json(200, &Value::Array(rows))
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
        _ => return None,
    };
    Some(response)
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
            { "partition": "strategy_validation", "from": "2024-01-01", "to": "2024-12-31", "overlap_from": "2024-01-01T00:00:00Z", "overlap_to": "2024-01-02T00:00:00Z", "overlap_days": 1, "covered": true, "instruments": ["BTCUSD", "ETHUSD", "XAUUSD"] },
            { "partition": "portfolio_holdout", "from": "2025-01-01", "to": "2025-12-31", "overlap_from": null, "overlap_to": null, "overlap_days": 0, "covered": false, "instruments": ["BTCUSD", "EURUSD"] }
        ],
        "holdout_covered": false,
        "excluded_2023": false
    })
}
