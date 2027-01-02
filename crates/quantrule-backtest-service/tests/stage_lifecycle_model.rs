//! Exhaustive abstract model of diagnostic stage, lease, retry and publication.
//!
//! Test-only formal model: it never calls production code and never feeds a
//! model reading or strategy decision. Claim attempts mirror the production
//! `MAX_ATTEMPTS` contract: every claim consumes one attempt and the terminal
//! exhausted state is a dead-letter failure.

use std::collections::BTreeSet;

use quantrule_service_api::MAX_ATTEMPTS;

fn max_attempts() -> u8 {
    u8::try_from(MAX_ATTEMPTS).expect("the production attempt bound fits the model")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum StageStatus {
    Queued,
    Claimed,
    Running,
    Computed,
    Manifest,
    Finalized,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct State {
    status: StageStatus,
    lease_term: u8,
    lease_live: bool,
    manifest_written: bool,
    published: bool,
    attempts: u8,
    outbox_delivered: bool,
    dead_lettered: bool,
    error_recorded: bool,
}

impl State {
    fn initial() -> Self {
        Self {
            status: StageStatus::Queued,
            lease_term: 0,
            lease_live: false,
            manifest_written: false,
            published: false,
            attempts: 0,
            outbox_delivered: true,
            dead_lettered: false,
            error_recorded: false,
        }
    }

    fn is_terminal(&self) -> bool {
        matches!(
            self.status,
            StageStatus::Finalized | StageStatus::Failed | StageStatus::Cancelled
        )
    }
}

fn invariants_hold(state: &State) -> bool {
    let max = max_attempts();
    if state.status == StageStatus::Finalized
        && (!state.manifest_written
            || !state.published
            || state.lease_live
            || !state.outbox_delivered)
    {
        return false;
    }
    if state.published && (state.status != StageStatus::Finalized || !state.manifest_written) {
        return false;
    }
    if state.manifest_written
        && !matches!(state.status, StageStatus::Manifest | StageStatus::Finalized)
    {
        return false;
    }
    if state.is_terminal() && state.lease_live {
        return false;
    }
    if state.status == StageStatus::Manifest && !state.lease_live {
        return false;
    }
    if state.attempts > max || state.lease_term != state.attempts {
        return false;
    }
    if state.dead_lettered
        && (state.status != StageStatus::Failed || !state.error_recorded || state.attempts != max)
    {
        return false;
    }
    true
}

fn cancel(state: State, is_owner: bool) -> Option<State> {
    if !is_owner || state.is_terminal() {
        return None;
    }
    let mut s = state;
    s.status = StageStatus::Cancelled;
    s.lease_live = false;
    s.manifest_written = false;
    s.published = false;
    Some(s)
}

/// Environment/worker actions only; owner cancellation is a separate action.
fn environment_transitions(state: &State) -> Vec<State> {
    let mut next = Vec::new();
    if state.is_terminal() {
        return next;
    }
    let max = max_attempts();
    match state.status {
        StageStatus::Queued => {
            if !state.outbox_delivered {
                let mut s = *state;
                s.outbox_delivered = true;
                next.push(s);
            } else if state.attempts < max {
                let mut s = *state;
                s.status = StageStatus::Claimed;
                s.attempts += 1;
                s.lease_term += 1;
                s.lease_live = true;
                next.push(s);
            } else {
                let mut s = *state;
                s.status = StageStatus::Failed;
                s.dead_lettered = true;
                s.error_recorded = true;
                next.push(s);
            }
        }
        StageStatus::Claimed => {
            if state.lease_live {
                let mut s = *state;
                s.status = StageStatus::Running;
                next.push(s);
            }
            if state.lease_live {
                let mut s = *state;
                s.lease_live = false;
                s.status = StageStatus::Queued;
                s.outbox_delivered = false;
                next.push(s);
            }
        }
        StageStatus::Running => {
            if state.lease_live {
                let mut s = *state;
                s.status = StageStatus::Computed;
                next.push(s);
            }
            if state.lease_live {
                let mut s = *state;
                s.lease_live = false;
                s.status = StageStatus::Queued;
                s.outbox_delivered = false;
                next.push(s);
            }
        }
        StageStatus::Computed => {
            if state.lease_live {
                let mut s = *state;
                s.status = StageStatus::Manifest;
                s.manifest_written = true;
                next.push(s);
            }
            if state.lease_live {
                let mut s = *state;
                s.lease_live = false;
                s.status = StageStatus::Queued;
                s.outbox_delivered = false;
                next.push(s);
            }
        }
        StageStatus::Manifest => {
            if state.lease_live && state.manifest_written && !state.published {
                let mut s = *state;
                s.status = StageStatus::Finalized;
                s.published = true;
                s.lease_live = false;
                next.push(s);
            }
            if state.lease_live {
                let mut s = *state;
                s.lease_live = false;
                s.manifest_written = false;
                s.status = StageStatus::Queued;
                s.outbox_delivered = false;
                next.push(s);
            }
        }
        StageStatus::Finalized | StageStatus::Failed | StageStatus::Cancelled => {}
    }
    next
}

/// All transitions including the owner cancellation action.
fn transitions(state: &State) -> Vec<State> {
    let mut next = environment_transitions(state);
    if let Some(s) = cancel(*state, true)
        && !next.contains(&s)
    {
        next.push(s);
    }
    next
}

fn explore() -> BTreeSet<State> {
    let mut seen = BTreeSet::new();
    let mut queue = vec![State::initial()];
    while let Some(state) = queue.pop() {
        if !seen.insert(state) {
            continue;
        }
        for next in transitions(&state) {
            if !seen.contains(&next) {
                queue.push(next);
            }
        }
    }
    seen
}

fn can_reach_terminal_without_cancel(start: &State) -> bool {
    let mut seen = BTreeSet::new();
    let mut queue = vec![*start];
    while let Some(state) = queue.pop() {
        if state.is_terminal() {
            return true;
        }
        if !seen.insert(state) {
            continue;
        }
        queue.extend(environment_transitions(&state));
    }
    false
}

#[test]
fn production_attempt_bound_matches_the_model() {
    assert_eq!(u32::from(max_attempts()), MAX_ATTEMPTS);
}

#[test]
fn every_stage_state_holds_invariants_and_reaches_terminal() {
    let states = explore();
    assert!(states.len() >= 30, "small stage model: {}", states.len());
    for state in &states {
        assert!(invariants_hold(state), "stage invariant failed: {state:?}");
        assert!(
            state.is_terminal() || !environment_transitions(state).is_empty(),
            "non-terminal stage has no environment transition: {state:?}"
        );
        assert!(
            can_reach_terminal_without_cancel(state),
            "state cannot reach terminal without cancel: {state:?}"
        );
    }
}

#[test]
fn no_partial_publish_and_no_duplicate_finalize() {
    let states = explore();
    let finalized: Vec<_> = states
        .iter()
        .filter(|state| state.status == StageStatus::Finalized)
        .collect();
    assert!(!finalized.is_empty());
    for state in &finalized {
        assert!(state.manifest_written);
        assert!(state.published);
        assert!(!state.lease_live);
        assert!(transitions(state).is_empty());
        assert!(
            !transitions(state)
                .iter()
                .any(|next| next.published && next != *state)
        );
    }
    for state in &states {
        if state.published {
            assert_eq!(state.status, StageStatus::Finalized);
        }
    }
}

#[test]
fn a_stale_lease_cannot_publish_a_manifest() {
    let states = explore();
    let live_manifest = states
        .iter()
        .find(|state| state.status == StageStatus::Manifest && state.lease_live)
        .expect("live manifest state");
    let published: Vec<_> = transitions(live_manifest)
        .into_iter()
        .filter(|state| state.published)
        .collect();
    assert!(!published.is_empty());
    for state in published {
        assert_eq!(state.status, StageStatus::Finalized);
        assert!(!state.lease_live);
    }
    let expired = environment_transitions(live_manifest)
        .into_iter()
        .find(|state| state.status == StageStatus::Queued && !state.lease_live)
        .expect("expiry transition");
    assert!(!expired.published);
    assert!(!expired.manifest_written);
    assert_ne!(expired.status, StageStatus::Finalized);
}

#[test]
fn attempts_are_bounded_exhaustion_is_terminal_and_no_queued_state_is_stuck() {
    let states = explore();
    let max = max_attempts();
    assert!(states.iter().any(|state| state.dead_lettered));
    for state in &states {
        assert!(state.attempts <= max);
        assert_eq!(state.attempts, state.lease_term);
        if state.dead_lettered {
            assert_eq!(state.status, StageStatus::Failed);
            assert!(state.error_recorded);
            assert_eq!(state.attempts, max);
            assert!(transitions(state).is_empty());
        }
        if state.status == StageStatus::Queued && state.outbox_delivered && state.attempts == max {
            let exhausted: Vec<_> = environment_transitions(state)
                .into_iter()
                .filter(|next| next.status == StageStatus::Failed)
                .collect();
            assert_eq!(
                exhausted.len(),
                1,
                "a delivered queued stage at the attempt bound must fail"
            );
        }
    }
}

#[test]
fn cancellation_requires_ownership_and_is_terminal() {
    let initial = State::initial();
    assert_eq!(cancel(initial, false), None);
    let cancelled = cancel(initial, true).expect("owner cancel");
    assert_eq!(cancelled.status, StageStatus::Cancelled);
    assert!(transitions(&cancelled).is_empty());
    for state in explore().iter().filter(|state| state.is_terminal()) {
        assert_eq!(cancel(*state, true), None);
        assert!(transitions(state).is_empty());
    }
}

#[test]
fn stage_exploration_is_deterministic() {
    assert_eq!(explore(), explore());
}
