//! Shared quantity-step arithmetic.
//!
//! Portfolio sizing and execution's notional and risk caps both floor a raw
//! quantity to the configured step. The rule lives here, below both modules, so
//! execution does not depend on portfolio types to round a cap.

/// The power-of-ten scale at which `step` is an integer, or `None` when the
/// step has no decimal grid.
///
/// A fixed twelve-decimal scale is wrong for a valid step below `1e-12` and for
/// a non-grid step such as `1/3000`; a `None` result keeps the raw step multiple
/// instead of rounding it to an integer.
fn quantity_scale(step: f64) -> Option<f64> {
    let mut scale = 1.0;
    for _ in 0..18 {
        let scaled = step * scale;
        if !scaled.is_finite() {
            break;
        }
        let nearest = scaled.round();
        let tolerance = 16.0 * f64::EPSILON * scaled.abs().max(f64::MIN_POSITIVE);
        if (scaled - nearest).abs() <= tolerance {
            return Some(scale);
        }
        scale *= 10.0;
    }
    None
}

/// Rounds a step multiple back onto the decimal grid of `step`.
pub(crate) fn normalize_quantity(quantity: f64, step: f64) -> f64 {
    if !quantity.is_finite() {
        return quantity;
    }
    let Some(scale) = quantity_scale(step) else {
        return quantity;
    };
    let scaled = quantity * scale;
    if !scaled.is_finite() {
        return quantity;
    }
    scaled.round() / scale
}

/// Floors `raw / step` without losing an exact boundary to binary rounding.
///
/// A decimal boundary such as `0.3 / 0.1` can evaluate to `2.999…`. The
/// tolerance is relative to the ratio and only absorbs representation error;
/// a ratio genuinely below the boundary still floors down.
pub(crate) fn floored_steps(raw: f64, step: f64) -> f64 {
    let ratio = raw / step;
    if !ratio.is_finite() {
        return ratio.floor();
    }
    let nearest = ratio.round();
    let tolerance = 16.0 * f64::EPSILON * ratio.abs().max(1.0);
    if (ratio - nearest).abs() <= tolerance {
        nearest.max(0.0)
    } else {
        ratio.floor()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_decimal_boundaries_floor_without_dropping_a_step() {
        assert_eq!(floored_steps(0.3, 0.1), 3.0);
        assert_eq!(floored_steps(5e-13, 1e-13), 5.0);
        assert_eq!(floored_steps(1.5e-12, 1.5e-12), 1.0);
    }

    #[test]
    fn a_ratio_below_the_boundary_still_floors_down() {
        assert_eq!(floored_steps(2.99, 1.0), 2.0);
        assert_eq!(floored_steps(0.6, 0.1), 6.0);
        assert_eq!(floored_steps(0.61, 0.1), 6.0);
    }

    #[test]
    fn non_finite_ratios_floor_safely() {
        assert_eq!(floored_steps(f64::INFINITY, 1.0), f64::INFINITY);
        assert!(floored_steps(f64::NAN, 1.0).is_nan());
    }

    #[test]
    fn a_non_grid_step_keeps_its_raw_multiple() {
        assert_eq!(
            normalize_quantity(3.0 * (1.0 / 3000.0), 1.0 / 3000.0),
            3.0 * (1.0 / 3000.0)
        );
    }
}
