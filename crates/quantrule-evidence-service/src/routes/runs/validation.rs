//! Submission validation shared by the run and research routes.

use quantrule_api::ErrorCode;
use quantrule_service_api::ConfigBundle;

use crate::routes::{ApiFailure, failure};

/// Refuse a new run that cites a pack the lifecycle does not allow.
///
/// The check is on submission only. A run that already recorded the reference
/// keeps its lineage readable after the pack is retired.
pub(super) fn require_frozen_packs(config: &ConfigBundle) -> Result<(), ApiFailure> {
    for reference in &config.references {
        if reference.kind.pack_kind().is_none() {
            continue;
        }
        let Some(pack) = &reference.pack else {
            return Err(failure(
                ErrorCode::PackInvalid,
                format!("pack {} has no lifecycle provenance", reference.id),
            ));
        };
        if !pack.state.allows_new_runs() {
            return Err(failure(
                ErrorCode::PackInvalid,
                format!(
                    "pack {} is {}; a new run requires a frozen pack",
                    reference.id, pack.state
                ),
            ));
        }
    }
    Ok(())
}
