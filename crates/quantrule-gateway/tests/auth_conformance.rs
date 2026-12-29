//! The shared `AuthStore` conformance suite.
//!
//! The same contract runs against `MemoryAuthStore` in the fast gate and,
//! when `QR_TEST_DATABASE_URL` names a disposable Postgres, against
//! `PgAuthStore`. It covers the credential-attempt, rate-window, session,
//! email-claim, and retention rules the gateway's two backends must share.

use quantrule_api::SessionKind;
use quantrule_gateway::adapters::postgres::auth::PgAuthStore;
use quantrule_gateway::auth::model::{
    LoginRecord, MAX_EMAIL_ATTEMPTS, MAX_LOGIN_ATTEMPTS, SessionRecord, UserRecord,
};
use quantrule_gateway::auth::store::{
    AuthStore, EmailClaimOutcome, LoginRequestOutcome, MemoryAuthStore,
};
use quantrule_gateway::auth::token::hash_secret;
use quantrule_runtime::adapters::postgres::{
    PgDatabase, apply_migrations_in as apply_postgres_migrations,
};

const USER_ID: &str = "auth-conformance-user";
const OLD_USER_ID: &str = "auth-conformance-old";
const EMAIL: &str = "auth-conformance@quantrule.test";
const OLD_EMAIL: &str = "auth-conformance-old@quantrule.test";
const NOW: &str = "2030-01-01T00:01:00Z";
const EXPIRES: &str = "2030-01-01T00:15:00Z";
const OLD: &str = "2020-01-01T00:00:00Z";

fn user(id: &str, email: &str, created_at: &str, verified: Option<&str>) -> UserRecord {
    UserRecord {
        user_id: id.to_owned(),
        email: email.to_owned(),
        status: "active".to_owned(),
        created_at: created_at.to_owned(),
        email_verified_at: verified.map(str::to_owned),
    }
}

fn login(id: &str, email: &str, link: &str, code: &str, created_at: &str) -> LoginRecord {
    LoginRecord {
        login_id: id.to_owned(),
        email: email.to_owned(),
        user_id: Some(USER_ID.to_owned()),
        link_hash: hash_secret(link),
        code_hash: hash_secret(code),
        purpose: "login".to_owned(),
        created_at: created_at.to_owned(),
        expires_at: EXPIRES.to_owned(),
        consumed_at: None,
        attempts: 0,
    }
}

fn session(
    id: &str,
    user_id: &str,
    token: &str,
    created_at: &str,
    expires_at: &str,
) -> SessionRecord {
    SessionRecord {
        session_id: id.to_owned(),
        user_id: user_id.to_owned(),
        token_hash: hash_secret(token),
        kind: SessionKind::Browser,
        label: None,
        created_at: created_at.to_owned(),
        last_used_at: None,
        expires_at: expires_at.to_owned(),
        revoked_at: None,
    }
}

async fn conformance(store: &dyn AuthStore) {
    let active = user(USER_ID, EMAIL, NOW, Some(NOW));
    store
        .create_user(active.clone())
        .await
        .expect("the conformance user creates");
    assert_eq!(
        store
            .find_user_by_email(EMAIL)
            .await
            .expect("the user lookup"),
        Some(active)
    );
    assert!(
        store
            .create_user(user("auth-conformance-duplicate", EMAIL, NOW, None))
            .await
            .is_err()
    );

    let global_since = "2031-01-01T00:00:00Z";
    let now = "2031-01-01T00:00:10Z";
    assert_eq!(
        store
            .record_request_if_allowed(EMAIL, now, global_since, global_since, 1)
            .await
            .expect("the first request"),
        LoginRequestOutcome::Recorded
    );
    assert_eq!(
        store
            .record_request_if_allowed(EMAIL, now, global_since, global_since, 1)
            .await
            .expect("the second request"),
        LoginRequestOutcome::RateLimited
    );

    store
        .create_login(login(
            "auth-conformance-login-1",
            EMAIL,
            "link-1",
            "code-1",
            NOW,
        ))
        .await
        .expect("the login creates");
    let grant = store
        .consume_login(
            Some(EMAIL),
            None,
            Some(&hash_secret("code-1")),
            "2030-01-01T00:02:00Z",
        )
        .await
        .expect("the code consumes")
        .expect("the grant");
    assert_eq!(grant.login_id, "auth-conformance-login-1");
    assert!(
        store
            .consume_login(
                Some(EMAIL),
                None,
                Some(&hash_secret("code-1")),
                "2030-01-01T00:03:00Z",
            )
            .await
            .expect("the replay")
            .is_none()
    );

    store
        .create_login(login(
            "auth-conformance-login-both",
            EMAIL,
            "link-both",
            "code-both",
            NOW,
        ))
        .await
        .expect("the dual-credential login creates");
    assert!(
        store
            .consume_login(
                Some(EMAIL),
                Some(&hash_secret("link-both")),
                Some(&hash_secret("code-both")),
                "2030-01-01T00:03:00Z",
            )
            .await
            .expect("the ambiguous request")
            .is_none(),
        "both credential forms in one request must be refused"
    );
    let unambiguous = store
        .consume_login(
            Some(EMAIL),
            Some(&hash_secret("link-both")),
            None,
            "2030-01-01T00:03:30Z",
        )
        .await
        .expect("the unambiguous retry")
        .expect("the grant");
    assert_eq!(unambiguous.login_id, "auth-conformance-login-both");

    store
        .create_login(login(
            "auth-conformance-login-2",
            EMAIL,
            "link-2",
            "code-2",
            NOW,
        ))
        .await
        .expect("the second login creates");
    for _ in 0..MAX_LOGIN_ATTEMPTS {
        assert!(
            store
                .consume_login(
                    Some(EMAIL),
                    None,
                    Some(&hash_secret("wrong-code")),
                    "2030-01-01T00:04:00Z",
                )
                .await
                .expect("the wrong code")
                .is_none()
        );
    }
    assert!(
        store
            .consume_login(
                Some(EMAIL),
                None,
                Some(&hash_secret("code-2")),
                "2030-01-01T00:05:00Z",
            )
            .await
            .expect("the exhausted code")
            .is_none()
    );

    store
        .create_session(session(
            "auth-conformance-session",
            USER_ID,
            "session-token",
            NOW,
            "2030-01-02T00:00:00Z",
        ))
        .await
        .expect("the session creates");
    let live = store
        .session_for_token(&hash_secret("session-token"), "2030-01-01T00:10:00Z")
        .await
        .expect("the session lookup")
        .expect("the live session");
    assert_eq!(live.user.user_id, USER_ID);
    assert!(
        store
            .revoke_session("auth-conformance-session", USER_ID, "2030-01-01T00:11:00Z",)
            .await
            .expect("the session revokes")
    );
    assert!(
        store
            .session_for_token(&hash_secret("session-token"), "2030-01-01T00:12:00Z")
            .await
            .expect("the revoked lookup")
            .is_none()
    );

    for attempt in 1..=MAX_EMAIL_ATTEMPTS {
        let email_id = format!("auth-conformance-email-{attempt}");
        assert!(
            store
                .claim_email(
                    &email_id,
                    USER_ID,
                    "run_succeeded",
                    "auth-run-1",
                    "2030-01-01T00:20:00Z",
                    "2030-01-01T00:00:00Z",
                )
                .await
                .expect("the email claim")
        );
        store
            .finish_email(
                &email_id,
                "failed",
                Some("relay down"),
                "2030-01-01T00:21:00Z",
            )
            .await
            .expect("the email outcome");
    }
    assert!(
        !store
            .claim_email(
                "auth-conformance-email-final",
                USER_ID,
                "run_succeeded",
                "auth-run-1",
                "2030-01-01T00:22:00Z",
                "2030-01-01T00:00:00Z",
            )
            .await
            .expect("the exhausted email claim")
    );
    assert_eq!(
        store
            .count_recent_emails(USER_ID, "run_succeeded", "2029-01-01T00:00:00Z", None,)
            .await
            .expect("the recent email count"),
        1
    );
    assert_eq!(
        store
            .count_recent_emails(
                USER_ID,
                "run_succeeded",
                "2029-01-01T00:00:00Z",
                Some("auth-run-1"),
            )
            .await
            .expect("the excluded email count"),
        0
    );

    for (index, expected) in [
        (0, EmailClaimOutcome::Claimed),
        (1, EmailClaimOutcome::Claimed),
        (2, EmailClaimOutcome::RateLimited),
    ] {
        assert_eq!(
            store
                .claim_email_limited(
                    &format!("auth-conformance-report-{index}"),
                    USER_ID,
                    "report",
                    &format!("auth-report-{index}"),
                    "2030-01-01T00:30:00Z",
                    "2030-01-01T00:00:00Z",
                    "2029-01-01T00:00:00Z",
                    2,
                )
                .await
                .expect("the capped claim"),
            expected,
            "capped claim {index}"
        );
    }
    assert_eq!(
        store
            .claim_email_limited(
                "auth-conformance-report-0-again",
                USER_ID,
                "report",
                "auth-report-0",
                "2030-01-01T00:31:00Z",
                "2030-01-01T00:00:00Z",
                "2029-01-01T00:00:00Z",
                2,
            )
            .await
            .expect("the duplicate capped claim"),
        EmailClaimOutcome::AlreadyClaimed
    );

    store
        .create_user(user(OLD_USER_ID, OLD_EMAIL, OLD, None))
        .await
        .expect("the old user creates");
    store
        .create_login(login(
            "auth-conformance-old-login",
            OLD_EMAIL,
            "old-link",
            "old-code",
            OLD,
        ))
        .await
        .expect("the old login creates");
    store
        .create_session(session(
            "auth-conformance-old-session",
            OLD_USER_ID,
            "old-session",
            OLD,
            OLD,
        ))
        .await
        .expect("the old session creates");
    let swept = store
        .sweep_expired(
            "2021-01-01T00:00:00Z",
            "2021-01-01T00:00:00Z",
            "2021-01-01T00:00:00Z",
            "2021-01-01T00:00:00Z",
            "2021-01-01T00:00:00Z",
        )
        .await
        .expect("the retention sweep");
    assert!(swept.users >= 1);
    assert!(
        store
            .find_user_by_id(OLD_USER_ID)
            .await
            .expect("the old user lookup")
            .is_none()
    );
}

#[tokio::test]
async fn the_memory_auth_store_conforms() {
    conformance(&MemoryAuthStore::default()).await;
}

async fn clean_postgres(pool: &sqlx::PgPool) {
    for statement in [
        "DELETE FROM gateway.email_log
          WHERE user_id IN ('auth-conformance-user', 'auth-conformance-old')",
        "DELETE FROM gateway.email_preferences
          WHERE user_id IN ('auth-conformance-user', 'auth-conformance-old')",
        "DELETE FROM gateway.sessions
          WHERE user_id IN ('auth-conformance-user', 'auth-conformance-old')",
        "DELETE FROM gateway.login_tokens
          WHERE email IN ('auth-conformance@quantrule.test',
                          'auth-conformance-old@quantrule.test')
             OR login_id LIKE 'auth-conformance-%'",
        "DELETE FROM gateway.login_requests
          WHERE email_normalized IN ('auth-conformance@quantrule.test',
                                     'auth-conformance-old@quantrule.test')",
        "DELETE FROM gateway.users
          WHERE user_id IN ('auth-conformance-user', 'auth-conformance-old',
                            'auth-conformance-duplicate')",
    ] {
        sqlx::query(statement)
            .execute(pool)
            .await
            .expect("the auth conformance cleanup");
    }
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_postgres_auth_store_conforms() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply_postgres_migrations(
        database.pool(),
        "gateway",
        &quantrule_gateway::migrations::gateway(),
    )
    .await
    .expect("the gateway migrations");
    clean_postgres(database.pool()).await;
    conformance(&PgAuthStore::new(database.pool().clone())).await;
    clean_postgres(database.pool()).await;
}
