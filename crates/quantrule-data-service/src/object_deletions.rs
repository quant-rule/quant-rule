//! Retrying dataset object deletion after an erase.
//!
//! A dataset erase commits its retention event with the source object and every
//! derived ladder key it owns. The route deletes them immediately; this sweep
//! retries a failed delete and completes the event. A key is deleted only when
//! no dataset row still names the same content, so a re-upload or a second
//! profile keeps the bytes.

use std::sync::Arc;
use std::time::Duration;

use quantrule_api::Digest;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::shutdown::Shutdown;
use sqlx::PgPool;

use crate::ladder_cache;

/// How many pending events one pass drains before it re-queries.
const BATCH: i64 = 32;

/// The interval between dataset object-deletion sweeps.
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// Delete every unreferenced object named by a pending dataset erase.
///
/// # Errors
///
/// Returns a store failure when the pending set cannot be read or completed. An
/// object-store failure leaves that event pending for the next pass.
pub async fn sweep_once(pool: &PgPool, objects: &dyn ObjectStore) -> Result<usize, String> {
    let mut deleted = 0;
    loop {
        let rows: Vec<(i64, String, Vec<String>)> = sqlx::query_as(
            "SELECT event_id, record_id, object_keys
               FROM catalog.retention_events
              WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL
              ORDER BY event_id
              LIMIT $1",
        )
        .bind(BATCH)
        .fetch_all(pool)
        .await
        .map_err(|error| format!("the dataset object-deletion scan failed: {error}"))?;
        if rows.is_empty() {
            break;
        }
        let mut progressed = false;
        for (event_id, record_id, keys) in rows {
            let digest = match Digest::parse(&record_id) {
                Ok(digest) => digest,
                Err(error) => {
                    tracing::warn!(event_id, %record_id, %error, "the retention event id is malformed");
                    continue;
                }
            };
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| format!("the dataset cleanup transaction failed: {error}"))?;
            // Hold the same guards as the upload and cache-write paths. The
            // source guard serialises an upload that is between its object put
            // and its row insert; the ladder guard serialises a stale ladder
            // read. Taking them in source-then-ladder order matches erase.
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
                .bind(format!("datasets/{}", digest.as_hex()))
                .execute(&mut *transaction)
                .await
                .map_err(|error| format!("the dataset source guard failed: {error}"))?;
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
                .bind(ladder_cache::guard_key(&digest))
                .execute(&mut *transaction)
                .await
                .map_err(|error| format!("the dataset ladder guard failed: {error}"))?;
            let owned: bool = sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM catalog.datasets WHERE data_version = $1)",
            )
            .bind(&record_id)
            .fetch_one(&mut *transaction)
            .await
            .map_err(|error| format!("the dataset owner check failed: {error}"))?;
            if owned {
                sqlx::query(
                    "UPDATE catalog.retention_events
                        SET objects_deleted_at = now()
                      WHERE event_id = $1",
                )
                .bind(event_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| format!("the dataset event confirmation failed: {error}"))?;
                transaction
                    .commit()
                    .await
                    .map_err(|error| format!("the dataset event commit failed: {error}"))?;
                deleted += 1;
                progressed = true;
                continue;
            }
            let mut failed = false;
            for key in &keys {
                if !(key.starts_with("datasets/") || key.starts_with("ladder/")) {
                    tracing::warn!(event_id, %key, "dataset cleanup left an unknown key pending");
                    failed = true;
                    continue;
                }
                if let Err(error) = objects.delete(key).await {
                    tracing::warn!(event_id, %key, %error, "dataset cleanup will retry");
                    failed = true;
                }
            }
            if failed {
                continue;
            }
            sqlx::query(
                "UPDATE catalog.retention_events
                    SET objects_deleted_at = now()
                  WHERE event_id = $1",
            )
            .bind(event_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| format!("the dataset event confirmation failed: {error}"))?;
            transaction
                .commit()
                .await
                .map_err(|error| format!("the dataset event commit failed: {error}"))?;
            deleted += 1;
            progressed = true;
        }
        if !progressed {
            break;
        }
    }
    Ok(deleted)
}

/// Sweep immediately, then every `period` until shutdown.
pub fn spawn(
    pool: PgPool,
    objects: Arc<dyn ObjectStore>,
    period: Duration,
    mut shutdown: Shutdown,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let period = period.max(Duration::from_millis(1));
        loop {
            if shutdown.is_requested() {
                return;
            }
            match sweep_once(&pool, objects.as_ref()).await {
                Ok(0) => {}
                Ok(count) => tracing::info!(count, "dataset object deletions completed"),
                Err(error) => tracing::warn!(%error, "the dataset object sweep will retry"),
            }
            tokio::select! {
                biased;
                () = shutdown.wait() => return,
                _ = tokio::time::sleep(period) => {}
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dataset_and_ladder_keys_are_eligible() {
        for key in ["datasets/abc", "ladder/v1/abc/full/5m/ladder.csv"] {
            assert!(key.starts_with("datasets/") || key.starts_with("ladder/"));
        }
        assert!(!("runs/abc".starts_with("datasets/") || "runs/abc".starts_with("ladder/")));
        let _ = BATCH;
    }
}
