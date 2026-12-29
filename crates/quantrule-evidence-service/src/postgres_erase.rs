//! The Postgres run-erase transaction.
//!
//! The submission delete, the dataset-release tombstone, the stage/signal
//! citation tombstones, and the object-deletion event commit together. A shared
//! run keeps its row; the erasing profile's citations are still recorded and
//! released.

use quantrule_runtime::adapters::BoxFuture;

use crate::postgres::{PgRunStore, run_state};
use crate::releases::CitationRelease;
use crate::runs::{RunEraseOutcome, RunEraseReceipt};

impl PgRunStore {
    pub(crate) fn pg_erase_with_citations(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
        citations: Vec<CitationRelease>,
    ) -> BoxFuture<Result<RunEraseOutcome, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let row: Option<(Option<String>, String, String, i64)> = sqlx::query_as(
                "SELECT to_char(s.archived_at AT TIME ZONE 'UTC',
                                'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        r.status, r.data_version, r.lease_term
                   FROM runs.submissions s
                   JOIN runs.runs r ON r.run_id = s.run_id
                  WHERE s.profile_id = $1 AND s.run_id = $2",
            )
            .bind(profile.as_str())
            .bind(&run_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let Some((archived_at, status_word, data_version, lease_term)) = row else {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                return Ok(RunEraseOutcome::Missing);
            };
            if archived_at.is_none() {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                return Ok(RunEraseOutcome::NotArchived);
            }
            let status = run_state(&status_word)?;
            if !matches!(
                status,
                quantrule_api::RunState::Failed | quantrule_api::RunState::Cancelled
            ) {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                return Ok(RunEraseOutcome::Protected(status));
            }
            let lease_term = u64::try_from(lease_term).map_err(|_| {
                crate::runs::RunStoreError("the stored lease term is negative".to_owned())
            })?;
            // The release commits with the delete and survives it. A failed
            // data-service call is retried from this tombstone instead of
            // leaving an orphan reference that blocks the dataset forever.
            sqlx::query(
                "INSERT INTO runs.dataset_reference_releases
                     (profile_id, data_version, reference_id, kind)
                 VALUES ($1, $2, $3, 'run')
                 ON CONFLICT (profile_id, data_version, reference_id)
                 DO UPDATE SET released_at = NULL, attempts = 0, last_error = NULL",
            )
            .bind(profile.as_str())
            .bind(&data_version)
            .bind(format!("run:{run_id}"))
            .execute(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            for citation in &citations {
                sqlx::query(
                    "INSERT INTO runs.artifact_reference_releases
                         (profile_id, artifact_kind, artifact_id, reference_id)
                     VALUES ($1, $2, $3, $4)
                     ON CONFLICT (profile_id, artifact_kind, artifact_id, reference_id)
                     DO UPDATE SET released_at = NULL, attempts = 0, last_error = NULL",
                )
                .bind(citation.profile.as_str())
                .bind(citation.kind.as_str())
                .bind(citation.artifact_id.to_string())
                .bind(&citation.reference_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            }
            sqlx::query("DELETE FROM runs.submissions WHERE profile_id = $1 AND run_id = $2")
                .bind(profile.as_str())
                .bind(&run_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let remaining: (i64,) =
                sqlx::query_as("SELECT count(*) FROM runs.submissions WHERE run_id = $1")
                    .bind(&run_id)
                    .fetch_one(&mut *transaction)
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let mut blobs = Vec::new();
            let mut bytes = 0u64;
            if remaining.0 == 0 {
                let artifacts: Vec<(String, i64)> = sqlx::query_as(
                    "SELECT sha256, bytes FROM runs.artifacts WHERE run_id = $1 ORDER BY sha256",
                )
                .bind(&run_id)
                .fetch_all(&mut *transaction)
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                sqlx::query("DELETE FROM runs.runs WHERE run_id = $1")
                    .bind(&run_id)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                let mut seen = std::collections::BTreeSet::new();
                for (sha, size) in artifacts {
                    if !seen.insert(sha.clone()) {
                        continue;
                    }
                    let references: (i64,) =
                        sqlx::query_as("SELECT count(*) FROM runs.artifacts WHERE sha256 = $1")
                            .bind(&sha)
                            .fetch_one(&mut *transaction)
                            .await
                            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                    if references.0 == 0 {
                        bytes = bytes.saturating_add(u64::try_from(size).unwrap_or(0));
                        blobs.push(quantrule_api::Digest::parse(&sha).map_err(|error| {
                            crate::runs::RunStoreError(format!(
                                "a stored artifact hash is malformed: {error}"
                            ))
                        })?);
                    }
                }
            }
            let mut object_keys = Vec::new();
            if remaining.0 == 0 {
                // Every attempt writes its own term manifest, and the legacy
                // key is kept for history. The retention event is the sweep's
                // only input, so it must name all of them; recording only the
                // legacy key leaves run metadata in object storage forever.
                object_keys.extend(quantrule_service_api::RunManifest::keys(
                    &run_id, lease_term,
                ));
                for blob in &blobs {
                    object_keys.push(quantrule_service_api::RunManifest::blob_key(blob));
                }
            }
            sqlx::query(
                "INSERT INTO runs.retention_events
                     (profile_id, kind, record_id, action, reason, bytes, object_keys)
                 VALUES ($1, 'run', $2, 'erase', 'operator.erase', $3, $4)",
            )
            .bind(profile.as_str())
            .bind(&run_id)
            .bind(i64::try_from(bytes).unwrap_or(i64::MAX))
            .bind(&object_keys)
            .execute(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            Ok(RunEraseOutcome::Erased(RunEraseReceipt {
                run_id: quantrule_api::RunId(quantrule_api::Digest::parse(&run_id).map_err(
                    |error| crate::runs::RunStoreError(format!("the run id is malformed: {error}")),
                )?),
                data_version: quantrule_api::Digest::parse(&data_version).map_err(|error| {
                    crate::runs::RunStoreError(format!(
                        "a stored data version is malformed: {error}"
                    ))
                })?,
                bytes,
                blobs,
                removed_run: remaining.0 == 0,
                deferred_objects: true,
            }))
        })
    }
}
