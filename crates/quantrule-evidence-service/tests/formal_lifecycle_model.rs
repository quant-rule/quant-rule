//! Exhaustive abstract model of run, outbox, lease, retry and publication.
//!
//! This is a test-only formal model: it never calls production code and never
//! feeds a model reading or a strategy decision. The abstraction is deliberately
//! small enough to enumerate every reachable state. Claim attempts mirror the
//! production `MAX_ATTEMPTS` contract: the initial claim is attempt one.

use std::collections::BTreeSet;

use quantrule_service_api::MAX_ATTEMPTS;

fn max_attempts() -> u8 {
    u8::try_from(MAX_ATTEMPTS).expect("the production attempt bound fits the model")
}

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
    outbox_pending: bool,
    lease_term: u8,
    lease_live: bool,
    stage_active: bool,
    artifacts_complete: bool,
    manifest_verified: bool,
    published: bool,
    finalized: bool,
    attempts: u8,
    dead_lettered: bool,
}

impl State {
    fn initial() -> Self {
        Self {
            run: RunState::Queued,
            outbox_pending: true,
            lease_term: 0,
            lease_live: false,
            stage_active: false,
            artifacts_complete: false,
            manifest_verified: false,
            published: false,
            finalized: false,
            attempts: 0,
            dead_lettered: false,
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
    let max = max_attempts();
    if state.run == RunState::Succeeded
        && !(state.finalized
            && state.manifest_verified
            && state.artifacts_complete
            && state.published
            && !state.lease_live
            && !state.stage_active
            && !state.outbox_pending)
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
            && state.artifacts_complete
            && !state.outbox_pending)
    {
        return false;
    }
    if state.manifest_verified && !state.artifacts_complete {
        return false;
    }
    if state.is_terminal() && (state.stage_active || state.lease_live) {
        return false;
    }
    if state.lease_term > max || state.attempts > max {
        return false;
    }
    if state.lease_term != state.attempts {
        return false;
    }
    if state.dead_lettered && state.run != RunState::Failed {
        return false;
    }
    if state.dead_lettered && state.attempts != max {
        return false;
    }
    true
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
    match state.run {
        RunState::Queued => {
            if state.outbox_pending {
                let mut s = *state;
                s.outbox_pending = false;
                next.push(s);
            } else if state.attempts < max {
                let mut s = *state;
                s.run = RunState::Running;
                s.attempts += 1;
                s.lease_term += 1;
                s.lease_live = true;
                s.stage_active = true;
                next.push(s);
            } else {
                let mut s = *state;
                s.run = RunState::Failed;
                s.dead_lettered = true;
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
                && !state.published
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
                s.artifacts_complete = false;
                next.push(s);
            }
            if !state.lease_live && state.attempts < max && !state.dead_lettered {
                let mut s = *state;
                s.attempts += 1;
                s.lease_term += 1;
                s.lease_live = true;
                s.stage_active = true;
                s.artifacts_complete = false;
                s.manifest_verified = false;
                next.push(s);
            }
            if !state.lease_live && state.attempts >= max && !state.dead_lettered {
                let mut s = *state;
                s.run = RunState::Failed;
                s.dead_lettered = true;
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
fn every_reachable_state_preserves_invariants_and_reaches_terminal() {
    let states = explore();
    assert!(!states.is_empty());
    assert!(
        states.len() > 30,
        "model unexpectedly small: {}",
        states.len()
    );
    for state in &states {
        assert!(invariants_hold(state), "invariant failed for {state:?}");
        assert!(
            state.is_terminal() || !environment_transitions(state).is_empty(),
            "non-terminal state has no environment transition: {state:?}"
        );
        assert!(
            can_reach_terminal_without_cancel(state),
            "non-terminal state cannot reach terminal without cancel: {state:?}"
        );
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
        assert!(!state.outbox_pending);
    }
}

#[test]
fn stale_lease_cannot_finalize_and_reclaim_keeps_verification() {
    let states = explore();
    for state in &states {
        if state.finalized {
            assert!(state.run == RunState::Succeeded);
            assert!(!state.lease_live);
        }
    }
    let running = states
        .iter()
        .find(|state| {
            state.run == RunState::Running
                && state.lease_live
                && state.stage_active
                && state.attempts < max_attempts()
        })
        .expect("a live running state");
    let expired = environment_transitions(running)
        .into_iter()
        .find(|state| !state.lease_live && !state.stage_active)
        .expect("lease expiry transition");
    assert!(!expired.published);
    assert!(!expired.manifest_verified);
    assert!(!expired.finalized);
    let expired_transitions = environment_transitions(&expired);
    assert!(
        !expired_transitions
            .iter()
            .any(|state| state.published && !state.lease_live)
    );
    assert!(
        expired_transitions
            .iter()
            .any(|state| state.lease_live && state.stage_active)
    );
}

#[test]
fn duplicate_finalize_is_impossible_and_terminal_states_are_absorbing() {
    let states = explore();
    for state in &states {
        if state.finalized {
            assert!(
                !transitions(state)
                    .iter()
                    .any(|next| next.finalized && next != state),
                "a finalized state can finalize again: {state:?}"
            );
        }
        if state.is_terminal() {
            assert!(
                transitions(state).is_empty(),
                "terminal state moved: {state:?}"
            );
            assert_eq!(cancel(*state, true), None);
        }
    }
    let initial = State::initial();
    assert_eq!(cancel(initial, false), None);
    assert_eq!(
        cancel(initial, true).map(|state| state.run),
        Some(RunState::Cancelled)
    );
}

#[test]
fn attempts_are_bounded_and_exhaustion_reaches_dead_letter() {
    let states = explore();
    let max = max_attempts();
    let dead_lettered: Vec<_> = states.iter().filter(|state| state.dead_lettered).collect();
    assert!(!dead_lettered.is_empty());
    for state in &states {
        assert!(state.attempts <= max);
        assert_eq!(state.attempts, state.lease_term);
    }
    for state in dead_lettered {
        assert_eq!(state.run, RunState::Failed);
        assert_eq!(state.attempts, max);
        assert!(transitions(state).is_empty());
    }
}

#[test]
fn model_exploration_is_deterministic() {
    let first = explore();
    let second = explore();
    assert_eq!(first, second);
    let ordered: BTreeSet<State> = first.iter().copied().collect();
    assert_eq!(first, ordered);
}
