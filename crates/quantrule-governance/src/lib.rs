//! Repository governance tools.
//!
//! The crate is developer tooling, not a product client. It owns historical
//! repository evidence retention: list, archive, and erase with a manifest.
//! It never reads the product services and never touches a runtime record.

#![forbid(unsafe_code)]
#![recursion_limit = "256"]
pub mod assessment;
pub mod check;
pub mod checks;
pub mod claims;
pub mod contract;
pub mod gate;
pub mod guard;
pub mod history;
pub mod improvement;
pub mod labels;
pub mod manifest;
pub mod registry;
pub mod release;
pub mod report;
pub mod research;
pub mod research_cli;
pub mod structure;
pub mod verification;
pub mod worktree;
