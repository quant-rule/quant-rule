//! The Postgres stage repository.
//!
//! Statements read or write the `stage` schema, except the dataset-release
//! tombstone the delete/TTL transaction writes to `runs.dataset_reference_releases`
//! so a reference cannot outlive the row. A succeeded row, its artifact rows, and
//! the artifact id commit together, so a killed worker leaves no visible artifact.
//! A claim is lease-fenced and a submission commits its intent in `stage.outbox`.

use quantrule_api::{
    ArtifactRef, Digest, ProfileId, StageArtifact, StageInput, StageKind, StageRunSummary,
    StageState,
};
use quantrule_runtime::adapters::BoxFuture;
use sqlx::PgPool;

use super::store::{
    NewStageRun, StageArtifactReferenceKind, StageCancelOutcome, StageClaimOutcome,
    StageCreateOutcome, StageDatasetReference, StageDeleteOutcome, StageExpiry,
    StageHeartbeatOutcome, StageRecord, StageStore, StageStoreError,
};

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

mod claim;
mod delete;
mod finalize;
mod references;
mod submit;

impl StageStore for PgStageStore {
    fn create(
        &self,
        profile: ProfileId,
        run: NewStageRun,
    ) -> BoxFuture<Result<StageCreateOutcome, StageStoreError>> {
        self.pg_create(profile, run)
    }

    fn list(
        &self,
        profile: ProfileId,
        kind_filter: Option<StageKind>,
        status: Option<StageState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<StageRunSummary>, StageStoreError>> {
        self.pg_list(profile, kind_filter, status, limit)
    }

    fn get(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        self.pg_get(profile, stage_run_id)
    }

    fn get_any(
        &self,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        self.pg_get_any(stage_run_id)
    }

    fn find_by_artifact(
        &self,
        profile: ProfileId,
        kind: StageKind,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        self.pg_find_by_artifact(profile, kind, artifact_id)
    }

    fn claim(
        &self,
        stage_run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<StageClaimOutcome, StageStoreError>> {
        self.pg_claim(stage_run_id, holder, continuation)
    }

    fn renew(
        &self,
        stage_run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<StageHeartbeatOutcome, StageStoreError>> {
        self.pg_renew(stage_run_id, holder, term)
    }

    fn complete(
        &self,
        stage_run_id: String,
        term: u64,
        artifact: StageArtifact,
    ) -> BoxFuture<Result<StageRecord, StageStoreError>> {
        self.pg_complete(stage_run_id, term, artifact)
    }

    fn fail(
        &self,
        stage_run_id: String,
        term: u64,
        error: String,
    ) -> BoxFuture<Result<StageRecord, StageStoreError>> {
        self.pg_fail(stage_run_id, term, error)
    }

    fn cancel(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<StageCancelOutcome, StageStoreError>> {
        self.pg_cancel(profile, stage_run_id)
    }

    fn delete(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<StageDeleteOutcome, StageStoreError>> {
        self.pg_delete(profile, stage_run_id)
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
        self.pg_submitted_datasets(limit)
    }

    fn mark_reconciled(
        &self,
        profile: ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), StageStoreError>> {
        self.pg_mark_reconciled(profile, kind, record_key)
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
