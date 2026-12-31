use super::*;
use crate::intent::RiskPolicy;
use crate::strategy::event::StateField;
use crate::strategy::event_input::{EventTimeframeView, EventView, TypedMeasurement};
use crate::strategy::registry::claim as meta;
use quantrule_model::timeframe::ModelStates;

fn states() -> ModelStates {
    ModelStates {
        ema_stack: Some(1),
        rsi_zone: Some(0),
        macd_state: Some(1),
        macd_histogram_state: Some(1),
        adx_regime: Some(1),
        adx_slope: Some(1),
        di_state: Some(1),
        rvol_regime: Some(1),
        vol_regime: Some(1),
        structure_state: Some(1),
    }
}

fn direction_condition() -> ClaimCondition {
    ClaimCondition::Event(TypedEventCondition {
        claim_id: "CLM-0132",
        timeframe_secs: 3600,
        event_type: 3,
        subtype: 2,
        source: 1,
        event_code: 9,
        direction: 1,
        contrarian: false,
    })
}

fn measurement_condition(claim_id: &'static str, threshold: f64) -> ClaimCondition {
    ClaimCondition::Measurement(MeasurementCondition {
        claim_id,
        timeframe_secs: 3600,
        operator: Comparison::Gte,
        threshold,
    })
}

fn measurement(value: Option<f64>, availability: usize) -> TypedMeasurement {
    let claim = meta("CLM-0038").expect("CLM-0038");
    TypedMeasurement {
        claim_id: claim.claim_id,
        subject: claim.subject,
        source_column: claim.source_column.expect("source column"),
        units: claim.units,
        timeframes: claim.timeframes,
        horizon_bars: claim.horizon_bars,
        model_version: claim.model_version,
        source_version: claim.source_version,
        definition_sha256: claim.definition_sha256,
        timeframe_secs: 3600,
        value,
        availability_bar_index: availability,
    }
}

fn event_view() -> EventView {
    EventView {
        event_code: 9,
        event_type: 3,
        subtype: 2,
        source: 1,
        direction: 1,
        occurred_bar_index: 0,
        available_bar_index: 0,
        reference_code: None,
        primary_value: None,
        reference_value: None,
    }
}

fn input(events: Vec<EventView>, value: Option<f64>, availability: usize) -> EventStrategyInput {
    EventStrategyInput {
        execution_timeframe_secs: 3600,
        execution_bar_index: 1,
        execution_open_time: 3600,
        execution_contiguous: true,
        timeframes: vec![EventTimeframeView {
            timeframe_secs: 3600,
            bar_index: 1,
            open_time: 3600,
            states: states(),
            progression_stage: None,
            progression_leg_direction: None,
            events,
            measurements: vec![measurement(value, availability)],
        }],
    }
}

static TEST_DIRECTION: ClaimMeta = ClaimMeta {
    claim_id: "CLM-0132",
    subject: "signal.ema_pair_cross",
    kind: "event",
    claim_type: "direction",
    eligible: true,
    trust_grade: Some("B"),
    acceptance_status: "accepted",
    predictive_status: "pass",
    source_column: None,
    units: None,
    timeframes: &[],
    horizon_bars: Some(20),
    model_version: "model:price-core@2026-12-25",
    source_version: "docs/registry/indicators.json@2026-12-25.1",
    definition_sha256: "test",
    owner_model: "trend",
};

static TEST_DIRECTION_ALT: ClaimMeta = ClaimMeta {
    claim_id: "CLM-0133",
    subject: "signal.ema_pair_cross",
    kind: "event",
    claim_type: "direction",
    eligible: true,
    trust_grade: Some("B"),
    acceptance_status: "accepted",
    predictive_status: "pass",
    source_column: None,
    units: None,
    timeframes: &[],
    horizon_bars: Some(20),
    model_version: "model:price-core@2026-12-25",
    source_version: "docs/registry/indicators.json@2026-12-25.1",
    definition_sha256: "test",
    owner_model: "trend",
};

fn test_lookup(claim_id: &str) -> Option<&'static ClaimMeta> {
    if claim_id == "CLM-0132" {
        Some(&TEST_DIRECTION)
    } else if claim_id == "CLM-0133" {
        Some(&TEST_DIRECTION_ALT)
    } else {
        meta(claim_id)
    }
}

#[test]
fn the_diagnostic_balance_price_claim_is_not_strategy_eligible() {
    let claim = meta("CLM-0449").expect("CLM-0449");
    assert_eq!(claim.subject, "balance_price");
    assert_eq!(claim.claim_type, "diagnostic");
    assert_eq!(claim.owner_model, "volume");
    assert!(!claim.eligible);
    assert!(matches!(
        validate_claim_eligibility(claim),
        Err(crate::strategy::config::StrategyConfigError::ClaimIneligible)
    ));
}

#[test]
fn the_diagnostic_balance_price_test_event_is_not_strategy_eligible() {
    let claim = meta("CLM-0450").expect("CLM-0450");
    assert_eq!(claim.subject, "level.balance_price_test");
    assert_eq!(claim.kind, "event");
    assert_eq!(claim.claim_type, "diagnostic");
    assert_eq!(claim.owner_model, "volume");
    assert!(!claim.eligible);
    assert!(matches!(
        validate_claim_eligibility(claim),
        Err(crate::strategy::config::StrategyConfigError::ClaimIneligible)
    ));
    let event = crate::strategy::registry::lookup_code(179).expect("event 179");
    assert_eq!(event.role, crate::strategy::registry::EventRole::Diagnostic);
    assert!(!crate::strategy::registry::is_strategy_role(event.role));
}

fn config() -> ClaimCompositeConfig {
    ClaimCompositeConfig::new_with_lookup(
        1,
        0,
        &[
            direction_condition(),
            measurement_condition("CLM-0038", 1.5),
        ],
        &[],
        &test_lookup,
    )
    .expect("typed config")
}

#[test]
fn a_direction_claim_and_measurement_filter_enter_when_both_match() {
    let strategy = ClaimCompositeStrategy::new(config(), RiskPolicy::default(), true);
    let decision = strategy.decide(
        &input(vec![event_view()], Some(1.6), 1),
        StrategyPosition::flat(),
    );
    assert!(matches!(decision, Decision::Enter(_)), "{decision:?}");
}

#[test]
fn a_measurement_below_the_threshold_holds() {
    let strategy = ClaimCompositeStrategy::new(config(), RiskPolicy::default(), true);
    let decision = strategy.decide(
        &input(vec![event_view()], Some(1.4), 1),
        StrategyPosition::flat(),
    );
    assert_eq!(decision, Decision::Hold);
}

#[test]
fn an_unavailable_measurement_holds() {
    let strategy = ClaimCompositeStrategy::new(config(), RiskPolicy::default(), true);
    let decision = strategy.decide(
        &input(vec![event_view()], None, 1),
        StrategyPosition::flat(),
    );
    assert_eq!(decision, Decision::Hold);
}

#[test]
fn a_measurement_available_after_the_decision_bar_holds() {
    let strategy = ClaimCompositeStrategy::new(config(), RiskPolicy::default(), true);
    let decision = strategy.decide(
        &input(vec![event_view()], Some(2.0), 2),
        StrategyPosition::flat(),
    );
    assert_eq!(decision, Decision::Hold);
}

#[test]
fn a_measurement_with_mismatched_metadata_holds() {
    let strategy = ClaimCompositeStrategy::new(config(), RiskPolicy::default(), true);
    let mut snapshot = input(vec![event_view()], Some(2.0), 1);
    snapshot.timeframes[0].measurements[0].units = Some("percent");
    let decision = strategy.decide(&snapshot, StrategyPosition::flat());
    assert_eq!(decision, Decision::Hold);
}

#[test]
fn a_magnitude_claim_cannot_select_a_side() {
    let error = ClaimCompositeConfig::new(
        1,
        0,
        &[ClaimCondition::Event(TypedEventCondition {
            claim_id: "CLM-0172",
            timeframe_secs: 3600,
            event_type: 3,
            subtype: 11,
            source: 6,
            event_code: 43,
            direction: 1,
            contrarian: false,
        })],
        &[],
    )
    .expect_err("magnitude cannot select side");
    assert_eq!(
        error,
        crate::strategy::StrategyConfigError::NonDirectionSideSelector
    );
}

#[test]
fn a_measurement_only_entry_is_rejected() {
    let error = ClaimCompositeConfig::new(1, 0, &[measurement_condition("CLM-0038", 1.5)], &[])
        .expect_err("measurement cannot select side");
    assert_eq!(
        error,
        crate::strategy::StrategyConfigError::NonDirectionSideSelector
    );
}

#[test]
fn a_duplicate_claim_identity_is_rejected() {
    let error = ClaimCompositeConfig::new_with_lookup(
        1,
        0,
        &[
            direction_condition(),
            measurement_condition("CLM-0038", 1.5),
            measurement_condition("CLM-0038", 2.0),
        ],
        &[],
        &test_lookup,
    )
    .expect_err("duplicate claim");
    assert_eq!(error, crate::strategy::StrategyConfigError::DuplicateClaim);
}

#[test]
fn an_inconsistent_lookup_returns_an_error_instead_of_panicking() {
    use std::cell::Cell;

    let calls = Cell::new(0_u8);
    let lookup = |claim_id: &str| -> Option<&'static ClaimMeta> {
        if claim_id != "CLM-0132" {
            return meta(claim_id);
        }
        let next = calls.get() + 1;
        calls.set(next);
        (next == 1).then_some(&TEST_DIRECTION)
    };
    let error = ClaimCompositeConfig::new_with_lookup(1, 0, &[direction_condition()], &[], &lookup)
        .expect_err("the second lookup is unregistered");
    assert_eq!(
        error,
        crate::strategy::StrategyConfigError::ClaimUnregistered
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn a_grade_c_or_d_claim_is_not_eligible() {
    let base = *meta("CLM-0132").expect("CLM-0132");
    let c = ClaimMeta {
        trust_grade: Some("C"),
        ..base
    };
    assert_eq!(
        validate_claim_eligibility(&c),
        Err(crate::strategy::StrategyConfigError::ClaimDiagnosticOnly)
    );
    let d = ClaimMeta {
        trust_grade: Some("D"),
        ..base
    };
    assert_eq!(
        validate_claim_eligibility(&d),
        Err(crate::strategy::StrategyConfigError::ClaimGradeD)
    );
    let pending = ClaimMeta {
        eligible: false,
        acceptance_status: "not_accepted",
        predictive_status: "pending",
        ..base
    };
    assert_eq!(
        validate_claim_eligibility(&pending),
        Err(crate::strategy::StrategyConfigError::ClaimIneligible)
    );
}

#[test]
fn a_state_condition_is_a_filter_only() {
    let condition = ClaimCondition::State {
        timeframe_secs: 3600,
        field: StateField::RvolRegime,
        value: 1,
    };
    assert!(condition.claim_id().is_none());
    assert!(
        condition
            .matched_event_directions(&input(vec![], Some(2.0), 1))
            .is_empty()
    );
}

fn context_measurement_condition() -> ClaimCondition {
    ClaimCondition::Measurement(MeasurementCondition {
        claim_id: "CLM-0038",
        timeframe_secs: 300,
        operator: Comparison::Gte,
        threshold: 1.5,
    })
}

fn context_measurement(value: Option<f64>, availability: usize) -> TypedMeasurement {
    let mut measurement = measurement(value, availability);
    measurement.timeframe_secs = 300;
    measurement
}

fn context_input(value: Option<f64>, availability: usize) -> EventStrategyInput {
    EventStrategyInput {
        execution_timeframe_secs: 3600,
        execution_bar_index: 1,
        execution_open_time: 3600,
        execution_contiguous: true,
        timeframes: vec![
            EventTimeframeView {
                timeframe_secs: 3600,
                bar_index: 1,
                open_time: 3600,
                states: states(),
                progression_stage: None,
                progression_leg_direction: None,
                events: vec![event_view()],
                measurements: Vec::new(),
            },
            EventTimeframeView {
                timeframe_secs: 300,
                bar_index: 12,
                open_time: 3600,
                states: states(),
                progression_stage: None,
                progression_leg_direction: None,
                events: Vec::new(),
                measurements: vec![context_measurement(value, availability)],
            },
        ],
    }
}

#[test]
fn a_faster_context_measurement_matches_at_the_same_instant() {
    assert!(
        context_measurement_condition().matches(&context_input(Some(1.6), 12)),
        "a 5m measurement available at its own view bar must be usable by a 1h rule"
    );
}

#[test]
fn a_future_context_measurement_holds() {
    assert!(!context_measurement_condition().matches(&context_input(Some(1.6), 13)));
}

#[test]
fn later_bars_do_not_change_an_earlier_decision() {
    let strategy = ClaimCompositeStrategy::new(config(), RiskPolicy::default(), true);
    let earlier = input(vec![event_view()], Some(1.6), 1);
    let mut with_later_event = earlier.clone();
    with_later_event.timeframes[0].events.push(EventView {
        event_code: 9,
        event_type: 3,
        subtype: 2,
        source: 1,
        direction: -1,
        occurred_bar_index: 5,
        available_bar_index: 5,
        reference_code: None,
        primary_value: None,
        reference_value: None,
    });
    assert_eq!(
        strategy.decide(&earlier, StrategyPosition::flat()),
        strategy.decide(&with_later_event, StrategyPosition::flat())
    );
}

fn direction_condition_for(
    claim_id: &'static str,
    direction: i8,
    contrarian: bool,
) -> ClaimCondition {
    ClaimCondition::Event(TypedEventCondition {
        claim_id,
        timeframe_secs: 3600,
        event_type: 3,
        subtype: 2,
        source: 1,
        event_code: 9,
        direction,
        contrarian,
    })
}

#[test]
fn an_agreeing_contrarian_pair_enters_the_effective_side() {
    let config = ClaimCompositeConfig::new_with_lookup(
        1,
        0,
        &[
            direction_condition_for("CLM-0132", -1, true),
            direction_condition_for("CLM-0133", 1, false),
        ],
        &[],
        &test_lookup,
    )
    .expect("both contrarian claims select the long side");
    let strategy = ClaimCompositeStrategy::new(config, RiskPolicy::default(), true);
    let mut opposite = event_view();
    opposite.direction = -1;
    let decision = strategy.decide(
        &input(vec![opposite, event_view()], None, 1),
        StrategyPosition::flat(),
    );
    let Decision::Enter(entry) = decision else {
        panic!("the agreeing contrarian entry must fire");
    };
    assert_eq!(entry.side(), Side::Long);
}

#[test]
fn a_conflicting_contrarian_pair_is_rejected() {
    let error = ClaimCompositeConfig::new_with_lookup(
        1,
        0,
        &[
            direction_condition_for("CLM-0132", 1, true),
            direction_condition_for("CLM-0133", 1, false),
        ],
        &[],
        &test_lookup,
    )
    .expect_err("opposite effective sides conflict");
    assert_eq!(
        error,
        crate::strategy::StrategyConfigError::EventDirectionConflict
    );
}
