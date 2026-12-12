//! Action availability for the pack and dataset records.
//!
//! The data service owns the lifecycle state each route enforces, so the list a
//! record publishes is computed here from that same state. Both clients only
//! enable a control the server published; neither re-derives a predicate.
//!
//! The order is the matrix order and is stable, so two records in the same
//! state serialize the same list.

use quantrule_api::{ActionId, PackState};

/// The actions a pack record allows.
///
/// `fetch` reads the stored canonical bytes and stays available in every state,
/// including a retired pack that existing runs still cite.
#[must_use]
pub(crate) fn pack_actions(state: PackState) -> Vec<ActionId> {
    let mut actions = Vec::new();
    match state {
        PackState::Draft => actions.push(ActionId::Validate),
        PackState::Validated => actions.push(ActionId::Freeze),
        PackState::Frozen => actions.push(ActionId::Retire),
        PackState::Retired => {}
    }
    actions.push(ActionId::Fetch);
    actions
}

/// The actions a dataset record allows.
///
/// A dataset is erased only after it is archived and every consumer reference
/// is released; the erase route enforces both, so the published list does not
/// offer an action that would be refused.
#[must_use]
pub(crate) fn dataset_actions(archived: bool, referenced: bool) -> Vec<ActionId> {
    if !archived {
        vec![ActionId::Archive]
    } else if referenced {
        Vec::new()
    } else {
        vec![ActionId::Erase]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(actions: Vec<ActionId>) -> serde_json::Value {
        serde_json::to_value(actions).expect("encode")
    }

    #[test]
    fn every_pack_state_publishes_its_actions() {
        for (state, expected) in [
            (PackState::Draft, serde_json::json!(["validate", "fetch"])),
            (PackState::Validated, serde_json::json!(["freeze", "fetch"])),
            (PackState::Frozen, serde_json::json!(["retire", "fetch"])),
            (PackState::Retired, serde_json::json!(["fetch"])),
        ] {
            assert_eq!(tokens(pack_actions(state)), expected, "{state}");
        }
    }

    #[test]
    fn a_dataset_publishes_archive_then_erase() {
        assert_eq!(
            tokens(dataset_actions(false, false)),
            serde_json::json!(["archive"])
        );
        assert_eq!(
            tokens(dataset_actions(true, false)),
            serde_json::json!(["erase"])
        );
        assert_eq!(
            tokens(dataset_actions(true, true)),
            serde_json::json!([]),
            "a referenced dataset must not offer erase"
        );
    }
}
