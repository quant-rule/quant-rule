//! Recording a hypothesis.
//!
//! The kata's first requirement: define the hypothesis before testing it. The
//! type enforces that by consuming the draft: once sealed, the record has no
//! setters, and its fingerprint is computed over the exact content that will be
//! tested.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::costs::{CostError, CostModel};
use crate::split::{Split, SplitError};

/// Why a hypothesis cannot be built or sealed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HypothesisError {
    /// The premise is blank.
    EmptyPremise,
    /// The rule reference is blank.
    EmptyRule,
    /// The dataset reference is blank.
    EmptyDataset,
    /// The pre-registered criteria are blank.
    EmptyCriteria,
    /// The seal time is blank.
    EmptySealTime,
    /// The split is not a valid non-overlapping development/validation split.
    InvalidSplit(SplitError),
    /// The cost model carries a negative or non-finite component.
    InvalidCost(CostError),
    /// The record could not be serialized for fingerprinting.
    Serialize,
}

impl std::fmt::Display for HypothesisError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPremise => formatter.write_str("a hypothesis needs a premise"),
            Self::EmptyRule => formatter.write_str("a hypothesis needs a rule reference"),
            Self::EmptyDataset => formatter.write_str("a hypothesis needs a dataset reference"),
            Self::EmptyCriteria => {
                formatter.write_str("a hypothesis needs pre-registered criteria")
            }
            Self::EmptySealTime => formatter.write_str("sealing a hypothesis needs a time"),
            Self::InvalidSplit(error) => {
                write!(formatter, "the hypothesis split is invalid: {error}")
            }
            Self::InvalidCost(error) => {
                write!(formatter, "the hypothesis cost model is invalid: {error}")
            }
            Self::Serialize => formatter.write_str("the hypothesis could not be fingerprinted"),
        }
    }
}

impl std::error::Error for HypothesisError {}

/// A hypothesis being written down.
///
/// It has no identity until it is sealed: the fingerprint is computed from the
/// final content, so two drafts that differ in one cost are two hypotheses.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hypothesis {
    /// One sentence: what is expected and why.
    pub premise: String,
    /// The rule under test, as a configuration reference.
    pub rule: String,
    /// The dataset version the test will consume.
    pub dataset: String,
    /// The costs the result must survive.
    pub costs: CostModel,
    /// The development and validation periods.
    pub split: Split,
    /// The criteria recorded before the run, for example "expectancy > 0 after costs".
    pub criteria: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HypothesisRepr {
    premise: String,
    rule: String,
    dataset: String,
    costs: CostModel,
    split: Split,
    criteria: String,
}

impl<'de> Deserialize<'de> for Hypothesis {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let repr = HypothesisRepr::deserialize(deserializer)?;
        let draft = Self {
            premise: repr.premise,
            rule: repr.rule,
            dataset: repr.dataset,
            costs: repr.costs,
            split: repr.split,
            criteria: repr.criteria,
        };
        draft.validate().map_err(D::Error::custom)?;
        Ok(draft)
    }
}

impl Hypothesis {
    /// Build a draft.
    ///
    /// # Errors
    ///
    /// Returns [`HypothesisError`] when a required field is blank.
    pub fn new(
        premise: impl Into<String>,
        rule: impl Into<String>,
        dataset: impl Into<String>,
        costs: CostModel,
        split: Split,
        criteria: impl Into<String>,
    ) -> Result<Self, HypothesisError> {
        let draft = Self {
            premise: premise.into(),
            rule: rule.into(),
            dataset: dataset.into(),
            costs,
            split,
            criteria: criteria.into(),
        };
        draft.validate()?;
        Ok(draft)
    }

    /// Seal the hypothesis for execution.
    ///
    /// Sealing consumes the draft, so the content cannot change afterwards. The
    /// caller supplies the time; this crate never reads a clock.
    ///
    /// # Errors
    ///
    /// Returns [`HypothesisError`] when a required field is blank or the record
    /// cannot be serialized.
    pub fn seal(self, sealed_at: impl Into<String>) -> Result<SealedHypothesis, HypothesisError> {
        let sealed_at = sealed_at.into();
        if sealed_at.trim().is_empty() {
            return Err(HypothesisError::EmptySealTime);
        }
        self.validate()?;
        let fingerprint = fingerprint(&self)?;
        Ok(SealedHypothesis {
            hypothesis: self,
            sealed_at,
            fingerprint,
        })
    }

    fn validate(&self) -> Result<(), HypothesisError> {
        if self.premise.trim().is_empty() {
            return Err(HypothesisError::EmptyPremise);
        }
        if self.rule.trim().is_empty() {
            return Err(HypothesisError::EmptyRule);
        }
        if self.dataset.trim().is_empty() {
            return Err(HypothesisError::EmptyDataset);
        }
        if self.criteria.trim().is_empty() {
            return Err(HypothesisError::EmptyCriteria);
        }
        self.split
            .validate()
            .map_err(HypothesisError::InvalidSplit)?;
        self.costs
            .validate()
            .map_err(HypothesisError::InvalidCost)?;
        Ok(())
    }
}

/// A hypothesis that may be tested and may not be edited.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SealedHypothesis {
    hypothesis: Hypothesis,
    sealed_at: String,
    fingerprint: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SealedHypothesisRepr {
    hypothesis: Hypothesis,
    sealed_at: String,
    fingerprint: String,
}

impl<'de> Deserialize<'de> for SealedHypothesis {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let repr = SealedHypothesisRepr::deserialize(deserializer)?;
        if repr.sealed_at.trim().is_empty() {
            return Err(D::Error::custom(HypothesisError::EmptySealTime));
        }
        repr.hypothesis.validate().map_err(D::Error::custom)?;
        let fingerprint = fingerprint(&repr.hypothesis).map_err(D::Error::custom)?;
        if fingerprint != repr.fingerprint {
            return Err(D::Error::custom(
                "the sealed fingerprint does not match the hypothesis content",
            ));
        }
        Ok(Self {
            hypothesis: repr.hypothesis,
            sealed_at: repr.sealed_at,
            fingerprint,
        })
    }
}

impl SealedHypothesis {
    /// The content.
    #[must_use]
    pub fn hypothesis(&self) -> &Hypothesis {
        &self.hypothesis
    }

    /// When the record was sealed, RFC 3339 UTC as supplied by the caller.
    #[must_use]
    pub fn sealed_at(&self) -> &str {
        &self.sealed_at
    }

    /// The identity of the exact content under test.
    #[must_use]
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    /// Whether another sealed record carries the same content.
    #[must_use]
    pub fn matches(&self, other: &Self) -> bool {
        self.fingerprint == other.fingerprint
    }
}

/// FNV-1a over the canonical JSON of the draft, in lowercase hexadecimal.
fn fingerprint(draft: &Hypothesis) -> Result<String, HypothesisError> {
    let bytes = serde_json::to_vec(draft).map_err(|_| HypothesisError::Serialize)?;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    Ok(format!("{hash:016x}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::split::Partition;

    fn split() -> Split {
        Split::new(
            Partition::new("dev", 100, 200).expect("dev"),
            Partition::new("val", 200, 300).expect("val"),
        )
        .expect("split")
    }

    fn draft() -> Hypothesis {
        Hypothesis::new(
            "a retest of a confirmed level holds",
            "strategy/retest.toml",
            "sha256:abc",
            CostModel::new(2.0, 1.0, 2.0).expect("costs"),
            split(),
            "expectancy above zero after costs",
        )
        .expect("draft")
    }

    #[test]
    fn a_draft_needs_every_field() {
        assert_eq!(
            Hypothesis::new("", "r", "d", CostModel::default(), split(), "c"),
            Err(HypothesisError::EmptyPremise)
        );
        assert_eq!(
            Hypothesis::new("p", "r", "d", CostModel::default(), split(), " "),
            Err(HypothesisError::EmptyCriteria)
        );
    }

    #[test]
    fn sealing_needs_a_time() {
        assert_eq!(draft().seal(""), Err(HypothesisError::EmptySealTime));
    }

    #[test]
    fn the_same_content_gives_the_same_fingerprint() {
        let first = draft().seal("2026-11-13T00:00:00Z").expect("first");
        let second = draft().seal("2026-11-13T00:00:00Z").expect("second");
        assert!(first.matches(&second));
    }

    #[test]
    fn a_changed_cost_is_a_different_hypothesis() {
        let first = draft().seal("2026-11-13T00:00:00Z").expect("first");
        let mut other = draft();
        other.costs = CostModel::new(5.0, 0.0, 0.0).expect("costs");
        let second = other.seal("2026-11-13T00:00:00Z").expect("second");
        assert!(!first.matches(&second));
    }

    #[test]
    fn the_sealed_record_round_trips_through_json() {
        let sealed = draft().seal("2026-11-13T00:00:00Z").expect("sealed");
        let text = serde_json::to_string(&sealed).expect("encode");
        let back: SealedHypothesis = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, sealed);
    }

    #[test]
    fn a_sealed_record_keeps_its_content() {
        let sealed = draft().seal("2026-11-13T00:00:00Z").expect("sealed");
        assert_eq!(sealed.hypothesis().rule, "strategy/retest.toml");
        assert_eq!(sealed.sealed_at(), "2026-11-13T00:00:00Z");
        assert_eq!(sealed.fingerprint().len(), 16);
    }

    #[test]
    fn deserializing_a_hypothesis_with_overlap_or_invalid_cost_is_refused() {
        let valid = serde_json::to_value(draft()).expect("draft json");
        let mut overlap = valid.clone();
        overlap["split"]["validation"]["start"] = serde_json::json!(150);
        assert!(serde_json::from_value::<Hypothesis>(overlap).is_err());

        let mut negative_cost = valid;
        negative_cost["costs"]["spread_bps"] = serde_json::json!(-1.0);
        assert!(serde_json::from_value::<Hypothesis>(negative_cost).is_err());
    }

    #[test]
    fn a_forged_sealed_fingerprint_is_refused() {
        let sealed = draft().seal("2026-11-13T00:00:00Z").expect("sealed");
        let mut value = serde_json::to_value(&sealed).expect("sealed json");
        value["fingerprint"] = serde_json::json!("0000000000000000");
        assert_ne!(
            value["fingerprint"],
            serde_json::json!(sealed.fingerprint())
        );
        assert!(serde_json::from_value::<SealedHypothesis>(value).is_err());
    }

    #[test]
    fn a_tampered_sealed_hypothesis_is_refused() {
        let sealed = draft().seal("2026-11-13T00:00:00Z").expect("sealed");
        let mut value = serde_json::to_value(&sealed).expect("sealed json");
        value["hypothesis"]["premise"] = serde_json::json!("a different premise");
        assert!(serde_json::from_value::<SealedHypothesis>(value).is_err());
    }
}
