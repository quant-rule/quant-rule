//! Action availability for the run, stage, and research records.
//!
//! The service owns the lifecycle state each route enforces, so the list a
//! record publishes is computed here from that same state. Both clients only
//! enable a control the server published; neither re-derives a predicate.
//!
//! The order is the matrix order and is stable, so two records in the same
//! state serialize the same list. A summary view additionally publishes
//! `archive`/`erase` because it carries the profile-scoped archive marker; a
//! detail view does not carry that marker, so it publishes the state-dependent
//! actions it can prove and leaves the archive actions to the history row.

use quantrule_api::{ActionId, ImprovementRunState, RunState, StageState};

/// The actions a run summary allows.
///
/// A run is erased only after it is archived and only when it is failed or
/// cancelled: the erase route refuses a succeeded run as evidence. Publishing
/// `erase` for an archived succeeded run would enable a control the server
/// rejects, so the protection is part of the predicate here.
#[must_use]
pub(crate) fn run_summary_actions(status: RunState, archived: bool) -> Vec<ActionId> {
    let mut actions = Vec::new();
    if status.is_cancellable() {
        actions.push(ActionId::Cancel);
    }
    if status == RunState::Succeeded {
        actions.push(ActionId::Fetch);
    }
    if archived {
        if matches!(status, RunState::Failed | RunState::Cancelled) {
            actions.push(ActionId::Erase);
        }
    } else {
        actions.push(ActionId::Archive);
    }
    actions
}

/// The actions a run detail allows.
///
/// The detail record carries no profile-scoped archive marker, so `archive` and
/// `erase` are published on the summary the history row reads. A shared run is
/// visible to every submitter, but only the owner may cancel it; publishing
/// `cancel` to a non-owner would enable a control the server rejects.
#[must_use]
pub(crate) fn run_detail_actions(
    status: RunState,
    has_artifacts: bool,
    is_owner: bool,
) -> Vec<ActionId> {
    let mut actions = Vec::new();
    if is_owner && status.is_cancellable() {
        actions.push(ActionId::Cancel);
    }
    if status == RunState::Succeeded && has_artifacts {
        actions.push(ActionId::Fetch);
    }
    actions
}

/// The actions a stage run allows, for both its summary and its detail.
///
/// A cited artifact cannot be deleted, so `delete` is omitted rather than
/// advertising a control the delete route refuses with `history.protected`.
/// `fetch` needs the artifact the succeeded stage recorded. Only the stage
/// owner may cancel a shared stage, so a non-owner never receives `cancel`.
#[must_use]
pub(crate) fn stage_actions(
    state: StageState,
    has_artifact: bool,
    cited: bool,
    is_owner: bool,
) -> Vec<ActionId> {
    let mut actions = Vec::new();
    if is_owner && state.is_cancellable() {
        actions.push(ActionId::Cancel);
    }
    if !cited {
        actions.push(ActionId::Delete);
    }
    if state == StageState::Succeeded && has_artifact {
        actions.push(ActionId::Fetch);
    }
    actions
}

/// The actions an improvement-run summary allows.
///
/// `decide` appears only once a pipeline run is linked, because the decision
/// route refuses a `created` record with a conflict. `erase` appears only for
/// an archived, undecided record: a decided record is evidence and the erase
/// route protects it.
#[must_use]
pub(crate) fn improvement_summary_actions(
    state: ImprovementRunState,
    archived: bool,
) -> Vec<ActionId> {
    let mut actions = Vec::new();
    if state == ImprovementRunState::Created {
        actions.push(ActionId::Submit);
    }
    if state == ImprovementRunState::Submitted {
        actions.push(ActionId::Decide);
    }
    actions.push(ActionId::Compare);
    if archived {
        if state != ImprovementRunState::Decided {
            actions.push(ActionId::Erase);
        }
    } else {
        actions.push(ActionId::Archive);
    }
    actions
}

/// The actions an improvement-run detail allows.
///
/// The detail record carries no profile-scoped archive marker, so `archive` and
/// `erase` are published on the summary the history row reads.
#[must_use]
pub(crate) fn improvement_detail_actions(state: ImprovementRunState) -> Vec<ActionId> {
    let mut actions = Vec::new();
    if state == ImprovementRunState::Created {
        actions.push(ActionId::Submit);
    }
    if state == ImprovementRunState::Submitted {
        actions.push(ActionId::Decide);
    }
    actions.push(ActionId::Compare);
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(actions: Vec<ActionId>) -> serde_json::Value {
        serde_json::to_value(actions).expect("encode")
    }

    #[test]
    fn every_run_state_publishes_its_actions() {
        for status in [
            RunState::Queued,
            RunState::Running,
            RunState::Succeeded,
            RunState::Failed,
            RunState::Cancelled,
        ] {
            for archived in [false, true] {
                let actions = run_summary_actions(status, archived);
                let expected = match (status, archived) {
                    (RunState::Queued | RunState::Running, false) => {
                        serde_json::json!(["cancel", "archive"])
                    }
                    (RunState::Queued | RunState::Running, true) => {
                        serde_json::json!(["cancel"])
                    }
                    (RunState::Succeeded, false) => serde_json::json!(["fetch", "archive"]),
                    (RunState::Succeeded, true) => serde_json::json!(["fetch"]),
                    (RunState::Failed, false) => serde_json::json!(["archive"]),
                    (RunState::Failed, true) => serde_json::json!(["erase"]),
                    (RunState::Cancelled, false) => serde_json::json!(["archive"]),
                    (RunState::Cancelled, true) => serde_json::json!(["erase"]),
                };
                assert_eq!(tokens(actions), expected, "{status:?} archived={archived}");
            }
        }
    }

    #[test]
    fn a_run_detail_publishes_cancel_to_the_owner_and_a_verified_fetch() {
        assert_eq!(
            tokens(run_detail_actions(RunState::Queued, false, true)),
            serde_json::json!(["cancel"])
        );
        assert_eq!(
            tokens(run_detail_actions(RunState::Queued, false, false)),
            serde_json::json!([])
        );
        assert_eq!(
            tokens(run_detail_actions(RunState::Succeeded, true, true)),
            serde_json::json!(["fetch"])
        );
        assert_eq!(
            tokens(run_detail_actions(RunState::Succeeded, false, true)),
            serde_json::json!([])
        );
        for status in [RunState::Failed, RunState::Cancelled] {
            assert_eq!(
                tokens(run_detail_actions(status, true, true)),
                serde_json::json!([])
            );
        }
    }

    #[test]
    fn every_stage_state_publishes_its_actions() {
        for state in [
            StageState::Queued,
            StageState::Running,
            StageState::Succeeded,
            StageState::Failed,
            StageState::Cancelled,
        ] {
            for has_artifact in [false, true] {
                for cited in [false, true] {
                    let expected = match (state, has_artifact, cited) {
                        (StageState::Queued | StageState::Running, _, false) => {
                            serde_json::json!(["cancel", "delete"])
                        }
                        (StageState::Queued | StageState::Running, _, true) => {
                            serde_json::json!(["cancel"])
                        }
                        (StageState::Succeeded, true, false) => {
                            serde_json::json!(["delete", "fetch"])
                        }
                        (StageState::Succeeded, true, true) => serde_json::json!(["fetch"]),
                        (StageState::Succeeded, false, false)
                        | (StageState::Failed, _, false)
                        | (StageState::Cancelled, _, false) => serde_json::json!(["delete"]),
                        (StageState::Succeeded, false, true)
                        | (StageState::Failed, _, true)
                        | (StageState::Cancelled, _, true) => serde_json::json!([]),
                    };
                    assert_eq!(
                        tokens(stage_actions(state, has_artifact, cited, true)),
                        expected,
                        "{state:?} artifact={has_artifact} cited={cited}"
                    );
                    if state.is_cancellable() {
                        assert!(
                            !tokens(stage_actions(state, has_artifact, cited, false))
                                .as_array()
                                .expect("actions")
                                .iter()
                                .any(|action| action == "cancel")
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_improvement_state_publishes_its_actions() {
        for state in [
            ImprovementRunState::Created,
            ImprovementRunState::Submitted,
            ImprovementRunState::Decided,
        ] {
            for archived in [false, true] {
                let expected = match (state, archived) {
                    (ImprovementRunState::Created, false) => {
                        serde_json::json!(["submit", "compare", "archive"])
                    }
                    (ImprovementRunState::Created, true) => {
                        serde_json::json!(["submit", "compare", "erase"])
                    }
                    (ImprovementRunState::Submitted, false) => {
                        serde_json::json!(["decide", "compare", "archive"])
                    }
                    (ImprovementRunState::Submitted, true) => {
                        serde_json::json!(["decide", "compare", "erase"])
                    }
                    (ImprovementRunState::Decided, false) => {
                        serde_json::json!(["compare", "archive"])
                    }
                    (ImprovementRunState::Decided, true) => serde_json::json!(["compare"]),
                };
                assert_eq!(
                    tokens(improvement_summary_actions(state, archived)),
                    expected,
                    "{state:?} archived={archived}"
                );
            }
            let expected = match state {
                ImprovementRunState::Created => serde_json::json!(["submit", "compare"]),
                ImprovementRunState::Submitted => serde_json::json!(["decide", "compare"]),
                ImprovementRunState::Decided => serde_json::json!(["compare"]),
            };
            assert_eq!(
                tokens(improvement_detail_actions(state)),
                expected,
                "{state:?}"
            );
        }
    }
}
