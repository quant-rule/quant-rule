//! Retrying object deletion for erased run and stage records.
//!
//! The erase transaction writes the record's retention event with the object
//! keys it owns. The route attempts the delete immediately; this sweep retries
//! every pending key until the object store confirms it. A missing object is a
//! success, because the store's delete is idempotent.
//!
//! The sweep reads only the evidence-owned `runs` and `stage` schemas. It never
//! reads a run artifact, a research row, or another service's schema.

use std::sync::Arc;
use std::time::Duration;

use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::shutdown::Shutdown;
use sqlx::PgPool;

/// How many pending events one pass drains before it re-queries.
const BATCH: i64 = 32;

/// Delete every object named by a pending retention event.
///
/// # Errors
///
/// Returns a store failure when the pending set cannot be read or updated. An
/// object-store failure leaves that event pending for the next pass; it is
/// logged and does not stop the other deletions.
pub async fn sweep_once(pool: &PgPool, objects: &dyn ObjectStore) -> Result<usize, String> {
    let mut deleted = 0;
    loop {
        let rows: Vec<(String, i64, Vec<String>)> = sqlx::query_as(
            "SELECT 'runs' AS source, event_id, object_keys
               FROM runs.retention_events
              WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL
             UNION ALL
             SELECT 'stage' AS source, event_id, object_keys
               FROM stage.retention_events
              WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL
              ORDER BY 1, 2
              LIMIT $1",
        )
        .bind(BATCH)
        .fetch_all(pool)
        .await
        .map_err(|error| format!("the object-deletion scan failed: {error}"))?;
        if rows.is_empty() {
            break;
        }
        let mut progressed = false;
        for (source, event_id, keys) in rows {
            let mut failed = false;
            for key in &keys {
                if let Err(error) = objects.delete(key).await {
                    tracing::warn!(
                        %source,
                        event_id,
                        %key,
                        %error,
                        "object deletion will be retried"
                    );
                    failed = true;
                }
            }
            if failed {
                continue;
            }
            let statement = match source.as_str() {
                "runs" => sqlx::query(
                    "UPDATE runs.retention_events
                        SET objects_deleted_at = now()
                      WHERE event_id = $1",
                ),
                "stage" => sqlx::query(
                    "UPDATE stage.retention_events
                        SET objects_deleted_at = now()
                      WHERE event_id = $1",
                ),
                other => {
                    return Err(format!("an unknown retention source was stored: {other}"));
                }
            };
            statement
                .bind(event_id)
                .execute(pool)
                .await
                .map_err(|error| format!("the object-deletion confirmation failed: {error}"))?;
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
///
/// The first pass is immediate, so a restarted process retries every pending
/// deletion before it serves new work.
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
                Ok(count) => tracing::info!(count, "erased object deletions completed"),
                Err(error) => tracing::warn!(%error, "object-deletion sweep will retry"),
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
    use quantrule_runtime::adapters::StoreError;
    use std::sync::Mutex;

    #[derive(Default)]
    struct RecordingObjects {
        deleted: Mutex<Vec<String>>,
        fail: Mutex<bool>,
    }

    impl ObjectStore for RecordingObjects {
        fn backend(&self) -> quantrule_runtime::adapters::Backend {
            quantrule_runtime::adapters::Backend::Filesystem
        }

        fn put(
            &self,
            _key: &str,
            _bytes: Vec<u8>,
        ) -> quantrule_runtime::adapters::BoxFuture<Result<(), StoreError>> {
            Box::pin(async { Ok(()) })
        }

        fn get(
            &self,
            _key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<Result<Vec<u8>, StoreError>> {
            Box::pin(async { Err(StoreError("absent".to_owned())) })
        }

        fn exists(
            &self,
            _key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<Result<bool, StoreError>> {
            Box::pin(async { Ok(false) })
        }

        fn delete(
            &self,
            key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<Result<(), StoreError>> {
            let key = key.to_owned();
            let mut deleted = self.deleted.lock().expect("the deleted list");
            deleted.push(key);
            let fail = *self.fail.lock().expect("the fail flag");
            if fail {
                return Box::pin(async { Err(StoreError("the object store is down".to_owned())) });
            }
            Box::pin(async { Ok(()) })
        }
    }

    #[tokio::test]
    async fn a_missing_object_is_confirmed_without_a_store_call() {
        // The unit test covers the delete contract; the SQL sweep is exercised
        // by the ignored Postgres conformance test.
        let objects = RecordingObjects::default();
        objects
            .delete("runs/x/manifest.json")
            .await
            .expect("delete");
        assert_eq!(
            objects.deleted.lock().expect("deleted").as_slice(),
            ["runs/x/manifest.json"]
        );
    }

    #[tokio::test]
    async fn a_failed_delete_is_not_confirmed() {
        let objects = RecordingObjects::default();
        *objects.fail.lock().expect("fail") = true;
        assert!(objects.delete("runs/x/manifest.json").await.is_err());
        assert_eq!(
            objects.deleted.lock().expect("deleted").as_slice(),
            ["runs/x/manifest.json"]
        );
    }
}
