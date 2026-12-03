//! Failed-submission reference release.
//!
//! A failed submission may already have registered dataset, stage, and signal
//! references. The route records a durable tombstone before attempting the
//! release, so a transient owner failure is retried by the reconciler.

use quantrule_api::{ArtifactKind, DatasetReferenceKind, Digest, ProfileId};
use quantrule_runtime::client::DataClient;

use crate::releases::{CitationKind, CitationRelease, ReferenceReleaseLog};
use crate::runs::{DatasetReferenceRelease, RunStore};
use crate::stage::StageStore;

/// The references one failed submission may have registered.
pub(super) struct UnownedRunReferences<'a> {
    pub(super) runs: &'a dyn RunStore,
    pub(super) data: &'a dyn DataClient,
    pub(super) stages: Option<&'a dyn StageStore>,
    pub(super) releases: Option<&'a dyn ReferenceReleaseLog>,
    pub(super) profile: &'a ProfileId,
    pub(super) run_id: &'a str,
    pub(super) data_version: &'a Digest,
    pub(super) stage_artifacts: &'a [Digest],
    pub(super) signal_artifacts: &'a [Digest],
}

/// Release a failed submission's references only when no run row owns them.
///
/// A store can commit the run and then fail its post-commit read. The route
/// cannot distinguish that from a pre-row failure by the error alone, so it
/// asks the store for the run before releasing. `Some` keeps the references:
/// the run is live. `None` releases them. An error keeps them: a leaked
/// reference blocks an erase, while deleting a live reference loses the run's
/// input.
pub(super) async fn release_unowned_run(references: UnownedRunReferences<'_>) {
    let UnownedRunReferences {
        runs,
        data,
        stages,
        releases,
        profile,
        run_id,
        data_version,
        stage_artifacts,
        signal_artifacts,
    } = references;
    match runs.get(profile.clone(), run_id.to_owned()).await {
        Ok(None) => {}
        Ok(Some(_)) => {
            tracing::warn!(
                run_id,
                "the failed submission already owns a run; keeping its references"
            );
            return;
        }
        Err(error) => {
            tracing::warn!(
                run_id,
                %error,
                "the failed submission's run could not be read; keeping its references"
            );
            return;
        }
    }
    let reference_id = format!("run:{run_id}");
    if let Some(releases) = releases {
        let release = DatasetReferenceRelease {
            profile: profile.clone(),
            data_version: data_version.clone(),
            reference_id: reference_id.clone(),
            kind: DatasetReferenceKind::Run,
        };
        if let Err(error) = releases.record(release).await {
            tracing::warn!(
                run_id,
                %error,
                "the failed submission's release was not recorded"
            );
        }
    }
    if let Err(error) = data
        .release_dataset_reference(profile.clone(), data_version.clone(), reference_id.clone())
        .await
    {
        tracing::warn!(
            run_id,
            %error,
            "the failed submission's dataset reference was not released"
        );
    }
    if let Some(releases) = releases {
        for artifact_id in stage_artifacts {
            let citation = CitationRelease {
                profile: profile.clone(),
                kind: CitationKind::Stage,
                artifact_id: artifact_id.clone(),
                reference_id: reference_id.clone(),
            };
            if let Err(error) = releases.record_citation(citation).await {
                tracing::warn!(
                    run_id,
                    %error,
                    "the failed submission's stage release was not recorded"
                );
            }
        }
        for artifact_id in signal_artifacts {
            let citation = CitationRelease {
                profile: profile.clone(),
                kind: CitationKind::Signal,
                artifact_id: artifact_id.clone(),
                reference_id: reference_id.clone(),
            };
            if let Err(error) = releases.record_citation(citation).await {
                tracing::warn!(
                    run_id,
                    %error,
                    "the failed submission's signal release was not recorded"
                );
            }
        }
    }
    if let Some(stages) = stages {
        for artifact_id in stage_artifacts {
            if let Err(error) = stages
                .release_artifact_reference(
                    profile.clone(),
                    artifact_id.clone(),
                    reference_id.clone(),
                )
                .await
            {
                tracing::warn!(
                    run_id,
                    %error,
                    "the failed submission's stage reference was not released"
                );
            }
        }
    }
    for artifact_id in signal_artifacts {
        if let Err(error) = data
            .release_artifact_reference(
                profile.clone(),
                ArtifactKind::Signal,
                artifact_id.clone(),
                reference_id.clone(),
            )
            .await
        {
            tracing::warn!(
                run_id,
                %error,
                "the failed submission's signal reference was not released"
            );
        }
    }
}
