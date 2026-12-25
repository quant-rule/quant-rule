//! Shared finite/range validation for improvement evaluator inputs.
//!
//! Evaluators reject non-finite, negative, or unbounded statistical parameters
//! before computation so malformed CLI or claim input cannot fabricate
//! favourable outcomes or poison JSON metrics.

use crate::research::eval;

/// Upper bound on requested or resolved permutation draws.
pub(super) const MAX_DRAWS: usize = 10_000_000;

/// Require a finite, non-negative number.
pub(super) fn finite_non_negative(value: f64, name: &str) -> Result<f64, String> {
    if !value.is_finite() || value < 0.0 {
        return Err(format!("{name} must be finite and non-negative"));
    }
    Ok(value)
}

/// Require a finite, strictly positive number.
pub(super) fn finite_positive(value: f64, name: &str) -> Result<f64, String> {
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("{name} must be finite and positive"));
    }
    Ok(value)
}

/// Require a finite probability strictly inside `(0, 1)`.
pub(super) fn probability(value: f64, name: &str) -> Result<f64, String> {
    if !value.is_finite() || value <= 0.0 || value >= 1.0 {
        return Err(format!("{name} must be finite and in (0, 1)"));
    }
    Ok(value)
}

/// Require a positive integer horizon that fits a vector index.
pub(super) fn horizon(value: i64, name: &str) -> Result<i64, String> {
    if value <= 0 {
        return Err(format!("{name} must be positive"));
    }
    usize::try_from(value).map_err(|_| format!("{name} is too large"))?;
    Ok(value)
}

/// Require a finite, positive, integral JSON number as a horizon.
pub(super) fn horizon_from_f64(value: f64, name: &str) -> Result<i64, String> {
    if !value.is_finite() || value <= 0.0 || value.fract() != 0.0 {
        return Err(format!("{name} must be a positive integer"));
    }
    if value > i64::MAX as f64 {
        return Err(format!("{name} is too large"));
    }
    horizon(value as i64, name)
}

/// Require a bounded non-negative draw count.
pub(super) fn draws(value: usize, name: &str) -> Result<usize, String> {
    if value > MAX_DRAWS {
        return Err(format!("{name} must be at most {MAX_DRAWS}"));
    }
    Ok(value)
}

/// Validate that the corrected alpha's minimum resolution stays bounded.
pub(super) fn control_resolution(
    corrected_alpha: f64,
    random_draws: usize,
    shuffle_draws: usize,
) -> Result<(), String> {
    if random_draws == 0 && shuffle_draws == 0 {
        return Ok(());
    }
    let minimum = eval::minimum_control_draws(corrected_alpha)
        .ok_or_else(|| "corrected alpha must be finite and positive".to_owned())?;
    if minimum > MAX_DRAWS {
        return Err(format!(
            "corrected alpha requires at least {minimum} draws, above the maximum {MAX_DRAWS}"
        ));
    }
    Ok(())
}
