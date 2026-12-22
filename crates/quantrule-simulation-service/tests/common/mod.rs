//! Shared in-memory simulation services and fixture bundles for the tests.
//!
//! The memory repository mirrors the Postgres semantics the routes rely on:
//! profile scoping, the decision lock, deterministic oracle replacement, and
//! the status transitions. The object store is the same in-memory store the
//! other service tests use.

// Each integration test compiles this module separately and uses only the
// helpers it needs, so a re-export unused in one target is expected.
#![allow(dead_code, unused_imports)]

/// The in-memory object store from `quantrule_runtime`.
// Each integration target compiles this module separately, and not every
// target exercises the object store.
#[allow(unused_imports)]
pub use quantrule_runtime::adapters::memory::MemoryObjects;

mod fixtures;
mod requests;
mod store;

pub use fixtures::{Fixture, store_bundle, store_bundle_variant};
pub use requests::{json, request, request_full, state};
pub use store::MemoryStore;
