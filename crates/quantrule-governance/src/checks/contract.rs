//! Check the client contract and every generated artifact.
//!
//! The checker is a thin adapter over the generator's read-only check so the
//! command surface, both clients, the legacy fixture, and the generated docs all
//! share one byte-exact comparison.

use std::path::Path;

use crate::report::Diagnostic;

/// Check the contract.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    crate::contract::check(root)
}
