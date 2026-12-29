//! The in-memory stage store.
//!
//! The memory store is the test double and the local-development backend. It
//! implements the same state machine as the Postgres store so a test cannot
//! accept a transition production rejects: a queued stage starts on a claim, a
//! live lease is never stolen, an expired running stage is reclaimed up to
//! [`MAX_ATTEMPTS`](crate::stage::store::MAX_ATTEMPTS), and only a running
//! stage under the current term can succeed or fail.

mod artifacts;
mod outbox;
mod state;
mod store;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use super::store::{StageArtifactReferenceKind, StageRecord};

#[derive(Debug, Default)]
struct MemoryState {
    runs: BTreeMap<String, StageRecord>,
    submissions: BTreeMap<(String, String), String>,
    leases: BTreeMap<String, MemoryLease>,
    lease_epochs: BTreeMap<String, u64>,
    notifications: BTreeMap<String, MemoryNotification>,
    artifact_references: BTreeMap<(String, String, String), StageArtifactReferenceKind>,
    next_event_id: i64,
    reconcile_marks: BTreeSet<(String, String, String)>,
}

#[derive(Debug, Clone)]
struct MemoryLease {
    holder: String,
    term: u64,
    expires_at: SystemTime,
}

#[derive(Debug, Clone)]
struct MemoryNotification {
    event_id: i64,
    attempts: u32,
    last_error: Option<String>,
    published: bool,
    published_at: Option<Instant>,
}

/// An in-memory stage store, for tests and for a local instance.
#[derive(Debug, Clone)]
pub struct MemoryStages {
    inner: Arc<Mutex<MemoryState>>,
    lease_ttl: Duration,
}
