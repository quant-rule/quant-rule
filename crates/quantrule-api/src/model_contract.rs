//! Multi-model contract records shared by services and clients.
//!
//! Indicator, event, claim, and evidence contracts are separate records that
//! share only provenance identity. The model runtime never carries evidence or
//! acceptance fields; validator decisions and human acceptance are separate
//! append-only governance records.

use serde::{Deserialize, Serialize};

/// Schema for the shared identity/provenance envelope.
pub const PROVENANCE_ENVELOPE_SCHEMA: &str = "quantrule.provenance-envelope/v1";
/// Schema for an indicator contract.
pub const INDICATOR_CONTRACT_SCHEMA: &str = "quantrule.indicator-contract/v1";
/// Schema for an event contract.
pub const EVENT_CONTRACT_SCHEMA: &str = "quantrule.event-contract/v1";
/// Schema for a claim contract.
pub const CLAIM_CONTRACT_SCHEMA: &str = "quantrule.claim-contract/v1";
/// Schema for an evidence record.
pub const EVIDENCE_CONTRACT_SCHEMA: &str = "quantrule.evidence-contract/v1";
/// Schema for a frozen research probe manifest.
pub const RESEARCH_PROBE_SCHEMA: &str = "quantrule.research-probe/v1";
/// Schema for a research programme version.
pub const RESEARCH_PROGRAMME_SCHEMA: &str = "quantrule.research-programme/v1";
/// Schema for one diagnostic coupled-probe execution result.
pub const PROBE_EXECUTION_SCHEMA: &str = "quantrule.probe-execution/v1";
/// Schema for the complete model-artifact computation identity.
pub const COMPUTATION_IDENTITY_SCHEMA: &str = "quantrule.computation-identity/v1";
/// Schema for one append-only experiment-ledger entry.
pub const EXPERIMENT_LEDGER_SCHEMA: &str = "quantrule.experiment-ledger-entry/v1";

/// Shared identity/provenance envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProvenanceEnvelope {
    /// Stable record identity.
    pub record_id: String,
    /// Record schema token.
    pub schema_version: String,
    /// Owner (library, model line, or governance role).
    pub owner: String,
    /// Immutable source/registry version.
    pub source_version: String,
    /// UTC creation date (`YYYY-MM-DD`).
    pub created_date: String,
}

/// Indicator contract: formula and causal measurement only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndicatorContract {
    /// Shared identity envelope.
    #[serde(flatten)]
    pub envelope: ProvenanceEnvelope,
    /// Numeric indicator code.
    pub code: u16,
    /// Shared registry/library owner.
    pub owner_library: String,
    /// Registry taxonomy.
    pub taxonomy: String,
    /// Registered role.
    pub role: String,
    /// Exact formula or contract reference.
    pub formula: String,
    /// Inputs consumed.
    pub inputs: Vec<String>,
    /// Parameter IDs.
    pub parameters: Vec<String>,
    /// Output units.
    pub units: String,
    /// First valid bar / warm-up.
    pub warmup: String,
    /// Numerical behavior and null rules.
    pub numerical_behavior: String,
    /// Dependencies on other indicators.
    pub dependencies: Vec<String>,
    /// Earliest availability rule.
    pub available_at: String,
    /// Reconstructed OHLCV allocation methodology when applicable.
    pub reconstruction_methodology: Option<String>,
    /// Edge-case behavior.
    pub edge_cases: String,
}

/// Event contract: trigger, anchor, confirmation, availability, ownership.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventContract {
    /// Shared identity envelope.
    #[serde(flatten)]
    pub envelope: ProvenanceEnvelope,
    /// Numeric event code.
    pub code: u16,
    /// Exclusive owning domain model line.
    pub owner_model: String,
    /// Trigger condition.
    pub trigger: String,
    /// Occurrence anchor.
    pub event_time: String,
    /// Confirmation requirement.
    pub confirmation: String,
    /// Lifecycle labels.
    pub lifecycle: Vec<String>,
    /// Earliest availability rule.
    pub available_at: String,
    /// Whether observation and resolution are separate records.
    pub observation_resolution_split: bool,
    /// Source indicator bindings.
    pub source_indicator_bindings: Vec<String>,
    /// Suppression precedence.
    pub precedence: Vec<String>,
}

/// Dependency relationship classification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DependencyRelations {
    /// Shared indicators, registry definitions, and source fields.
    pub computation_dependencies: Vec<String>,
    /// Similar underlying constructs.
    pub semantic_overlap: Vec<String>,
    /// Observed evidence dependence with scope.
    pub evidence_dependence: Vec<String>,
    /// Conditions for simultaneous strategy use.
    pub composition_policy: String,
}

/// Claim contract: research target only, no measured evidence or acceptance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimContract {
    /// Shared identity envelope.
    #[serde(flatten)]
    pub envelope: ProvenanceEnvelope,
    /// Stable claim identity.
    pub claim_id: String,
    /// Exclusive owning model line.
    pub model_owner: String,
    /// Claim type.
    pub claim_type: String,
    /// Target variable.
    pub target_variable: String,
    /// Forward horizon.
    pub horizon: String,
    /// Target units.
    pub units: String,
    /// Evaluation population/cohort.
    pub evaluation_population: String,
    /// Earliest claim availability.
    pub available_at: String,
    /// Event/occurrence time.
    pub event_time: String,
    /// Causal provenance.
    pub causal_provenance: String,
    /// Null hypothesis.
    pub null_hypothesis: String,
    /// Expected direction.
    pub expected_direction: String,
    /// Minimum meaningful effect.
    pub minimum_meaningful_effect: f64,
    /// Evaluation metric.
    pub evaluation_metric: String,
    /// Comparison baseline.
    pub baseline: String,
    /// Multiplicity correction family.
    pub correction_family: String,
    /// Required validation evidence.
    pub validation_requirements: Vec<String>,
    /// Source indicator/event bindings.
    pub source_bindings: Vec<String>,
    /// Broad underlying market phenomenon.
    pub primitive_family: String,
    /// Related claim IDs.
    pub related_claims: Vec<String>,
    /// Shared indicators, registry definitions, and source fields.
    pub computation_dependencies: Vec<String>,
    /// Similar underlying constructs.
    pub semantic_overlap: Vec<String>,
    /// Observed evidence dependence with scope.
    pub evidence_dependence: Vec<String>,
    /// Conditions for simultaneous strategy use.
    pub permitted_composition: serde_json::Value,
    /// Source indicators.
    pub source_indicators: Vec<String>,
    /// Preregistration reference.
    pub preregistration_reference: String,
}

/// One append-only entry in the complete experiment/search ledger.
///
/// Every explored indicator, parameter, threshold, horizon, timeframe, model,
/// rejected variant, abandoned programme, or strategy combination is recorded
/// before its outcome. A changed experiment is a new entry with `amendment_of`
/// pointing at the entry it amends; it never rewrites history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExperimentLedgerEntry {
    /// Schema token.
    pub schema: String,
    /// Immutable experiment identity, never reused.
    pub experiment_id: String,
    /// UTC pre-registration timestamp, RFC 3339.
    pub preregistered_at: String,
    /// Configuration content hash.
    pub config_hash: String,
    /// Code/build content hash.
    pub code_hash: String,
    /// Parent hypothesis or programme cell, when derived from one.
    pub parent_hypothesis: Option<String>,
    /// Data partition used.
    pub partition: String,
    /// Result reference, filled after an outcome exists; never a payload value.
    pub result_ref: Option<String>,
    /// Earlier experiment ID this entry amends, when it is an amendment.
    pub amendment_of: Option<String>,
    /// Structured experiment description (indicator, parameters, cohort, etc.).
    pub payload: serde_json::Value,
}

impl ExperimentLedgerEntry {
    /// Whether the entry carries the required immutable ledger fields.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.schema == EXPERIMENT_LEDGER_SCHEMA
            && !self.experiment_id.trim().is_empty()
            && !self.preregistered_at.trim().is_empty()
            && !self.config_hash.trim().is_empty()
            && !self.code_hash.trim().is_empty()
            && !self.partition.trim().is_empty()
            && self.payload.is_object()
    }
}

/// One append-only evidence record; never edits its claim or runtime output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceContract {
    /// Shared identity envelope.
    #[serde(flatten)]
    pub envelope: ProvenanceEnvelope,
    /// Evidence identity.
    pub evidence_id: String,
    /// Claim evaluated.
    pub claim_id: String,
    /// Data partitions used.
    pub partition_keys: Vec<String>,
    /// Immutable data keys/digests.
    pub data_keys: Vec<String>,
    /// Sample count.
    pub sample_count: u64,
    /// Evaluation cohort.
    pub cohort: String,
    /// Measured results.
    pub measured_results: serde_json::Value,
    /// Uncertainty interval/lower bound.
    pub uncertainty: serde_json::Value,
    /// Control results.
    pub controls: serde_json::Value,
    /// Correction family.
    pub correction_family: String,
    /// Correction method.
    pub correction_method: String,
    /// Corrected thresholds.
    pub corrected_thresholds: serde_json::Value,
    /// Grade A/B/C/D.
    pub grade: String,
    /// Validator record digest.
    pub validator_record: String,
    /// Append-only history.
    pub immutable_history: Vec<serde_json::Value>,
}

/// A separate immutable validator decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidatorDecision {
    /// Decision record identity.
    pub decision_id: String,
    /// Evidence record the decision reviews.
    pub evidence_id: String,
    /// Validator identity/role.
    pub validator: String,
    /// Verdict (`pass`, `fail`, `insufficient_evidence`).
    pub verdict: String,
    /// UTC decision date.
    pub date: String,
}

/// A separate immutable human acceptance decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AcceptanceDecision {
    /// Acceptance record identity.
    pub acceptance_id: String,
    /// Evidence and validator records accepted.
    pub evidence_id: String,
    /// Validator decision reviewed.
    pub decision_id: String,
    /// Accepted baseline identity.
    pub baseline_id: String,
    /// Human acceptor.
    pub accepted_by: String,
    /// UTC acceptance date.
    pub accepted_on: String,
    /// Accepted scope.
    pub scope: String,
}

/// Frozen research probe configuration; never a production strategy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchProbeManifest {
    /// Schema token.
    pub schema: String,
    /// Probe identity.
    pub probe_id: String,
    /// Candidate model identity.
    pub model_id: String,
    /// Frozen diagnostic/unaccepted claims evaluated.
    pub diagnostic_claims: Vec<String>,
    /// Fixed evaluation rules.
    pub evaluation_rules: String,
    /// Fixed control strategy reference.
    pub control_strategy: String,
    /// Fixed execution config reference.
    pub execution_config: String,
    /// Fixed portfolio config reference.
    pub portfolio_config: String,
    /// Manifest hash frozen before the run.
    pub manifest_hash: String,
    /// Whether the probe may enter production strategy selection (always false).
    pub production_strategy_selectable: bool,
    /// Whether the probe is research-only (always true).
    pub research_only: bool,
}

impl ResearchProbeManifest {
    /// Whether this manifest is a valid frozen research-only probe.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.schema == RESEARCH_PROBE_SCHEMA
            && !self.probe_id.trim().is_empty()
            && !self.model_id.trim().is_empty()
            && !self.diagnostic_claims.is_empty()
            && self.diagnostic_claims.iter().all(|claim| {
                claim.strip_prefix("CLM-").is_some_and(|digits| {
                    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                })
            })
            && !self.evaluation_rules.trim().is_empty()
            && !self.control_strategy.trim().is_empty()
            && !self.execution_config.trim().is_empty()
            && !self.portfolio_config.trim().is_empty()
            && !self.manifest_hash.trim().is_empty()
            && !self.production_strategy_selectable
            && self.research_only
    }
}

/// Immutable research programme version with its own error budget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchProgrammeVersion {
    /// Schema token.
    pub schema: String,
    /// Programme identity.
    pub programme_id: String,
    /// Version number, never reused.
    pub version: u32,
    /// Parent version when a wave extends the programme.
    pub parent_version: Option<u32>,
    /// Error-control objective.
    pub error_control: String,
    /// Programme-wide family definition.
    pub family_definition: String,
    /// Model-family acceptance rule.
    pub acceptance_rule: String,
    /// Allocated alpha/error budget.
    pub error_budget: f64,
    /// Consumed budget.
    pub consumed_budget: f64,
    /// Number of model families.
    pub model_families: u32,
    /// Number of pre-registered primary cells.
    pub primary_cells: u32,
    /// Frozen date.
    pub frozen_date: String,
    /// Whether confirmatory results were accessed under this version.
    pub confirmatory_access: bool,
}

impl ResearchProgrammeVersion {
    /// Whether the version is internally consistent.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.schema == RESEARCH_PROGRAMME_SCHEMA
            && self.version > 0
            && !self.programme_id.trim().is_empty()
            && !self.error_control.trim().is_empty()
            && !self.family_definition.trim().is_empty()
            && !self.acceptance_rule.trim().is_empty()
            && !self.frozen_date.trim().is_empty()
            && self.error_budget > 0.0
            && self.error_budget <= 1.0
            && self.consumed_budget >= 0.0
            && self.consumed_budget <= self.error_budget
            && self.model_families > 0
            && self.primary_cells >= self.model_families
    }
}

/// Diagnostic result of executing one frozen research probe through the
/// model-tier coupled pipeline path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProbeExecutionResult {
    /// Schema token.
    pub schema: String,
    /// Frozen probe identity.
    pub probe_id: String,
    /// Candidate model identity.
    pub model_id: String,
    /// Frozen probe manifest hash.
    pub manifest_hash: String,
    /// Coupled pipeline run created for the probe.
    pub run_id: crate::run::RunId,
    /// Current state of that pipeline run.
    pub run_status: crate::run::RunState,
    /// Whether this execution created the run.
    pub created: bool,
    /// Diagnostic experiment-ledger entry identity.
    pub experiment_id: String,
    /// Model-tier development partition only.
    pub partition: String,
    /// Always true: this execution is diagnostic only.
    pub diagnostic_only: bool,
    /// Always false: a probe never accepts a claim.
    pub claim_acceptance_created: bool,
    /// Always false: a probe is never production-strategy selectable.
    pub production_strategy_selectable: bool,
}

impl ProbeExecutionResult {
    /// Whether the result carries only diagnostic, non-production flags.
    #[must_use]
    pub fn is_diagnostic_only(&self) -> bool {
        self.schema == PROBE_EXECUTION_SCHEMA
            && !self.probe_id.trim().is_empty()
            && !self.model_id.trim().is_empty()
            && !self.manifest_hash.trim().is_empty()
            && !self.experiment_id.trim().is_empty()
            && self.partition == "model_dev"
            && self.diagnostic_only
            && !self.claim_acceptance_created
            && !self.production_strategy_selectable
    }
}

/// Complete model-artifact computation identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComputationIdentity {
    /// Schema token.
    pub schema: String,
    /// Exact input data snapshot/version.
    pub data_version: String,
    /// Instrument-universe membership version.
    pub universe_version: String,
    /// Model identity and frozen manifest hash.
    pub model_id: String,
    /// Frozen model manifest hash.
    pub manifest_hash: String,
    /// Indicator registry version.
    pub registry_version: String,
    /// Indicator definition dependencies.
    pub indicator_dependencies: Vec<String>,
    /// Deterministic fingerprint of the model's dependency definitions.
    pub dependency_fingerprint: String,
    /// All parameters.
    pub parameters_hash: String,
    /// Source/build code identity.
    pub code_identity: String,
    /// Runtime/image version.
    pub runtime_version: String,
    /// Timeframe ladder and alignment policy.
    pub timeframes: Vec<String>,
    /// Alignment policy token.
    pub alignment_policy: String,
    /// Canonical output serialization/schema version.
    pub output_schema: String,
}

impl ComputationIdentity {
    /// Identifies whether every dependency dimension is populated.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.schema == COMPUTATION_IDENTITY_SCHEMA
            && !self.data_version.is_empty()
            && !self.universe_version.is_empty()
            && !self.model_id.is_empty()
            && !self.manifest_hash.is_empty()
            && !self.registry_version.is_empty()
            && !self.dependency_fingerprint.is_empty()
            && !self.parameters_hash.is_empty()
            && !self.code_identity.is_empty()
            && !self.runtime_version.is_empty()
            && !self.timeframes.is_empty()
            && !self.alignment_policy.is_empty()
            && !self.output_schema.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CLAIM_CONTRACT_SCHEMA, ClaimContract, DependencyRelations, EVIDENCE_CONTRACT_SCHEMA,
        EventContract, EvidenceContract, INDICATOR_CONTRACT_SCHEMA, IndicatorContract,
        PROVENANCE_ENVELOPE_SCHEMA, ProvenanceEnvelope, RESEARCH_PROBE_SCHEMA,
        RESEARCH_PROGRAMME_SCHEMA, ResearchProbeManifest, ResearchProgrammeVersion,
    };
    use serde_json::json;

    fn envelope(id: &str, schema: &str) -> ProvenanceEnvelope {
        ProvenanceEnvelope {
            record_id: id.to_owned(),
            schema_version: schema.to_owned(),
            owner: "shared_registry".to_owned(),
            source_version: "2026-12-17.1".to_owned(),
            created_date: "2026-12-17".to_owned(),
        }
    }

    #[test]
    fn indicator_contract_rejects_claim_and_evidence_fields() {
        let value = json!({
            "record_id": "ema",
            "schema_version": INDICATOR_CONTRACT_SCHEMA,
            "owner": "shared_registry",
            "source_version": "2026-12-17.1",
            "created_date": "2026-12-17",
            "code": 1,
            "owner_library": "shared_registry",
            "taxonomy": "trend",
            "role": "signal",
            "formula": "EMA",
            "inputs": ["close"],
            "parameters": [],
            "units": "price",
            "warmup": "period",
            "numerical_behavior": "null until warm",
            "dependencies": [],
            "available_at": "bar close",
            "edge_cases": "empty input is empty",
            "trust_grade": "A"
        });
        assert!(serde_json::from_value::<IndicatorContract>(value).is_err());
    }

    #[test]
    fn claim_contract_rejects_measured_evidence_fields() {
        let value = json!({
            "record_id": "CLM-0001",
            "schema_version": CLAIM_CONTRACT_SCHEMA,
            "owner": "trend",
            "source_version": "2026-12-17.1",
            "created_date": "2026-12-17",
            "claim_id": "CLM-0001",
            "model_owner": "trend",
            "claim_type": "direction",
            "target_variable": "barrier_net",
            "horizon": "20 bars",
            "units": "ATR",
            "evaluation_population": "model_dev",
            "available_at": "bar close",
            "event_time": "bar close",
            "causal_provenance": "closed OHLCV only",
            "null_hypothesis": "zero lift",
            "expected_direction": "positive",
            "minimum_meaningful_effect": 0.05,
            "evaluation_metric": "barrier_net",
            "baseline": "matched_barrier",
            "correction_family": "PROGRAM-2026-12-17-01",
            "validation_requirements": ["one-shot validation"],
            "source_bindings": ["signal.ema_pair_cross"],
            "primitive_family": "directional_persistence",
            "related_claims": [],
            "computation_dependencies": [],
            "semantic_overlap": [],
            "evidence_dependence": [],
            "permitted_composition": {"policy": "explicit"},
            "source_indicators": ["ema"],
            "preregistration_reference": "PROGRAM-2026-12-17-01",
            "measured_results": {"lift": 0.2}
        });
        assert!(serde_json::from_value::<ClaimContract>(value).is_err());
    }

    #[test]
    fn evidence_contract_has_no_formula_authority_and_round_trips() {
        let record = EvidenceContract {
            envelope: envelope("E-1", EVIDENCE_CONTRACT_SCHEMA),
            evidence_id: "E-1".to_owned(),
            claim_id: "CLM-0001".to_owned(),
            partition_keys: vec!["model_dev".to_owned()],
            data_keys: vec!["sha256:abc".to_owned()],
            sample_count: 10,
            cohort: "BTCUSDT".to_owned(),
            measured_results: json!({"lift": 0.1}),
            uncertainty: json!({"lower": 0.02}),
            controls: json!({"shuffle": 0.0}),
            correction_family: "PROGRAM-2026-12-17-01".to_owned(),
            correction_method: "bonferroni".to_owned(),
            corrected_thresholds: json!({"alpha": 0.000333}),
            grade: "B".to_owned(),
            validator_record: "VAL-1".to_owned(),
            immutable_history: vec![json!({"seq": 1, "event": "recorded"})],
        };
        let text = serde_json::to_string(&record).expect("serializes");
        assert!(serde_json::from_str::<EvidenceContract>(&text).is_ok());
        let mut value: serde_json::Value = serde_json::from_str(&text).expect("json");
        value["formula"] = json!("EMA");
        assert!(serde_json::from_value::<EvidenceContract>(value).is_err());
    }

    #[test]
    fn committed_contract_records_deserialize_into_their_contract_types() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/registry/contracts.json"
        );
        let text = std::fs::read_to_string(path).expect("contracts json");
        let value: serde_json::Value = serde_json::from_str(&text).expect("contracts json");
        for row in value["indicators"].as_array().expect("indicators") {
            serde_json::from_value::<IndicatorContract>(row.clone()).expect("indicator contract");
        }
        for row in value["events"].as_array().expect("events") {
            serde_json::from_value::<EventContract>(row.clone()).expect("event contract");
        }
        for row in value["claims"].as_array().expect("claims") {
            serde_json::from_value::<ClaimContract>(row.clone()).expect("claim contract");
        }
    }

    #[test]
    fn envelope_schema_is_shared() {
        assert_eq!(
            envelope("x", PROVENANCE_ENVELOPE_SCHEMA).schema_version,
            "quantrule.provenance-envelope/v1"
        );
    }

    #[test]
    fn a_research_probe_manifest_is_never_production_selectable() {
        let mut probe = ResearchProbeManifest {
            schema: RESEARCH_PROBE_SCHEMA.to_owned(),
            probe_id: "PROBE-2026-12-17-01".to_owned(),
            model_id: "model:trend@2026-12-17".to_owned(),
            diagnostic_claims: vec!["CLM-0237".to_owned()],
            evaluation_rules: "fixed".to_owned(),
            control_strategy: "cfg:control".to_owned(),
            execution_config: "cfg:exec".to_owned(),
            portfolio_config: "cfg:port".to_owned(),
            manifest_hash: "sha256:00".to_owned(),
            production_strategy_selectable: false,
            research_only: true,
        };
        assert!(probe.is_valid());
        probe.production_strategy_selectable = true;
        assert!(!probe.is_valid());
        let mut blank_claims = ResearchProbeManifest {
            schema: RESEARCH_PROBE_SCHEMA.to_owned(),
            probe_id: "PROBE-2026-12-17-01".to_owned(),
            model_id: "model:trend@2026-12-17".to_owned(),
            diagnostic_claims: vec![],
            evaluation_rules: "fixed".to_owned(),
            control_strategy: "cfg:control".to_owned(),
            execution_config: "cfg:exec".to_owned(),
            portfolio_config: "cfg:port".to_owned(),
            manifest_hash: "sha256:00".to_owned(),
            production_strategy_selectable: false,
            research_only: true,
        };
        assert!(!blank_claims.is_valid());
        blank_claims.diagnostic_claims = vec!["not-a-claim".to_owned()];
        assert!(!blank_claims.is_valid());
    }

    #[test]
    fn a_programme_version_carries_its_own_error_budget() {
        let mut version = ResearchProgrammeVersion {
            schema: RESEARCH_PROGRAMME_SCHEMA.to_owned(),
            programme_id: "PROGRAM-2026-12-17-01".to_owned(),
            version: 1,
            parent_version: None,
            error_control: "hierarchical FWER Bonferroni".to_owned(),
            family_definition: "15 model families x 10 cells".to_owned(),
            acceptance_rule: "model primary family plus programme correction".to_owned(),
            error_budget: 0.05,
            consumed_budget: 0.0,
            model_families: 15,
            primary_cells: 150,
            frozen_date: "2026-12-17".to_owned(),
            confirmatory_access: false,
        };
        assert!(version.is_valid());
        version.error_control = " ".to_owned();
        assert!(!version.is_valid());
    }

    #[test]
    fn an_experiment_ledger_entry_validates_its_identity_and_payload() {
        let mut entry = super::ExperimentLedgerEntry {
            schema: super::EXPERIMENT_LEDGER_SCHEMA.to_owned(),
            experiment_id: "EXP-0001".to_owned(),
            preregistered_at: "2026-12-17T00:00:00Z".to_owned(),
            config_hash: "sha256:00".to_owned(),
            code_hash: "sha256:11".to_owned(),
            parent_hypothesis: None,
            partition: "model_dev".to_owned(),
            result_ref: None,
            amendment_of: None,
            payload: json!({"indicator": "rsi", "threshold": 30}),
        };
        assert!(entry.is_valid());
        entry.payload = json!([1, 2]);
        assert!(!entry.is_valid());
    }

    #[test]
    fn a_probe_execution_result_is_diagnostic_only() {
        let result = super::ProbeExecutionResult {
            schema: super::PROBE_EXECUTION_SCHEMA.to_owned(),
            probe_id: "PROBE-2026-12-17-01".to_owned(),
            model_id: "model:trend@2026-12-17".to_owned(),
            manifest_hash: "fnv1a64:test".to_owned(),
            run_id: crate::run::RunId(crate::digest::Digest::sha256(b"run")),
            run_status: crate::run::RunState::Queued,
            created: true,
            experiment_id: "EXP-PROBE-2026-12-17-01".to_owned(),
            partition: "model_dev".to_owned(),
            diagnostic_only: true,
            claim_acceptance_created: false,
            production_strategy_selectable: false,
        };
        assert!(result.is_diagnostic_only());
        let mut invalid = result;
        invalid.claim_acceptance_created = true;
        assert!(!invalid.is_diagnostic_only());
    }

    #[test]
    fn dependency_relations_keep_four_dimensions() {
        let relations = DependencyRelations {
            computation_dependencies: vec!["atr".to_owned()],
            semantic_overlap: vec!["risk".to_owned()],
            evidence_dependence: vec!["shared market factor".to_owned()],
            composition_policy: "explicit pre-registered strategy evidence".to_owned(),
        };
        assert_eq!(relations.computation_dependencies.len(), 1);
    }
}
