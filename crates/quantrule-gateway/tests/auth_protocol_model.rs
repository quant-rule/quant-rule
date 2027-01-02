//! Exhaustive abstract model of passwordless authentication and ownership.
//!
//! Test-only formal model: symbolic credential/session transitions without
//! cryptography or transport. Production cookie/hash/email details remain
//! covered by the gateway integration tests.

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Credential {
    Issued,
    Consumed,
    Expired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Session {
    None,
    Active,
    Revoked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct State {
    credential: Credential,
    session: Session,
    attempts: u8,
    profile_owner: bool,
    authenticated: bool,
    owner_matches: bool,
}

impl State {
    fn initial() -> Self {
        Self {
            credential: Credential::Issued,
            session: Session::None,
            attempts: 0,
            profile_owner: true,
            authenticated: false,
            owner_matches: true,
        }
    }
}

fn transitions(state: &State) -> Vec<State> {
    let mut next = Vec::new();
    if state.credential == Credential::Issued && state.attempts < 3 {
        // Correct single-use verification issues a session.
        let mut s = *state;
        s.credential = Credential::Consumed;
        s.session = Session::Active;
        s.authenticated = true;
        next.push(s);

        // An incorrect attempt increments the bounded counter and keeps the link.
        let mut wrong = *state;
        wrong.attempts = state.attempts.saturating_add(1);
        if wrong.attempts >= 3 {
            wrong.credential = Credential::Expired;
        }
        next.push(wrong);

        // Expiry can happen before verification.
        let mut expired = *state;
        expired.credential = Credential::Expired;
        next.push(expired);
    }
    if state.session == Session::Active {
        let mut revoked = *state;
        revoked.session = Session::Revoked;
        revoked.authenticated = false;
        next.push(revoked);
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

fn verify(state: State) -> Option<State> {
    if state.credential != Credential::Issued || state.attempts >= 3 {
        return None;
    }
    let mut s = state;
    s.credential = Credential::Consumed;
    s.session = Session::Active;
    s.authenticated = true;
    Some(s)
}

fn authorize_profile(state: State) -> bool {
    state.authenticated
        && state.session == Session::Active
        && state.owner_matches
        && state.profile_owner
}

#[test]
fn credentials_are_single_use_and_expired_or_replayed_credentials_never_verify() {
    let states = explore();
    assert!(!states.is_empty());
    for state in &states {
        if state.credential != Credential::Issued {
            assert!(
                verify(*state).is_none(),
                "non-issued credential verified: {state:?}"
            );
        }
        if state.attempts >= 3 {
            assert!(!state.authenticated);
        }
    }
}

#[test]
fn revoked_sessions_never_authorize_and_ownership_is_required() {
    let states = explore();
    for state in &states {
        if state.session == Session::Revoked {
            assert!(!authorize_profile(*state));
        }
        if !state.owner_matches || !state.profile_owner {
            assert!(!authorize_profile(*state));
        }
    }
    let active = states
        .iter()
        .find(|state| state.session == Session::Active)
        .expect("active session trace");
    assert!(authorize_profile(*active));
    let mut wrong_owner = *active;
    wrong_owner.owner_matches = false;
    assert!(!authorize_profile(wrong_owner));
}

#[test]
fn expired_link_and_three_wrong_attempts_are_terminal_for_that_credential() {
    let states = explore();
    for state in &states {
        if state.credential == Credential::Expired {
            assert!(verify(*state).is_none());
        }
    }
    let initial = State::initial();
    let one = transitions(&initial)
        .into_iter()
        .find(|state| state.attempts == 1)
        .expect("wrong attempt");
    let two = transitions(&one)
        .into_iter()
        .find(|state| state.attempts == 2)
        .expect("second wrong attempt");
    let three = transitions(&two)
        .into_iter()
        .find(|state| state.attempts == 3)
        .expect("third wrong attempt");
    assert_eq!(three.credential, Credential::Expired);
    assert!(verify(three).is_none());
}
