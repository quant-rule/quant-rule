//! The result-email claim lease against a disposable Postgres.
//!
//! The fast gate uses the in-memory store. This opt-in case proves the SQL
//! treats a live pending claim as in flight and a stale one as a crashed claim,
//! which is the window a gateway restart leaves behind.

use quantrule_gateway::adapters::postgres::auth::PgAuthStore;
use quantrule_gateway::auth::store::{AuthStore, AuthStoreError, EmailClaimOutcome};
use quantrule_runtime::adapters::postgres::{
    PgDatabase, apply_migrations_in as apply_postgres_migrations,
};

const USER_ID: &str = "claim-lease-user";
const EMAIL_ID: &str = "claim-lease-email";

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn a_stale_pending_claim_is_reclaimed_and_a_live_one_is_not() {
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
    sqlx::query("DELETE FROM gateway.email_log WHERE user_id = $1")
        .bind(USER_ID)
        .execute(database.pool())
        .await
        .expect("the email cleanup");
    sqlx::query("DELETE FROM gateway.users WHERE user_id = $1")
        .bind(USER_ID)
        .execute(database.pool())
        .await
        .expect("the user cleanup");
    sqlx::query(
        "INSERT INTO gateway.users
            (user_id, email, email_normalized, status, created_at, email_verified_at)
         VALUES ($1, 'claim-lease@quantrule.test', 'claim-lease@quantrule.test',
                 'active', $2::timestamptz, $2::timestamptz)",
    )
    .bind(USER_ID)
    .bind("2026-12-04T00:00:00Z")
    .execute(database.pool())
    .await
    .expect("the claim-lease user");

    let store = PgAuthStore::new(database.pool().clone());
    assert!(
        store
            .claim_email(
                EMAIL_ID,
                USER_ID,
                "run_succeeded",
                "run-1",
                "2026-12-04T00:00:00Z",
                "2026-12-03T23:50:00Z",
            )
            .await
            .expect("the first claim")
    );
    assert!(
        !store
            .email_accepted(USER_ID, "run_succeeded", "run-1")
            .await
            .expect("the pending acceptance check"),
        "a pending claim is not an accepted email"
    );
    assert!(
        !store
            .claim_email(
                "claim-lease-email-2",
                USER_ID,
                "run_succeeded",
                "run-1",
                "2026-12-04T00:05:00Z",
                "2026-12-03T23:55:00Z",
            )
            .await
            .expect("the live redelivery")
    );
    assert!(
        store
            .claim_email(
                "claim-lease-email-3",
                USER_ID,
                "run_succeeded",
                "run-1",
                "2026-12-04T00:10:01Z",
                "2026-12-04T00:00:01Z",
            )
            .await
            .expect("the stale redelivery")
    );
    store
        .finish_email("claim-lease-email-3", "sent", None, "2026-12-04T00:10:02Z")
        .await
        .expect("the sent outcome");
    assert!(
        store
            .email_accepted(USER_ID, "run_succeeded", "run-1")
            .await
            .expect("the sent acceptance check"),
        "a sent row is accepted"
    );
    assert!(
        !store
            .email_accepted(USER_ID, "run_succeeded", "other-subject")
            .await
            .expect("the other-subject acceptance check"),
        "acceptance is scoped by kind and subject"
    );
    assert!(
        !store
            .email_accepted(USER_ID, "report", "run-1")
            .await
            .expect("the other-kind acceptance check"),
        "acceptance is not shared across kinds"
    );
    let duplicate: Result<bool, AuthStoreError> = store
        .claim_email(
            "claim-lease-email-4",
            USER_ID,
            "run_succeeded",
            "run-1",
            "2026-12-04T00:11:00Z",
            "2026-12-04T00:01:00Z",
        )
        .await;
    assert!(!duplicate.expect("the duplicate claim"));

    sqlx::query("DELETE FROM gateway.email_log WHERE user_id = $1")
        .bind(USER_ID)
        .execute(database.pool())
        .await
        .expect("the email cleanup");
    sqlx::query("DELETE FROM gateway.users WHERE user_id = $1")
        .bind(USER_ID)
        .execute(database.pool())
        .await
        .expect("the user cleanup");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn eleven_concurrent_distinct_subjects_accept_exactly_ten_in_postgres() {
    use std::sync::Arc;

    const CAP_USER: &str = "claim-cap-user";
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
    sqlx::query("DELETE FROM gateway.email_log WHERE user_id = $1")
        .bind(CAP_USER)
        .execute(database.pool())
        .await
        .expect("the email cleanup");
    sqlx::query("DELETE FROM gateway.users WHERE user_id = $1")
        .bind(CAP_USER)
        .execute(database.pool())
        .await
        .expect("the user cleanup");
    sqlx::query(
        "INSERT INTO gateway.users
            (user_id, email, email_normalized, status, created_at, email_verified_at)
         VALUES ($1, 'claim-cap@quantrule.test', 'claim-cap@quantrule.test',
                 'active', $2::timestamptz, $2::timestamptz)",
    )
    .bind(CAP_USER)
    .bind("2026-12-04T00:00:00Z")
    .execute(database.pool())
    .await
    .expect("the capped user");
    let store = Arc::new(PgAuthStore::new(database.pool().clone()));
    let barrier = Arc::new(tokio::sync::Barrier::new(11));
    let mut tasks = Vec::new();
    for index in 0..11 {
        let store = Arc::clone(&store);
        let barrier = Arc::clone(&barrier);
        tasks.push(tokio::spawn(async move {
            barrier.wait().await;
            store
                .claim_email_limited(
                    &format!("cap-email-{index}"),
                    CAP_USER,
                    "report",
                    &format!("run-{index}"),
                    "2026-12-04T00:10:00Z",
                    "2026-12-04T00:00:00Z",
                    "2026-12-04T00:00:00Z",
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
    assert_eq!(claimed, 10);
    assert_eq!(rate_limited, 1);
    sqlx::query("DELETE FROM gateway.email_log WHERE user_id = $1")
        .bind(CAP_USER)
        .execute(database.pool())
        .await
        .expect("the email cleanup");
    sqlx::query("DELETE FROM gateway.users WHERE user_id = $1")
        .bind(CAP_USER)
        .execute(database.pool())
        .await
        .expect("the user cleanup");
}
