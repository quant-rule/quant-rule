//! The session last-used refresh is display metadata, not authorization.
//!
//! The fast gate covers the in-memory store. This opt-in case installs a
//! trigger that refuses the `last_used_at` update and proves a valid session is
//! still authorized, so a metadata write failure cannot reject the user.

use quantrule_api::SessionKind;
use quantrule_gateway::adapters::postgres::auth::PgAuthStore;
use quantrule_gateway::auth::model::{SessionRecord, UserRecord};
use quantrule_gateway::auth::store::AuthStore;
use quantrule_gateway::auth::token::hash_secret;
use quantrule_runtime::adapters::postgres::{
    PgDatabase, apply_migrations_in as apply_postgres_migrations,
};

const USER_ID: &str = "session-usage-user";
const SESSION_ID: &str = "session-usage-test";
const TOKEN: &str = "session-usage-token";

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn a_failed_last_used_write_still_authorizes_the_session() {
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
    cleanup(database.pool()).await;

    let store = PgAuthStore::new(database.pool().clone());
    store
        .create_user(UserRecord {
            user_id: USER_ID.to_owned(),
            email: "session-usage@quantrule.test".to_owned(),
            status: "active".to_owned(),
            created_at: "2026-12-06T00:00:00Z".to_owned(),
            email_verified_at: Some("2026-12-06T00:00:00Z".to_owned()),
        })
        .await
        .expect("the user");
    let token_hash = hash_secret(TOKEN);
    store
        .create_session(SessionRecord {
            session_id: SESSION_ID.to_owned(),
            user_id: USER_ID.to_owned(),
            token_hash: token_hash.clone(),
            kind: SessionKind::Cli,
            label: None,
            created_at: "2026-12-06T00:00:00Z".to_owned(),
            last_used_at: None,
            expires_at: "2027-01-05T00:00:00Z".to_owned(),
            revoked_at: None,
        })
        .await
        .expect("the session");

    sqlx::query(
        "CREATE OR REPLACE FUNCTION gateway.reject_session_usage()
         RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
           IF NEW.session_id = 'session-usage-test'
              AND NEW.last_used_at IS DISTINCT FROM OLD.last_used_at THEN
             RAISE EXCEPTION 'test: last_used_at refused';
           END IF;
           RETURN NEW;
         END $$",
    )
    .execute(database.pool())
    .await
    .expect("the refusing function");
    sqlx::query("DROP TRIGGER IF EXISTS reject_session_usage ON gateway.sessions")
        .execute(database.pool())
        .await
        .expect("the old trigger");
    sqlx::query(
        "CREATE TRIGGER reject_session_usage BEFORE UPDATE ON gateway.sessions
         FOR EACH ROW EXECUTE FUNCTION gateway.reject_session_usage()",
    )
    .execute(database.pool())
    .await
    .expect("the refusing trigger");

    let grant = store
        .session_for_token(&token_hash, "2026-12-06T00:00:01Z")
        .await
        .expect("the session read")
        .expect("the valid session");
    assert_eq!(grant.session.session_id, SESSION_ID);
    assert_eq!(
        grant.session.last_used_at.as_deref(),
        Some("2026-12-06T00:00:01Z"),
        "the returned session carries the attempted use time"
    );

    sqlx::query("DROP TRIGGER IF EXISTS reject_session_usage ON gateway.sessions")
        .execute(database.pool())
        .await
        .expect("the trigger cleanup");
    sqlx::query("DROP FUNCTION IF EXISTS gateway.reject_session_usage()")
        .execute(database.pool())
        .await
        .expect("the function cleanup");
    cleanup(database.pool()).await;
}

async fn cleanup(pool: &sqlx::PgPool) {
    sqlx::query("DELETE FROM gateway.sessions WHERE user_id = $1")
        .bind(USER_ID)
        .execute(pool)
        .await
        .expect("the session cleanup");
    sqlx::query("DELETE FROM gateway.users WHERE user_id = $1")
        .bind(USER_ID)
        .execute(pool)
        .await
        .expect("the user cleanup");
}
