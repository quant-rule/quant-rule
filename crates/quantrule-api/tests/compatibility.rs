//! Backward-compatibility contract fixtures for the public API types.

use quantrule_api::{AnalysisMetric, ImprovementManifest};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/improvement-run-v3.json")).expect("fixture json")
}

#[test]
fn current_analysis_metric_v1_fixture_parses() {
    let metric: AnalysisMetric =
        serde_json::from_str(include_str!("fixtures/analysis-metric-v1.json"))
            .expect("analysis metric");
    assert_eq!(metric.id, "analysis.total_return");
    assert_eq!(metric.status, "available");
    assert_eq!(metric.observations, Some(250));
}

#[test]
fn current_improvement_v3_fixture_parses() {
    let manifest = ImprovementManifest::parse(&fixture()).expect("v3 manifest");
    assert_eq!(manifest.improvement_id, "STRATEGY-2027-01-02-01");
    assert_eq!(manifest.seed, 7);
}

#[test]
fn historical_v2_and_unknown_schemas_are_refused() {
    let mut v2 = fixture();
    v2["schema"] = serde_json::json!("quantrule.improvement-run/v2");
    assert!(ImprovementManifest::parse(&v2).is_err());
    let mut unknown = fixture();
    unknown["schema"] = serde_json::json!("quantrule.improvement-run/v99");
    assert!(ImprovementManifest::parse(&unknown).is_err());
}

#[test]
fn unknown_fields_are_rejected_until_a_new_schema_version() {
    let mut extended = fixture();
    extended["future_additive_field"] = serde_json::json!({"note": "requires a new schema"});
    assert!(ImprovementManifest::parse(&extended).is_err());
}

#[test]
fn missing_seed_and_wrong_tier_partition_fail() {
    let mut missing = fixture();
    missing.as_object_mut().expect("object").remove("seed");
    assert!(ImprovementManifest::parse(&missing).is_err());
    let mut wrong = fixture();
    wrong["partition"] = serde_json::json!("portfolio_holdout");
    assert!(ImprovementManifest::parse(&wrong).is_err());
}
