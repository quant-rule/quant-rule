//! Run listing, lookup, and citation queries for the Postgres run store.

use quantrule_runtime::adapters::BoxFuture;

use crate::postgres::{PgRunStore, load_run, load_run_rows, run_state};
use crate::runs::{RunDatasetReference, RunStageCitation};

impl PgRunStore {
    pub(super) fn pg_list(
        &self,
        profile: quantrule_api::ProfileId,
        status: Option<quantrule_api::RunState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<quantrule_api::RunSummary>, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let rows: Vec<(String, String, String, String, String)> = match status {
                Some(status) => {
                    sqlx::query_as(
                        "SELECT r.run_id, r.status, r.config_id, r.data_version,
                                to_char(r.submitted_at AT TIME ZONE 'UTC',
                                        'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                         FROM runs.runs r
                         JOIN runs.submissions s ON s.run_id = r.run_id
                         WHERE s.profile_id = $1 AND r.status = $2
                           AND s.archived_at IS NULL
                         ORDER BY r.submitted_at DESC, r.run_id ASC LIMIT $3",
                    )
                    .bind(profile.as_str())
                    .bind(status.as_str())
                    .bind(limit)
                    .fetch_all(&pool)
                    .await
                }
                None => {
                    sqlx::query_as(
                        "SELECT r.run_id, r.status, r.config_id, r.data_version,
                                to_char(r.submitted_at AT TIME ZONE 'UTC',
                                        'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                         FROM runs.runs r
                         JOIN runs.submissions s ON s.run_id = r.run_id
                         WHERE s.profile_id = $1 AND s.archived_at IS NULL
                         ORDER BY r.submitted_at DESC, r.run_id ASC LIMIT $2",
                    )
                    .bind(profile.as_str())
                    .bind(limit)
                    .fetch_all(&pool)
                    .await
                }
            }
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            rows.into_iter()
                .map(|(run_id, status, config_id, data_version, submitted_at)| {
                    Ok(quantrule_api::RunSummary {
                        run_id: quantrule_api::RunId(
                            quantrule_api::Digest::parse(&run_id).map_err(|error| {
                                crate::runs::RunStoreError(format!(
                                    "a stored run id is malformed: {error}"
                                ))
                            })?,
                        ),
                        status: run_state(&status)?,
                        config_id,
                        data_version: quantrule_api::Digest::parse(&data_version).map_err(
                            |error| {
                                crate::runs::RunStoreError(format!(
                                    "a stored data version is malformed: {error}"
                                ))
                            },
                        )?,
                        submitted_at,
                        elapsed_ms: None,
                        archived_at: None,
                    })
                })
                .collect()
        })
    }

    pub(super) fn pg_list_including_archived(
        &self,
        profile: quantrule_api::ProfileId,
        status: Option<quantrule_api::RunState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<quantrule_api::RunSummary>, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let rows: Vec<(String, String, String, String, String, Option<String>)> =
                match status {
                    Some(status) => {
                        sqlx::query_as(
                            "SELECT r.run_id, r.status, r.config_id, r.data_version,
                                to_char(r.submitted_at AT TIME ZONE 'UTC',
                                        'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                                to_char(s.archived_at AT TIME ZONE 'UTC',
                                        'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                         FROM runs.runs r
                         JOIN runs.submissions s ON s.run_id = r.run_id
                         WHERE s.profile_id = $1 AND r.status = $2
                         ORDER BY r.submitted_at DESC, r.run_id ASC LIMIT $3",
                        )
                        .bind(profile.as_str())
                        .bind(status.as_str())
                        .bind(limit)
                        .fetch_all(&pool)
                        .await
                    }
                    None => {
                        sqlx::query_as(
                            "SELECT r.run_id, r.status, r.config_id, r.data_version,
                                to_char(r.submitted_at AT TIME ZONE 'UTC',
                                        'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                                to_char(s.archived_at AT TIME ZONE 'UTC',
                                        'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                         FROM runs.runs r
                         JOIN runs.submissions s ON s.run_id = r.run_id
                         WHERE s.profile_id = $1
                         ORDER BY r.submitted_at DESC, r.run_id ASC LIMIT $2",
                        )
                        .bind(profile.as_str())
                        .bind(limit)
                        .fetch_all(&pool)
                        .await
                    }
                }
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            rows.into_iter()
                .map(
                    |(run_id, status, config_id, data_version, submitted_at, archived_at)| {
                        Ok(quantrule_api::RunSummary {
                            run_id: quantrule_api::RunId(
                                quantrule_api::Digest::parse(&run_id).map_err(|error| {
                                    crate::runs::RunStoreError(format!(
                                        "a stored run id is malformed: {error}"
                                    ))
                                })?,
                            ),
                            status: run_state(&status)?,
                            config_id,
                            data_version: quantrule_api::Digest::parse(&data_version).map_err(
                                |error| {
                                    crate::runs::RunStoreError(format!(
                                        "a stored data version is malformed: {error}"
                                    ))
                                },
                            )?,
                            submitted_at,
                            elapsed_ms: None,
                            archived_at,
                        })
                    },
                )
                .collect()
        })
    }

    pub(super) fn pg_get(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<Option<crate::runs::RunRecord>, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move { load_run(&pool, profile.as_str(), &run_id).await })
    }

    pub(super) fn pg_get_any(
        &self,
        run_id: String,
    ) -> BoxFuture<Result<Option<crate::runs::RunRecord>, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move { load_run_rows(&pool, None, &run_id).await })
    }

    pub(super) fn pg_submitters(
        &self,
        run_id: String,
    ) -> BoxFuture<Result<Vec<quantrule_api::ProfileId>, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let rows: Vec<(String,)> = sqlx::query_as(
                "SELECT profile_id FROM runs.submissions
                  WHERE run_id = $1
                  ORDER BY profile_id",
            )
            .bind(&run_id)
            .fetch_all(&pool)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            rows.into_iter()
                .map(|(profile,)| {
                    quantrule_api::ProfileId::parse(&profile)
                        .map_err(|error| crate::runs::RunStoreError(error.to_string()))
                })
                .collect()
        })
    }

    pub(super) fn pg_submitted_datasets(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunDatasetReference>, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let rows: Vec<(String, String, String)> = sqlx::query_as(
                "SELECT s.profile_id, r.run_id, r.data_version
                   FROM runs.submissions s
                   JOIN runs.runs r ON r.run_id = s.run_id
                  WHERE NOT EXISTS (SELECT 1 FROM runs.profile_reconcile_marks m
                         WHERE m.profile_id = s.profile_id
                           AND m.kind = 'run' AND m.record_key = r.run_id)
                  ORDER BY s.profile_id, r.run_id
                  LIMIT $1",
            )
            .bind(limit)
            .fetch_all(&pool)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            rows.into_iter()
                .map(|(profile, run_id, data_version)| {
                    Ok(RunDatasetReference {
                        profile: quantrule_api::ProfileId::parse(&profile).map_err(|error| {
                            crate::runs::RunStoreError(format!(
                                "a stored profile is malformed: {error}"
                            ))
                        })?,
                        run_id: quantrule_api::RunId(
                            quantrule_api::Digest::parse(&run_id).map_err(|error| {
                                crate::runs::RunStoreError(format!(
                                    "a stored run id is malformed: {error}"
                                ))
                            })?,
                        ),
                        data_version: quantrule_api::Digest::parse(&data_version).map_err(
                            |error| {
                                crate::runs::RunStoreError(format!(
                                    "a stored data version is malformed: {error}"
                                ))
                            },
                        )?,
                    })
                })
                .collect()
        })
    }

    pub(super) fn pg_stage_citations(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunStageCitation>, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let rows: Vec<(String, String, String)> = sqlx::query_as(
                "SELECT s.profile_id, r.run_id, r.model_artifact_id
                   FROM runs.submissions s
                   JOIN runs.runs r ON r.run_id = s.run_id
                  WHERE r.model_artifact_id IS NOT NULL
                    AND NOT EXISTS (SELECT 1 FROM runs.profile_reconcile_marks m
                         WHERE m.profile_id = s.profile_id
                           AND m.kind IN ('run-citation', 'run-citation-skipped')
                           AND m.record_key = r.run_id)
                  ORDER BY s.profile_id, r.run_id
                  LIMIT $1",
            )
            .bind(limit)
            .fetch_all(&pool)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            rows.into_iter()
                .map(|(profile, run_id, artifact_id)| {
                    Ok(RunStageCitation {
                        profile: quantrule_api::ProfileId::parse(&profile).map_err(|error| {
                            crate::runs::RunStoreError(format!(
                                "a stored profile is malformed: {error}"
                            ))
                        })?,
                        run_id: quantrule_api::RunId(
                            quantrule_api::Digest::parse(&run_id).map_err(|error| {
                                crate::runs::RunStoreError(format!(
                                    "a stored run id is malformed: {error}"
                                ))
                            })?,
                        ),
                        artifact_id: quantrule_api::Digest::parse(&artifact_id).map_err(
                            |error| {
                                crate::runs::RunStoreError(format!(
                                    "a stored model artifact id is malformed: {error}"
                                ))
                            },
                        )?,
                    })
                })
                .collect()
        })
    }

    pub(super) fn pg_mark_reconciled(
        &self,
        profile: quantrule_api::ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), crate::runs::RunStoreError>> {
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
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            Ok(())
        })
    }
}
