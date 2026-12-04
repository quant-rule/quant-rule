//! Profiles.
//!
//! A profile is a user-owned organisational scope. The store records the owner,
//! and the gateway proves the session user owns the profile before it forwards
//! a record request; every catalog row carries one, and the objects themselves
//! are shared.

pub mod routes;
pub mod store;

pub use routes::{create_profile, list_profiles};
pub use store::{MemoryProfiles, ProfileError, ProfileRecord, ProfileStore};
