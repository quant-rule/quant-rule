//! Published-number comparison for one improvement run.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use quantrule_api::{
    ComparisonRow, CriteriaResult, ErrorCode, ImprovementComparison, ImprovementTier, RunState,
};
use quantrule_service_api::RunRecord;
use serde::Deserialize;
use serde_json::Value;

use super::{
    artifact_json, current_baseline, linked_run, load, parse_run_id, refresh_digest, store,
    store_failure,
};
use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

/// The optional baseline override.
#[derive(Debug, Deserialize)]
pub(crate) struct CompareQuery {
    baseline: Option<String>,
}

const MODEL: &str = "model/report.json";
const PORTFOLIO: &str = "portfolio/metrics.json";

/// Compare the candidate's published numbers with the selected baseline.
pub(crate) async fn compare(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    query: Result<Query<CompareQuery>, QueryRejection>,
) -> Result<axum::Json<ImprovementComparison>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the query is not a comparison filter",
        )
    })?;
    Ok(axum::Json(
        load_comparison(&state, &profile, &id, query.baseline).await?,
    ))
}

/// Build the published-number comparison for one improvement run.
///
/// The JSON route and the PDF document route share this loader, so both
/// compare the candidate with the same selected baseline and note.
pub(crate) async fn load_comparison(
    state: &EvidenceState,
    profile: &quantrule_api::ProfileId,
    id: &str,
    baseline_override: Option<String>,
) -> Result<ImprovementComparison, ApiFailure> {
    let store = store(state)?;
    let detail = load(store.as_ref(), profile, id).await?;
    let detail = refresh_digest(state, store.as_ref(), profile, detail).await?;
    let candidate = linked_run(state, profile, &detail).await?;
    if candidate.status != RunState::Succeeded {
        return Err(failure(
            ErrorCode::ResearchConflict,
            format!(
                "the candidate pipeline run is {}; a comparison needs a succeeded run",
                candidate.status.as_str()
            ),
        ));
    }
    let candidate_digest = candidate.digest.clone().ok_or_else(|| {
        failure(
            ErrorCode::ResearchConflict,
            "the candidate pipeline run has no canonical digest",
        )
    })?;
    let candidate_name = match detail.manifest.tier {
        ImprovementTier::Model => MODEL,
        _ => PORTFOLIO,
    };
    let candidate_json = artifact_json(state, &candidate, candidate_name)
        .await
        .map_err(|message| failure(ErrorCode::ResearchConflict, message))?
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchConflict,
                format!("the candidate run does not publish {candidate_name}"),
            )
        })?;

    let baselines = store
        .baselines(profile.clone())
        .await
        .map_err(store_failure)?;
    let requested = baseline_override.or(detail.manifest.baseline.clone());
    let baseline = match requested {
        Some(id) => baselines
            .iter()
            .find(|row| row.baseline_id == id)
            .cloned()
            .ok_or_else(|| {
                failure(
                    ErrorCode::ResearchNotFound,
                    format!("baseline {id} is unknown"),
                )
            })?,
        None => current_baseline(&baselines, detail.manifest.tier)
            .cloned()
            .ok_or_else(|| {
                failure(
                    ErrorCode::ResearchNotFound,
                    format!(
                        "no accepted {} baseline exists",
                        detail.manifest.tier.as_str()
                    ),
                )
            })?,
    };

    let (baseline_run, baseline_digest, mut note) = baseline_run(state, profile, &baseline).await;
    if baseline_run.is_none() && note.is_none() {
        note = Some(
            "the baseline has no succeeded pipeline run; baseline metrics are unavailable"
                .to_owned(),
        );
    }
    let baseline_json = match baseline_run.as_ref() {
        Some(run) => match artifact_json(state, run, candidate_name).await {
            Ok(Some(value)) => Some(value),
            Ok(None) => {
                note = Some(format!(
                    "the baseline run does not publish {candidate_name}; baseline metrics are unavailable"
                ));
                None
            }
            Err(message) => {
                note = Some(format!("the baseline metrics could not be read: {message}"));
                None
            }
        },
        None => None,
    };
    let rows = match detail.manifest.tier {
        ImprovementTier::Model => model_rows(&candidate_json, baseline_json.as_ref())?,
        _ => portfolio_rows(&candidate_json, baseline_json.as_ref()),
    };
    let (criteria, criteria_note) = criteria_results(
        &detail.manifest.green_criteria,
        &candidate_json,
        detail.manifest.tier,
    );

    Ok(ImprovementComparison {
        improvement_id: detail.improvement_id,
        tier: detail.manifest.tier,
        candidate_run_id: candidate.run_id,
        baseline_id: Some(baseline.baseline_id),
        candidate_digest: Some(candidate_digest),
        baseline_digest,
        rows,
        criteria_note,
        criteria,
        note,
    })
}

fn criteria_results(
    green: &serde_json::Map<String, Value>,
    candidate: &Value,
    tier: ImprovementTier,
) -> (Vec<CriteriaResult>, Option<String>) {
    let Some(specs) = green.get("criteria") else {
        return (
            Vec::new(),
            Some("the manifest has no structured green criteria".to_owned()),
        );
    };
    let Some(specs) = specs.as_array() else {
        return (
            Vec::new(),
            Some("green_criteria.criteria is not an array".to_owned()),
        );
    };
    let mut results = Vec::new();
    for (index, spec) in specs.iter().enumerate() {
        let Some(spec) = spec.as_object() else {
            return (
                Vec::new(),
                Some(format!("green_criteria.criteria[{index}] is not an object")),
            );
        };
        let metric = spec
            .get("metric")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let operator = spec
            .get("operator")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let target = spec.get("target").and_then(Value::as_f64);
        let unit = spec.get("unit").and_then(Value::as_str).unwrap_or_default();
        let Some(target) = target else {
            return (
                Vec::new(),
                Some(format!(
                    "green_criteria.criteria[{index}] has no numeric target"
                )),
            );
        };
        if !matches!(operator, "gte" | "lte" | "gt" | "lt" | "eq") {
            return (
                Vec::new(),
                Some(format!(
                    "green_criteria.criteria[{index}] has an invalid operator"
                )),
            );
        }
        let observed = metric_value(candidate, tier, metric);
        let (passed, reason) = match observed {
            None => (
                false,
                Some(format!("the candidate does not publish {metric}")),
            ),
            Some(value) => {
                let passed = match operator {
                    "gte" => value >= target,
                    "lte" => value <= target,
                    "gt" => value > target,
                    "lt" => value < target,
                    _ => value == target,
                };
                (
                    passed,
                    (!passed).then(|| format!("observed {value} did not meet {operator} {target}")),
                )
            }
        };
        results.push(CriteriaResult {
            metric: metric.to_owned(),
            operator: operator.to_owned(),
            target,
            observed,
            passed,
            reason,
            unit: unit.to_owned(),
        });
    }
    (results, None)
}

fn metric_value(candidate: &Value, tier: ImprovementTier, metric: &str) -> Option<f64> {
    if let Some(value) = candidate.get(metric).and_then(Value::as_f64) {
        return Some(value);
    }
    if tier != ImprovementTier::Model {
        return None;
    }
    let (label, field) = metric.rsplit_once('.')?;
    let frames = candidate
        .pointer("/flat_report/timeframes")
        .and_then(Value::as_array)?;
    let frame = frames.iter().find(|frame| {
        frame
            .get("timeframe_secs")
            .and_then(Value::as_u64)
            .map(timeframe_label)
            .as_deref()
            == Some(label)
    })?;
    number(frame, field)
}

async fn baseline_run(
    state: &EvidenceState,
    profile: &quantrule_api::ProfileId,
    baseline: &quantrule_api::BaselineRecord,
) -> (
    Option<RunRecord>,
    Option<quantrule_api::Digest>,
    Option<String>,
) {
    let store = match super::store(state) {
        Ok(store) => store,
        Err(error) => return (None, None, Some(message(error))),
    };
    let run_id = if let Some(improvement_id) = &baseline.improvement_id {
        match store.get(profile.clone(), improvement_id.clone()).await {
            Ok(Some(record)) => record.pipeline_run_id.map(|id| id.to_string()),
            Ok(None) => None,
            Err(error) => return (None, None, Some(error.to_string())),
        }
    } else {
        baseline.run_id.clone()
    };
    let Some(run_id) = run_id else {
        return (
            None,
            None,
            Some(
                "the baseline is a historical registry row without a pipeline run; baseline metrics are unavailable"
                    .to_owned(),
            ),
        );
    };
    let Some(run_id) = parse_run_id(&run_id) else {
        return (
            None,
            None,
            Some(
                "the baseline names a historical run range, not a pipeline run; baseline metrics are unavailable"
                    .to_owned(),
            ),
        );
    };
    let Some(runs) = state.runs.as_ref() else {
        return (None, None, Some("no run store is configured".to_owned()));
    };
    let record = match runs.get(profile.clone(), run_id.to_string()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return (
                None,
                None,
                Some("the baseline pipeline run is unknown".to_owned()),
            );
        }
        Err(error) => return (None, None, Some(error.to_string())),
    };
    if record.status != RunState::Succeeded {
        return (
            None,
            record.digest.clone(),
            Some(format!(
                "the baseline pipeline run is {}; baseline metrics are unavailable",
                record.status.as_str()
            )),
        );
    }
    let digest = record.digest.clone();
    (Some(record), digest, None)
}

fn message(error: ApiFailure) -> String {
    let (_, body) = error;
    body.0.error.message
}

fn model_rows(
    candidate: &Value,
    baseline: Option<&Value>,
) -> Result<Vec<ComparisonRow>, ApiFailure> {
    let frames = candidate
        .pointer("/flat_report/timeframes")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            failure(
                ErrorCode::ResearchConflict,
                "the candidate report has no flat_report.timeframes",
            )
        })?;
    let baseline_frames = baseline
        .and_then(|value| value.pointer("/flat_report/timeframes"))
        .and_then(Value::as_array)
        .map(|frames| {
            frames
                .iter()
                .filter_map(|frame| {
                    let label = frame
                        .get("timeframe_secs")
                        .and_then(Value::as_u64)
                        .map(timeframe_label)?;
                    Some((label, frame))
                })
                .collect::<BTreeMap<String, &Value>>()
        })
        .unwrap_or_default();
    let fields = [
        "bars",
        "expected_bars",
        "missing_bars",
        "coverage_share",
        "session_expected_bars",
        "session_missing_bars",
        "session_coverage_share",
    ];
    let mut rows = Vec::new();
    for frame in frames {
        let Some(label) = frame
            .get("timeframe_secs")
            .and_then(Value::as_u64)
            .map(timeframe_label)
        else {
            continue;
        };
        let baseline_frame = baseline_frames.get(&label).copied();
        for field in fields {
            let candidate_value = number(frame, field);
            let baseline_value = baseline_frame.and_then(|frame| number(frame, field));
            rows.push(row(
                format!("{label}.{field}"),
                candidate_value,
                baseline_value,
            ));
        }
    }
    Ok(rows)
}

fn portfolio_rows(candidate: &Value, baseline: Option<&Value>) -> Vec<ComparisonRow> {
    let fields = [
        "total_return",
        "max_drawdown",
        "trades",
        "profit_factor",
        "win_rate",
        "exposure",
        "net_pnl",
        "final_equity",
    ];
    fields
        .into_iter()
        .map(|field| {
            row(
                field.to_owned(),
                number(candidate, field),
                baseline.and_then(|value| number(value, field)),
            )
        })
        .collect()
}

fn row(metric: String, candidate: Option<f64>, baseline: Option<f64>) -> ComparisonRow {
    let delta = match (candidate, baseline) {
        (Some(candidate), Some(baseline)) => Some(candidate - baseline),
        _ => None,
    };
    ComparisonRow {
        metric,
        candidate,
        baseline,
        delta,
    }
}

fn number(value: &Value, field: &str) -> Option<f64> {
    let value = value.get(field)?;
    value
        .as_f64()
        .or_else(|| value.as_i64().map(|number| number as f64))
        .or_else(|| value.as_u64().map(|number| number as f64))
}

fn timeframe_label(seconds: u64) -> String {
    match seconds {
        60 => "1m".to_owned(),
        300 => "5m".to_owned(),
        900 => "15m".to_owned(),
        3_600 => "1h".to_owned(),
        14_400 => "4h".to_owned(),
        86_400 => "1d".to_owned(),
        other => format!("{other}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn green(criteria: Value) -> serde_json::Map<String, Value> {
        let mut map = serde_json::Map::new();
        map.insert("criteria".to_owned(), criteria);
        map
    }

    #[test]
    fn a_structured_criterion_passes_and_fails_against_published_numbers() {
        let candidate = serde_json::json!({"profit_factor": 2.0, "max_drawdown": 0.3});
        let (results, note) = criteria_results(
            &green(serde_json::json!([
                {"metric": "profit_factor", "operator": "gte", "target": 1.2, "unit": "ratio"},
                {"metric": "max_drawdown", "operator": "lte", "target": 0.2, "unit": "fraction"}
            ])),
            &candidate,
            ImprovementTier::Strategy,
        );
        assert_eq!(note, None);
        assert_eq!(results.len(), 2);
        assert!(results[0].passed);
        assert!(!results[1].passed);
        assert!(
            results[1]
                .reason
                .as_deref()
                .unwrap_or_default()
                .contains("did not meet")
        );
    }

    #[test]
    fn a_missing_metric_fails_with_a_reason() {
        let (results, note) = criteria_results(
            &green(serde_json::json!([
                {"metric": "profit_factor", "operator": "gte", "target": 1.2}
            ])),
            &serde_json::json!({}),
            ImprovementTier::Portfolio,
        );
        assert_eq!(note, None);
        assert!(!results[0].passed);
        assert_eq!(results[0].observed, None);
        assert!(
            results[0]
                .reason
                .as_deref()
                .unwrap_or_default()
                .contains("does not publish")
        );
    }

    #[test]
    fn a_model_metric_resolves_by_timeframe_label() {
        let candidate = serde_json::json!({
            "flat_report": {
                "timeframes": [
                    {"timeframe_secs": 60, "coverage_share": 0.98},
                    {"timeframe_secs": 300, "coverage_share": 0.95}
                ]
            }
        });
        let (results, note) = criteria_results(
            &green(serde_json::json!([
                {"metric": "1m.coverage_share", "operator": "gte", "target": 0.97}
            ])),
            &candidate,
            ImprovementTier::Model,
        );
        assert_eq!(note, None);
        assert_eq!(results[0].observed, Some(0.98));
        assert!(results[0].passed);
    }

    #[test]
    fn a_legacy_manifest_is_not_scored() {
        let mut map = serde_json::Map::new();
        map.insert("return_target".to_owned(), serde_json::json!(0.1));
        let (results, note) =
            criteria_results(&map, &serde_json::json!({}), ImprovementTier::Strategy);
        assert!(results.is_empty());
        assert!(
            note.as_deref()
                .unwrap_or_default()
                .contains("no structured")
        );
    }
}
