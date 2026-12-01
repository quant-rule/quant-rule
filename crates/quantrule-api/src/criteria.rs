//! The green-criteria schema and its published scorecard.
//!
//! A manifest may carry a structured `criteria` array. Validation is part of
//! the manifest contract; evaluation belongs to the comparison route. A legacy
//! free-form object is accepted for reproduction but is not scored.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::improvement::ImprovementManifestError;

/// One green-criterion evaluation against the candidate's published numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CriteriaResult {
    /// The published metric name.
    pub metric: String,
    /// `gte`, `lte`, `gt`, `lt`, or `eq`.
    pub operator: String,
    /// The pre-registered target.
    pub target: f64,
    /// The candidate value, when published.
    pub observed: Option<f64>,
    /// Whether the criterion passed.
    pub passed: bool,
    /// Why it failed or could not be evaluated.
    pub reason: Option<String>,
    /// The criterion's unit, or an empty string.
    pub unit: String,
}

pub(crate) fn validate_green_criteria(
    criteria: &serde_json::Map<String, Value>,
) -> Result<(), ImprovementManifestError> {
    let Some(specs) = criteria.get("criteria") else {
        return Ok(());
    };
    let specs = specs.as_array().ok_or_else(|| {
        ImprovementManifestError("green_criteria.criteria must be an array".to_owned())
    })?;
    if specs.is_empty() {
        return Err(ImprovementManifestError(
            "green_criteria.criteria must not be empty".to_owned(),
        ));
    }
    for (index, spec) in specs.iter().enumerate() {
        let spec = spec.as_object().ok_or_else(|| {
            ImprovementManifestError(format!(
                "green_criteria.criteria[{index}] must be an object"
            ))
        })?;
        let metric = spec
            .get("metric")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if metric.trim().is_empty() {
            return Err(ImprovementManifestError(format!(
                "green_criteria.criteria[{index}].metric must be a non-empty string"
            )));
        }
        let operator = spec
            .get("operator")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !matches!(operator, "gte" | "lte" | "gt" | "lt" | "eq") {
            return Err(ImprovementManifestError(format!(
                "green_criteria.criteria[{index}].operator must be gte, lte, gt, lt, or eq"
            )));
        }
        let Some(target) = spec.get("target").and_then(Value::as_f64) else {
            return Err(ImprovementManifestError(format!(
                "green_criteria.criteria[{index}].target must be a number"
            )));
        };
        if !target.is_finite() {
            return Err(ImprovementManifestError(format!(
                "green_criteria.criteria[{index}].target must be finite"
            )));
        }
        if let Some(unit) = spec.get("unit")
            && !unit.is_string()
        {
            return Err(ImprovementManifestError(format!(
                "green_criteria.criteria[{index}].unit must be a string"
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn structured() -> serde_json::Map<String, Value> {
        serde_json::json!({
            "criteria": [
                {"metric": "profit_factor", "operator": "gte", "target": 1.2, "unit": "ratio"},
                {"metric": "max_drawdown", "operator": "lte", "target": 0.2, "unit": "fraction"}
            ]
        })
        .as_object()
        .expect("object")
        .clone()
    }

    #[test]
    fn a_structured_scorecard_validates() {
        assert!(validate_green_criteria(&structured()).is_ok());
    }

    #[test]
    fn a_legacy_object_is_accepted_but_not_structured() {
        let legacy = serde_json::json!({"return_target": 0.1});
        assert!(validate_green_criteria(legacy.as_object().expect("object")).is_ok());
    }

    #[test]
    fn a_missing_metric_or_bad_operator_is_refused() {
        let mut missing = structured();
        missing["criteria"] = serde_json::json!([{"operator": "gte", "target": 1.0}]);
        assert!(validate_green_criteria(&missing).is_err());

        let mut bad = structured();
        bad["criteria"] = serde_json::json!([
            {"metric": "profit_factor", "operator": "around", "target": 1.0}
        ]);
        assert!(validate_green_criteria(&bad).is_err());
    }

    #[test]
    fn an_empty_scorecard_is_refused() {
        let mut empty = structured();
        empty["criteria"] = serde_json::json!([]);
        assert!(validate_green_criteria(&empty).is_err());
    }
}
