//! The partition-access SQL used by the Postgres research ledger.
//!
//! The claim and the reset insert run inside the caller's transaction, so the
//! access index and the pre-registration commit together. `rerun_id` compares
//! the manifest without its server-assigned id and creation time.

use quantrule_api::ImprovementManifest;
use sqlx::{PgConnection, PgPool};

use super::super::access::access_key;
use super::super::store::ImprovementStoreError;

/// The improvement id of a byte-identical run, apart from id and time.
pub(super) async fn rerun_id(
    conn: &mut PgConnection,
    profile_id: &str,
    body: &str,
) -> Result<Option<String>, ImprovementStoreError> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT improvement_id FROM research.improvement_runs
          WHERE profile_id = $1
            AND (manifest - 'improvement_id' - 'created_utc')
              = ($2::jsonb - 'improvement_id' - 'created_utc')
          ORDER BY created_at
          LIMIT 1",
    )
    .bind(profile_id)
    .bind(body)
    .fetch_optional(conn)
    .await
    .map_err(|error| ImprovementStoreError(error.to_string()))?;
    Ok(row.map(|(id,)| id))
}

/// The same lookup on a pool, for the read-only route guard.
pub(super) async fn rerun_id_on_pool(
    pool: &PgPool,
    profile_id: &str,
    body: &str,
) -> Result<Option<String>, ImprovementStoreError> {
    let mut conn = pool
        .acquire()
        .await
        .map_err(|error| ImprovementStoreError(error.to_string()))?;
    rerun_id(&mut conn, profile_id, body).await
}

/// Claim the next access index for a gated manifest.
pub(super) async fn claim(
    tx: &mut PgConnection,
    profile_id: &str,
    manifest: &ImprovementManifest,
    improvement_id: &str,
    created_at: &str,
) -> Result<(), ImprovementStoreError> {
    let Some(access) = access_key(manifest) else {
        return Ok(());
    };
    let (last_access,): (i32,) = sqlx::query_as(
        "SELECT COALESCE(MAX(access_index), 0) FROM research.partition_access
          WHERE profile_id = $1 AND partition = $2 AND access_key = $3",
    )
    .bind(profile_id)
    .bind(manifest.partition.as_str())
    .bind(&access)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| ImprovementStoreError(error.to_string()))?;
    let (last_reset,): (i32,) = sqlx::query_as(
        "SELECT COALESCE(MAX(reset_index), 0) FROM research.partition_access_resets
          WHERE profile_id = $1 AND partition = $2 AND access_key = $3",
    )
    .bind(profile_id)
    .bind(manifest.partition.as_str())
    .bind(&access)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| ImprovementStoreError(error.to_string()))?;
    let next = last_access + 1;
    if next > 1 && last_reset < next {
        return Err(ImprovementStoreError(format!(
            "the {} access is already used; a NewHypothesis decision must authorize another",
            manifest.partition.as_str()
        )));
    }
    sqlx::query(
        "INSERT INTO research.partition_access
             (profile_id, partition, access_key, access_index, improvement_id, accessed_at)
         VALUES ($1, $2, $3, $4, $5, $6::timestamptz)",
    )
    .bind(profile_id)
    .bind(manifest.partition.as_str())
    .bind(&access)
    .bind(next)
    .bind(improvement_id)
    .bind(created_at)
    .execute(&mut *tx)
    .await
    .map_err(|error| ImprovementStoreError(error.to_string()))?;
    Ok(())
}

/// Write the next unused index after a human `NewHypothesis` decision.
pub(super) async fn grant_reset(
    tx: &mut PgConnection,
    profile_id: &str,
    improvement_id: &str,
    manifest_body: &str,
    decided_at: &str,
) -> Result<(), ImprovementStoreError> {
    let manifest: ImprovementManifest = serde_json::from_str(manifest_body).map_err(|error| {
        ImprovementStoreError(format!("the stored manifest is not readable: {error}"))
    })?;
    let Some(access) = access_key(&manifest) else {
        return Ok(());
    };
    let consumed: Option<(i32,)> = sqlx::query_as(
        "SELECT 1 FROM research.partition_access
          WHERE profile_id = $1 AND improvement_id = $2",
    )
    .bind(profile_id)
    .bind(improvement_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| ImprovementStoreError(error.to_string()))?;
    if consumed.is_none() {
        return Ok(());
    }
    let (last_access,): (i32,) = sqlx::query_as(
        "SELECT COALESCE(MAX(access_index), 0)
           FROM research.partition_access
          WHERE profile_id = $1 AND partition = $2 AND access_key = $3",
    )
    .bind(profile_id)
    .bind(manifest.partition.as_str())
    .bind(&access)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| ImprovementStoreError(error.to_string()))?;
    sqlx::query(
        "INSERT INTO research.partition_access_resets
             (profile_id, partition, access_key, reset_index,
              improvement_id, authorized_by, authorized_at)
         VALUES ($1, $2, $3, $4, $5, 'Human', $6::timestamptz)
         ON CONFLICT DO NOTHING",
    )
    .bind(profile_id)
    .bind(manifest.partition.as_str())
    .bind(&access)
    .bind(last_access + 1)
    .bind(improvement_id)
    .bind(decided_at)
    .execute(&mut *tx)
    .await
    .map_err(|error| ImprovementStoreError(error.to_string()))?;
    Ok(())
}
