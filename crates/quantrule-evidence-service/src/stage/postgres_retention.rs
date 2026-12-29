//! The Postgres stage-retention transaction.
//!
//! A stage TTL pass deletes expired submissions per profile. A stage whose
//! other profiles still hold a fresh submission keeps its shared row and
//! artifacts; only when the last submission expires are the row and its object
//! keys recorded in per-profile retention events. The object-deletion sweep
//! rechecks live references before it deletes a shared object.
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
    /// Delete the expired submissions and the rows whose last submission left.
    ///
    /// The submissions, the shared rows, the dataset-release tombstones, and
    /// the per-profile stage retention events commit together. A failed object
    /// delete is therefore retryable from the event instead of leaving an
    /// unowned object.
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
            // Lock the affected stage rows and every submission of those rows,
            // including fresh co-submissions, so a concurrent submission cannot
            // race the remaining-submission count.
            let rows: Vec<(String, String, String, i64, bool)> = sqlx::query_as(
                "SELECT r.stage_run_id, s.profile_id, r.data_version, r.lease_term,
                        (s.submitted_at < $1::timestamptz)
                   FROM stage.runs r
                   JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                  WHERE (r.artifact_id IS NULL OR NOT EXISTS (
                            SELECT 1 FROM stage.artifact_references ref
                             WHERE ref.artifact_id = r.artifact_id
                        ))
                    AND EXISTS (
                        SELECT 1 FROM stage.submissions expired
                         WHERE expired.stage_run_id = r.stage_run_id
                           AND expired.submitted_at < $1::timestamptz
                    )
                  ORDER BY r.stage_run_id, s.profile_id
                  FOR UPDATE OF r, s",
            )
            .bind(&cutoff)
            .fetch_all(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;

            struct StageSubmissions {
                lease_term: i64,
                profiles: Vec<(String, bool)>,
            }
            let mut by_stage: BTreeMap<String, (String, StageSubmissions)> = BTreeMap::new();
            for (stage_run_id, profile, data_version, lease_term, expired) in rows {
                let entry = by_stage.entry(stage_run_id).or_insert_with(|| {
                    (
                        data_version,
                        StageSubmissions {
                            lease_term,
                            profiles: Vec::new(),
                        },
                    )
                });
                entry.1.profiles.push((profile, expired));
            }

            let mut stages = Vec::new();
            let mut releases = Vec::new();
            let mut hashes = Vec::new();
            for (stage_run_id, (data_version, stage)) in &by_stage {
                let expired_profiles: Vec<&str> = stage
                    .profiles
                    .iter()
                    .filter(|(_, expired)| *expired)
                    .map(|(profile, _)| profile.as_str())
                    .collect();
                if expired_profiles.is_empty() {
                    continue;
                }
                let remaining = stage.profiles.iter().any(|(_, expired)| !expired);
                let lease_term = u64::try_from(stage.lease_term).map_err(|error| {
                    StageStoreError(format!("a stored stage lease term is malformed: {error}"))
                })?;
                let data_version = Digest::parse(data_version).map_err(|error| {
                    StageStoreError(format!("a stored stage data version is malformed: {error}"))
                })?;
                for profile in &expired_profiles {
                    releases.push(DatasetReferenceRelease {
                        profile: ProfileId::parse(profile).map_err(|error| {
                            StageStoreError(format!("a stored stage profile is malformed: {error}"))
                        })?,
                        data_version: data_version.clone(),
                        reference_id: format!("stage:{stage_run_id}"),
                        kind: DatasetReferenceKind::Stage,
                    });
                }
                let stage_id = quantrule_api::StageRunId(digest(stage_run_id, "id")?);
                if remaining {
                    for profile in &expired_profiles {
                        sqlx::query(
                            "DELETE FROM stage.submissions
                              WHERE profile_id = $1 AND stage_run_id = $2",
                        )
                        .bind(profile)
                        .bind(stage_run_id)
                        .execute(&mut *transaction)
                        .await
                        .map_err(|error| StageStoreError(error.to_string()))?;
                    }
                    for profile in &expired_profiles {
                        sqlx::query(
                            "INSERT INTO stage.retention_events
                                 (profile_id, kind, record_id, action, reason, bytes, object_keys)
                             VALUES ($1, 'stage', $2, 'erase', 'retention.expire', 0, $3)",
                        )
                        .bind(profile)
                        .bind(stage_run_id)
                        .bind(Vec::<String>::new())
                        .execute(&mut *transaction)
                        .await
                        .map_err(|error| StageStoreError(error.to_string()))?;
                    }
                } else {
                    let artifacts: Vec<(String, i64)> = sqlx::query_as(
                        "SELECT sha256, bytes FROM stage.artifacts
                          WHERE stage_run_id = $1
                          ORDER BY sha256, name",
                    )
                    .bind(stage_run_id)
                    .fetch_all(&mut *transaction)
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                    let mut bytes = 0_i64;
                    let mut stage_hashes = Vec::new();
                    for (sha256, size) in artifacts {
                        bytes = bytes.saturating_add(size);
                        if !stage_hashes.contains(&sha256) {
                            stage_hashes.push(sha256);
                        }
                    }
                    stage_hashes.sort();
                    let object_keys =
                        super::objects::stage_object_keys(&stage_id, lease_term, &stage_hashes);
                    for profile in &expired_profiles {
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
                    sqlx::query("DELETE FROM stage.runs WHERE stage_run_id = $1")
                        .bind(stage_run_id)
                        .execute(&mut *transaction)
                        .await
                        .map_err(|error| StageStoreError(error.to_string()))?;
                    stages.push(StageManifestRef {
                        stage_run_id: stage_id,
                        lease_term,
                    });
                    hashes.extend(stage_hashes);
                }
            }
            for release in &releases {
                sqlx::query(
                    "INSERT INTO runs.dataset_reference_releases
                         (profile_id, data_version, reference_id, kind)
                     VALUES ($1, $2, $3, 'stage')
                     ON CONFLICT (profile_id, data_version, reference_id)
                     DO UPDATE SET released_at = NULL, attempts = 0, last_error = NULL",
                )
                .bind(release.profile.as_str())
                .bind(release.data_version.to_string())
                .bind(&release.reference_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            }
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            hashes.sort();
            hashes.dedup();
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
