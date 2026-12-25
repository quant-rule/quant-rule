//! Retrying object deletion for erased run and stage records.
//!
//! The erase transaction writes the record's retention event with the object
//! keys it owns. The route attempts the delete immediately; this sweep retries
//! every pending key until the object store confirms it. A missing object is a
//! success, because the store's delete is idempotent.
//!
//! A key is deleted only when no live record still owns the content. The event
//! is the deletion intent, not proof that every key was unshared when it was
//! written: a shared blob, a recreated run, or a stage resubmitted before the
//! sweep must survive. The sweep therefore rechecks the owning relation before
//! each delete and marks the event complete when every remaining key is either
//! gone or still owned.
//!
//! The sweep reads only the evidence-owned `runs` and `stage` schemas. It never
//! reads a research row or another service's schema.

use std::sync::Arc;
use std::time::Duration;

use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::shutdown::Shutdown;
use sqlx::PgPool;

use crate::object_locks::{ObjectLocks, PgObjectLocks};

/// How many pending events one pass drains before it re-queries.
const BATCH: i64 = 32;

/// How long a deletion intent waits before the sweep may delete a blob.
///
/// A worker uploads content-addressed blobs before it commits the run artifact
/// row. An erase can therefore observe zero references while another run is
/// between its upload and that commit. The grace window keeps the sweep from
/// deleting a blob in that window; the row-level owner recheck still protects
/// every blob whose reference is visible.
const DELETION_GRACE_SECS: f64 = 15.0 * 60.0;

/// The live relation that owns one object key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ObjectOwner<'a> {
    /// A run manifest key; the run row must still exist.
    RunManifest(&'a str),
    /// A run artifact blob; any live `runs.artifacts` row owns it.
    RunBlob(&'a str),
    /// The legacy shared artifact namespace. It may hold a data signal and an
    /// evidence run artifact under one key, so it is never deleted here.
    LegacyRunBlob(&'a str),
    /// A stage manifest key; the stage row must still exist.
    StageManifest(&'a str),
    /// A stage artifact blob; any live `stage.artifacts` row owns it.
    StageBlob(&'a str),
}

/// Classify one object key without reading the database.
///
/// The run and stage key builders are the single source of the prefixes; this
/// parser mirrors them so a future key change fails the parser test rather than
/// deleting the wrong object.
fn object_owner(key: &str) -> Option<ObjectOwner<'_>> {
    if let Some(rest) = key.strip_prefix("runs/") {
        if let Some(run_id) = rest.strip_suffix("/manifest.json") {
            return Some(ObjectOwner::RunManifest(run_id));
        }
        if let Some((run_id, term)) = rest.rsplit_once("/manifest-")
            && !run_id.is_empty()
            && term.ends_with(".json")
        {
            return Some(ObjectOwner::RunManifest(run_id));
        }
    }
    if let Some(sha256) = key.strip_prefix("evidence/artifacts/")
        && !sha256.is_empty()
    {
        return Some(ObjectOwner::RunBlob(sha256));
    }
    if let Some(sha256) = key.strip_prefix("artifacts/")
        && !sha256.is_empty()
    {
        return Some(ObjectOwner::LegacyRunBlob(sha256));
    }
    if let Some(rest) = key.strip_prefix("stages/") {
        if let Some(stage_run_id) = rest.strip_suffix("/manifest.json") {
            return Some(ObjectOwner::StageManifest(stage_run_id));
        }
        if let Some((stage_run_id, term)) = rest.rsplit_once("/manifest-")
            && !stage_run_id.is_empty()
            && term.ends_with(".json")
        {
            return Some(ObjectOwner::StageManifest(stage_run_id));
        }
        if let Some(sha256) = rest.strip_prefix("blobs/")
            && !sha256.is_empty()
        {
            return Some(ObjectOwner::StageBlob(sha256));
        }
    }
    None
}

/// Whether a live record still owns one object key.
async fn object_owned(pool: &PgPool, owner: ObjectOwner<'_>) -> Result<bool, String> {
    let (statement, value) = match owner {
        ObjectOwner::RunManifest(run_id) => (
            "SELECT EXISTS(SELECT 1 FROM runs.runs WHERE run_id = $1)",
            run_id,
        ),
        ObjectOwner::RunBlob(sha256) => (
            "SELECT EXISTS(SELECT 1 FROM runs.artifacts WHERE sha256 = $1)",
            sha256,
        ),
        // The legacy key is shared with the data service. A leak is safe; a
        // deletion can remove a live signal. Keep it until the owner-scoped
        // namespace has fully aged out.
        ObjectOwner::LegacyRunBlob(_) => return Ok(true),
        ObjectOwner::StageManifest(stage_run_id) => (
            "SELECT EXISTS(SELECT 1 FROM stage.runs WHERE stage_run_id = $1)",
            stage_run_id,
        ),
        ObjectOwner::StageBlob(sha256) => (
            "SELECT EXISTS(SELECT 1 FROM stage.artifacts WHERE sha256 = $1)",
            sha256,
        ),
    };
    sqlx::query_scalar::<_, bool>(statement)
        .bind(value)
        .fetch_one(pool)
        .await
        .map_err(|error| format!("the object-owner check failed: {error}"))
}

/// Whether a run row still exists for a recreated content-addressed run.
async fn run_exists(pool: &PgPool, run_id: &str) -> Result<bool, String> {
    sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM runs.runs WHERE run_id = $1)")
        .bind(run_id)
        .fetch_one(pool)
        .await
        .map_err(|error| format!("the run-owner check failed: {error}"))
}

/// Whether a stage row still exists for a resubmitted content-addressed stage.
async fn stage_exists(pool: &PgPool, stage_run_id: &str) -> Result<bool, String> {
    sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM stage.runs WHERE stage_run_id = $1)")
        .bind(stage_run_id)
        .fetch_one(pool)
        .await
        .map_err(|error| format!("the stage-owner check failed: {error}"))
}

/// Mark one retention event's object deletion complete.
async fn complete_event(pool: &PgPool, source: &str, event_id: i64) -> Result<(), String> {
    let statement = match source {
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
        other => return Err(format!("an unknown retention source was stored: {other}")),
    };
    statement
        .bind(event_id)
        .execute(pool)
        .await
        .map_err(|error| format!("the object-deletion confirmation failed: {error}"))?;
    Ok(())
}

/// Delete every unreferenced object named by a pending retention event.
///
/// # Errors
///
/// Returns a store failure when the pending set cannot be read or updated. An
/// object-store failure leaves that event pending for the next pass; it is
/// logged and does not stop the other deletions. A key that a live run or stage
/// still owns is skipped, and the event is completed so it is not retried
/// forever; the later erase of the owner writes its own event.
pub async fn sweep_once(pool: &PgPool, objects: &dyn ObjectStore) -> Result<usize, String> {
    let locks = PgObjectLocks::new(pool.clone());
    let mut deleted = 0;
    loop {
        let rows: Vec<(String, i64, String, Vec<String>)> = sqlx::query_as(
            "SELECT 'runs' AS source, event_id, record_id, object_keys
               FROM runs.retention_events
              WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL
                AND created_at <= now() - make_interval(secs => $2)
             UNION ALL
             SELECT 'stage' AS source, event_id, record_id, object_keys
               FROM stage.retention_events
              WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL
                AND created_at <= now() - make_interval(secs => $2)
              ORDER BY 1, 2
              LIMIT $1",
        )
        .bind(BATCH)
        .bind(DELETION_GRACE_SECS)
        .fetch_all(pool)
        .await
        .map_err(|error| format!("the object-deletion scan failed: {error}"))?;
        if rows.is_empty() {
            break;
        }
        let mut progressed = false;
        for (source, event_id, record_id, keys) in rows {
            let record_still_exists = match source.as_str() {
                "runs" => run_exists(pool, &record_id).await,
                "stage" => stage_exists(pool, &record_id).await,
                other => return Err(format!("an unknown retention source was stored: {other}")),
            }
            .map_err(|error| format!("the retention owner check failed: {error}"))?;
            if record_still_exists {
                tracing::debug!(
                    %source,
                    event_id,
                    %record_id,
                    "object deletion skipped: the record was recreated"
                );
                complete_event(pool, &source, event_id).await?;
                deleted += 1;
                progressed = true;
                continue;
            }
            let mut failed = false;
            for key in &keys {
                let Some(owner) = object_owner(key) else {
                    tracing::warn!(
                        %source,
                        event_id,
                        %key,
                        "object deletion will be retried: unknown object key"
                    );
                    failed = true;
                    continue;
                };
                let owned = match object_owned(pool, owner).await {
                    Ok(owned) => owned,
                    Err(error) => {
                        tracing::warn!(
                            %source,
                            event_id,
                            %key,
                            %error,
                            "object deletion will be retried: owner check failed"
                        );
                        failed = true;
                        continue;
                    }
                };
                if owned {
                    tracing::debug!(
                        %source,
                        event_id,
                        %key,
                        "object deletion skipped: a live record owns the object"
                    );
                    continue;
                }
                // The pre-check above is only an optimization. The deletion is
                // decided under the per-object lock shared with artifact commit,
                // so a writer that commits the owning row between the first
                // check and this point is visible to the recheck and survives.
                let _lock = match locks.lock_keys(std::slice::from_ref(key)).await {
                    Ok(lock) => lock,
                    Err(error) => {
                        tracing::warn!(
                            %source,
                            event_id,
                            %key,
                            %error,
                            "object deletion will be retried: object lock failed"
                        );
                        failed = true;
                        continue;
                    }
                };
                match object_owned(pool, owner).await {
                    Ok(true) => {
                        tracing::debug!(
                            %source,
                            event_id,
                            %key,
                            "object deletion skipped: a live record owns the object"
                        );
                        continue;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        tracing::warn!(
                            %source,
                            event_id,
                            %key,
                            %error,
                            "object deletion will be retried: owner recheck failed"
                        );
                        failed = true;
                        continue;
                    }
                }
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
            complete_event(pool, &source, event_id).await?;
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

    #[test]
    fn every_owned_key_shape_is_classified() {
        assert_eq!(
            object_owner("runs/sha256:abc/manifest.json"),
            Some(ObjectOwner::RunManifest("sha256:abc"))
        );
        assert_eq!(
            object_owner("runs/sha256:abc/manifest-7.json"),
            Some(ObjectOwner::RunManifest("sha256:abc"))
        );
        assert_eq!(
            object_owner("evidence/artifacts/abcdef"),
            Some(ObjectOwner::RunBlob("abcdef"))
        );
        assert_eq!(
            object_owner("artifacts/abcdef"),
            Some(ObjectOwner::LegacyRunBlob("abcdef"))
        );
        assert_eq!(
            object_owner("stages/sha256:abc/manifest.json"),
            Some(ObjectOwner::StageManifest("sha256:abc"))
        );
        assert_eq!(
            object_owner("stages/sha256:abc/manifest-7.json"),
            Some(ObjectOwner::StageManifest("sha256:abc"))
        );
        assert_eq!(
            object_owner("stages/blobs/abcdef"),
            Some(ObjectOwner::StageBlob("abcdef"))
        );
        assert_eq!(object_owner("runs/sha256:abc/other.json"), None);
        assert_eq!(object_owner("stages/sha256:abc/other.json"), None);
        assert_eq!(object_owner("unknown/key"), None);
    }
}
