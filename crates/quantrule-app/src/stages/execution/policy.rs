//! The portfolio policy shared by the coupled fold and the diagnostic stage.
//!
//! Exposure, per-trade risk, minimum holding, and the entry-cost reserve are
//! pure arithmetic over the current equity, cash, and decision. Keeping one
//! implementation means `backtest run` and `stage run portfolio` cannot publish
//! different fills for the same configuration.

use quantrule_backtest::intent::StopSpec;
use quantrule_backtest::portfolio::SizingRejection;
use quantrule_backtest::strategy::Decision;

/// A sized entry with the typed reason that produced no quantity.
pub(crate) struct EntryQuantity {
    pub(crate) quantity: Option<f64>,
    pub(crate) rejection: Option<&'static str>,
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
    equity: f64,
    close: f64,
    atr: Option<f64>,
    stop: StopSpec,
    per_trade_risk: f64,
    step: f64,
) -> EntryQuantity {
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
        StopSpec::Price { price } => Some((close - price).abs()),
    };
    let Some(distance) = distance.filter(|distance| distance.is_finite() && *distance > 0.0) else {
        return EntryQuantity {
            quantity: None,
            rejection: None,
        };
    };
    if !equity.is_finite() || equity <= 0.0 || !step.is_finite() || step <= 0.0 {
        return EntryQuantity {
            quantity: None,
            rejection: None,
        };
    }
    let risk_quantity = equity * per_trade_risk / distance;
    let capped = (risk_quantity / step).floor() * step;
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

/// Delays a strategy exit until the pack's minimum holding has elapsed.
///
/// A protective stop or target is execution-owned and is not in `Decision`.
/// This only affects the strategy's event/time exit, which is a policy decision.
pub(crate) fn enforce_min_holding(decision: Decision, bars_held: u64, minimum: u32) -> Decision {
    if matches!(decision, Decision::Exit(_)) && bars_held < u64::from(minimum) {
        Decision::Hold
    } else {
        decision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposure_caps_the_entry_notional() {
        assert_eq!(entry_notional_cap(10_000.0, 10_000.0, 0.5), 5_000.0);
        assert_eq!(entry_notional_cap(5_000.0, 10_000.0, 1.0), 5_000.0);
    }

    #[test]
    fn a_wide_stop_reduces_the_risk_quantity() {
        let cap = cap_entry_quantity(
            Ok(10.0),
            10_000.0,
            100.0,
            Some(10.0),
            StopSpec::AtrMultiple { multiple: 2.0 },
            0.01,
            0.0001,
        );
        assert_eq!(cap.quantity, Some(5.0));
        assert_eq!(cap.rejection, None);
    }

    #[test]
    fn minimum_holding_delays_a_strategy_exit() {
        let exit = quantrule_backtest::strategy::Exit {
            side: quantrule_backtest::side::Side::Long,
            bar: quantrule_backtest::strategy::StrategyInput::new(300, 2, 1_700_000_600),
            reason: quantrule_backtest::strategy::ExitReason::EventCondition,
        };
        assert_eq!(
            enforce_min_holding(Decision::Exit(exit), 1, 3),
            Decision::Hold
        );
        assert_eq!(
            enforce_min_holding(Decision::Exit(exit), 3, 3),
            Decision::Exit(exit)
        );
    }

    #[test]
    fn a_missing_stop_distance_rejects_the_entry() {
        let cap = cap_entry_quantity(
            Ok(10.0),
            10_000.0,
            100.0,
            None,
            StopSpec::AtrMultiple { multiple: 2.0 },
            0.01,
            0.0001,
        );
        assert_eq!(cap.quantity, None);
        assert_eq!(cap.rejection, None);
    }

    #[test]
    fn a_risk_cap_below_one_step_rejects_the_entry() {
        let cap = cap_entry_quantity(
            Ok(10.0),
            10_000.0,
            100.0,
            Some(1_000.0),
            StopSpec::AtrMultiple { multiple: 2.0 },
            0.01,
            1.0,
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
                10_000.0,
                100.0,
                Some(1.0),
                StopSpec::AtrMultiple { multiple: 1.0 },
                1.0,
                1.0,
            );
            assert_eq!(cap.quantity, None);
            assert_eq!(cap.rejection, Some(code));
        }
    }
}
