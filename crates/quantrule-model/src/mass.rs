//! Deterministic conversion from canonical floating-point volume to integer mass.
//!
//! Canonical candle volume is an `f64`. ELPM and the anchored activity indicator
//! require integer mass so that aggregation and conservation are exact. This
//! module converts the exact value of a finite binary64 number at a registered
//! positive integer scale. It uses integer arithmetic only; no formatted decimal
//! text and no floating-point rounding operation participates in the decision.

use std::fmt;

/// Unsigned integer activity mass used by the anchored activity distribution.
pub type MassUnits = u128;

/// A registered number of integer mass units per source volume unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MassScale(u64);

impl MassScale {
    /// Creates a positive registered mass scale.
    ///
    /// # Errors
    ///
    /// Returns [`MassConversionError::InvalidScale`] when `units_per_volume` is zero.
    pub fn new(units_per_volume: u64) -> Result<Self, MassConversionError> {
        if units_per_volume == 0 {
            return Err(MassConversionError::InvalidScale);
        }
        Ok(Self(units_per_volume))
    }

    /// Returns the number of integer mass units per source volume unit.
    #[must_use]
    pub fn units_per_volume(self) -> u64 {
        self.0
    }
}

/// A volume-to-mass conversion failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MassConversionError {
    /// The registered mass scale is zero.
    InvalidScale,
    /// No canonical volume value is available.
    Unavailable,
    /// A finite canonical value is negative.
    Negative,
    /// The canonical value is NaN or infinite.
    NonFinite,
    /// A positive value rounds to zero integer mass units.
    BelowQuantum,
    /// The converted value does not fit the canonical integer representation.
    Overflow,
}

impl fmt::Display for MassConversionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidScale => "mass scale must be positive",
            Self::Unavailable => "volume is unavailable",
            Self::Negative => "volume is negative",
            Self::NonFinite => "volume is not finite",
            Self::BelowQuantum => "positive volume rounds to zero mass",
            Self::Overflow => "converted mass exceeds the integer representation",
        })
    }
}

impl std::error::Error for MassConversionError {}

/// Converts an optional canonical volume, preserving missing as unavailable.
///
/// # Errors
///
/// Returns [`MassConversionError::Unavailable`] for `None`; otherwise the
/// errors of [`convert_volume`].
pub fn convert_optional_volume(
    volume: Option<f64>,
    scale: MassScale,
) -> Result<MassUnits, MassConversionError> {
    let Some(volume) = volume else {
        return Err(MassConversionError::Unavailable);
    };
    convert_volume(volume, scale)
}

/// Converts a finite binary64 volume to integer mass at `scale`.
///
/// The exact value represented by the IEEE-754 binary64 bits is multiplied by
/// the registered integer scale. The result is rounded to the nearest integer,
/// with exact halfway cases rounded to the even integer. Zero volume converts
/// to zero; a positive value that rounds to zero is rejected. Integer overflow
/// and invalid values are rejected rather than wrapped or replaced by zero.
///
/// # Errors
///
/// Returns a [`MassConversionError`] for a negative, non-finite, sub-quantum, or
/// overflowing value.
pub fn convert_volume(volume: f64, scale: MassScale) -> Result<MassUnits, MassConversionError> {
    if volume.is_nan() || volume.is_infinite() {
        return Err(MassConversionError::NonFinite);
    }
    if volume == 0.0 {
        return Ok(0);
    }
    if volume.is_sign_negative() {
        return Err(MassConversionError::Negative);
    }

    let bits = volume.to_bits();
    let exponent_bits = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    let (mantissa, exponent) = if exponent_bits == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1_u64 << 52), exponent_bits - 1023 - 52)
    };
    let product = u128::from(mantissa)
        .checked_mul(u128::from(scale.0))
        .ok_or(MassConversionError::Overflow)?;
    let rounded = round_power_of_two(product, exponent)?;
    if rounded == 0 {
        return Err(MassConversionError::BelowQuantum);
    }
    Ok(rounded)
}

/// Rounds a non-negative integer times `2^exponent` to the nearest integer,
/// ties to even, reporting overflow.
fn round_power_of_two(value: u128, exponent: i32) -> Result<u128, MassConversionError> {
    if exponent >= 0 {
        let shift = exponent as u32;
        if shift >= u128::BITS || value > (u128::MAX >> shift) {
            return Err(MassConversionError::Overflow);
        }
        return Ok(value << shift);
    }

    let shift = exponent.unsigned_abs();
    // A positive binary64 times any u64 scale is below 2^117, so a right shift
    // of 128 or more is below half an integer. This guard also keeps the mask
    // below within the width of u128.
    if shift >= u128::BITS {
        return Ok(0);
    }
    let integer = value >> shift;
    let remainder = value & ((1_u128 << shift) - 1);
    let half = 1_u128 << (shift - 1);
    if remainder > half || (remainder == half && integer & 1 == 1) {
        integer.checked_add(1).ok_or(MassConversionError::Overflow)
    } else {
        Ok(integer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scale(units: u64) -> MassScale {
        MassScale::new(units).expect("a positive scale")
    }

    #[test]
    fn zero_and_signed_zero_convert_to_zero() {
        assert_eq!(convert_volume(0.0, scale(1)), Ok(0));
        assert_eq!(convert_volume(-0.0, scale(1)), Ok(0));
    }

    #[test]
    fn a_zero_scale_is_invalid() {
        assert_eq!(MassScale::new(0), Err(MassConversionError::InvalidScale));
    }

    #[test]
    fn missing_volume_is_unavailable() {
        assert_eq!(
            convert_optional_volume(None, scale(1)),
            Err(MassConversionError::Unavailable)
        );
    }

    #[test]
    fn negative_and_non_finite_values_are_rejected() {
        assert_eq!(
            convert_volume(-1.0, scale(1)),
            Err(MassConversionError::Negative)
        );
        assert_eq!(
            convert_volume(f64::NAN, scale(1)),
            Err(MassConversionError::NonFinite)
        );
        assert_eq!(
            convert_volume(f64::INFINITY, scale(1)),
            Err(MassConversionError::NonFinite)
        );
    }

    #[test]
    fn halfways_round_to_even() {
        assert_eq!(convert_volume(1.5, scale(1)), Ok(2));
        assert_eq!(convert_volume(2.5, scale(1)), Ok(2));
        assert_eq!(convert_volume(3.5, scale(1)), Ok(4));
        assert_eq!(convert_volume(4.5, scale(1)), Ok(4));
    }

    #[test]
    fn exact_binary_value_is_used() {
        // 0.1 is slightly above one tenth in binary64. At a 1e8 scale the
        // exact product is just above 10,000,000 and rounds to 10,000,000.
        assert_eq!(convert_volume(0.1, scale(100_000_000)), Ok(10_000_000));
    }

    #[test]
    fn positive_sub_quantum_values_are_rejected() {
        assert_eq!(
            convert_volume(1.0e-9, scale(1)),
            Err(MassConversionError::BelowQuantum)
        );
        assert_eq!(
            convert_volume(f64::from_bits(1), scale(1)),
            Err(MassConversionError::BelowQuantum)
        );
    }

    #[test]
    fn overflow_is_reported_not_wrapped() {
        assert_eq!(
            convert_volume(1.0e40, scale(1)),
            Err(MassConversionError::Overflow)
        );
        assert_eq!(
            convert_volume(f64::MAX, scale(u64::MAX)),
            Err(MassConversionError::Overflow)
        );
    }

    #[test]
    fn large_representable_values_convert_exactly() {
        assert_eq!(
            convert_volume(1.0e30, scale(1)),
            Ok(1_000_000_000_000_000_019_884_624_838_656)
        );
    }
}
