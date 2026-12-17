//! Read models for the model portfolio, claim grades, and model selection.
//!
//! These are presentation-safe projections over the compiled registry and the
//! append-only evidence/baseline ledger. They contain no reading, event value,
//! evidence payload, or acceptance decision; a runtime artifact never embeds
//! them.

use serde::{Deserialize, Serialize};

use crate::digest::Digest;
use crate::improvement::BaselineRecord;

/// Schema for the model roster view.
pub const MODEL_PORTFOLIO_VIEW_SCHEMA: &str = "quantrule.model-portfolio-view/v1";
/// Schema for a strategy model-selection view.
pub const MODEL_SELECTION_VIEW_SCHEMA: &str = "quantrule.model-selection-view/v1";

/// One ranked claim state shown with its model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelClaimGrade {
    /// Stable claim identity.
    pub claim_id: String,
    /// Indicator or event the claim is about.
    pub subject: String,
    /// `indicator` or `event`.
    pub kind: String,
    /// Claim type (`direction`, `magnitude`, `context`, `risk`, `structure`, ...).
    pub claim_type: String,
    /// Evaluation metric, when declared.
    pub metric: Option<String>,
    /// Latest trust grade, when assigned.
    pub trust_grade: Option<String>,
    /// Latest acceptance status.
    pub acceptance_status: String,
    /// Latest predictive status.
    pub predictive_status: String,
    /// Whether this claim is eligible for production strategy selection.
    pub eligible: bool,
    /// Claim model identity, such as `model:trend@2026-12-17`.
    pub model_version: String,
    /// Owning candidate model line.
    pub owner_model: String,
    /// Declared timeframes.
    pub timeframes: Vec<String>,
}

/// One candidate domain model in the portfolio roster.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRosterEntry {
    /// Stable candidate line.
    pub line: String,
    /// Reporting area.
    pub area: String,
    /// Whether the line has an executable artifact contract.
    pub executable: bool,
    /// Bound shared indicator definitions.
    pub indicators: Vec<String>,
    /// Owned event identifiers.
    pub owned_events: Vec<String>,
    /// Shared OHLCV/indicator inputs consumed by the bound definitions.
    pub computation_inputs: Vec<String>,
    /// Claims owned by this model.
    pub claims: Vec<ModelClaimGrade>,
    /// Number of eligible accepted claims.
    pub eligible_claims: u64,
    /// Total claims owned by this model.
    pub total_claims: u64,
}

/// The complete read-only model portfolio roster.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPortfolioView {
    /// Schema token.
    pub schema: String,
    /// Registry version the roster was built from.
    pub registry_version: String,
    /// Candidate domain models in fixed order.
    pub models: Vec<ModelRosterEntry>,
    /// Accepted baselines from the evidence ledger.
    pub baselines: Vec<BaselineRecord>,
}

/// One model selected by a strategy configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectedModel {
    /// Exact selected model identity.
    pub model_id: String,
    /// Owning candidate line, when recognized.
    pub owner_model: Option<String>,
    /// Exact accepted baseline reference declared for this model.
    pub baseline_ref: String,
    /// Whether the model line is executable.
    pub executable: bool,
    /// Claim identities referenced by the strategy conditions.
    pub claim_ids: Vec<String>,
    /// Claims owned by the selected model, with their grade state.
    pub claims: Vec<ModelClaimGrade>,
    /// Number of eligible claims owned by the model.
    pub eligible_claims: u64,
    /// Number of claims owned by the model.
    pub total_claims: u64,
}

/// A strategy configuration's model selection and declared baselines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSelectionView {
    /// Schema token.
    pub schema: String,
    /// Configuration the selection came from.
    pub config_id: String,
    /// Strategy identity, when present.
    pub strategy_id: Option<String>,
    /// Canonical digest of the ordered selected models and baseline references.
    pub selection_digest: Digest,
    /// Selected models in declared order.
    pub selected_models: Vec<SelectedModel>,
}

#[cfg(test)]
mod tests {
    use super::{
        MODEL_PORTFOLIO_VIEW_SCHEMA, MODEL_SELECTION_VIEW_SCHEMA, ModelRosterEntry,
        ModelSelectionView,
    };
    use crate::digest::Digest;

    #[test]
    fn model_portfolio_views_have_stable_schemas() {
        assert_eq!(
            MODEL_PORTFOLIO_VIEW_SCHEMA,
            "quantrule.model-portfolio-view/v1"
        );
        assert_eq!(
            MODEL_SELECTION_VIEW_SCHEMA,
            "quantrule.model-selection-view/v1"
        );
        let entry = ModelRosterEntry {
            line: "trend".to_owned(),
            area: "trend".to_owned(),
            executable: true,
            indicators: vec!["ema".to_owned()],
            owned_events: vec!["signal.ema_pair_cross".to_owned()],
            computation_inputs: vec!["close".to_owned()],
            claims: Vec::new(),
            eligible_claims: 0,
            total_claims: 0,
        };
        assert_eq!(entry.line, "trend");
        let selection = ModelSelectionView {
            schema: MODEL_SELECTION_VIEW_SCHEMA.to_owned(),
            config_id: "cfg_1".to_owned(),
            strategy_id: None,
            selection_digest: Digest::sha256(b"selection"),
            selected_models: Vec::new(),
        };
        assert_eq!(selection.config_id, "cfg_1");
    }
}
