//! Validation of single-reading state filters in model-claim documents.
//!
//! The direct evaluator CLI accepts a custom claims file, so it must apply the
//! same completeness and type rules as the registry validation checker instead
//! of treating a partial state filter as an unconditional match.

pub(super) fn validate_state_filter(
    claim_id: &str,
    claim_kind: &str,
    state_column: Option<&str>,
    state_values: Option<&[f64]>,
    state_min: Option<f64>,
    state_max: Option<f64>,
    state_all: bool,
) -> Result<(), String> {
    let values_present = state_values.is_some();
    let min_present = state_min.is_some();
    let max_present = state_max.is_some();
    let has_condition = values_present || min_present || max_present;
    if state_all && claim_kind == "event" {
        return Err(format!(
            "claim {claim_id} state_all is not supported on an event claim"
        ));
    }
    if state_all && state_column.is_some() {
        return Err(format!(
            "claim {claim_id} must not mix state_column with state_all"
        ));
    }
    if state_all && has_condition {
        return Err(format!(
            "claim {claim_id} must not mix state_all with state_values or state_min/state_max"
        ));
    }
    if state_column.is_none() {
        if has_condition {
            return Err(format!(
                "claim {claim_id} state_values and state_min/state_max require state_column"
            ));
        }
        return Ok(());
    }
    if values_present && (min_present || max_present) {
        return Err(format!(
            "claim {claim_id} must not mix state_values with state_min/state_max"
        ));
    }
    if !state_all && !has_condition {
        return Err(format!(
            "claim {claim_id} needs state_values or a state bound"
        ));
    }
    if let (Some(minimum), Some(maximum)) = (state_min, state_max)
        && minimum > maximum
    {
        return Err(format!(
            "claim {claim_id} state_min must not exceed state_max"
        ));
    }
    Ok(())
}
