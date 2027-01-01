//! Frozen model research probe.
//!
//! A probe is research-only: it evaluates diagnostic/unaccepted candidate
//! claims under fixed evaluation rules, control strategy, execution config, and
//! portfolio config frozen before the run. It is never production strategy
//! selectable, never accepts a claim, and cannot tune a model from strategy P&L.

use serde::{Deserialize, Serialize};

/// Why a probe could not be frozen or evaluated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeError {
    /// A required configuration field is blank.
    EmptyField(&'static str),
    /// A probe cannot be production strategy selectable.
    ProductionSelectable,
    /// The probe must be research-only.
    NotResearchOnly,
    /// No diagnostic/unaccepted claim was named.
    EmptyDiagnosticClaims,
    /// A diagnostic claim identity is not a `CLM-<digits>` identity.
    InvalidClaimId(String),
    /// No synthetic/designated fixture observations were supplied.
    EmptyFixture,
    /// A fixture observation was non-finite.
    NonFiniteObservation,
    /// Serialization failed while hashing.
    Serialize,
}

impl std::fmt::Display for ProbeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyField(field) => write!(formatter, "a probe field is blank: {field}"),
            Self::ProductionSelectable => {
                formatter.write_str("a research probe cannot be production-selectable")
            }
            Self::NotResearchOnly => formatter.write_str("a research probe must be research-only"),
            Self::EmptyDiagnosticClaims => {
                formatter.write_str("a probe needs at least one diagnostic claim")
            }
            Self::InvalidClaimId(id) => {
                write!(formatter, "a probe claim identity is invalid: {id}")
            }
            Self::EmptyFixture => {
                formatter.write_str("a probe needs a non-empty synthetic fixture")
            }
            Self::NonFiniteObservation => {
                formatter.write_str("a probe fixture observation must be finite")
            }
            Self::Serialize => formatter.write_str("the probe manifest could not be hashed"),
        }
    }
}

impl std::error::Error for ProbeError {}

/// A frozen research probe manifest (schema `quantrule.research-probe/v1`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchProbe {
    /// Schema token.
    pub schema: String,
    /// Probe identity.
    pub probe_id: String,
    /// Candidate model identity.
    pub model_id: String,
    /// Diagnostic/unaccepted claims the probe evaluates.
    pub diagnostic_claims: Vec<String>,
    /// Frozen evaluation rules.
    pub evaluation_rules: String,
    /// Frozen control strategy reference.
    pub control_strategy: String,
    /// Frozen execution config reference.
    pub execution_config: String,
    /// Frozen portfolio config reference.
    pub portfolio_config: String,
    /// Whether a production strategy can select this probe (must be false).
    pub production_strategy_selectable: bool,
    /// Whether the probe is research-only (must be true).
    pub research_only: bool,
    /// Frozen manifest hash.
    pub manifest_hash: String,
}

impl ResearchProbe {
    /// Freezes a probe configuration and returns it with its content hash.
    ///
    /// # Errors
    ///
    /// Returns [`ProbeError`] when a field is blank, the probe claims production
    /// eligibility, or it is not research-only.
    pub fn freeze(
        probe_id: &str,
        model_id: &str,
        diagnostic_claims: Vec<String>,
        evaluation_rules: &str,
        control_strategy: &str,
        execution_config: &str,
        portfolio_config: &str,
    ) -> Result<Self, ProbeError> {
        for (field, value) in [
            ("probe_id", probe_id),
            ("model_id", model_id),
            ("evaluation_rules", evaluation_rules),
            ("control_strategy", control_strategy),
            ("execution_config", execution_config),
            ("portfolio_config", portfolio_config),
        ] {
            if value.trim().is_empty() {
                return Err(ProbeError::EmptyField(field));
            }
        }
        if diagnostic_claims.is_empty() {
            return Err(ProbeError::EmptyDiagnosticClaims);
        }
        for claim in &diagnostic_claims {
            let valid = claim.strip_prefix("CLM-").is_some_and(|digits| {
                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
            });
            if !valid {
                return Err(ProbeError::InvalidClaimId(claim.clone()));
            }
        }
        let mut probe = Self {
            schema: String::from("quantrule.research-probe/v1"),
            probe_id: probe_id.to_owned(),
            model_id: model_id.to_owned(),
            diagnostic_claims,
            evaluation_rules: evaluation_rules.to_owned(),
            control_strategy: control_strategy.to_owned(),
            execution_config: execution_config.to_owned(),
            portfolio_config: portfolio_config.to_owned(),
            production_strategy_selectable: false,
            research_only: true,
            manifest_hash: String::new(),
        };
        probe.manifest_hash = probe.hash_without_manifest()?;
        Ok(probe)
    }

    /// Whether a production strategy may select this probe. Always false.
    #[must_use]
    pub const fn production_strategy_can_select(&self) -> bool {
        false
    }

    /// Whether the frozen manifest hash matches its content.
    ///
    /// # Errors
    ///
    /// Returns [`ProbeError::Serialize`] if the manifest cannot be serialized.
    pub fn verify_hash(&self) -> Result<bool, ProbeError> {
        Ok(self.manifest_hash == self.hash_without_manifest()?)
    }

    fn hash_without_manifest(&self) -> Result<String, ProbeError> {
        #[derive(Serialize)]
        struct Hashable<'a> {
            schema: &'a str,
            probe_id: &'a str,
            model_id: &'a str,
            diagnostic_claims: &'a [String],
            evaluation_rules: &'a str,
            control_strategy: &'a str,
            execution_config: &'a str,
            portfolio_config: &'a str,
            production_strategy_selectable: bool,
            research_only: bool,
        }
        let value = Hashable {
            schema: &self.schema,
            probe_id: &self.probe_id,
            model_id: &self.model_id,
            diagnostic_claims: &self.diagnostic_claims,
            evaluation_rules: &self.evaluation_rules,
            control_strategy: &self.control_strategy,
            execution_config: &self.execution_config,
            portfolio_config: &self.portfolio_config,
            production_strategy_selectable: self.production_strategy_selectable,
            research_only: self.research_only,
        };
        let bytes = serde_json::to_vec(&value).map_err(|_| ProbeError::Serialize)?;
        Ok(format!("fnv1a64:{}", fnv1a64_hex(&bytes)))
    }

    /// Evaluates a synthetic/designated fixture deterministically.
    ///
    /// The result is a diagnostic summary only: no claim acceptance, grade, or
    /// production eligibility is produced.
    ///
    /// # Errors
    ///
    /// Returns [`ProbeError`] when the fixture is empty or non-finite.
    pub fn evaluate_fixture(&self, observations: &[f64]) -> Result<ProbeResult, ProbeError> {
        if !self.research_only {
            return Err(ProbeError::NotResearchOnly);
        }
        if self.production_strategy_selectable {
            return Err(ProbeError::ProductionSelectable);
        }
        if observations.is_empty() {
            return Err(ProbeError::EmptyFixture);
        }
        if observations.iter().any(|value| !value.is_finite()) {
            return Err(ProbeError::NonFiniteObservation);
        }
        let sum: f64 = observations.iter().sum();
        Ok(ProbeResult {
            probe_id: self.probe_id.clone(),
            manifest_hash: self.manifest_hash.clone(),
            observations: observations.len() as u64,
            mean: sum / observations.len() as f64,
            claim_acceptance_created: false,
            production_strategy_selectable: false,
        })
    }
}

/// Deterministic probe result; never an acceptance or production eligibility.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProbeResult {
    /// Probe identity.
    pub probe_id: String,
    /// Frozen manifest hash.
    pub manifest_hash: String,
    /// Number of fixture observations.
    pub observations: u64,
    /// Fixture mean (diagnostic only).
    pub mean: f64,
    /// Always false: a probe never accepts a claim.
    pub claim_acceptance_created: bool,
    /// Always false.
    pub production_strategy_selectable: bool,
}

fn fnv1a64_hex(bytes: &[u8]) -> String {
    // The research crate has no cryptographic dependency; the probe manifest
    // hash is a deterministic content fingerprint, not a security boundary.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::{ProbeError, ResearchProbe};

    fn frozen() -> ResearchProbe {
        ResearchProbe::freeze(
            "PROBE-2026-12-17-01",
            "model:trend@2026-12-17",
            vec!["CLM-0237".to_owned()],
            "fixed evaluation rules",
            "cfg:control",
            "cfg:execution",
            "cfg:portfolio",
        )
        .expect("probe freezes")
    }

    #[test]
    fn a_probe_is_frozen_and_hash_verified() {
        let probe = frozen();
        assert!(probe.verify_hash().expect("hash"));
        assert!(!probe.production_strategy_can_select());
        assert!(probe.research_only);
        assert!(!probe.production_strategy_selectable);
    }

    #[test]
    fn changing_a_probe_field_changes_the_hash() {
        let first = frozen();
        let second = ResearchProbe::freeze(
            "PROBE-2026-12-17-01",
            "model:trend@2026-12-17",
            vec!["CLM-0237".to_owned()],
            "different rules",
            "cfg:control",
            "cfg:execution",
            "cfg:portfolio",
        )
        .expect("probe freezes");
        assert_ne!(first.manifest_hash, second.manifest_hash);
    }

    #[test]
    fn a_probe_evaluates_a_synthetic_fixture_without_acceptance() {
        let probe = frozen();
        let result = probe.evaluate_fixture(&[0.1, 0.2, 0.3]).expect("fixture");
        assert_eq!(result.observations, 3);
        assert!((result.mean - 0.2).abs() < 1e-12);
        assert!(!result.claim_acceptance_created);
        assert!(!result.production_strategy_selectable);
        assert_eq!(
            result,
            probe.evaluate_fixture(&[0.1, 0.2, 0.3]).expect("repeat")
        );
    }

    #[test]
    fn a_probe_requires_a_finite_non_empty_fixture() {
        let probe = frozen();
        assert_eq!(probe.evaluate_fixture(&[]), Err(ProbeError::EmptyFixture));
        assert_eq!(
            probe.evaluate_fixture(&[f64::NAN]),
            Err(ProbeError::NonFiniteObservation)
        );
    }

    #[test]
    fn a_probe_rejects_blank_fields_and_production_selection() {
        assert_eq!(
            ResearchProbe::freeze("", "m", vec![], "r", "c", "e", "p"),
            Err(ProbeError::EmptyField("probe_id"))
        );
        let mut probe = frozen();
        probe.production_strategy_selectable = true;
        assert_eq!(
            probe.evaluate_fixture(&[1.0]),
            Err(ProbeError::ProductionSelectable)
        );
        let mut probe = frozen();
        probe.research_only = false;
        assert_eq!(
            probe.evaluate_fixture(&[1.0]),
            Err(ProbeError::NotResearchOnly)
        );
        assert_eq!(
            ResearchProbe::freeze("p", "m", vec![], "r", "c", "e", "p"),
            Err(ProbeError::EmptyDiagnosticClaims)
        );
        assert!(matches!(
            ResearchProbe::freeze("p", "m", vec!["not-a-claim".to_owned()], "r", "c", "e", "p"),
            Err(ProbeError::InvalidClaimId(_))
        ));
    }
}

#[cfg(test)]
mod fixture_tests {
    use super::ResearchProbe;

    #[test]
    fn the_frozen_program_probe_fixture_verifies_its_hash_and_is_not_selectable() {
        let text = include_str!(
            "../../../config/research/PROGRAM-2026-12-17-01/probe-trend-volatility.json"
        );
        let probe: ResearchProbe = serde_json::from_str(text).expect("probe fixture parses");
        assert!(probe.research_only);
        assert!(!probe.production_strategy_selectable);
        assert!(!probe.production_strategy_can_select());
        assert!(probe.verify_hash().expect("hash"));
    }
}
