//! Multi-model research governance storage.
//!
//! The governance ledger owns the immutable records that sit between a claim
//! and an accepted baseline: programme versions and their error budgets, the
//! append-only experiment/search ledger, evidence records, separate validator
//! decisions and human acceptance decisions, and frozen research probes.
//! Evidence is never rewritten when a later governance decision changes; the
//! store rejects an update or duplicate identity rather than editing history.

use quantrule_api::{
    AcceptanceDecision, EvidenceContract, ExperimentLedgerEntry, ProfileId, ResearchProbeManifest,
    ResearchProgrammeVersion, ValidatorDecision,
};
use quantrule_runtime::adapters::BoxFuture;

/// A multi-model governance storage failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernanceError(pub String);

impl GovernanceError {
    /// The error for reuse of an identity with different immutable content.
    #[must_use]
    pub fn conflict(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl std::fmt::Display for GovernanceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for GovernanceError {}

/// What an immutable-ledger append did.
#[derive(Debug, Clone, PartialEq)]
pub enum WriteOutcome<T> {
    /// A new immutable record was written.
    Created(T),
    /// The byte-identical record already existed; nothing changed.
    Existing(T),
}

impl<T> WriteOutcome<T> {
    /// The stored record either way.
    #[must_use]
    pub fn record(&self) -> &T {
        match self {
            Self::Created(record) | Self::Existing(record) => record,
        }
    }

    /// Whether a new record was written.
    #[must_use]
    pub const fn created(&self) -> bool {
        matches!(self, Self::Created(_))
    }
}

/// Where multi-model governance records live.
pub trait GovernanceStore: Send + Sync {
    /// Freeze one programme version with its own error budget.
    fn create_programme_version(
        &self,
        profile: ProfileId,
        version: ResearchProgrammeVersion,
    ) -> BoxFuture<Result<WriteOutcome<ResearchProgrammeVersion>, GovernanceError>>;

    /// List one programme's frozen versions, oldest first.
    fn programme_versions(
        &self,
        profile: ProfileId,
        programme_id: String,
    ) -> BoxFuture<Result<Vec<ResearchProgrammeVersion>, GovernanceError>>;

    /// Read one frozen programme version.
    fn programme_version(
        &self,
        profile: ProfileId,
        programme_id: String,
        version: u32,
    ) -> BoxFuture<Result<Option<ResearchProgrammeVersion>, GovernanceError>>;

    /// Append one experiment-ledger entry in chronological order.
    fn append_experiment(
        &self,
        profile: ProfileId,
        entry: ExperimentLedgerEntry,
    ) -> BoxFuture<Result<WriteOutcome<ExperimentLedgerEntry>, GovernanceError>>;

    /// List the experiment ledger chronologically by pre-registration time.
    fn experiments(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ExperimentLedgerEntry>, GovernanceError>>;

    /// Append one immutable evidence record.
    fn append_evidence(
        &self,
        profile: ProfileId,
        record: EvidenceContract,
    ) -> BoxFuture<Result<WriteOutcome<EvidenceContract>, GovernanceError>>;

    /// List evidence records, optionally filtered by claim identity.
    fn evidence(
        &self,
        profile: ProfileId,
        claim_id: Option<String>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<EvidenceContract>, GovernanceError>>;

    /// Read one evidence record.
    fn evidence_record(
        &self,
        profile: ProfileId,
        evidence_id: String,
    ) -> BoxFuture<Result<Option<EvidenceContract>, GovernanceError>>;

    /// Append a separate validator decision for an existing evidence record.
    fn append_validator_decision(
        &self,
        profile: ProfileId,
        decision: ValidatorDecision,
    ) -> BoxFuture<Result<WriteOutcome<ValidatorDecision>, GovernanceError>>;

    /// List validator decisions newest first.
    fn validator_decisions(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ValidatorDecision>, GovernanceError>>;

    /// Append a separate human acceptance decision for an eligible evidence
    /// record and passing validator decision.
    fn append_acceptance(
        &self,
        profile: ProfileId,
        decision: AcceptanceDecision,
    ) -> BoxFuture<Result<WriteOutcome<AcceptanceDecision>, GovernanceError>>;

    /// List human acceptance decisions newest first.
    fn acceptances(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<AcceptanceDecision>, GovernanceError>>;

    /// Freeze one research probe after verifying its content hash.
    fn freeze_probe(
        &self,
        profile: ProfileId,
        probe: ResearchProbeManifest,
        frozen_at: String,
    ) -> BoxFuture<Result<WriteOutcome<ResearchProbeManifest>, GovernanceError>>;

    /// List frozen research probes.
    fn probes(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<ResearchProbeManifest>, GovernanceError>>;

    /// Read one frozen research probe.
    fn probe(
        &self,
        profile: ProfileId,
        probe_id: String,
    ) -> BoxFuture<Result<Option<ResearchProbeManifest>, GovernanceError>>;
}
