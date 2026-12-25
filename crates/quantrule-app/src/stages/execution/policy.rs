//! The portfolio policy shared by the coupled fold and the diagnostic stage.
//!
//! Exposure, per-trade risk, minimum holding, and the entry-cost reserve are
//! pure arithmetic over the current equity, cash, and decision. Keeping one
//! implementation means `backtest run` and `stage run portfolio` cannot publish
//! different fills for the same configuration.

use quantrule_backtest::execution::RiskBudget;
use quantrule_backtest::intent::{StopSpec, StrategyPosition};
use quantrule_backtest::portfolio::SizingRejection;
use quantrule_backtest::quantity::{floored_steps, normalize_quantity};
use quantrule_backtest::strategy::{Decision, Exit};

/// A sized entry with the typed reason that produced no quantity.
pub(crate) struct EntryQuantity {
    pub(crate) quantity: Option<f64>,
    pub(crate) rejection: Option<&'static str>,
}

/// The fill-resolved budget passed to execution when the cap is active.
///
/// The engine caps the quantity after the entry fill and bracket are known.
/// When `per_trade_risk` is `1.0` the cap is disabled and the normal gap-fill
/// rule is used.
#[must_use]
pub(crate) fn risk_budget(
    equity: f64,
    per_trade_risk: f64,
    commission_rate: f64,
    fee_rate: f64,
    slippage_rate: f64,
) -> Option<RiskBudget> {
    if per_trade_risk >= 1.0 {
        return None;
    }
    Some(RiskBudget {
        max_loss: equity * per_trade_risk,
        commission: 2.0 * commission_rate * equity,
        fee_rate,
        slippage_rate,
    })
}

/// The inputs to one per-trade risk cap.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RiskSizing {
    pub(crate) equity: f64,
    pub(crate) close: f64,
    pub(crate) atr: Option<f64>,
    pub(crate) stop: StopSpec,
    pub(crate) per_trade_risk: f64,
    pub(crate) slippage_rate: f64,
    pub(crate) fee_rate: f64,
    pub(crate) commission_rate: f64,
    pub(crate) step: f64,
}

/// Caps an entry notional at the portfolio's maximum exposure.
///
/// A non-finite or out-of-range exposure leaves that cap untouched; the
/// configuration validator rejects such a value before the fold starts.
pub(crate) fn entry_notional_cap(sizing_cap: f64, equity: f64, max_exposure: f64) -> f64 {
    if !equity.is_finite() || equity < 0.0 || !max_exposure.is_finite() || max_exposure <= 0.0 {
        return sizing_cap;
    }
    sizing_cap.min(equity * max_exposure)
}

/// Reserves the entry's commission and execution fee from the cash budget.
///
/// A cash account cannot spend its whole balance on notional and then pay the
/// costs from the same balance. The commission is charged on the pre-operation
/// equity, so it is withheld first; the execution fee is charged on the
/// executed notional, so the remaining budget is divided by `1 + fee_rate`.
/// The execution engine then caps the fill notional at this value, which keeps
/// cash non-negative even when the next open gaps above the decision close.
pub(crate) fn reserve_entry_costs(
    requested: f64,
    cash: f64,
    commission_rate: f64,
    fee_rate: f64,
) -> f64 {
    if !requested.is_finite()
        || !cash.is_finite()
        || !commission_rate.is_finite()
        || commission_rate < 0.0
        || !fee_rate.is_finite()
        || fee_rate < 0.0
    {
        return requested;
    }
    if cash <= 0.0 {
        return 0.0;
    }
    let commission = commission_rate * cash;
    let budget = cash - commission;
    if budget <= 0.0 {
        return 0.0;
    }
    requested.min(budget / (1.0 + fee_rate))
}

/// Caps an entry quantity at the portfolio's per-trade risk budget.
///
/// The stop distance is the initial risk per unit. A wider stop therefore
/// produces a smaller quantity; a missing or invalid stop distance returns
/// `None`, so the engine rejects the entry rather than inventing a risk cap. A
/// cap below one step also returns `None` instead of silently rounding up.
/// Execution still owns the fill and the notional caps.
pub(crate) fn cap_entry_quantity(
    quantity: Result<f64, SizingRejection>,
    sizing: RiskSizing,
) -> EntryQuantity {
    let RiskSizing {
        equity,
        close,
        atr,
        stop,
        per_trade_risk,
        slippage_rate,
        fee_rate,
        commission_rate,
        step,
    } = sizing;
    let quantity = match quantity {
        Ok(quantity) => quantity,
        Err(rejection) => {
            return EntryQuantity {
                quantity: None,
                rejection: Some(rejection.code()),
            };
        }
    };
    if per_trade_risk >= 1.0 {
        return EntryQuantity {
            quantity: Some(quantity),
            rejection: None,
        };
    }
    let distance = match stop {
        StopSpec::AtrMultiple { multiple } => atr.map(|atr| multiple * atr),
        // The next-open entry gap is unknown before the fill, so an absolute
        // price stop cannot be bounded against the risk budget. Refuse it
        // instead of claiming a cap the execution model cannot guarantee.
        StopSpec::Price { .. } => {
            return EntryQuantity {
                quantity: None,
                rejection: Some("unbounded_price_stop"),
            };
        }
    };
    let Some(distance) = distance.filter(|distance| distance.is_finite() && *distance > 0.0) else {
        return EntryQuantity {
            quantity: None,
            rejection: None,
        };
    };
    if !equity.is_finite()
        || equity <= 0.0
        || !close.is_finite()
        || close <= 0.0
        || !slippage_rate.is_finite()
        || slippage_rate < 0.0
        || !fee_rate.is_finite()
        || fee_rate < 0.0
        || !commission_rate.is_finite()
        || commission_rate < 0.0
        || !step.is_finite()
        || step <= 0.0
    {
        return EntryQuantity {
            quantity: None,
            rejection: None,
        };
    }
    // The ATR stop is resolved against the entry fill, so its distance is
    // fixed. Entry and exit slippage, the execution fee on both fills, and the
    // two operation commissions are the remaining worst-case loss.
    let slippage = close * slippage_rate;
    let per_unit_loss = distance + slippage + 2.0 * fee_rate * (close + distance + slippage);
    let commission = 2.0 * commission_rate * equity;
    let risk_budget = equity * per_trade_risk - commission;
    if !per_unit_loss.is_finite() || per_unit_loss <= 0.0 || risk_budget <= 0.0 {
        return EntryQuantity {
            quantity: None,
            rejection: Some("risk_budget_exhausted"),
        };
    }
    let risk_quantity = risk_budget / per_unit_loss;
    let capped = normalize_quantity(floored_steps(risk_quantity, step) * step, step);
    if !capped.is_finite() || capped <= 0.0 {
        return EntryQuantity {
            quantity: None,
            rejection: None,
        };
    }
    EntryQuantity {
        quantity: Some(quantity.min(capped)),
        rejection: None,
    }
}

/// Whether a strategy exit may execute at this bar.
///
/// A protective stop or target is execution-owned and is never delayed. The
/// runner latches a strategy exit that arrives early and emits it here once the
/// minimum has elapsed; it does not discard the exit.
pub(crate) fn minimum_holding_elapsed(bars_held: u64, minimum: u32) -> bool {
    bars_held >= u64::from(minimum)
}

/// What the minimum-holding gate says about one bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExitGate<T> {
    /// Use the strategy's observed decision.
    Observed,
    /// Emit this latched exit.
    Exit(T),
    /// Hold; a latched exit is still waiting.
    Hold,
}

/// Apply the minimum-holding delay to one strategy exit.
///
/// The first early exit is retained until the position is eligible. A flat
/// position clears the latch, so a protective stop or target ends the pending
/// exit with the trade. The first exit wins; a later one does not replace it.
pub(crate) fn gate_exit<T: Copy>(
    pending: &mut Option<T>,
    observed_exit: Option<T>,
    position_open: bool,
    bars_held: u64,
    minimum: u32,
) -> ExitGate<T> {
    if !position_open {
        *pending = None;
        return ExitGate::Observed;
    }
    if let Some(exit) = pending.take() {
        if minimum_holding_elapsed(bars_held, minimum) {
            return ExitGate::Exit(exit);
        }
        *pending = Some(exit);
        return ExitGate::Hold;
    }
    if let Some(exit) = observed_exit
        && !minimum_holding_elapsed(bars_held, minimum)
    {
        *pending = Some(exit);
        return ExitGate::Hold;
    }
    ExitGate::Observed
}

/// Apply the minimum-holding gate to a coupled strategy decision.
pub(crate) fn gate_decision(
    pending: &mut Option<Exit>,
    observed: Decision,
    position: StrategyPosition,
    minimum: u32,
) -> Decision {
    let observed_exit = match observed {
        Decision::Exit(exit) => Some(exit),
        _ => None,
    };
    match gate_exit(
        pending,
        observed_exit,
        position.is_open(),
        position.bars_held,
        minimum,
    ) {
        ExitGate::Observed => observed,
        ExitGate::Exit(exit) => Decision::Exit(exit),
        ExitGate::Hold => Decision::Hold,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn risk() -> RiskSizing {
        RiskSizing {
            equity: 10_000.0,
            close: 100.0,
            atr: Some(10.0),
            stop: StopSpec::AtrMultiple { multiple: 2.0 },
            per_trade_risk: 0.01,
            slippage_rate: 0.0,
            fee_rate: 0.0,
            commission_rate: 0.0,
            step: 0.0001,
        }
    }

    #[test]
    fn an_active_risk_cap_reserves_two_commissions_for_the_fill_budget() {
        let budget = risk_budget(10_000.0, 0.01, 0.001, 0.0005, 0.001).expect("the cap is active");
        assert_eq!(budget.max_loss, 100.0);
        assert_eq!(budget.commission, 20.0);
    }

    #[test]
    fn a_disabled_risk_cap_has_no_fill_budget() {
        assert!(risk_budget(10_000.0, 1.0, 0.001, 0.0005, 0.001).is_none());
    }

    #[test]
    fn exposure_caps_the_entry_notional() {
        assert_eq!(entry_notional_cap(10_000.0, 10_000.0, 0.5), 5_000.0);
        assert_eq!(entry_notional_cap(5_000.0, 10_000.0, 1.0), 5_000.0);
    }

    #[test]
    fn a_wide_stop_reduces_the_risk_quantity() {
        let cap = cap_entry_quantity(Ok(10.0), risk());
        assert_eq!(cap.quantity, Some(5.0));
        assert_eq!(cap.rejection, None);
    }

    #[test]
    fn exact_decimal_step_boundary_matches_the_risk_budget() {
        let cap = cap_entry_quantity(
            Ok(100.0),
            RiskSizing {
                equity: 10_000.0,
                close: 100.0,
                atr: Some(10.0),
                stop: StopSpec::AtrMultiple { multiple: 2.0 },
                per_trade_risk: 0.000_6,
                slippage_rate: 0.0,
                fee_rate: 0.0,
                commission_rate: 0.0,
                step: 0.1,
            },
        );
        let budget = risk_budget(10_000.0, 0.000_6, 0.0, 0.0, 0.0).expect("the cap is active");
        let expected = budget.quantity(100.0, 80.0, Some(0.1));
        assert_eq!(cap.quantity, expected);
        assert!(
            (cap.quantity.expect("sized") - 0.3).abs() < 1e-12,
            "the boundary was under-sized: {:?}",
            cap.quantity
        );
    }

    #[test]
    fn minimum_holding_elapsed_is_inclusive() {
        assert!(!minimum_holding_elapsed(1, 3));
        assert!(minimum_holding_elapsed(3, 3));
        assert!(minimum_holding_elapsed(0, 0));
    }

    #[test]
    fn an_early_exit_is_latched_until_eligible() {
        let mut pending = None;
        assert_eq!(
            gate_exit(&mut pending, Some(7_u8), true, 1, 3),
            ExitGate::Hold
        );
        assert_eq!(pending, Some(7));
        assert_eq!(
            gate_exit(&mut pending, Some(9_u8), true, 2, 3),
            ExitGate::Hold
        );
        assert_eq!(pending, Some(7), "a later exit replaced the first");
        assert_eq!(gate_exit(&mut pending, None, true, 3, 3), ExitGate::Exit(7));
        assert_eq!(pending, None);
    }

    #[test]
    fn the_coupled_gate_latches_and_then_executes_the_exit() {
        let exit = Exit {
            side: quantrule_backtest::side::Side::Long,
            bar: quantrule_backtest::strategy::StrategyInput::new(60, 1, 1_700_000_060),
            reason: quantrule_backtest::strategy::ExitReason::EventCondition,
        };
        let mut position = StrategyPosition::opened(quantrule_backtest::side::Side::Long, 1);
        position.bars_held = 1;
        let mut pending = None;
        assert_eq!(
            gate_decision(&mut pending, Decision::Exit(exit), position, 3),
            Decision::Hold
        );
        assert_eq!(pending, Some(exit));
        position.bars_held = 3;
        assert_eq!(
            gate_decision(&mut pending, Decision::Hold, position, 3),
            Decision::Exit(exit)
        );
        assert_eq!(pending, None);
    }

    #[test]
    fn a_flat_position_clears_the_latch() {
        let mut pending = Some(7_u8);
        assert_eq!(
            gate_exit(&mut pending, None, false, 1, 3),
            ExitGate::Observed
        );
        assert_eq!(pending, None);
    }

    #[test]
    fn a_price_stop_is_rejected_when_the_risk_cap_is_on() {
        let cap = cap_entry_quantity(
            Ok(10.0),
            RiskSizing {
                atr: Some(1.0),
                stop: StopSpec::Price { price: 95.0 },
                ..risk()
            },
        );
        assert_eq!(cap.quantity, None);
        assert_eq!(cap.rejection, Some("unbounded_price_stop"));
    }

    #[test]
    fn a_disabled_risk_cap_keeps_a_price_stop() {
        let cap = cap_entry_quantity(
            Ok(10.0),
            RiskSizing {
                atr: Some(1.0),
                stop: StopSpec::Price { price: 95.0 },
                per_trade_risk: 1.0,
                ..risk()
            },
        );
        assert_eq!(cap.quantity, Some(10.0));
    }

    #[test]
    fn slippage_fees_and_commission_reduce_the_risk_quantity() {
        let cap = cap_entry_quantity(
            Ok(100.0),
            RiskSizing {
                atr: Some(1.0),
                slippage_rate: 0.01,
                fee_rate: 0.001,
                commission_rate: 0.001,
                ..risk()
            },
        );
        let quantity = cap.quantity.expect("a bounded ATR stop is sized");
        assert!(
            quantity < 25.0,
            "the cost-aware cap was ignored: {quantity}"
        );
        assert!(quantity > 20.0, "the cap was too small: {quantity}");
    }

    #[test]
    fn the_cost_aware_quantity_stays_inside_the_risk_budget() {
        let sizing = RiskSizing {
            atr: Some(10.0),
            slippage_rate: 0.01,
            fee_rate: 0.001,
            commission_rate: 0.001,
            ..risk()
        };
        let cap = cap_entry_quantity(Ok(100.0), sizing);
        let quantity = cap.quantity.expect("a bounded ATR stop is sized");
        let distance = 20.0;
        let slippage = 100.0 * 0.01;
        let per_unit = distance + slippage + 2.0 * 0.001 * (100.0 + distance + slippage);
        let loss = per_unit * quantity + 2.0 * 0.001 * 10_000.0;
        assert!(
            loss <= 10_000.0 * 0.01 + 1e-9,
            "the sized loss {loss} exceeded the risk budget"
        );
    }

    #[test]
    fn a_commission_larger_than_the_risk_budget_rejects_the_entry() {
        let cap = cap_entry_quantity(
            Ok(10.0),
            RiskSizing {
                atr: Some(1.0),
                commission_rate: 0.1,
                ..risk()
            },
        );
        assert_eq!(cap.quantity, None);
        assert_eq!(cap.rejection, Some("risk_budget_exhausted"));
    }

    #[test]
    fn a_missing_stop_distance_rejects_the_entry() {
        let cap = cap_entry_quantity(
            Ok(10.0),
            RiskSizing {
                atr: None,
                ..risk()
            },
        );
        assert_eq!(cap.quantity, None);
        assert_eq!(cap.rejection, None);
    }

    #[test]
    fn a_risk_cap_below_one_step_rejects_the_entry() {
        let cap = cap_entry_quantity(
            Ok(10.0),
            RiskSizing {
                atr: Some(1_000.0),
                step: 1.0,
                ..risk()
            },
        );
        assert_eq!(cap.quantity, None);
        assert_eq!(cap.rejection, None);
    }

    #[test]
    fn a_reserved_entry_keeps_the_costs_inside_the_cash_budget() {
        let cap = reserve_entry_costs(10_000.0, 10_000.0, 0.001, 0.0005);
        assert!(cap < 10_000.0);
        let commission = 10_000.0 * 0.001;
        let fee = cap * 0.0005;
        assert!(cap + commission + fee <= 10_000.0 + 1e-9);
    }

    #[test]
    fn a_sizing_rejection_keeps_its_typed_code() {
        for (rejection, code) in [
            (
                SizingRejection::BelowOneStep {
                    raw: 0.000_01,
                    step: 1.0,
                },
                "below_one_step",
            ),
            (SizingRejection::Halted, "halted"),
        ] {
            let cap = cap_entry_quantity(
                Err(rejection),
                RiskSizing {
                    atr: Some(1.0),
                    stop: StopSpec::AtrMultiple { multiple: 1.0 },
                    per_trade_risk: 1.0,
                    step: 1.0,
                    ..risk()
                },
            );
            assert_eq!(cap.quantity, None);
            assert_eq!(cap.rejection, Some(code));
        }
    }
}
