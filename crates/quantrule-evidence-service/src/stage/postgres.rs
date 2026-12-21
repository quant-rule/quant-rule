//! The Postgres stage repository.
//!
//! Statements read or write the `stage` schema, except the dataset-release
//! tombstone the delete/TTL transaction writes to `runs.dataset_reference_releases`
//! so a reference cannot outlive the row. A succeeded row, its artifact rows, and
//! the artifact id commit together, so a killed worker leaves no visible artifact.
//! A claim is lease-fenced and a submission commits its intent in `stage.outbox`.

use quantrule_api::{
    ArtifactRef, DatasetReferenceKind, Digest, ProfileId, StageArtifact, StageInput, StageKind,
    StageRunSummary, StageState,
};
use quantrule_runtime::adapters::BoxFuture;
use sqlx::PgPool;

use super::store::{
    MAX_ATTEMPTS, NewStageRun, StageArtifactReferenceKind, StageCancelOutcome, StageClaimOutcome,
    StageCreateOutcome, StageDatasetReference, StageDeleteOutcome, StageDeletion, StageExpiry,
    StageHeartbeatOutcome, StageRecord, StageStore, StageStoreError, validate_artifact,
    validate_new_stage,
};
use crate::runs::DatasetReferenceRelease;

/// A stage store backed by Postgres.
#[derive(Debug, Clone)]
pub struct PgStageStore {
    pub(crate) pool: PgPool,
}

impl PgStageStore {
    /// Build the store over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

type StageRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    i32,
    i64,
);
type StageListRow = (String, String, String, String, String, Option<String>, bool);

pub(super) fn digest(value: &str, what: &str) -> Result<Digest, StageStoreError> {
    Digest::parse(value)
        .map_err(|error| StageStoreError(format!("a stored stage {what} is malformed: {error}")))
}

fn state(value: &str) -> Result<StageState, StageStoreError> {
    StageState::parse(value)
        .ok_or_else(|| StageStoreError(format!("a stored stage has an unknown status: {value}")))
}

fn kind(value: &str) -> Result<StageKind, StageStoreError> {
    StageKind::parse(value)
        .ok_or_else(|| StageStoreError(format!("a stored stage has an unknown kind: {value}")))
}

fn input(
    input_kind: &str,
    input_digest: &str,
    selection: &[String],
) -> Result<StageInput, StageStoreError> {
    let parsed = digest(input_digest, "input")?;
    match input_kind {
        "data_version" => Ok(StageInput::DataVersion {
            data_version: parsed,
        }),
        "model_artifact" => Ok(StageInput::ModelArtifact {
            model_artifact_id: parsed,
        }),
        "model_artifacts" => {
            let mut ids = Vec::with_capacity(selection.len());
            for id in selection {
                ids.push(digest(id, "input")?);
            }
            let canonical = StageInput::model_artifacts(ids)
                .map_err(|error| StageStoreError(error.to_string()))?;
            if canonical.digest() != &parsed {
                return Err(StageStoreError(
                    "a stored model selection does not match its selection digest".to_owned(),
                ));
            }
            Ok(canonical)
        }
        "decisions_artifact" => Ok(StageInput::DecisionsArtifact {
            decisions_artifact_id: parsed,
        }),
        other => Err(StageStoreError(format!(
            "a stored stage has an unknown input kind: {other}"
        ))),
    }
}

async fn load_selection(pool: &PgPool, stage_run_id: &str) -> Result<Vec<String>, StageStoreError> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT model_artifact_id FROM stage.selection_artifacts
         WHERE stage_run_id = $1 ORDER BY ordinal",
    )
    .bind(stage_run_id)
    .fetch_all(pool)
    .await
    .map_err(|error| StageStoreError(error.to_string()))?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

async fn load_files(
    pool: &PgPool,
    stage_run_id: &str,
) -> Result<Vec<ArtifactRef>, StageStoreError> {
    let rows: Vec<(String, i64, String)> = sqlx::query_as(
        "SELECT name, bytes, sha256 FROM stage.artifacts
         WHERE stage_run_id = $1 ORDER BY name",
    )
    .bind(stage_run_id)
    .fetch_all(pool)
    .await
    .map_err(|error| StageStoreError(error.to_string()))?;
    rows.into_iter()
        .map(|(name, bytes, sha256)| {
            Ok(ArtifactRef {
                name,
                bytes: u64::try_from(bytes).map_err(|_| {
                    StageStoreError("a stored stage artifact size is negative".to_owned())
                })?,
                sha256: digest(&sha256, "artifact hash")?,
            })
        })
        .collect()
}

fn record(
    row: StageRow,
    files: Vec<ArtifactRef>,
    selection: Vec<String>,
) -> Result<StageRecord, StageStoreError> {
    let stage_run_id = quantrule_api::StageRunId(digest(&row.0, "id")?);
    let artifact = match &row.11 {
        Some(value) => {
            let artifact_id = digest(value, "artifact id")?;
            let artifact = StageArtifact::from_files(files)
                .map_err(|error| StageStoreError(error.to_string()))?;
            if artifact.artifact_id != artifact_id {
                return Err(StageStoreError(
                    "a stored stage artifact id does not match its files".to_owned(),
                ));
            }
            Some(artifact)
        }
        None => {
            if !files.is_empty() {
                return Err(StageStoreError(
                    "a stored stage has artifact files but no artifact id".to_owned(),
                ));
            }
            None
        }
    };
    let record = StageRecord {
        stage_run_id,
        kind: kind(&row.1)?,
        state: state(&row.2)?,
        owner: row.3,
        config_id: row.4,
        input: input(&row.5, &row.6, &selection)?,
        provenance: quantrule_api::StageProvenance {
            data_version: digest(&row.7, "data version")?,
            config_hash: digest(&row.8, "config hash")?,
            model_version: row.9,
            image_digest: digest(&row.10, "image digest")?,
        },
        artifact,
        submitted_at: row.12,
        error: row.13,
        attempts: u32::try_from(row.14)
            .map_err(|_| StageStoreError("a stored stage attempt count is negative".to_owned()))?,
        lease_term: u64::try_from(row.15)
            .map_err(|_| StageStoreError("a stored stage lease term is negative".to_owned()))?,
    };
    if !record.has_derived_id() {
        return Err(StageStoreError(
            "a stored stage id is not the one its identity derives".to_owned(),
        ));
    }
    Ok(record)
}

async fn load_stage(
    pool: &PgPool,
    profile: Option<&str>,
    stage_run_id: &str,
) -> Result<Option<StageRecord>, StageStoreError> {
    let row: Option<StageRow> = match profile {
        Some(profile) => {
            sqlx::query_as(
                "SELECT r.stage_run_id, r.kind, r.status, r.owner, r.config_id,
                        r.input_kind, r.input_digest, r.data_version, r.config_hash,
                        r.model_version, r.image_digest, r.artifact_id,
                        to_char(r.submitted_at AT TIME ZONE 'UTC',
                                'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        r.error, r.attempts, r.lease_term
                   FROM stage.runs r
                   JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                  WHERE s.profile_id = $1 AND r.stage_run_id = $2",
            )
            .bind(profile)
            .bind(stage_run_id)
            .fetch_optional(pool)
            .await
        }
        None => {
            sqlx::query_as(
                "SELECT r.stage_run_id, r.kind, r.status, r.owner, r.config_id,
                        r.input_kind, r.input_digest, r.data_version, r.config_hash,
                        r.model_version, r.image_digest, r.artifact_id,
                        to_char(r.submitted_at AT TIME ZONE 'UTC',
                                'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        r.error, r.attempts, r.lease_term
                   FROM stage.runs r
                  WHERE r.stage_run_id = $1",
            )
            .bind(stage_run_id)
            .fetch_optional(pool)
            .await
        }
    }
    .map_err(|error| StageStoreError(error.to_string()))?;
    let Some(row) = row else {
        return Ok(None);
    };
    let files = load_files(pool, &row.0).await?;
    let selection = load_selection(pool, &row.0).await?;
    record(row, files, selection).map(Some)
}

async fn insert_artifacts(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    stage_run_id: &str,
    artifact: &StageArtifact,
) -> Result<(), StageStoreError> {
    for file in &artifact.files {
        let bytes = i64::try_from(file.bytes)
            .map_err(|_| StageStoreError("a stage artifact size does not fit".to_owned()))?;
        sqlx::query(
            "INSERT INTO stage.artifacts (stage_run_id, name, bytes, sha256)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (stage_run_id, name) DO UPDATE SET
                 bytes = EXCLUDED.bytes,
                 sha256 = EXCLUDED.sha256",
        )
        .bind(stage_run_id)
        .bind(&file.name)
        .bind(bytes)
        .bind(file.sha256.as_hex())
        .execute(&mut **transaction)
        .await
        .map_err(|error| StageStoreError(error.to_string()))?;
    }
    Ok(())
}

impl StageStore for PgStageStore {
    fn create(
        &self,
        profile: ProfileId,
        run: NewStageRun,
    ) -> BoxFuture<Result<StageCreateOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_new_stage(&run)?;
            let stage_run_id = run.stage_run_id.to_string();
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let inserted = sqlx::query(
                "INSERT INTO stage.runs
                     (stage_run_id, kind, status, owner, config_id, input_kind,
                      input_digest, data_version, config_hash, model_version,
                      image_digest, submitted_at)
                 VALUES ($1, $2, 'queued', $3, $4, $5, $6, $7, $8, $9, $10,
                         $11::timestamptz)
                 ON CONFLICT (stage_run_id) DO NOTHING",
            )
            .bind(&stage_run_id)
            .bind(run.kind.as_str())
            .bind(&run.owner)
            .bind(&run.config_id)
            .bind(run.input.label())
            .bind(run.input.digest().to_string())
            .bind(run.provenance.data_version.to_string())
            .bind(run.provenance.config_hash.to_string())
            .bind(&run.provenance.model_version)
            .bind(run.provenance.image_digest.to_string())
            .bind(&run.submitted_at)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let created = inserted.rows_affected() == 1;
            if let StageInput::ModelArtifacts {
                model_artifact_ids, ..
            } = &run.input
            {
                for (ordinal, artifact_id) in model_artifact_ids.iter().enumerate() {
                    sqlx::query(
                        "INSERT INTO stage.selection_artifacts
                             (stage_run_id, ordinal, model_artifact_id)
                         VALUES ($1, $2, $3)
                         ON CONFLICT (stage_run_id, ordinal) DO NOTHING",
                    )
                    .bind(&stage_run_id)
                    .bind(i32::try_from(ordinal).map_err(|_| {
                        StageStoreError("the model selection is too large".to_owned())
                    })?)
                    .bind(artifact_id.to_string())
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                }
            }
            sqlx::query(
                "INSERT INTO stage.submissions (profile_id, stage_run_id, submitted_at)
                 VALUES ($1, $2, $3::timestamptz) ON CONFLICT DO NOTHING",
            )
            .bind(profile.as_str())
            .bind(&stage_run_id)
            .bind(&run.submitted_at)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            // The request intent commits with the stage row. A repeated
            // submission re-arms an unfinished stage so a lost publish is
            // recovered without a second execution; a terminal stage is never
            // re-armed.
            sqlx::query(
                "INSERT INTO stage.outbox (stage_run_id, routing_key)
                 SELECT $1, 'stage.requested'
                  WHERE EXISTS (
                      SELECT 1 FROM stage.runs
                       WHERE stage_run_id = $1
                         AND status IN ('queued', 'running')
                  )
                 ON CONFLICT (stage_run_id, routing_key) DO NOTHING",
            )
            .bind(&stage_run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            sqlx::query(
                "UPDATE stage.outbox SET published_at = NULL, last_error = NULL
                  WHERE stage_run_id = $1 AND routing_key = 'stage.requested'
                    AND published_at IS NOT NULL
                    AND EXISTS (
                        SELECT 1 FROM stage.runs
                         WHERE stage_run_id = $1
                           AND status IN ('queued', 'running')
                    )",
            )
            .bind(&stage_run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let record = load_stage(&pool, Some(profile.as_str()), &stage_run_id)
                .await?
                .ok_or_else(|| StageStoreError("the stage vanished after submission".to_owned()))?;
            Ok(if created {
                StageCreateOutcome::Created(record)
            } else {
                StageCreateOutcome::Existing(record)
            })
        })
    }

    fn list(
        &self,
        profile: ProfileId,
        kind_filter: Option<StageKind>,
        status: Option<StageState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<StageRunSummary>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let kind_filter = kind_filter.map(|kind| kind.as_str().to_owned());
            let status = status.map(|status| status.as_str().to_owned());
            let rows: Vec<StageListRow> = sqlx::query_as(
                "SELECT r.stage_run_id, r.kind, r.status, r.config_id,
                            to_char(r.submitted_at AT TIME ZONE 'UTC',
                                    'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                            r.artifact_id,
                            EXISTS(SELECT 1 FROM stage.artifact_references ref
                                    WHERE ref.artifact_id = r.artifact_id)
                       FROM stage.runs r
                       JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                      WHERE s.profile_id = $1
                        AND ($2::text IS NULL OR r.kind = $2)
                        AND ($3::text IS NULL OR r.status = $3)
                      ORDER BY r.submitted_at DESC, r.stage_run_id ASC LIMIT $4",
            )
            .bind(profile.as_str())
            .bind(kind_filter)
            .bind(status)
            .bind(limit)
            .fetch_all(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            rows.into_iter()
                .map(
                    |(
                        stage_run_id,
                        kind_value,
                        state_value,
                        config_id,
                        submitted_at,
                        artifact_id,
                        cited,
                    )| {
                        Ok(StageRunSummary {
                            stage_run_id: quantrule_api::StageRunId(digest(&stage_run_id, "id")?),
                            kind: kind(&kind_value)?,
                            state: state(&state_value)?,
                            config_id,
                            submitted_at,
                            artifact_id: artifact_id
                                .map(|value| digest(&value, "artifact id"))
                                .transpose()?,
                            cited,
                            evidence: false,
                        })
                    },
                )
                .collect()
        })
    }

    fn get(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move { load_stage(&pool, Some(profile.as_str()), &stage_run_id).await })
    }

    fn get_any(
        &self,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move { load_stage(&pool, None, &stage_run_id).await })
    }

    fn find_by_artifact(
        &self,
        profile: ProfileId,
        kind: StageKind,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let id: Option<String> = sqlx::query_scalar(
                "SELECT r.stage_run_id
                   FROM stage.runs r
                   JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                  WHERE s.profile_id = $1
                    AND r.kind = $2
                    AND r.status = 'succeeded'
                    AND r.artifact_id = $3
                  ORDER BY r.submitted_at DESC, r.stage_run_id ASC
                  LIMIT 1",
            )
            .bind(profile.as_str())
            .bind(kind.as_str())
            .bind(artifact_id.to_string())
            .fetch_optional(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            match id {
                Some(id) => load_stage(&pool, Some(profile.as_str()), &id).await,
                None => Ok(None),
            }
        })
    }

    fn claim(
        &self,
        stage_run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<StageClaimOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let continuation = continuation
                .map(i64::try_from)
                .transpose()
                .map_err(|_| StageStoreError("a stage claim term does not fit".to_owned()))?;
            // One conditional statement is the claim. The lease is the claim
            // right: a queued stage, an absent/expired lease, or the same
            // holder's own live continuation. A live lease held by another
            // attempt matches no branch and is never stolen.
            let claimed = sqlx::query(
                "UPDATE stage.runs
                    SET status = 'running', started_at = now(), attempts = attempts + 1,
                        lease_holder = $2, lease_term = lease_term + 1,
                        lease_expires_at = now() + make_interval(secs => $3)
                  WHERE stage_run_id = $1
                    AND attempts < $4
                    AND (
                        status = 'queued'
                        OR (status = 'running' AND artifact_id IS NULL
                            AND (lease_expires_at IS NULL
                                 OR lease_expires_at < now()
                                 OR (lease_holder = $2 AND lease_term = $5)))
                    )",
            )
            .bind(&stage_run_id)
            .bind(&holder)
            .bind(quantrule_service_api::STAGE_LEASE_TTL_SECONDS as f64)
            .bind(i64::from(MAX_ATTEMPTS))
            .bind(continuation)
            .execute(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let Some(record) = load_stage(&pool, None, &stage_run_id).await? else {
                return Ok(StageClaimOutcome::Missing);
            };
            if claimed.rows_affected() == 1 {
                return Ok(StageClaimOutcome::Claimed(record));
            }
            if record.state != StageState::Running {
                return Ok(StageClaimOutcome::Terminal(record));
            }
            let (live, spent): (bool, bool) = sqlx::query_as(
                "SELECT lease_expires_at IS NOT NULL AND lease_expires_at >= now(),
                        attempts >= $2
                   FROM stage.runs WHERE stage_run_id = $1",
            )
            .bind(&stage_run_id)
            .bind(i64::from(MAX_ATTEMPTS))
            .fetch_one(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if live || !spent {
                Ok(StageClaimOutcome::Running(record))
            } else {
                Ok(StageClaimOutcome::Exhausted(record))
            }
        })
    }

    fn renew(
        &self,
        stage_run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<StageHeartbeatOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let term = i64::try_from(term)
                .map_err(|_| StageStoreError("a stage lease term does not fit".to_owned()))?;
            let renewed = sqlx::query(
                "UPDATE stage.runs
                    SET lease_expires_at = now() + make_interval(secs => $4)
                  WHERE stage_run_id = $1 AND status = 'running'
                    AND lease_holder = $2 AND lease_term = $3
                    AND lease_expires_at IS NOT NULL
                    AND lease_expires_at >= now()",
            )
            .bind(&stage_run_id)
            .bind(&holder)
            .bind(term)
            .bind(quantrule_service_api::STAGE_LEASE_TTL_SECONDS as f64)
            .execute(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let Some(record) = load_stage(&pool, None, &stage_run_id).await? else {
                return Ok(StageHeartbeatOutcome::Missing);
            };
            if renewed.rows_affected() == 1 {
                Ok(StageHeartbeatOutcome::Renewed(Box::new(record)))
            } else {
                Ok(StageHeartbeatOutcome::Stale)
            }
        })
    }

    fn complete(
        &self,
        stage_run_id: String,
        term: u64,
        artifact: StageArtifact,
    ) -> BoxFuture<Result<StageRecord, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_artifact(&artifact)?;
            let term = i64::try_from(term)
                .map_err(|_| StageStoreError("a stage lease term does not fit".to_owned()))?;
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            // The term is the fence: a stale worker cannot write the artifact
            // set of a later attempt.
            let updated = sqlx::query(
                "UPDATE stage.runs
                    SET status = 'succeeded', artifact_id = $2, finished_at = now(),
                        lease_holder = NULL, lease_expires_at = NULL
                  WHERE stage_run_id = $1 AND status = 'running' AND lease_term = $3",
            )
            .bind(&stage_run_id)
            .bind(artifact.artifact_id.to_string())
            .bind(term)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if updated.rows_affected() == 0 {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return load_stage(&pool, None, &stage_run_id)
                    .await?
                    .ok_or_else(|| StageStoreError(format!("stage {stage_run_id} is unknown")));
            }
            insert_artifacts(&mut transaction, &stage_run_id, &artifact).await?;
            sqlx::query("DELETE FROM stage.outbox WHERE stage_run_id = $1")
                .bind(&stage_run_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            load_stage(&pool, None, &stage_run_id)
                .await?
                .ok_or_else(|| StageStoreError(format!("stage {stage_run_id} is unknown")))
        })
    }

    fn fail(
        &self,
        stage_run_id: String,
        term: u64,
        error: String,
    ) -> BoxFuture<Result<StageRecord, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let term = i64::try_from(term)
                .map_err(|_| StageStoreError("a stage lease term does not fit".to_owned()))?;
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let updated = sqlx::query(
                "UPDATE stage.runs
                    SET status = 'failed', error = $2, finished_at = now(),
                        lease_holder = NULL, lease_expires_at = NULL
                  WHERE stage_run_id = $1 AND status = 'running' AND lease_term = $3",
            )
            .bind(&stage_run_id)
            .bind(&error)
            .bind(term)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if updated.rows_affected() == 1 {
                sqlx::query("DELETE FROM stage.outbox WHERE stage_run_id = $1")
                    .bind(&stage_run_id)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
            }
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            load_stage(&pool, None, &stage_run_id)
                .await?
                .ok_or_else(|| StageStoreError(format!("stage {stage_run_id} is unknown")))
        })
    }

    fn cancel(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<StageCancelOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let Some(record) = load_stage(&pool, Some(profile.as_str()), &stage_run_id).await?
            else {
                return Ok(StageCancelOutcome::Missing);
            };
            if !record.state.is_cancellable() {
                return Ok(StageCancelOutcome::Conflict(record));
            }
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let updated = sqlx::query(
                "UPDATE stage.runs
                    SET status = 'cancelled', finished_at = now(),
                        lease_holder = NULL, lease_expires_at = NULL
                  WHERE stage_run_id = $1 AND status IN ('queued', 'running')",
            )
            .bind(&stage_run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if updated.rows_affected() == 1 {
                sqlx::query("DELETE FROM stage.outbox WHERE stage_run_id = $1")
                    .bind(&stage_run_id)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
            }
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let record = load_stage(&pool, Some(profile.as_str()), &stage_run_id)
                .await?
                .ok_or_else(|| {
                    StageStoreError("the stage vanished after cancellation".to_owned())
                })?;
            if updated.rows_affected() == 1 {
                Ok(StageCancelOutcome::Cancelled(record))
            } else {
                Ok(StageCancelOutcome::Conflict(record))
            }
        })
    }

    fn delete(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<StageDeleteOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            // Lock the stage row for the whole check-and-delete. A concurrent
            // citation insert locks the same row in `pg_add_artifact_reference`,
            // so the two transactions order: either the citation is visible to
            // the check or the insert sees the stage is gone.
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let locked: Option<(String,)> = sqlx::query_as(
                "SELECT r.stage_run_id
                   FROM stage.runs r
                   JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                  WHERE s.profile_id = $1 AND r.stage_run_id = $2
                  FOR UPDATE OF r",
            )
            .bind(profile.as_str())
            .bind(&stage_run_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if locked.is_none() {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return Ok(StageDeleteOutcome::Missing);
            }
            let Some(record) = load_stage(&pool, Some(profile.as_str()), &stage_run_id).await?
            else {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return Ok(StageDeleteOutcome::Missing);
            };
            if let Some(artifact) = record.artifact.as_ref() {
                let cited: bool = sqlx::query_scalar(
                    "SELECT EXISTS(
                         SELECT 1 FROM stage.artifact_references
                          WHERE artifact_id = $1
                     )",
                )
                .bind(artifact.artifact_id.to_string())
                .fetch_one(&pool)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
                if cited {
                    transaction
                        .rollback()
                        .await
                        .map_err(|error| StageStoreError(error.to_string()))?;
                    return Ok(StageDeleteOutcome::Protected);
                }
            }
            let hashes: Vec<String> = sqlx::query_scalar(
                "SELECT sha256 FROM stage.artifacts
                  WHERE stage_run_id = $1 ORDER BY sha256",
            )
            .bind(&stage_run_id)
            .fetch_all(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let profiles: Vec<String> = sqlx::query_scalar(
                "SELECT profile_id FROM stage.submissions
                  WHERE stage_run_id = $1 ORDER BY profile_id",
            )
            .bind(&stage_run_id)
            .fetch_all(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let data_version = record.provenance.data_version.clone();
            let reference_id = format!("stage:{stage_run_id}");
            let object_keys =
                super::objects::stage_object_keys(&record.stage_run_id, record.lease_term, &hashes);
            sqlx::query("DELETE FROM stage.runs WHERE stage_run_id = $1")
                .bind(&stage_run_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            sqlx::query(
                "INSERT INTO stage.retention_events
                     (profile_id, kind, record_id, action, reason, bytes, object_keys)
                 VALUES ($1, 'stage', $2, 'erase', 'operator.erase', 0, $3)",
            )
            .bind(profile.as_str())
            .bind(&stage_run_id)
            .bind(&object_keys)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            for owner in &profiles {
                sqlx::query(
                    "INSERT INTO runs.dataset_reference_releases
                         (profile_id, data_version, reference_id, kind)
                     VALUES ($1, $2, $3, 'stage')
                     ON CONFLICT (profile_id, data_version, reference_id) DO NOTHING",
                )
                .bind(owner)
                .bind(data_version.to_string())
                .bind(&reference_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            }
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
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
            let releases = profiles
                .into_iter()
                .map(|owner| {
                    Ok(DatasetReferenceRelease {
                        profile: ProfileId::parse(&owner).map_err(|error| {
                            StageStoreError(format!("a stored stage profile is malformed: {error}"))
                        })?,
                        data_version: data_version.clone(),
                        reference_id: reference_id.clone(),
                        kind: DatasetReferenceKind::Stage,
                    })
                })
                .collect::<Result<Vec<_>, StageStoreError>>()?;
            Ok(StageDeleteOutcome::Deleted(StageDeletion {
                lease_term: record.lease_term,
                stage_run_id: record.stage_run_id,
                artifact_hashes,
                releases,
            }))
        })
    }

    fn purge_expired(&self, cutoff: &str) -> BoxFuture<Result<StageExpiry, StageStoreError>> {
        self.pg_purge_expired(cutoff.to_owned())
    }

    fn artifact_referenced(&self, sha256: Digest) -> BoxFuture<Result<bool, StageStoreError>> {
        self.pg_artifact_referenced(sha256)
    }

    fn artifact_cited(&self, artifact_id: Digest) -> BoxFuture<Result<bool, StageStoreError>> {
        self.pg_artifact_cited(artifact_id)
    }

    fn submitted_datasets(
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

    fn mark_reconciled(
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

    fn add_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
        kind: StageArtifactReferenceKind,
    ) -> BoxFuture<Result<u64, StageStoreError>> {
        self.pg_add_artifact_reference(profile, artifact_id, reference_id, kind)
    }

    fn release_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<u64, StageStoreError>> {
        self.pg_release_artifact_reference(profile, artifact_id, reference_id)
    }
}
