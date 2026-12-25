//! Per-entry risk budget resolved against the actual fill.
//!
//! A budget is only supplied when the portfolio enables `per_trade_risk`. The
//! engine then caps the quantity so the loss at the protective stop, including
//! both execution fees, both operation commissions, and exit slippage, stays
//! inside the budget. The protective stop is guaranteed at its trigger price:
//! a next-open gap does not fill through it. That is the gap convention the
//! cap promises; without the budget the normal gap-fill rule is unchanged.

use crate::quantity::{floored_steps, normalize_quantity};

/// The worst-case loss one entry may take.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RiskBudget {
    /// Maximum loss in quote currency before commissions.
    pub max_loss: f64,
    /// Total commission for the entry and exit operations, in quote currency.
    pub commission: f64,
    /// Execution fee rate applied to each fill's notional.
    pub fee_rate: f64,
    /// Exit slippage rate applied to the guaranteed stop fill.
    pub slippage_rate: f64,
}

impl RiskBudget {
    /// The quantity whose guaranteed-stop loss fits the budget, or `None` when
    /// the budget cannot cover one quantity step.
    #[must_use]
    pub fn quantity(
        &self,
        fill_price: f64,
        stop_price: f64,
        quantity_step: Option<f64>,
    ) -> Option<f64> {
        if !self.max_loss.is_finite()
            || self.max_loss <= 0.0
            || !self.commission.is_finite()
            || self.commission < 0.0
            || !self.fee_rate.is_finite()
            || self.fee_rate < 0.0
            || !self.slippage_rate.is_finite()
            || self.slippage_rate < 0.0
            || !fill_price.is_finite()
            || fill_price <= 0.0
            || !stop_price.is_finite()
            || stop_price <= 0.0
        {
            return None;
        }
        let budget = self.max_loss - self.commission;
        if budget <= 0.0 {
            return None;
        }
        // The stop is resolved from the fill, so entry slippage is already in
        // the distance. The exit fill is guaranteed at the stop plus its
        // configured slippage, and both fills pay the execution fee. Use the
        // adverse exit notional so a short's fee is not understated.
        let exit_notional = stop_price * (1.0 + self.slippage_rate);
        let per_unit = (fill_price - stop_price).abs()
            + self.fee_rate * (fill_price + exit_notional)
            + self.slippage_rate * stop_price;
        if !per_unit.is_finite() || per_unit <= 0.0 {
            return None;
        }
        let mut capped = budget / per_unit;
        if let Some(step) = quantity_step {
            if !step.is_finite() || step <= 0.0 {
                return None;
            }
            let steps = floored_steps(capped, step);
            if steps < 1.0 {
                return None;
            }
            capped = normalize_quantity(steps * step, step);
        }
        (capped.is_finite() && capped > 0.0).then_some(capped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget() -> RiskBudget {
        RiskBudget {
            max_loss: 100.0,
            commission: 2.0,
            fee_rate: 0.001,
            slippage_rate: 0.001,
        }
    }

    #[test]
    fn the_stop_distance_and_costs_bound_the_quantity() {
        let quantity = budget()
            .quantity(101.0, 81.0, Some(0.0001))
            .expect("the budget covers one step");
        let loss = (101.0 - 81.0) * quantity
            + 0.001 * (101.0 + 81.0) * quantity
            + 0.001 * 81.0 * quantity
            + 2.0;
        assert!(loss <= 100.0 + 1e-9, "the loss was {loss}");
    }

    #[test]
    fn an_entry_gap_does_not_increase_the_risk_quantity() {
        // The stop moves with the fill, so the distance stays 20 and the
        // quantity stays inside the same budget.
        let before = budget()
            .quantity(100.0, 80.0, Some(0.0001))
            .expect("the flat fill");
        let after = budget()
            .quantity(150.0, 130.0, Some(0.0001))
            .expect("the gapped fill");
        assert!(
            after <= before,
            "the gapped fill sized more: {after} > {before}"
        );
    }

    #[test]
    fn the_entry_gap_boundary_stays_inside_the_budget() {
        let budget = RiskBudget {
            max_loss: 100.0,
            commission: 20.0,
            fee_rate: 0.001,
            slippage_rate: 0.01,
        };
        let quantity = budget
            .quantity(151.5, 131.5, Some(0.0001))
            .expect("the gapped entry fits the budget");
        let exit_notional = 131.5 * 1.01;
        let loss = (151.5 - 131.5) * quantity
            + 0.001 * (151.5 + exit_notional) * quantity
            + 0.01 * 131.5 * quantity
            + 20.0;
        assert!(loss <= 100.0 + 1e-9, "the loss was {loss}");
    }

    #[test]
    fn an_exact_decimal_step_boundary_keeps_the_last_step() {
        let budget = RiskBudget {
            max_loss: 6.0,
            commission: 0.0,
            fee_rate: 0.0,
            slippage_rate: 0.0,
        };
        let quantity = budget
            .quantity(100.0, 80.0, Some(0.1))
            .expect("the budget admits three steps");
        assert!(
            (quantity - 0.3).abs() < 1e-12,
            "the exact boundary sized {quantity}"
        );
        assert!((quantity / 0.1 - 3.0).abs() < 1e-12);
    }

    #[test]
    fn a_budget_that_cannot_cover_one_step_is_refused() {
        let small = RiskBudget {
            max_loss: 10.0,
            ..budget()
        };
        assert_eq!(small.quantity(101.0, 81.0, Some(1.0)), None);
    }
}
