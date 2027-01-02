//! Exhaustive abstract model of passwordless authentication, sessions, tokens
//! and ownership.
//!
//! Test-only formal model: symbolic credential/session transitions without
//! cryptography or transport. Production cookie/hash/email details remain
//! covered by the gateway integration tests. The short-code attempt bound is
//! imported from the production model constant.

use std::collections::BTreeSet;

use quantrule_gateway::auth::model::MAX_LOGIN_ATTEMPTS;

fn max_attempts() -> u8 {
    u8::try_from(MAX_LOGIN_ATTEMPTS)
        .expect("the production short-code attempt bound fits the model")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum CredentialKind {
    Code,
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum CredentialState {
    Issued,
    Consumed,
    Expired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum SessionState {
    None,
    Active,
    Revoked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum TokenState {
    None,
    Active,
    Revoked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct State {
    kind: CredentialKind,
    credential: CredentialState,
    session: SessionState,
    token: TokenState,
    token_generation: u8,
    attempts: u8,
    rate_limited: bool,
    profile_owner: bool,
    owner_matches: bool,
    authenticated: bool,
}

impl State {
    fn initial() -> Self {
        Self {
            kind: CredentialKind::Code,
            credential: CredentialState::Issued,
            session: SessionState::None,
            token: TokenState::None,
            token_generation: 0,
            attempts: 0,
            rate_limited: false,
            profile_owner: true,
            owner_matches: true,
            authenticated: false,
        }
    }
}

fn transitions(state: &State) -> Vec<State> {
    let mut next = Vec::new();
    let max = max_attempts();
    if state.credential == CredentialState::Issued && state.attempts < max {
        if !state.rate_limited {
            let mut verified = *state;
            verified.credential = CredentialState::Consumed;
            verified.session = SessionState::Active;
            verified.token = TokenState::Active;
            verified.token_generation = verified.token_generation.saturating_add(1);
            verified.authenticated = true;
            next.push(verified);
        }
        let mut wrong = *state;
        wrong.attempts = state.attempts.saturating_add(1);
        if wrong.attempts >= max {
            wrong.credential = CredentialState::Expired;
            wrong.rate_limited = true;
            wrong.authenticated = false;
        }
        next.push(wrong);

        let mut expired = *state;
        expired.credential = CredentialState::Expired;
        next.push(expired);
    }
    if state.session == SessionState::Active {
        let mut revoked = *state;
        revoked.session = SessionState::Revoked;
        revoked.authenticated = false;
        next.push(revoked);
    }
    if state.token == TokenState::Active {
        let mut revoked = *state;
        revoked.token = TokenState::Revoked;
        revoked.authenticated = false;
        next.push(revoked);
        let mut rotated = *state;
        rotated.token_generation = rotated.token_generation.saturating_add(1);
        next.push(rotated);
    }
    next
}

fn explore() -> BTreeSet<State> {
    let mut seen = BTreeSet::new();
    let link_initial = State {
        kind: CredentialKind::Link,
        ..State::initial()
    };
    let mut queue = vec![State::initial(), link_initial];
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

fn verify(state: State) -> Option<State> {
    if state.credential != CredentialState::Issued
        || state.attempts >= max_attempts()
        || state.rate_limited
    {
        return None;
    }
    let mut s = state;
    s.credential = CredentialState::Consumed;
    s.session = SessionState::Active;
    s.token = TokenState::Active;
    s.token_generation = s.token_generation.saturating_add(1);
    s.authenticated = true;
    Some(s)
}

fn authorize_profile(state: State) -> bool {
    state.authenticated
        && state.credential == CredentialState::Consumed
        && state.session == SessionState::Active
        && state.token == TokenState::Active
        && state.owner_matches
        && state.profile_owner
}

#[test]
fn production_attempt_bound_matches_the_model() {
    assert_eq!(u32::from(max_attempts()), MAX_LOGIN_ATTEMPTS);
}

#[test]
fn credentials_are_single_use_and_expired_or_replayed_credentials_never_verify() {
    let states = explore();
    let max = max_attempts();
    assert!(!states.is_empty());
    assert!(
        states
            .iter()
            .any(|state| state.kind == CredentialKind::Code)
    );
    assert!(
        states
            .iter()
            .any(|state| state.kind == CredentialKind::Link)
    );
    for state in &states {
        if state.credential != CredentialState::Issued {
            assert!(
                verify(*state).is_none(),
                "non-issued credential verified: {state:?}"
            );
        }
        if state.attempts >= max {
            assert!(!state.authenticated);
            assert_eq!(state.credential, CredentialState::Expired);
        }
        if state.authenticated {
            assert_eq!(state.credential, CredentialState::Consumed);
            assert_eq!(state.session, SessionState::Active);
            assert_eq!(state.token, TokenState::Active);
        }
    }
}

#[test]
fn revoked_sessions_tokens_and_wrong_owner_never_authorize() {
    let states = explore();
    for state in &states {
        if state.session == SessionState::Revoked {
            assert!(!authorize_profile(*state));
        }
        if state.token == TokenState::Revoked {
            assert!(!authorize_profile(*state));
        }
        if !state.owner_matches || !state.profile_owner {
            assert!(!authorize_profile(*state));
        }
    }
    let active = states
        .iter()
        .find(|state| state.session == SessionState::Active && state.token == TokenState::Active)
        .expect("active session trace");
    assert!(authorize_profile(*active));
    for state in &states {
        let mut wrong_owner = *state;
        wrong_owner.owner_matches = false;
        assert!(!authorize_profile(wrong_owner));
        let mut foreign_profile = *state;
        foreign_profile.profile_owner = false;
        assert!(!authorize_profile(foreign_profile));
    }
}

#[test]
fn expired_link_and_max_wrong_attempts_are_terminal_for_that_credential() {
    let states = explore();
    let max = max_attempts();
    for state in &states {
        if state.credential == CredentialState::Expired {
            assert!(verify(*state).is_none());
            assert!(!state.authenticated);
        }
    }
    for kind in [CredentialKind::Code, CredentialKind::Link] {
        let mut current = State {
            kind,
            ..State::initial()
        };
        for attempt in 1..=max {
            current = transitions(&current)
                .into_iter()
                .find(|state| state.attempts == attempt)
                .expect("wrong attempt transition");
            if attempt < max {
                assert_eq!(current.credential, CredentialState::Issued);
                assert!(!current.rate_limited);
            }
        }
        assert_eq!(current.attempts, max);
        assert_eq!(current.credential, CredentialState::Expired);
        assert!(current.rate_limited);
        assert!(verify(current).is_none());
    }
}

#[test]
fn token_rotation_preserves_only_active_access_and_cannot_resurrect_revocation() {
    let states = explore();
    let active = states
        .iter()
        .find(|state| state.token == TokenState::Active)
        .expect("active token");
    let rotations: Vec<_> = transitions(active)
        .into_iter()
        .filter(|state| {
            state.token == TokenState::Active
                && state.token_generation == active.token_generation + 1
        })
        .collect();
    assert!(!rotations.is_empty());
    for rotated in rotations {
        assert_eq!(rotated.token_generation, active.token_generation + 1);
        assert!(authorize_profile(rotated));
    }
    for state in &states {
        if state.token == TokenState::Revoked {
            assert!(transitions(state).iter().all(|next| {
                next.token == TokenState::Revoked
                    || next.token == TokenState::Active && next == state
            }));
        }
    }
}

#[test]
fn rate_limited_and_ownership_checked_traces_never_authorize() {
    let states = explore();
    assert!(states.iter().any(|state| state.rate_limited));
    for state in &states {
        if state.rate_limited {
            assert!(!authorize_profile(*state));
            assert!(verify(*state).is_none());
        }
    }
}

#[test]
fn auth_exploration_is_deterministic() {
    assert_eq!(explore(), explore());
}
