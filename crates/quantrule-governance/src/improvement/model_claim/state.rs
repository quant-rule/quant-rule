//! Validation of single-reading state filters in model-claim documents.
//!
//! The direct evaluator CLI accepts a custom claims file, so it must apply the
//! same completeness, type, and claim-kind rules as the registry validation
//! checker instead of treating a partial or ignored state filter as valid.

pub(super) struct StateFilter<'a> {
    pub claim_id: &'a str,
    pub claim_kind: &'a str,
    pub claim_type: &'a str,
    pub state_column: Option<&'a str>,
    pub state_values: Option<&'a [f64]>,
    pub state_min: Option<f64>,
    pub state_max: Option<f64>,
    pub state_all: bool,
}

pub(super) fn validate_state_filter(filter: StateFilter<'_>) -> Result<(), String> {
    let StateFilter {
        claim_id,
        claim_kind,
        claim_type,
        state_column,
        state_values,
        state_min,
        state_max,
        state_all,
    } = filter;
    let values_present = state_values.is_some();
    let min_present = state_min.is_some();
    let max_present = state_max.is_some();
    let has_condition = values_present || min_present || max_present;
    let any_state_key = state_column.is_some() || has_condition || state_all;
    let consumes_state = match claim_type {
        "context" => true,
        "magnitude" | "risk" => claim_kind == "event",
        _ => false,
    };
    if !consumes_state {
        if any_state_key {
            return Err(format!(
                "claim {claim_id} state fields are not supported on this claim type"
            ));
        }
        return Ok(());
    }
    if state_all && claim_kind == "event" && claim_type != "context" {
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
        if claim_type == "context" && !state_all {
            return Err(format!("claim {claim_id} needs state_column or state_all"));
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
