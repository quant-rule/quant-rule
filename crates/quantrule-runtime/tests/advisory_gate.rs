//! The session advisory gate release and cancellation contract.
//!
//! Run against a disposable Postgres:
//!
//! ```text
//! QR_TEST_DATABASE_URL=postgres://quantrule:quantrule@127.0.0.1:55432/quantrule \
//!   cargo test -p quantrule-runtime --test advisory_gate -- --ignored --nocapture
//! ```
//!
//! The test is ignored in the fast gate because it needs a database.

use std::time::Duration;

use quantrule_runtime::adapters::postgres::{Acquisition, AdvisoryGate, PgDatabase};

const GATE_KEY: i64 = 0x5152_5445_5354_4147;

fn database_url() -> String {
    std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    )
}

async fn assert_reacquires(gate: &AdvisoryGate) {
    let second = tokio::time::timeout(Duration::from_secs(5), gate.lock())
        .await
        .expect("the advisory lock stayed held after release")
        .expect("the second lock");
    second.release().await.expect("the second release");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn explicit_release_and_drop_both_free_the_session_lock() {
    let url = database_url();
    let database = PgDatabase::connect(&url).await.expect("the pool");
    let gate = AdvisoryGate::new(database.pool().clone(), GATE_KEY, Acquisition::TryWithRetry);

    let held = gate.lock().await.expect("the first lock");
    held.release().await.expect("the explicit release");
    assert_reacquires(&gate).await;

    let dropped = gate.lock().await.expect("the lock before drop");
    drop(dropped);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_reacquires(&gate).await;
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn a_cancelled_release_future_does_not_leak_the_lock() {
    let url = database_url();
    let database = PgDatabase::connect(&url).await.expect("the pool");
    let gate = AdvisoryGate::new(database.pool().clone(), GATE_KEY, Acquisition::TryWithRetry);

    let held = gate.lock().await.expect("the lock before cancellation");
    {
        let release = held.release();
        tokio::pin!(release);
        // Drop the future before it completes. The guard it owns must close or
        // unlock the session rather than return a locked connection to the pool.
        tokio::task::yield_now().await;
    }
    assert_reacquires(&gate).await;
}
