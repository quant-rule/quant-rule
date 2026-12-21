//! The Postgres run-store implementation.
//!
//! Each capability module owns the inherent operation methods; this module
//! holds the single `RunStore` impl with thin delegations so the trait contract
//! stays in one place and each lifecycle seam stays readable.

use quantrule_runtime::adapters::BoxFuture;

use crate::postgres::PgRunStore;
use crate::releases::CitationRelease;
use crate::runs::{RunArchiveOutcome, RunDatasetReference, RunEraseOutcome, RunStageCitation};

mod archive;
mod finalize;
mod lease;
mod query;
mod submit;

impl crate::runs::RunStore for PgRunStore {
    fn submit(
        &self,
        profile: quantrule_api::ProfileId,
        run: crate::runs::NewRun,
    ) -> BoxFuture<Result<crate::runs::SubmitOutcome, crate::runs::RunStoreError>> {
        self.pg_submit(profile, run)
    }

    fn list(
        &self,
        profile: quantrule_api::ProfileId,
        status: Option<quantrule_api::RunState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<quantrule_api::RunSummary>, crate::runs::RunStoreError>> {
        self.pg_list(profile, status, limit)
    }

    fn list_including_archived(
        &self,
        profile: quantrule_api::ProfileId,
        status: Option<quantrule_api::RunState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<quantrule_api::RunSummary>, crate::runs::RunStoreError>> {
        self.pg_list_including_archived(profile, status, limit)
    }

    fn get(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<Option<crate::runs::RunRecord>, crate::runs::RunStoreError>> {
        self.pg_get(profile, run_id)
    }

    fn archive(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
        archived_at: String,
    ) -> BoxFuture<Result<RunArchiveOutcome, crate::runs::RunStoreError>> {
        self.pg_archive(profile, run_id, archived_at)
    }

    fn erase(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<RunEraseOutcome, crate::runs::RunStoreError>> {
        self.pg_erase_with_citations(profile, run_id, Vec::new())
    }

    fn erase_with_citations(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
        citations: Vec<CitationRelease>,
    ) -> BoxFuture<Result<RunEraseOutcome, crate::runs::RunStoreError>> {
        self.pg_erase_with_citations(profile, run_id, citations)
    }

    fn submitted_datasets(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunDatasetReference>, crate::runs::RunStoreError>> {
        self.pg_submitted_datasets(limit)
    }

    fn stage_citations(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunStageCitation>, crate::runs::RunStoreError>> {
        self.pg_stage_citations(limit)
    }

    fn cancel(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<crate::runs::CancelOutcome, crate::runs::RunStoreError>> {
        self.pg_cancel(profile, run_id)
    }

    fn get_any(
        &self,
        run_id: String,
    ) -> BoxFuture<Result<Option<crate::runs::RunRecord>, crate::runs::RunStoreError>> {
        self.pg_get_any(run_id)
    }

    fn submitters(
        &self,
        run_id: String,
    ) -> BoxFuture<Result<Vec<quantrule_api::ProfileId>, crate::runs::RunStoreError>> {
        self.pg_submitters(run_id)
    }

    fn claim(
        &self,
        run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<crate::runs::ClaimOutcome, crate::runs::RunStoreError>> {
        self.pg_claim(run_id, holder, continuation)
    }

    fn heartbeat(
        &self,
        run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<crate::runs::HeartbeatOutcome, crate::runs::RunStoreError>> {
        self.pg_heartbeat(run_id, holder, term)
    }

    fn computed(
        &self,
        run_id: String,
        term: u64,
        digest: quantrule_api::Digest,
        artifacts: Vec<quantrule_api::ArtifactRef>,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> BoxFuture<Result<crate::runs::RunRecord, crate::runs::RunStoreError>> {
        self.pg_computed(run_id, term, digest, artifacts, stages)
    }

    fn computed_with_selection(
        &self,
        run_id: String,
        term: u64,
        digest: quantrule_api::Digest,
        artifacts: Vec<quantrule_api::ArtifactRef>,
        stages: Vec<quantrule_api::StageProgress>,
        model_selection: Option<quantrule_api::ModelSelectionManifest>,
    ) -> BoxFuture<Result<crate::runs::RunRecord, crate::runs::RunStoreError>> {
        self.pg_computed_with_selection(run_id, term, digest, artifacts, stages, model_selection)
    }

    fn complete(
        &self,
        run_id: String,
        term: u64,
        leader_term: u64,
        digest: quantrule_api::Digest,
        artifacts: Vec<quantrule_api::ArtifactRef>,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> BoxFuture<Result<crate::runs::RunRecord, crate::runs::RunStoreError>> {
        self.pg_complete(run_id, term, leader_term, digest, artifacts, stages)
    }

    fn fail_finalization(
        &self,
        run_id: String,
        term: u64,
        leader_term: u64,
        error: String,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> BoxFuture<Result<crate::runs::RunRecord, crate::runs::RunStoreError>> {
        self.pg_fail_finalization(run_id, term, leader_term, error, stages)
    }

    fn fail(
        &self,
        run_id: String,
        term: u64,
        error: String,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> BoxFuture<Result<crate::runs::RunRecord, crate::runs::RunStoreError>> {
        self.pg_fail(run_id, term, error, stages)
    }

    fn mark_reconciled(
        &self,
        profile: quantrule_api::ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), crate::runs::RunStoreError>> {
        self.pg_mark_reconciled(profile, kind, record_key)
    }
}
