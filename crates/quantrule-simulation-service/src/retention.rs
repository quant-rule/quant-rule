//! Durable object deletion for erased simulation records.
//!
//! The erase transaction deletes the run row and writes a retention event with
//! the mark-mirror keys it owns. The route attempts the delete immediately; the
//! sweep retries every pending event until the object store confirms it. A
//! missing object is success because the store's delete is idempotent.

use std::time::Duration;

use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::shutdown::Shutdown;
use sqlx::PgPool;

/// How often the simulation mirror sweep retries pending deletions.
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(60);

/// Every mark-mirror object key one simulation run owns.
#[must_use]
pub fn object_keys(sim_id: &str) -> Vec<String> {
    ["marks-human.csv", "marks-oracle.csv"]
        .into_iter()
        .map(|suffix| format!("simulation/runs/{sim_id}/{suffix}"))
        .collect()
}

/// Delete every unreferenced mirror named by a pending retention event.
///
/// A failed object delete leaves that event pending for the next pass. A run
/// re-created with the same content identity owns the mirror keys again, so its
/// event is completed without deleting the live mirrors.
///
/// # Errors
///
/// Returns a store failure when the pending set cannot be read or updated. An
/// object-store failure is logged and retried on the next pass.
pub async fn sweep_once(pool: &PgPool, objects: &dyn ObjectStore) -> Result<usize, String> {
    let rows: Vec<(i64, String, Vec<String>)> = sqlx::query_as(
        "SELECT event_id, record_id, object_keys
           FROM simulation.retention_events
          WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL
          ORDER BY event_id",
    )
    .fetch_all(pool)
    .await
    .map_err(|error| format!("the simulation object-deletion scan failed: {error}"))?;
    let mut completed = 0;
    for (event_id, record_id, keys) in rows {
        let recreated: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM simulation.runs WHERE sim_id = $1)")
                .bind(&record_id)
                .fetch_one(pool)
                .await
                .map_err(|error| format!("the simulation owner check failed: {error}"))?;
        if recreated {
            tracing::debug!(event_id, %record_id, "simulation mirror deletion skipped: the run was recreated");
            mark_complete(pool, event_id).await?;
            completed += 1;
            continue;
        }
        let mut failed = false;
        for key in &keys {
            if let Err(error) = objects.delete(key).await {
                tracing::warn!(event_id, %key, %error, "simulation mirror deletion will be retried");
                failed = true;
            }
        }
        if failed {
            continue;
        }
        mark_complete(pool, event_id).await?;
        completed += 1;
    }
    Ok(completed)
}

async fn mark_complete(pool: &PgPool, event_id: i64) -> Result<(), String> {
    sqlx::query(
        "UPDATE simulation.retention_events
            SET objects_deleted_at = now()
          WHERE event_id = $1",
    )
    .bind(event_id)
    .execute(pool)
    .await
    .map_err(|error| format!("the simulation object-deletion confirmation failed: {error}"))?;
    Ok(())
}

/// Sweep immediately, then every `period` until shutdown.
pub fn spawn(
    pool: PgPool,
    objects: std::sync::Arc<dyn ObjectStore>,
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
                Ok(count) => tracing::info!(count, "erased simulation mirror deletions completed"),
                Err(error) => tracing::warn!(%error, "simulation mirror sweep will retry"),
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
    use super::object_keys;

    #[test]
    fn a_simulation_owns_both_mark_mirrors() {
        assert_eq!(
            object_keys("sim_abc"),
            vec![
                "simulation/runs/sim_abc/marks-human.csv".to_owned(),
                "simulation/runs/sim_abc/marks-oracle.csv".to_owned(),
            ]
        );
    }
}
