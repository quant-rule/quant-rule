//! The read-only research preflight types.
//!
//! The route applies the create validation without writing a record. The report
//! carries the windows and costs the server read, plus one check per rule, so a
//! client never has to reproduce a validation decision.

use serde::{Deserialize, Serialize};

use crate::improvement::{HoldoutAccess, ImprovementPartition, ImprovementTier};

/// One preflight rule and whether the dry-run passed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResearchCheck {
    /// Stable check id: `config`, `coupled`, `partition`, or `manifest`.
    pub id: String,
    /// Whether the rule passed.
    pub passed: bool,
    /// The first failure message, or `None` when the rule passed.
    pub message: Option<String>,
}

/// A read-only research preflight report.
///
/// The route applies the same validation as create, but allocates no id,
/// writes no record, and registers no dataset reference. The windows and costs
/// are read from the config bundle so both clients show the same values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResearchValidation {
    /// Whether every check passed.
    pub valid: bool,
    /// The tier the request would change.
    pub tier: ImprovementTier,
    /// The declared partition.
    pub partition: ImprovementPartition,
    /// The holdout access the partition implies.
    pub holdout_access: HoldoutAccess,
    /// The config data window start, `YYYY-MM-DD`, when declared.
    pub config_from: Option<String>,
    /// The config data window end, `YYYY-MM-DD`, when declared.
    pub config_to: Option<String>,
    /// The dataset's first bar, Unix seconds UTC, when the dataset exists.
    pub dataset_first_bar: Option<u64>,
    /// The dataset's last bar, Unix seconds UTC, when the dataset exists.
    pub dataset_last_bar: Option<u64>,
    /// The execution fee rate, when the config declares it.
    pub fee_rate: Option<f64>,
    /// The execution slippage in basis points, when the config declares it.
    pub slippage_bps: Option<f64>,
    /// One entry per rule, in fixed order.
    pub checks: Vec<ResearchCheck>,
}
