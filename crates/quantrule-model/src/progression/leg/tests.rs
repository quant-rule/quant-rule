use super::target::{ATR_FALLBACK_BASIS, Target};
use super::{Leg, Lifecycle, stage_for};
use crate::input::ProgressionSettings;
use crate::kernel::UnavailableReason;
use crate::levels::ConfirmedLevelRegistry;
use crate::readings::{PivotCandidate, PivotKind, PivotScale, PivotSeries};

fn empty_registry() -> ConfirmedLevelRegistry {
    ConfirmedLevelRegistry::from_pivots(&PivotSeries::compute(&[]))
}

fn candidate(kind: PivotKind, price: f64, occurred_at: usize) -> PivotCandidate {
    PivotCandidate {
        scale: PivotScale::Minor,
        kind,
        price,
        occurred_at,
        available_at: occurred_at,
    }
}

fn forming_leg(direction: i8) -> Leg {
    let kind = if direction > 0 {
        PivotKind::Low
    } else {
        PivotKind::High
    };
    let registry = empty_registry();
    let mut index = super::target::LevelIndex::new(&registry);
    index.advance(4);
    Leg::new(1, candidate(kind, 100.0, 4), &index, None)
}

fn active_leg(origin: f64, target: f64, direction: i8, atr: Option<f64>) -> Leg {
    let mut leg = forming_leg(direction);
    leg.origin_price = origin;
    leg.target = Some(Target {
        price: target,
        basis_code: 1,
    });
    leg.target_stable = true;
    leg.atr_at_origin = atr;
    leg.confirm(6);
    leg
}

#[test]
fn a_custom_target_atr_changes_the_fallback_target() {
    let registry = empty_registry();
    let mut index = super::target::LevelIndex::new(&registry);
    index.advance(4);
    let settings = ProgressionSettings {
        target_atr: 3.0,
        ..ProgressionSettings::DEFAULT
    };
    let leg = Leg::new_with_settings(
        1,
        candidate(PivotKind::Low, 100.0, 4),
        &index,
        Some(10.0),
        settings,
    );
    assert_eq!(leg.target.map(|target| target.price), Some(130.0));
}

#[test]
fn lifecycle_codes_match_the_contract() {
    assert_eq!(Lifecycle::Forming.code(), 0);
    assert_eq!(Lifecycle::Active.code(), 1);
    assert_eq!(Lifecycle::Completed.code(), 2);
    assert_eq!(Lifecycle::Invalidated.code(), 3);
    assert_eq!(Lifecycle::Superseded.code(), 4);
    assert!(Lifecycle::Completed.is_terminal());
    assert!(Lifecycle::Invalidated.is_terminal());
    assert!(Lifecycle::Superseded.is_terminal());
    assert!(!Lifecycle::Forming.is_terminal());
    assert!(!Lifecycle::Active.is_terminal());
}

#[test]
fn a_candidate_creates_a_forming_leg_with_its_origin() {
    let leg = forming_leg(1);

    assert_eq!(leg.origin_price, 100.0);
    assert_eq!(leg.origin_occurred_at, 4);
    assert_eq!(leg.direction, 1);
    assert_eq!(leg.lifecycle, Lifecycle::Forming);
    assert!(!leg.origin_confirmed);
    assert_eq!(leg.origin_available_at, None);
    assert_eq!(leg.target, None);
    assert_eq!(leg.target_version, 0);
    assert_eq!(leg.stage, None);
}

#[test]
fn confirmation_promotes_a_forming_leg_and_records_the_bar() {
    let mut leg = forming_leg(1);
    leg.confirm(6);

    assert_eq!(leg.lifecycle, Lifecycle::Active);
    assert!(leg.origin_confirmed);
    assert_eq!(leg.origin_available_at, Some(6));
}

#[test]
fn confirmation_never_reopens_a_terminal_leg() {
    let mut leg = forming_leg(1);
    leg.terminate(Lifecycle::Completed);
    leg.confirm(6);

    assert_eq!(leg.lifecycle, Lifecycle::Completed);
    assert!(leg.origin_confirmed);
    assert_eq!(leg.origin_available_at, Some(6));
}

#[test]
fn an_opposing_confirmation_completes_the_prior_leg() {
    let mut prior = forming_leg(1);
    prior.confirm(5);
    let mut legs = [prior, forming_leg(-1)];
    super::super::transition_prior(&mut legs, 1);

    assert_eq!(legs[0].lifecycle, Lifecycle::Completed);
    assert_eq!(legs[1].lifecycle, Lifecycle::Forming);
}

#[test]
fn a_same_kind_confirmation_supersedes_the_prior_leg() {
    let mut prior = forming_leg(1);
    prior.confirm(5);
    let mut legs = [prior, forming_leg(1)];
    super::super::transition_prior(&mut legs, 1);

    assert_eq!(legs[0].lifecycle, Lifecycle::Superseded);
}

#[test]
fn a_terminal_prior_leg_is_not_transitioned_again() {
    let mut prior = forming_leg(1);
    prior.confirm(5);
    prior.terminate(Lifecycle::Completed);
    let mut legs = [prior, forming_leg(-1)];
    super::super::transition_prior(&mut legs, 1);

    assert_eq!(legs[0].lifecycle, Lifecycle::Completed);
}

#[test]
fn a_forming_prior_leg_is_not_transitioned() {
    let mut legs = [forming_leg(1), forming_leg(-1)];
    super::super::transition_prior(&mut legs, 1);

    assert_eq!(legs[0].lifecycle, Lifecycle::Forming);
}

#[test]
fn the_most_recent_active_leg_is_transitioned_past_discarded_candidates() {
    let mut active = forming_leg(1);
    active.confirm(5);
    let mut discarded = forming_leg(-1);
    discarded.terminate(Lifecycle::Invalidated);
    let mut legs = [active, discarded, forming_leg(-1)];
    super::super::transition_prior(&mut legs, 2);

    assert_eq!(legs[0].lifecycle, Lifecycle::Completed);
    assert_eq!(legs[1].lifecycle, Lifecycle::Invalidated);
    assert_eq!(legs[2].lifecycle, Lifecycle::Forming);
}

#[test]
fn progress_is_unclamped_in_both_directions() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));

    leg.update(Some(105.0), 7);
    assert_eq!(leg.progress, Some(0.5));
    assert_eq!(leg.displacement_price, Some(5.0));
    assert_eq!(leg.displacement_atr, Some(5.0));
    assert_eq!(leg.stage, Some(3));
    assert_eq!(leg.target_reached, Some(0));

    leg.update(Some(95.0), 8);
    assert_eq!(leg.progress, Some(-0.5));
    assert_eq!(leg.stage, Some(0));

    leg.update(Some(115.0), 9);
    assert_eq!(leg.progress, Some(1.5));
    assert_eq!(leg.stage, Some(4));
    assert_eq!(leg.target_reached, Some(1));
}

#[test]
fn a_degenerate_target_nulls_progress_with_reason_three() {
    let mut leg = active_leg(100.0, 100.1, 1, Some(1.0));
    leg.update(Some(100.0), 7);

    assert_eq!(leg.progress, None);
    assert_eq!(leg.target_reached, None);
    assert_eq!(
        leg.unavailable_reason(),
        Some(UnavailableReason::InvalidDenominator)
    );
    assert_eq!(leg.stage, None);
}

#[test]
fn a_missing_target_nulls_progress_with_reason_four() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.target = None;
    leg.update(Some(105.0), 7);

    assert_eq!(leg.progress, None);
    assert_eq!(leg.unavailable_reason(), Some(UnavailableReason::NoTarget));
    assert_eq!(leg.stage, None);
    assert_eq!(leg.displacement_price, Some(5.0));
}

#[test]
fn a_missing_close_nulls_progress_with_reason_one() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.update(None, 7);

    assert_eq!(leg.progress, None);
    assert_eq!(leg.stage, None);
    assert_eq!(
        leg.unavailable_reason(),
        Some(UnavailableReason::InsufficientBars)
    );
}

#[test]
fn a_terminal_leg_frozen_on_a_missing_close_keeps_reason_one() {
    // A terminal leg freezes on the bar it ends. When that bar has no
    // candle, the null progress is caused by the missing close, not by a
    // degenerate target, and later bars must not relabel it.
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.terminate(Lifecycle::Completed);
    leg.update(None, 7);
    leg.update(Some(105.0), 8);
    leg.update(Some(105.0), 9);

    assert_eq!(leg.stage, Some(5));
    assert_eq!(leg.progress, None);
    assert_eq!(
        leg.unavailable_reason(),
        Some(UnavailableReason::InsufficientBars)
    );
}

#[test]
fn an_unconfirmed_origin_publishes_progress_but_no_stage() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.lifecycle = Lifecycle::Forming;
    leg.origin_confirmed = false;
    leg.origin_available_at = None;
    leg.update(Some(105.0), 7);

    assert_eq!(leg.progress, Some(0.5));
    assert_eq!(leg.stage, None);
    assert_eq!(leg.unavailable_reason(), None);
}

#[test]
fn a_forming_leg_without_a_target_reports_reason_six() {
    let mut leg = forming_leg(1);
    leg.update(Some(105.0), 7);

    assert_eq!(leg.progress, None);
    assert_eq!(leg.stage, None);
    assert_eq!(
        leg.unavailable_reason(),
        Some(UnavailableReason::OriginUnconfirmed)
    );
}

#[test]
fn a_forming_leg_reports_reason_six_before_the_target_reason() {
    // The origin is unconfirmed, so the progression reports reason 6 even
    // when a target exists and degenerates. This is what makes reason 6
    // reachable on a leg created from a candidate, as §8.4 requires.
    let mut leg = active_leg(100.0, 100.0, 1, Some(1.0));
    leg.lifecycle = Lifecycle::Forming;
    leg.origin_confirmed = false;
    leg.origin_available_at = None;
    leg.update(Some(100.0), 7);

    assert_eq!(leg.progress, None);
    assert_eq!(
        leg.unavailable_reason(),
        Some(UnavailableReason::OriginUnconfirmed)
    );
}

#[test]
fn a_zero_atr_fallback_degenerates_and_can_be_invalidated() {
    // A strict pivot cannot occur on a fully flat prefix, so the zero-ATR
    // leg is built directly. The contract still defines what a zero
    // denominator means when the measurement is present.
    let registry = empty_registry();
    let mut index = super::target::LevelIndex::new(&registry);
    index.advance(4);
    let mut leg = Leg::new(1, candidate(PivotKind::Low, 100.0, 4), &index, Some(0.0));

    assert_eq!(
        leg.target,
        Some(Target {
            price: 100.0,
            basis_code: ATR_FALLBACK_BASIS,
        })
    );
    leg.confirm(6);
    leg.update(Some(100.5), 7);
    assert_eq!(leg.progress, None);
    assert_eq!(leg.displacement_atr, None);
    assert_eq!(
        leg.unavailable_reason(),
        Some(UnavailableReason::InvalidDenominator)
    );
    assert!(!leg.breach(100.0));
    assert!(leg.breach(99.9));
}

#[test]
fn a_confirmed_origin_forgets_the_forming_breach() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.lifecycle = Lifecycle::Forming;
    leg.origin_confirmed = false;
    leg.origin_available_at = None;
    leg.breached = true;

    leg.confirm(7);

    assert_eq!(leg.lifecycle, Lifecycle::Active);
    assert!(!leg.breached);
}

#[test]
fn an_unstable_target_suppresses_the_stage() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.revise(
        Target {
            price: 108.0,
            basis_code: 1,
        },
        7,
    );
    leg.update(Some(105.0), 7);

    assert_eq!(leg.progress, Some(0.625));
    assert_eq!(leg.stage, None);
}

#[test]
fn a_same_target_does_not_manufacture_a_revision() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.revise(
        Target {
            price: 110.0,
            basis_code: 1,
        },
        10,
    );

    assert_eq!(leg.target_version, 0);
    assert!(leg.target_stable);
    assert_eq!(leg.revision_bar, None);
}

#[test]
fn stability_returns_on_the_third_unchanged_closed_bar() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    let next = Target {
        price: 108.0,
        basis_code: 1,
    };
    leg.revise(next, 10);
    assert!(!leg.target_stable);
    assert_eq!(leg.target_version, 1);

    leg.update(Some(105.0), 10);
    assert!(!leg.target_stable);
    leg.update(Some(105.0), 11);
    assert!(!leg.target_stable);
    leg.update(Some(105.0), 12);
    assert!(!leg.target_stable);
    leg.update(Some(105.0), 13);
    assert!(leg.target_stable);
    assert_eq!(leg.stage, Some(3));
}

#[test]
fn a_second_revision_restarts_the_stability_clock() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.revise(
        Target {
            price: 108.0,
            basis_code: 1,
        },
        10,
    );
    leg.update(Some(105.0), 11);
    leg.update(Some(105.0), 12);
    assert!(!leg.target_stable);

    // A second revision at bar 12 must restart the three-bar count, so the
    // target does not stabilise at 13.
    leg.revise(
        Target {
            price: 107.0,
            basis_code: 1,
        },
        12,
    );
    assert_eq!(leg.target_version, 2);
    leg.update(Some(105.0), 13);
    leg.update(Some(105.0), 14);
    assert!(!leg.target_stable);
    leg.update(Some(105.0), 15);
    assert!(leg.target_stable);
}

#[test]
fn a_terminal_leg_regains_target_stability() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.revise(
        Target {
            price: 108.0,
            basis_code: 1,
        },
        7,
    );
    leg.terminate(Lifecycle::Completed);

    leg.update(Some(105.0), 7);
    assert_eq!(leg.stage, None);
    assert!(!leg.target_stable);

    leg.update(Some(200.0), 8);
    leg.update(Some(200.0), 9);
    assert!(!leg.target_stable);
    leg.update(Some(200.0), 10);
    assert!(leg.target_stable);

    // The measurements remain frozen even though the stability clock ran.
    assert_eq!(leg.progress, Some(0.625));
    assert_eq!(leg.displacement_price, Some(5.0));
    assert_eq!(leg.stage, Some(5));
}

#[test]
fn a_revision_changes_progress_without_a_price_move() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    let close = 105.0;
    leg.update(Some(close), 7);
    assert_eq!(leg.progress, Some(0.5));

    leg.revise(
        Target {
            price: 108.0,
            basis_code: 1,
        },
        8,
    );
    leg.update(Some(close), 8);

    assert_eq!(leg.target_version, 1);
    assert_eq!(leg.progress, Some(0.625));
    assert_eq!(leg.displacement_price, Some(5.0));
}

#[test]
fn a_revision_that_does_not_change_the_selection_does_not_increment() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.revise(
        Target {
            price: 110.0,
            basis_code: 1,
        },
        8,
    );

    assert_eq!(leg.target_version, 0);
    assert!(leg.target_stable);
}

#[test]
fn the_breach_threshold_is_strict() {
    let leg = active_leg(100.0, 110.0, 1, Some(5.0));

    assert!(!leg.breach(99.0));
    assert!(leg.breach(98.99));
    assert!(!leg.breach(100.0));
    assert!(leg.breach(98.0));

    let down = active_leg(100.0, 90.0, -1, Some(5.0));
    assert!(!down.breach(101.0));
    assert!(down.breach(101.01));
}

#[test]
fn a_leg_without_atr_is_never_invalidated_by_the_rule() {
    let leg = active_leg(100.0, 110.0, 1, None);
    assert!(!leg.breach(0.0));
}

#[test]
fn a_terminal_leg_freezes_its_measurements() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.update(Some(105.0), 7);
    leg.terminate(Lifecycle::Completed);
    leg.update(Some(105.0), 7);
    assert_eq!(leg.stage, Some(5));
    assert_eq!(leg.progress, Some(0.5));

    leg.update(Some(200.0), 8);
    assert_eq!(leg.progress, Some(0.5));
    assert_eq!(leg.displacement_price, Some(5.0));
    assert_eq!(leg.stage, Some(5));
}

#[test]
fn every_stage_boundary_has_its_contract_bucket() {
    assert_eq!(stage_for(-0.1), 0);
    assert_eq!(stage_for(-0.0), 1);
    assert_eq!(stage_for(0.0), 1);
    assert_eq!(stage_for(0.249), 1);
    assert_eq!(stage_for(0.25), 2);
    assert_eq!(stage_for(0.499), 2);
    assert_eq!(stage_for(0.5), 3);
    assert_eq!(stage_for(0.749), 3);
    assert_eq!(stage_for(0.75), 4);
    assert_eq!(stage_for(2.0), 4);
}

#[test]
fn a_missing_candle_clears_the_measurements_but_not_the_target() {
    let mut leg = active_leg(100.0, 110.0, 1, Some(1.0));
    leg.update(Some(105.0), 7);
    leg.update(None, 8);

    assert_eq!(leg.progress, None);
    assert_eq!(leg.displacement_price, None);
    assert_eq!(leg.displacement_atr, None);
    assert_eq!(leg.target_version, 0);
}
