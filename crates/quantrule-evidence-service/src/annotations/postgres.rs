//! The Postgres annotation store.

use quantrule_api::{Digest, ProfileId, RunAnnotation, RunId};
use quantrule_runtime::adapters::BoxFuture;
use sqlx::{PgPool, Row};

use super::{AnnotationStore, AnnotationStoreError};

/// A Postgres-backed annotation history.
pub struct PgAnnotations {
    pool: PgPool,
}

impl PgAnnotations {
    /// Build the store over one pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl AnnotationStore for PgAnnotations {
    fn append(
        &self,
        profile: ProfileId,
        run_id: RunId,
        owner: String,
        note: String,
        tags: Vec<String>,
        created_at: String,
    ) -> BoxFuture<Result<RunAnnotation, AnnotationStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| AnnotationStoreError(error.to_string()))?;
            let lock = format!("{}:{}", profile.as_str(), run_id);
            sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
                .bind(&lock)
                .execute(&mut *transaction)
                .await
                .map_err(|error| AnnotationStoreError(error.to_string()))?;
            let version: i64 = sqlx::query_scalar(
                "SELECT COALESCE(MAX(version), 0) + 1 FROM runs.annotations WHERE profile_id = $1 AND run_id = $2",
            )
            .bind(profile.as_str())
            .bind(run_id.to_string())
            .fetch_one(&mut *transaction)
            .await
            .map_err(|error| AnnotationStoreError(error.to_string()))?;
            let row = sqlx::query(
                "INSERT INTO runs.annotations (profile_id, run_id, version, owner, note, tags, created_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7)
                 RETURNING run_id, version, owner, note, tags, created_at",
            )
            .bind(profile.as_str())
            .bind(run_id.to_string())
            .bind(version)
            .bind(&owner)
            .bind(&note)
            .bind(&tags)
            .bind(&created_at)
            .fetch_one(&mut *transaction)
            .await
            .map_err(|error| AnnotationStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| AnnotationStoreError(error.to_string()))?;
            annotation_from_row(&row)
        })
    }

    fn list(
        &self,
        profile: ProfileId,
        run_id: RunId,
    ) -> BoxFuture<Result<Vec<RunAnnotation>, AnnotationStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let rows = sqlx::query(
                "SELECT run_id, version, owner, note, tags, created_at
                 FROM runs.annotations
                 WHERE profile_id = $1 AND run_id = $2
                 ORDER BY version DESC",
            )
            .bind(profile.as_str())
            .bind(run_id.to_string())
            .fetch_all(&pool)
            .await
            .map_err(|error| AnnotationStoreError(error.to_string()))?;
            rows.iter().map(annotation_from_row).collect()
        })
    }
}

fn annotation_from_row(row: &sqlx::postgres::PgRow) -> Result<RunAnnotation, AnnotationStoreError> {
    let run_id: String = row
        .try_get("run_id")
        .map_err(|error| AnnotationStoreError(error.to_string()))?;
    Ok(RunAnnotation {
        run_id: RunId(
            Digest::parse(&run_id).map_err(|error| AnnotationStoreError(error.to_string()))?,
        ),
        version: u64::try_from(
            row.try_get::<i64, _>("version")
                .map_err(|error| AnnotationStoreError(error.to_string()))?,
        )
        .map_err(|error| AnnotationStoreError(error.to_string()))?,
        owner: row
            .try_get("owner")
            .map_err(|error| AnnotationStoreError(error.to_string()))?,
        note: row
            .try_get("note")
            .map_err(|error| AnnotationStoreError(error.to_string()))?,
        tags: row
            .try_get("tags")
            .map_err(|error| AnnotationStoreError(error.to_string()))?,
        created_at: row
            .try_get("created_at")
            .map_err(|error| AnnotationStoreError(error.to_string()))?,
    })
}
