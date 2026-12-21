//! Disposable-Postgres coverage for the profile-scoped reconciliation marks
//! migration. The fast gate compiles this target but skips the database case
//! unless `QR_TEST_DATABASE_URL` names a disposable database.

use quantrule_evidence_service::migrations;

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn migration_43_adds_profile_scoped_marks_without_touching_legacy_rows() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = quantrule_runtime::adapters::postgres::PgDatabase::connect(&url)
        .await
        .expect("the Postgres pool");
    let available = migrations::available();
    quantrule_runtime::adapters::postgres::apply_migrations_in(database.pool(), "runs", &available)
        .await
        .expect("the evidence migrations");
    let migration = available
        .iter()
        .find(|migration| migration.version == 43)
        .expect("migration 43");

    let mut transaction = database.pool().begin().await.expect("a transaction");
    sqlx::raw_sql(
        "DROP TABLE runs.profile_reconcile_marks;
         INSERT INTO runs.reconcile_registered (kind, record_key)
         VALUES ('run', 'legacy-run')
         ON CONFLICT (kind, record_key) DO NOTHING;",
    )
    .execute(&mut *transaction)
    .await
    .expect("the pre-0043 state");
    sqlx::raw_sql(migration.sql)
        .execute(&mut *transaction)
        .await
        .expect("migration 43");

    let legacy: (String, String) = sqlx::query_as(
        "SELECT kind, record_key FROM runs.reconcile_registered
          WHERE kind = 'run' AND record_key = 'legacy-run'",
    )
    .fetch_one(&mut *transaction)
    .await
    .expect("the preserved legacy row");
    assert_eq!(legacy, ("run".to_owned(), "legacy-run".to_owned()));

    for profile in ["alpha", "beta"] {
        sqlx::query(
            "INSERT INTO runs.profile_reconcile_marks (profile_id, kind, record_key)
             VALUES ($1, 'run', 'legacy-run')
             ON CONFLICT (profile_id, kind, record_key) DO NOTHING",
        )
        .bind(profile)
        .execute(&mut *transaction)
        .await
        .expect("a profile-scoped mark");
    }
    sqlx::query(
        "INSERT INTO runs.profile_reconcile_marks (profile_id, kind, record_key)
         VALUES ('alpha', 'run', 'legacy-run')
         ON CONFLICT (profile_id, kind, record_key) DO NOTHING",
    )
    .execute(&mut *transaction)
    .await
    .expect("an idempotent repeat");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM runs.profile_reconcile_marks
          WHERE kind = 'run' AND record_key = 'legacy-run'",
    )
    .fetch_one(&mut *transaction)
    .await
    .expect("the mark count");
    assert_eq!(count, 2, "alpha and beta marks must coexist once each");

    let missing_profile = sqlx::query(
        "INSERT INTO runs.profile_reconcile_marks (kind, record_key)
         VALUES ('run', 'no-profile')",
    )
    .execute(&mut *transaction)
    .await;
    assert!(missing_profile.is_err(), "new marks must name a profile");

    transaction.rollback().await.expect("the rollback");
}
