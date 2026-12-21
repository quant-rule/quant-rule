//! Stage dataset references and artifact citations for the Postgres stage store.

use quantrule_api::{Digest, ProfileId};
use quantrule_runtime::adapters::BoxFuture;

use super::super::store::{StageDatasetReference, StageStoreError};
use super::PgStageStore;

impl PgStageStore {
    pub(super) fn pg_artifact_cited(
        &self,
        artifact_id: Digest,
    ) -> BoxFuture<Result<bool, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM stage.artifact_references WHERE artifact_id = $1)",
            )
            .bind(artifact_id.to_string())
            .fetch_one(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))
        })
    }

    pub(super) fn pg_submitted_datasets(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<StageDatasetReference>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let rows: Vec<(String, String, String)> = sqlx::query_as(
                "SELECT s.profile_id, r.stage_run_id, r.data_version
                   FROM stage.submissions s
                   JOIN stage.runs r ON r.stage_run_id = s.stage_run_id
                  WHERE NOT EXISTS (SELECT 1 FROM runs.profile_reconcile_marks m
                         WHERE m.profile_id = s.profile_id
                           AND m.kind = 'stage'
                           AND m.record_key = r.stage_run_id)
                  ORDER BY s.profile_id, r.stage_run_id
                  LIMIT $1",
            )
            .bind(limit)
            .fetch_all(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            rows.into_iter()
                .map(|(profile, stage_run_id, data_version)| {
                    Ok(StageDatasetReference {
                        profile: ProfileId::parse(&profile).map_err(|error| {
                            StageStoreError(format!("a stored stage profile is malformed: {error}"))
                        })?,
                        stage_run_id: quantrule_api::StageRunId(
                            Digest::parse(&stage_run_id).map_err(|error| {
                                StageStoreError(format!("a stored stage id is malformed: {error}"))
                            })?,
                        ),
                        data_version: Digest::parse(&data_version).map_err(|error| {
                            StageStoreError(format!(
                                "a stored stage data version is malformed: {error}"
                            ))
                        })?,
                    })
                })
                .collect()
        })
    }

    pub(super) fn pg_mark_reconciled(
        &self,
        profile: ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), StageStoreError>> {
        let pool = self.pool.clone();
        let profile = profile.as_str().to_owned();
        let kind = kind.to_owned();
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO runs.profile_reconcile_marks (profile_id, kind, record_key)
                 VALUES ($1, $2, $3)
                 ON CONFLICT (profile_id, kind, record_key) DO NOTHING",
            )
            .bind(&profile)
            .bind(&kind)
            .bind(&record_key)
            .execute(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            Ok(())
        })
    }
}
