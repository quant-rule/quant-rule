//! Reject state-filter keys on claim types that do not evaluate them.
//!
//! Only context claims and event magnitude/risk claims consume state filters.
//! Rejecting stray keys here prevents a registered claim from passing
//! validation while its filter is silently ignored by the evaluator.

use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

const STATE_KEYS: [&str; 5] = [
    "state_column",
    "state_values",
    "state_min",
    "state_max",
    "state_all",
];

pub(super) fn reject_state_fields(
    claim: &serde_json::Map<String, Value>,
    label: &str,
    path: &Path,
    root: &Path,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for key in STATE_KEYS {
        if claim.get(key).is_some() {
            diagnostics.push(Diagnostic::path(
                "validation",
                path,
                root,
                format!("{label}.{key} is not supported on this claim type"),
            ));
        }
    }
}
