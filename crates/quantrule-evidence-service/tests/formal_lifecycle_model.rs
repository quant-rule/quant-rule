//! Exhaustive abstract model of run, stage, lease and publication lifecycle.
//!
//! This is a test-only formal model: it never calls production code and never
//! feeds a model reading or a strategy decision. The abstraction is deliberately
//! small enough to enumerate every reachable state.

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum RunState {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct State {
    run: RunState,
    stage_active: bool,
    lease_term: u8,
    lease_live: bool,
    artifacts_complete: bool,
    manifest_verified: bool,
    published: bool,
    finalized: bool,
    outbox_pending: bool,
}

impl State {
    fn initial() -> Self {
        Self {
            run: RunState::Queued,
            stage_active: false,
            lease_term: 0,
            lease_live: false,
            artifacts_complete: false,
            manifest_verified: false,
            published: false,
            finalized: false,
            outbox_pending: true,
        }
    }

    fn is_terminal(&self) -> bool {
        matches!(
            self.run,
            RunState::Succeeded | RunState::Failed | RunState::Cancelled
        )
    }
}

fn invariants_hold(state: &State) -> bool {
    if state.run == RunState::Succeeded
        && !(state.finalized
            && state.manifest_verified
            && state.artifacts_complete
            && state.published
            && !state.lease_live)
    {
        return false;
    }
    if state.finalized
        && !(state.run == RunState::Succeeded
            && state.manifest_verified
            && state.artifacts_complete
            && state.published)
    {
        return false;
    }
    if state.published
        && !(state.run == RunState::Succeeded
            && state.manifest_verified
            && state.artifacts_complete)
    {
        return false;
    }
    if state.manifest_verified && !state.artifacts_complete {
        return false;
    }
    if state.is_terminal() && state.stage_active {
        return false;
    }
    if state.lease_term > 3 && state.lease_live {
        // The finite abstraction bounds lease rotation at three terms; real
        // leases are bounded by the retry/lease policy.
        return false;
    }
    true
}

fn transitions(state: &State) -> Vec<State> {
    let mut next = Vec::new();
    if state.is_terminal() {
        return next;
    }
    match state.run {
        RunState::Queued => {
            if state.outbox_pending && state.lease_term < 3 {
                let mut s = *state;
                s.run = RunState::Running;
                s.lease_term += 1;
                s.lease_live = true;
                s.stage_active = true;
                s.outbox_pending = false;
                next.push(s);
            }
        }
        RunState::Running => {
            if state.stage_active && state.lease_live {
                let mut s = *state;
                s.stage_active = false;
                s.artifacts_complete = true;
                next.push(s);
            }
            if state.artifacts_complete
                && state.lease_live
                && !state.manifest_verified
                && !state.stage_active
            {
                let mut s = *state;
                s.manifest_verified = true;
                next.push(s);
            }
            if state.manifest_verified
                && state.lease_live
                && !state.stage_active
                && !state.finalized
            {
                let mut s = *state;
                s.finalized = true;
                s.published = true;
                s.run = RunState::Succeeded;
                s.lease_live = false;
                next.push(s);
            }
            if state.lease_live {
                let mut s = *state;
                s.lease_live = false;
                s.stage_active = false;
                s.manifest_verified = false;
                next.push(s);
            }
            if !state.lease_live && state.lease_term < 3 {
                let mut s = *state;
                s.lease_term += 1;
                s.lease_live = true;
                s.stage_active = true;
                s.manifest_verified = false;
                next.push(s);
            }
            if !state.stage_active && !state.published {
                let mut s = *state;
                s.run = RunState::Failed;
                s.lease_live = false;
                next.push(s);
            }
        }
        RunState::Succeeded | RunState::Failed | RunState::Cancelled => {}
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

fn cancel(state: State, is_owner: bool) -> Option<State> {
    if !is_owner || state.is_terminal() {
        return None;
    }
    let mut s = state;
    s.run = RunState::Cancelled;
    s.lease_live = false;
    s.stage_active = false;
    s.manifest_verified = false;
    Some(s)
}

#[test]
fn every_reachable_state_preserves_lifecycle_safety_invariants() {
    let states = explore();
    assert!(!states.is_empty());
    assert!(
        states.len() > 20,
        "model unexpectedly small: {}",
        states.len()
    );
    for state in &states {
        assert!(invariants_hold(state), "invariant failed for {state:?}");
    }
}

#[test]
fn a_succeeded_run_is_finalized_only_after_verified_complete_artifacts() {
    let states = explore();
    let succeeded: Vec<_> = states
        .iter()
        .filter(|state| state.run == RunState::Succeeded)
        .collect();
    assert!(!succeeded.is_empty());
    for state in succeeded {
        assert!(state.finalized);
        assert!(state.manifest_verified);
        assert!(state.artifacts_complete);
        assert!(state.published);
        assert!(!state.lease_live);
    }
}

#[test]
fn stale_lease_cannot_finalize_and_reclaim_reaches_the_same_terminal_flags() {
    let states = explore();
    for state in &states {
        if state.finalized {
            assert!(state.run == RunState::Succeeded);
            assert!(!state.lease_live);
        }
    }
    let running = states
        .iter()
        .find(|state| state.run == RunState::Running && state.lease_live)
        .expect("a live running state");
    let expired = transitions(running)
        .into_iter()
        .find(|state| !state.lease_live)
        .expect("lease expiry transition");
    assert!(!expired.finalized);
    assert!(
        transitions(&expired)
            .iter()
            .any(|state| state.lease_live && state.stage_active)
    );
}

#[test]
fn terminal_states_are_absorbing_and_cancel_requires_ownership() {
    let states = explore();
    for state in states.iter().filter(|state| state.is_terminal()) {
        assert!(
            transitions(state).is_empty(),
            "terminal state moved: {state:?}"
        );
        assert_eq!(cancel(*state, true), None);
    }
    let initial = State::initial();
    assert_eq!(cancel(initial, false), None);
    assert_eq!(
        cancel(initial, true).map(|state| state.run),
        Some(RunState::Cancelled)
    );
}
