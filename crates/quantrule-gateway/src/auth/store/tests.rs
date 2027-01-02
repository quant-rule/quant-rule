//! Account-store tests, split from the store implementation.

use super::*;
use crate::auth::token::hash_secret;

fn user(id: &str, email: &str) -> UserRecord {
    UserRecord {
        user_id: id.to_owned(),
        email: email.to_owned(),
        status: "active".to_owned(),
        created_at: "2026-12-04T00:00:00Z".to_owned(),
        email_verified_at: None,
    }
}

#[tokio::test]
async fn a_user_round_trips_and_duplicate_email_is_refused() {
    let store = MemoryAuthStore::default();
    store
        .create_user(user("u1", "a@quantrule.test"))
        .await
        .expect("create");
    assert_eq!(
        store
            .find_user_by_email("a@quantrule.test")
            .await
            .expect("find"),
        Some(user("u1", "a@quantrule.test"))
    );
    assert!(
        store
            .create_user(user("u2", "a@quantrule.test"))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_sign_in_request_limit_is_atomic() {
    let store = MemoryAuthStore::default();
    let now = "2026-12-10T00:00:00Z";
    let since = "2026-12-09T23:59:00Z";
    let (left, right) = tokio::join!(
        store.record_request_if_allowed("a@quantrule.test", now, since, since, 1),
        store.record_request_if_allowed("b@quantrule.test", now, since, since, 1),
    );
    let outcomes = [left.expect("left"), right.expect("right")];
    assert_eq!(
        outcomes
            .iter()
            .filter(|outcome| **outcome == LoginRequestOutcome::Recorded)
            .count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|outcome| **outcome == LoginRequestOutcome::RateLimited)
            .count(),
        1
    );
}

#[tokio::test]
async fn a_code_is_consumed_once_and_expires_after_five_attempts() {
    let store = MemoryAuthStore::default();
    store
        .create_login(LoginRecord {
            login_id: "l1".to_owned(),
            email: "a@quantrule.test".to_owned(),
            user_id: Some("u1".to_owned()),
            link_hash: hash_secret("link"),
            code_hash: hash_secret("CODE"),
            purpose: "login".to_owned(),
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            expires_at: "2026-12-04T00:15:00Z".to_owned(),
            consumed_at: None,
            attempts: 0,
        })
        .await
        .expect("login");
    let grant = store
        .consume_login(
            Some("a@quantrule.test"),
            None,
            Some(&hash_secret("CODE")),
            "2026-12-04T00:01:00Z",
        )
        .await
        .expect("consume")
        .expect("grant");
    assert_eq!(grant.email, "a@quantrule.test");
    assert!(
        store
            .consume_login(
                Some("a@quantrule.test"),
                None,
                Some(&hash_secret("CODE")),
                "2026-12-04T00:02:00Z",
            )
            .await
            .expect("second")
            .is_none()
    );
}

#[tokio::test]
async fn a_failed_email_can_be_claimed_again_but_a_sent_one_cannot() {
    let store = MemoryAuthStore::default();
    assert!(
        store
            .claim_email(
                "e1",
                "u1",
                "run_succeeded",
                "r1",
                "2026-12-04T00:00:00Z",
                "2026-12-03T23:50:00Z",
            )
            .await
            .expect("claim")
    );
    store
        .finish_email("e1", "failed", Some("relay down"), "2026-12-04T00:01:00Z")
        .await
        .expect("finish");
    assert!(
        store
            .claim_email(
                "e2",
                "u1",
                "run_succeeded",
                "r1",
                "2026-12-04T00:02:00Z",
                "2026-12-03T23:52:00Z",
            )
            .await
            .expect("retry")
    );
    store
        .finish_email(
            "e2",
            "failed",
            Some("relay still down"),
            "2026-12-04T00:03:00Z",
        )
        .await
        .expect("second failure");
    assert!(
        store
            .claim_email(
                "e3",
                "u1",
                "run_succeeded",
                "r1",
                "2026-12-04T00:04:00Z",
                "2026-12-03T23:54:00Z",
            )
            .await
            .expect("third attempt")
    );
    store
        .finish_email("e3", "sent", None, "2026-12-04T00:05:00Z")
        .await
        .expect("finish");
    assert!(
        !store
            .claim_email(
                "e4",
                "u1",
                "run_succeeded",
                "r1",
                "2026-12-04T00:06:00Z",
                "2026-12-03T23:56:00Z",
            )
            .await
            .expect("duplicate")
    );
}

#[tokio::test]
async fn a_live_pending_email_claim_is_not_reclaimed_but_a_stale_one_is() {
    let store = MemoryAuthStore::default();
    assert!(
        store
            .claim_email(
                "e1",
                "u1",
                "run_succeeded",
                "r1",
                "2026-12-04T00:00:00Z",
                "2026-12-03T23:50:00Z",
            )
            .await
            .expect("claim")
    );
    // A redelivery while the first consumer is still sending must not send
    // the same email twice.
    assert!(
        !store
            .claim_email(
                "e2",
                "u1",
                "run_succeeded",
                "r1",
                "2026-12-04T00:05:00Z",
                "2026-12-03T23:55:00Z",
            )
            .await
            .expect("live claim")
    );
    // Once the lease has expired, the row is a crashed claim and may be
    // reclaimed by the redelivery.
    assert!(
        store
            .claim_email(
                "e3",
                "u1",
                "run_succeeded",
                "r1",
                "2026-12-04T00:10:01Z",
                "2026-12-04T00:00:01Z",
            )
            .await
            .expect("stale claim")
    );
}

#[tokio::test]
async fn an_email_claim_stops_at_five_attempts() {
    let store = MemoryAuthStore::default();
    for attempt in 0..5 {
        let now = format!("2026-12-04T00:0{attempt}:00Z");
        let stale_before = format!("2026-12-03T23:5{attempt}:00Z");
        assert!(
            store
                .claim_email("e1", "u1", "run_succeeded", "r1", &now, &stale_before)
                .await
                .expect("claim")
        );
        store
            .finish_email("e1", "failed", Some("relay down"), &now)
            .await
            .expect("finish");
    }
    assert!(
        !store
            .claim_email(
                "e6",
                "u1",
                "run_succeeded",
                "r1",
                "2026-12-04T01:00:00Z",
                "2026-12-04T00:50:00Z",
            )
            .await
            .expect("sixth attempt")
    );
}

#[tokio::test]
async fn a_session_refreshes_its_last_used_time() {
    let store = MemoryAuthStore::default();
    store
        .create_user(user("u1", "a@quantrule.test"))
        .await
        .expect("user");
    let token_hash = hash_secret("session-token");
    store
        .create_session(SessionRecord {
            session_id: "s1".to_owned(),
            user_id: "u1".to_owned(),
            token_hash: token_hash.clone(),
            kind: SessionKind::Cli,
            label: None,
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            last_used_at: None,
            expires_at: "2026-12-05T00:00:00Z".to_owned(),
            revoked_at: None,
        })
        .await
        .expect("session");
    let first = store
        .session_for_token(&token_hash, "2026-12-04T00:00:10Z")
        .await
        .expect("first use")
        .expect("grant");
    assert_eq!(
        first.session.last_used_at.as_deref(),
        Some("2026-12-04T00:00:10Z")
    );
    let second = store
        .session_for_token(&token_hash, "2026-12-04T00:00:20Z")
        .await
        .expect("second use")
        .expect("grant");
    assert_eq!(
        second.session.last_used_at.as_deref(),
        Some("2026-12-04T00:00:20Z")
    );
    let listed = store.list_sessions("u1").await.expect("list");
    assert_eq!(
        listed[0].last_used_at.as_deref(),
        Some("2026-12-04T00:00:20Z")
    );
}

#[tokio::test]
async fn revocation_is_owner_scoped_and_hashed_tokens_fail_closed() {
    let store = MemoryAuthStore::default();
    store
        .create_user(user("u1", "a@quantrule.test"))
        .await
        .expect("user");
    store
        .create_user(user("u2", "b@quantrule.test"))
        .await
        .expect("user");
    store
        .create_session(SessionRecord {
            session_id: "s1".to_owned(),
            user_id: "u1".to_owned(),
            token_hash: hash_secret("raw-session-token"),
            kind: SessionKind::Cli,
            label: None,
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            last_used_at: None,
            expires_at: "2026-12-05T00:00:00Z".to_owned(),
            revoked_at: None,
        })
        .await
        .expect("session");
    assert!(
        store
            .session_for_token("raw-session-token", "2026-12-04T00:00:10Z")
            .await
            .expect("raw lookup")
            .is_none(),
        "a raw token must not match the stored hash"
    );
    assert!(
        !store
            .revoke_session("s1", "u2", "2026-12-04T00:01:00Z")
            .await
            .expect("foreign revoke")
    );
    let before = store.list_sessions("u1").await.expect("list");
    assert!(before[0].revoked_at.is_none());
    assert!(
        store
            .revoke_session("s1", "u1", "2026-12-04T00:02:00Z")
            .await
            .expect("owner revoke")
    );
    let after = store.list_sessions("u1").await.expect("list");
    assert_eq!(after[0].revoked_at.as_deref(), Some("2026-12-04T00:02:00Z"));
    assert!(
        store
            .session_for_token(&hash_secret("raw-session-token"), "2026-12-04T00:02:00Z")
            .await
            .expect("revoked lookup")
            .is_none()
    );
}

#[tokio::test]
async fn five_wrong_codes_consume_the_row() {
    let store = MemoryAuthStore::default();
    store
        .create_login(LoginRecord {
            login_id: "l1".to_owned(),
            email: "a@quantrule.test".to_owned(),
            user_id: Some("u1".to_owned()),
            link_hash: hash_secret("link"),
            code_hash: hash_secret("CODE"),
            purpose: "login".to_owned(),
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            expires_at: "2026-12-04T00:15:00Z".to_owned(),
            consumed_at: None,
            attempts: 0,
        })
        .await
        .expect("login");
    for attempt in 0..5 {
        let grant = store
            .consume_login(
                Some("a@quantrule.test"),
                None,
                Some(&hash_secret(&format!("WRONG{attempt}"))),
                "2026-12-04T00:01:00Z",
            )
            .await
            .expect("wrong code");
        assert!(grant.is_none());
    }
    let grant = store
        .consume_login(
            Some("a@quantrule.test"),
            None,
            Some(&hash_secret("CODE")),
            "2026-12-04T00:02:00Z",
        )
        .await
        .expect("correct code");
    assert!(grant.is_none(), "the fifth failure consumed the row");
}

#[tokio::test]
async fn eleven_concurrent_distinct_email_claims_accept_exactly_ten() {
    let store = Arc::new(MemoryAuthStore::default());
    let now = "2026-12-04T00:10:00Z";
    let stale_before = "2026-12-04T00:00:00Z";
    let since = "2026-12-04T00:00:00Z";
    let mut tasks = Vec::new();
    for index in 0..11 {
        let store = Arc::clone(&store);
        tasks.push(tokio::spawn(async move {
            let email_id = format!("email-{index}");
            let subject = format!("run-{index}");
            store
                .claim_email_limited(
                    &email_id,
                    "u1",
                    "report",
                    &subject,
                    now,
                    stale_before,
                    since,
                    10,
                )
                .await
                .expect("the capped claim")
        }));
    }
    let mut claimed = 0;
    let mut rate_limited = 0;
    for task in tasks {
        match task.await.expect("the claim task") {
            EmailClaimOutcome::Claimed => claimed += 1,
            EmailClaimOutcome::RateLimited => rate_limited += 1,
            EmailClaimOutcome::AlreadyClaimed => panic!("a distinct subject was already claimed"),
        }
    }
    assert_eq!(claimed, 10, "the hourly cap did not admit ten subjects");
    assert_eq!(rate_limited, 1, "the eleventh subject was not rate limited");
    assert_eq!(
        store
            .count_recent_emails("u1", "report", since, None)
            .await
            .expect("the count"),
        10
    );
}
