//! Action availability for the simulation records.
//!
//! The service owns the research-loop status each route enforces, so the list a
//! record publishes is computed here from that same state. Both clients only
//! enable a control the server published; neither re-derives a predicate.
//!
//! A decision closes marking and the oracle, but the stored check stays
//! readable, so `check` is available in every state. The order is the matrix
//! order and is stable, so two records in the same state serialize the same
//! list.

use quantrule_api::{ActionId, SimulationStatus};

/// The actions a simulation summary or detail allows.
///
/// A draft run has no selected windows, so marking and the oracle are not
/// offered until selection; unmark is offered only when a human mark exists.
/// The check and decision routes accept a run without a selection, so those
/// remain available until a decision closes the run.
#[must_use]
pub(crate) fn simulation_actions(
    status: SimulationStatus,
    has_selection: bool,
    has_marks: bool,
) -> Vec<ActionId> {
    let mut actions = Vec::new();
    if status != SimulationStatus::Decided && has_selection {
        actions.push(ActionId::Mark);
        if has_marks {
            actions.push(ActionId::Unmark);
        }
        actions.push(ActionId::Oracle);
    }
    actions.push(ActionId::Check);
    if status != SimulationStatus::Decided {
        actions.push(ActionId::Decide);
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(actions: Vec<ActionId>) -> serde_json::Value {
        serde_json::to_value(actions).expect("encode")
    }

    #[test]
    fn every_simulation_state_publishes_its_actions() {
        assert_eq!(
            tokens(simulation_actions(SimulationStatus::Draft, false, false)),
            serde_json::json!(["check", "decide"])
        );
        assert_eq!(
            tokens(simulation_actions(SimulationStatus::Marking, true, false)),
            serde_json::json!(["mark", "oracle", "check", "decide"])
        );
        for status in [
            SimulationStatus::Marking,
            SimulationStatus::Reviewed,
            SimulationStatus::Checked,
        ] {
            assert_eq!(
                tokens(simulation_actions(status, true, true)),
                serde_json::json!(["mark", "unmark", "oracle", "check", "decide"]),
                "{status:?}"
            );
        }
        assert_eq!(
            tokens(simulation_actions(SimulationStatus::Decided, true, true)),
            serde_json::json!(["check"])
        );
    }
}
