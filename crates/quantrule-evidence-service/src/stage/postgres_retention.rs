//! The Postgres stage-retention transaction.
//!
//! A stage TTL pass deletes the stage rows and writes the object-deletion
//! intent in one transaction. The intent names the manifest and every blob the
//! expired stage contributed; the object-deletion sweep rechecks live references
//! before it deletes a shared object.
//!
//! This module is the retention seam of [`super::postgres`]; it reads only the
//! `stage` schema and the dataset-release tombstone the delete path owns.

use std::collections::BTreeMap;

use quantrule_api::{DatasetReferenceKind, Digest, ProfileId};
use quantrule_runtime::adapters::BoxFuture;

use super::postgres::{PgStageStore, digest};
use super::store::{StageExpiry, StageManifestRef, StageStoreError};
use crate::runs::DatasetReferenceRelease;

impl PgStageStore {
    /// Delete the expired stage rows and return their object references.
    ///
    /// The rows, the dataset-release tombstones, and the stage retention events
    /// commit together. A failed object delete is therefore retryable from the
    /// event instead of leaving an unowned object.
    pub(crate) fn pg_purge_expired(
        &self,
        cutoff: String,
    ) -> BoxFuture<Result<StageExpiry, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let rows: Vec<(String, String, String, i64)> = sqlx::query_as(
                "SELECT r.stage_run_id, s.profile_id, r.data_version, r.lease_term
                   FROM stage.runs r
                   JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                  WHERE r.submitted_at < $1::timestamptz
                    AND (r.artifact_id IS NULL OR NOT EXISTS (
                        SELECT 1 FROM stage.artifact_references ref
                         WHERE ref.artifact_id = r.artifact_id
                    ))
                  ORDER BY r.stage_run_id, s.profile_id",
            )
            .bind(&cutoff)
            .fetch_all(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let mut stage_terms: BTreeMap<String, u64> = BTreeMap::new();
            let mut releases = Vec::with_capacity(rows.len());
            for (stage_run_id, profile, data_version, lease_term) in &rows {
                stage_terms.insert(
                    stage_run_id.clone(),
                    u64::try_from(*lease_term).map_err(|error| {
                        StageStoreError(format!("a stored stage lease term is malformed: {error}"))
                    })?,
                );
                releases.push(DatasetReferenceRelease {
                    profile: ProfileId::parse(profile).map_err(|error| {
                        StageStoreError(format!("a stored stage profile is malformed: {error}"))
                    })?,
                    data_version: Digest::parse(data_version).map_err(|error| {
                        StageStoreError(format!(
                            "a stored stage data version is malformed: {error}"
                        ))
                    })?,
                    reference_id: format!("stage:{stage_run_id}"),
                    kind: DatasetReferenceKind::Stage,
                });
            }
            let artifacts: Vec<(String, String, i64)> = sqlx::query_as(
                "SELECT a.stage_run_id, a.sha256, a.bytes FROM stage.artifacts a
                   JOIN stage.runs r ON r.stage_run_id = a.stage_run_id
                  WHERE r.submitted_at < $1::timestamptz
                    AND (r.artifact_id IS NULL OR NOT EXISTS (
                        SELECT 1 FROM stage.artifact_references ref
                         WHERE ref.artifact_id = r.artifact_id
                    ))
                  ORDER BY a.stage_run_id, a.sha256, a.name",
            )
            .bind(&cutoff)
            .fetch_all(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let mut stage_objects: BTreeMap<String, (i64, Vec<String>)> = BTreeMap::new();
            let mut hashes = Vec::new();
            for (stage_run_id, sha256, bytes) in &artifacts {
                let entry = stage_objects
                    .entry(stage_run_id.clone())
                    .or_insert_with(|| (0, Vec::new()));
                entry.0 = entry.0.saturating_add(*bytes);
                if !entry.1.contains(sha256) {
                    entry.1.push(sha256.clone());
                }
                if !hashes.contains(sha256) {
                    hashes.push(sha256.clone());
                }
            }
            hashes.sort();
            for release in &releases {
                sqlx::query(
                    "INSERT INTO runs.dataset_reference_releases
                         (profile_id, data_version, reference_id, kind)
                     VALUES ($1, $2, $3, 'stage')
                     ON CONFLICT (profile_id, data_version, reference_id) DO NOTHING",
                )
                .bind(release.profile.as_str())
                .bind(release.data_version.to_string())
                .bind(&release.reference_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            }
            for (stage_run_id, profile, _, lease_term) in &rows {
                let stage_id = quantrule_api::StageRunId(digest(stage_run_id, "id")?);
                let (bytes, artifact_hashes) = stage_objects
                    .get(stage_run_id)
                    .cloned()
                    .unwrap_or((0, Vec::new()));
                let lease_term = u64::try_from(*lease_term).map_err(|error| {
                    StageStoreError(format!("a stored stage lease term is malformed: {error}"))
                })?;
                let object_keys =
                    super::objects::stage_object_keys(&stage_id, lease_term, &artifact_hashes);
                sqlx::query(
                    "INSERT INTO stage.retention_events
                         (profile_id, kind, record_id, action, reason, bytes, object_keys)
                     VALUES ($1, 'stage', $2, 'erase', 'retention.expire', $3, $4)",
                )
                .bind(profile)
                .bind(stage_run_id)
                .bind(bytes)
                .bind(&object_keys)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            }
            sqlx::query(
                "DELETE FROM stage.runs r
                  WHERE r.submitted_at < $1::timestamptz
                    AND (r.artifact_id IS NULL OR NOT EXISTS (
                        SELECT 1 FROM stage.artifact_references ref
                         WHERE ref.artifact_id = r.artifact_id
                    ))",
            )
            .bind(&cutoff)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let stages = stage_terms
                .into_iter()
                .map(|(id, lease_term)| {
                    Ok(StageManifestRef {
                        stage_run_id: quantrule_api::StageRunId(Digest::parse(&id).map_err(
                            |error| {
                                StageStoreError(format!("a stored stage id is malformed: {error}"))
                            },
                        )?),
                        lease_term,
                    })
                })
                .collect::<Result<Vec<_>, StageStoreError>>()?;
            let artifact_hashes = hashes
                .into_iter()
                .map(|hash| {
                    Digest::parse(&hash).map_err(|error| {
                        StageStoreError(format!(
                            "a stored stage artifact hash is malformed: {error}"
                        ))
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(StageExpiry {
                stages,
                artifact_hashes,
                releases,
            })
        })
    }
}
