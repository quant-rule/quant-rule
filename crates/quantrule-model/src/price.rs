//! Deterministic decimal price quantization.
//!
//! The registered price quantum is expressed as a positive number of quanta per
//! quote-currency unit. Quantization snaps a positive binary64 price to the
//! nearest representable quantum using exact integer arithmetic and ties-to-even
//! rounding. Grid boundaries and transformed destination prices use the same
//! rule before comparison.

use std::fmt;

use crate::mass::{MassConversionError, MassScale, convert_volume};

/// A registered positive number of price quanta per quote-currency unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PriceQuantizer {
    quanta_per_unit: u64,
}

/// A price quantization failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceQuantizationError {
    /// The number of quanta per unit is zero.
    InvalidScale,
    /// The source price is not finite and positive.
    InvalidPrice,
    /// A positive price rounds to zero quanta and cannot form a price.
    BelowQuantum,
    /// The scaled price does not fit the supported integer representation.
    Overflow,
}

impl fmt::Display for PriceQuantizationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidScale => "price quantization scale must be positive",
            Self::InvalidPrice => "price must be finite and positive",
            Self::BelowQuantum => "price is below the registered price quantum",
            Self::Overflow => "scaled price exceeds the quantization representation",
        })
    }
}

impl std::error::Error for PriceQuantizationError {}

impl PriceQuantizer {
    /// Creates a quantizer for a positive number of quanta per price unit.
    ///
    /// # Errors
    ///
    /// Returns [`PriceQuantizationError::InvalidScale`] for zero.
    pub fn new(quanta_per_unit: u64) -> Result<Self, PriceQuantizationError> {
        if quanta_per_unit == 0 {
            return Err(PriceQuantizationError::InvalidScale);
        }
        Ok(Self { quanta_per_unit })
    }

    /// Returns the number of quanta per quote-currency unit.
    #[must_use]
    pub fn quanta_per_unit(self) -> u64 {
        self.quanta_per_unit
    }

    /// Quantizes a positive price to the nearest registered quantum.
    ///
    /// Halfway cases round to the even quantum. The result is the quantized
    /// integer quantum count divided by the scale in binary64.
    ///
    /// # Errors
    ///
    /// Returns [`PriceQuantizationError`] when the price is not finite and
    /// positive, is below half a quantum, or overflows.
    pub fn quantize(self, price: f64) -> Result<f64, PriceQuantizationError> {
        if !price.is_finite() || price <= 0.0 {
            return Err(PriceQuantizationError::InvalidPrice);
        }
        let scale = MassScale::new(self.quanta_per_unit)
            .map_err(|_| PriceQuantizationError::InvalidScale)?;
        let quanta = convert_volume(price, scale).map_err(|error| match error {
            MassConversionError::InvalidScale => PriceQuantizationError::InvalidScale,
            MassConversionError::Unavailable
            | MassConversionError::Negative
            | MassConversionError::NonFinite => PriceQuantizationError::InvalidPrice,
            MassConversionError::BelowQuantum => PriceQuantizationError::BelowQuantum,
            MassConversionError::Overflow => PriceQuantizationError::Overflow,
        })?;
        Ok(quanta as f64 / self.quanta_per_unit as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_scale_is_rejected() {
        assert_eq!(
            PriceQuantizer::new(0),
            Err(PriceQuantizationError::InvalidScale)
        );
    }

    #[test]
    fn invalid_prices_are_rejected() {
        let quantizer = PriceQuantizer::new(100).expect("scale");
        for price in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                quantizer.quantize(price),
                Err(PriceQuantizationError::InvalidPrice)
            );
        }
    }

    #[test]
    fn half_quantum_ties_round_to_even() {
        let quantizer = PriceQuantizer::new(2).expect("scale");
        assert_eq!(quantizer.quantize(0.75), Ok(1.0));
        assert_eq!(quantizer.quantize(1.25), Ok(1.0));
        assert_eq!(quantizer.quantize(1.75), Ok(2.0));
    }

    #[test]
    fn prices_below_one_quantum_are_rejected() {
        let quantizer = PriceQuantizer::new(100).expect("scale");
        assert_eq!(
            quantizer.quantize(0.004),
            Err(PriceQuantizationError::BelowQuantum)
        );
        assert_eq!(quantizer.quantize(0.005), Ok(0.01));
    }

    #[test]
    fn decimal_quantization_is_stable() {
        let quantizer = PriceQuantizer::new(100).expect("scale");
        assert_eq!(quantizer.quantize(123.456), Ok(123.46));
        assert_eq!(quantizer.quantize(0.1), Ok(0.1));
        assert_eq!(quantizer.quantize(99.994), Ok(99.99));
    }
}
