//! Multi-model research governance records.
//!
//! The module owns storage and validation for programme versions, the
//! append-only experiment ledger, evidence records, separate validator and
//! acceptance decisions, and frozen research probes. It never evaluates a
//! claim and never changes an accepted baseline.

mod memory;
mod postgres;
mod store;
mod validate;

pub use memory::MemoryGovernanceStore;
pub use postgres::PgGovernanceStore;
pub use store::{GovernanceError, GovernanceStore, WriteOutcome};
pub use validate::{
    validate_acceptance, validate_acceptance_chain, validate_evidence, validate_experiment,
    validate_probe, validate_programme_version, validate_validator_decision,
};
