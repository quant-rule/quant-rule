//! The one-shot access key and the rerun identity.
//!
//! The key is the hypothesis for a validation partition and one shared key for
//! the portfolio holdout, so changing the hypothesis cannot buy a second
//! holdout. The rerun identity ignores the server-assigned id and creation time,
//! so a byte-identical determinism rerun returns the first record.

use quantrule_api::{ImprovementManifest, ImprovementPartition};

/// The ledger key for a gated partition, or `None` for a development run.
#[must_use]
pub fn access_key(manifest: &ImprovementManifest) -> Option<String> {
    match manifest.partition {
        ImprovementPartition::ModelValidation
        | ImprovementPartition::ModelConfirmation
        | ImprovementPartition::StrategyValidation => Some(manifest.hypothesis.trim().to_owned()),
        ImprovementPartition::PortfolioHoldout => Some("holdout".to_owned()),
        ImprovementPartition::ModelDev
        | ImprovementPartition::StrategyDev
        | ImprovementPartition::PortfolioDev => None,
    }
}

/// Whether two manifests describe the same run apart from the id and time.
#[must_use]
pub fn same_identity(left: &ImprovementManifest, right: &ImprovementManifest) -> bool {
    let mut left = left.clone();
    let mut right = right.clone();
    left.improvement_id.clear();
    right.improvement_id.clear();
    left.created_utc.clear();
    right.created_utc.clear();
    left == right
}
