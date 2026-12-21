//! Finite signed price grid and comparison-only price-bin lookup.
//!
//! The grid is built and frozen outside the per-bar model calculation. Its
//! mathematical indices are signed and may be negative; storage positions in the
//! boundary table are zero-based. Lookup compares a quantized price with the
//! frozen boundaries, so no logarithm or other transcendental operation is used
//! in the model path.

use std::fmt;

use crate::price::PriceQuantizer;

/// Maximum number of boundaries one anchored grid may allocate.
///
/// The bound keeps configuration validation ahead of allocation and iteration
/// so an extreme signed index range returns an explicit error instead of
/// exhausting memory or time.
pub const MAX_GRID_BOUNDARIES: usize = 1_000_000;

/// A finite ordered boundary table with quantized bin representatives.
#[derive(Debug, Clone, PartialEq)]
pub struct PriceGrid {
    k_min: i32,
    k_max: i32,
    boundaries: Vec<f64>,
    representatives: Vec<f64>,
}

/// A price-grid construction or lookup failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceGridError {
    /// The signed index range is empty or inverted.
    InvalidIndexRange,
    /// The signed index range exceeds [`MAX_GRID_BOUNDARIES`].
    TooManyBoundaries,
    /// The boundary or representative count does not match the index range.
    InvalidCount,
    /// A boundary or representative is not finite.
    NonFinite,
    /// Quantized boundaries are not strictly increasing.
    NotStrictlyIncreasing,
    /// A representative does not lie in its own bin.
    RepresentativeOutsideBin,
    /// The anchor or multiplier is invalid for a multiplicative grid.
    InvalidSpecification,
    /// A boundary or representative could not be quantized to a positive price.
    Quantization,
    /// A price is not finite or lies outside the supported domain.
    OutOfRange,
}

impl fmt::Display for PriceGridError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidIndexRange => "grid index range is invalid",
            Self::TooManyBoundaries => "grid index range exceeds the maximum boundary count",
            Self::InvalidCount => "grid table count does not match the index range",
            Self::NonFinite => "grid value is not finite",
            Self::NotStrictlyIncreasing => "grid boundaries are not strictly increasing",
            Self::RepresentativeOutsideBin => "representative price lies outside its bin",
            Self::InvalidSpecification => "anchor or multiplier is invalid",
            Self::Quantization => "grid value could not be quantized",
            Self::OutOfRange => "price lies outside the supported grid domain",
        })
    }
}

impl std::error::Error for PriceGridError {}

impl PriceGrid {
    /// Builds a finite anchored multiplicative grid from a signed index range.
    ///
    /// The anchor has mathematical index zero and need not lie inside the
    /// registered range. Each boundary is `Q(anchor * multiplier^k)` computed
    /// directly from the anchor with deterministic binary64 multiplication or
    /// division and one registered quantization; there is no recursive
    /// quantization from a neighbouring boundary. Representatives are the
    /// quantized arithmetic midpoints of each bin.
    ///
    /// # Errors
    ///
    /// Returns a [`PriceGridError`] for an invalid range, anchor, multiplier, or
    /// quantization, when the span or anchor generation distance exceeds
    /// [`MAX_GRID_BOUNDARIES`], or when quantization prevents a strictly
    /// increasing table.
    pub fn build_anchored(
        k_min: i32,
        k_max: i32,
        anchor: f64,
        multiplier: f64,
        quantizer: PriceQuantizer,
    ) -> Result<Self, PriceGridError> {
        if k_max <= k_min {
            return Err(PriceGridError::InvalidIndexRange);
        }
        if !anchor.is_finite() || anchor <= 0.0 || !multiplier.is_finite() || multiplier <= 1.0 {
            return Err(PriceGridError::InvalidSpecification);
        }
        let boundary_count = usize::try_from(i64::from(k_max) - i64::from(k_min) + 1)
            .map_err(|_| PriceGridError::InvalidIndexRange)?;
        if boundary_count > MAX_GRID_BOUNDARIES {
            return Err(PriceGridError::TooManyBoundaries);
        }
        // The direct formula still iterates every signed index; bound the
        // distance from the anchor so a small span far from zero cannot make
        // validation walk billions of steps.
        let generation_distance = i64::from(k_min)
            .unsigned_abs()
            .max(i64::from(k_max).unsigned_abs());
        let generation_limit = u64::try_from(MAX_GRID_BOUNDARIES).unwrap_or(u64::MAX);
        if generation_distance > generation_limit {
            return Err(PriceGridError::TooManyBoundaries);
        }
        let mut boundaries = Vec::with_capacity(boundary_count);
        for index in k_min..=k_max {
            let magnitude = index.unsigned_abs();
            let raw = match index.cmp(&0) {
                std::cmp::Ordering::Equal => anchor,
                std::cmp::Ordering::Greater => anchor * positive_power(multiplier, magnitude),
                std::cmp::Ordering::Less => anchor / positive_power(multiplier, magnitude),
            };
            boundaries.push(
                quantizer
                    .quantize(raw)
                    .map_err(|_| PriceGridError::Quantization)?,
            );
        }

        let mut representatives = Vec::with_capacity(boundary_count - 1);
        for pair in boundaries.windows(2) {
            representatives.push(
                quantizer
                    .quantize((pair[0] + pair[1]) / 2.0)
                    .map_err(|_| PriceGridError::Quantization)?,
            );
        }
        Self::from_quantized(k_min, k_max, boundaries, representatives)
    }

    /// Creates a validated grid from quantized boundaries and representatives.
    ///
    /// `boundaries` has `k_max - k_min + 1` entries and `representatives` has
    /// `k_max - k_min` entries. Boundaries must be strictly increasing; every
    /// representative must fall in its lower-inclusive, upper-exclusive bin.
    ///
    /// # Errors
    ///
    /// Returns a [`PriceGridError`] when the range, count, ordering, finiteness,
    /// or representative placement is invalid.
    pub fn from_quantized(
        k_min: i32,
        k_max: i32,
        boundaries: Vec<f64>,
        representatives: Vec<f64>,
    ) -> Result<Self, PriceGridError> {
        if k_max <= k_min {
            return Err(PriceGridError::InvalidIndexRange);
        }
        let boundary_count = i64::from(k_max) - i64::from(k_min) + 1;
        let bin_count = i64::from(k_max) - i64::from(k_min);
        if usize::try_from(boundary_count).is_ok_and(|count| count > MAX_GRID_BOUNDARIES) {
            return Err(PriceGridError::TooManyBoundaries);
        }
        if i64::try_from(boundaries.len()).ok() != Some(boundary_count)
            || i64::try_from(representatives.len()).ok() != Some(bin_count)
        {
            return Err(PriceGridError::InvalidCount);
        }
        if boundaries.iter().any(|value| !value.is_finite())
            || representatives.iter().any(|value| !value.is_finite())
        {
            return Err(PriceGridError::NonFinite);
        }
        if boundaries.windows(2).any(|pair| pair[1] <= pair[0]) {
            return Err(PriceGridError::NotStrictlyIncreasing);
        }
        for (position, representative) in representatives.iter().enumerate() {
            if *representative < boundaries[position] || *representative >= boundaries[position + 1]
            {
                return Err(PriceGridError::RepresentativeOutsideBin);
            }
        }
        Ok(Self {
            k_min,
            k_max,
            boundaries,
            representatives,
        })
    }

    /// Returns the first signed boundary index.
    #[must_use]
    pub fn k_min(&self) -> i32 {
        self.k_min
    }

    /// Returns the last signed boundary index.
    #[must_use]
    pub fn k_max(&self) -> i32 {
        self.k_max
    }

    /// Returns the number of registered boundaries.
    #[must_use]
    pub fn boundary_count(&self) -> usize {
        self.boundaries.len()
    }

    /// Returns the number of valid price bins.
    #[must_use]
    pub fn bin_count(&self) -> usize {
        self.representatives.len()
    }

    /// Returns the boundary at signed index `k`.
    #[must_use]
    pub fn boundary(&self, k: i32) -> Option<f64> {
        let position = self.storage_position(k)?;
        self.boundaries.get(position).copied()
    }

    /// Returns the representative price of the bin beginning at signed index `k`.
    #[must_use]
    pub fn representative(&self, k: i32) -> Option<f64> {
        if k >= self.k_max {
            return None;
        }
        let position = self.storage_position(k)?;
        self.representatives.get(position).copied()
    }

    /// Converts a signed boundary index to its zero-based table position.
    ///
    /// The final boundary index `k_max` has a storage position even though no
    /// bin begins there.
    #[must_use]
    pub fn storage_position(&self, k: i32) -> Option<usize> {
        if k < self.k_min || k > self.k_max {
            return None;
        }
        usize::try_from(i64::from(k) - i64::from(self.k_min)).ok()
    }

    /// Converts a zero-based bin position to its signed index.
    #[must_use]
    pub fn bin_index_at(&self, position: usize) -> Option<i32> {
        if position >= self.bin_count() {
            return None;
        }
        let offset = i64::try_from(position).ok()?;
        i32::try_from(i64::from(self.k_min) + offset).ok()
    }

    /// Returns the signed bin index for a quantized price.
    ///
    /// Boundaries are lower-inclusive and upper-exclusive. The maximum price is
    /// therefore outside the supported domain. Lookup uses comparisons only.
    ///
    /// # Errors
    ///
    /// Returns [`PriceGridError::OutOfRange`] for a non-finite price, a price
    /// below the first boundary, or a price at or above the final boundary.
    pub fn bin_index(&self, price: f64) -> Result<i32, PriceGridError> {
        let Some(&first) = self.boundaries.first() else {
            return Err(PriceGridError::OutOfRange);
        };
        let Some(&last) = self.boundaries.last() else {
            return Err(PriceGridError::OutOfRange);
        };
        if !price.is_finite() || price < first || price >= last {
            return Err(PriceGridError::OutOfRange);
        }
        let upper = self
            .boundaries
            .partition_point(|boundary| *boundary <= price);
        if upper == 0 || upper >= self.boundaries.len() {
            return Err(PriceGridError::OutOfRange);
        }
        let position = upper - 1;
        let offset = i64::try_from(position).map_err(|_| PriceGridError::OutOfRange)?;
        i32::try_from(i64::from(self.k_min) + offset).map_err(|_| PriceGridError::OutOfRange)
    }
}

/// Deterministic binary64 integer power using only multiplication.
///
/// Exponentiation by squaring has a fixed operation order, so the same base and
/// exponent yield the same bits on every conforming platform.
fn positive_power(base: f64, mut exponent: u32) -> f64 {
    let mut result = 1.0;
    let mut factor = base;
    while exponent > 0 {
        if exponent & 1 == 1 {
            result *= factor;
        }
        exponent >>= 1;
        if exponent > 0 {
            factor *= factor;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> PriceGrid {
        PriceGrid::from_quantized(
            -2,
            2,
            vec![0.25, 0.5, 1.0, 2.0, 4.0],
            vec![0.375, 0.75, 1.5, 3.0],
        )
        .expect("valid grid")
    }

    #[test]
    fn signed_indices_map_to_zero_based_storage() {
        let grid = grid();
        assert_eq!(grid.k_min(), -2);
        assert_eq!(grid.k_max(), 2);
        assert_eq!(grid.boundary_count(), 5);
        assert_eq!(grid.bin_count(), 4);
        assert_eq!(grid.storage_position(-2), Some(0));
        assert_eq!(grid.storage_position(0), Some(2));
        assert_eq!(grid.storage_position(1), Some(3));
        assert_eq!(grid.storage_position(2), Some(4));
        assert_eq!(grid.storage_position(3), None);
        assert_eq!(grid.bin_index_at(0), Some(-2));
        assert_eq!(grid.bin_index_at(3), Some(1));
        assert_eq!(grid.bin_index_at(4), None);
    }

    #[test]
    fn lookup_is_lower_inclusive_and_upper_exclusive() {
        let grid = grid();
        assert_eq!(grid.bin_index(0.25), Ok(-2));
        assert_eq!(grid.bin_index(0.5), Ok(-1));
        assert_eq!(grid.bin_index(0.999), Ok(-1));
        assert_eq!(grid.bin_index(1.0), Ok(0));
        assert_eq!(grid.bin_index(2.0), Ok(1));
        assert_eq!(grid.bin_index(3.999), Ok(1));
    }

    #[test]
    fn prices_outside_the_finite_domain_are_rejected() {
        let grid = grid();
        assert_eq!(grid.bin_index(0.249), Err(PriceGridError::OutOfRange));
        assert_eq!(grid.bin_index(4.0), Err(PriceGridError::OutOfRange));
        assert_eq!(grid.bin_index(f64::NAN), Err(PriceGridError::OutOfRange));
        assert_eq!(
            grid.bin_index(f64::INFINITY),
            Err(PriceGridError::OutOfRange)
        );
    }

    #[test]
    fn invalid_tables_are_rejected() {
        assert_eq!(
            PriceGrid::from_quantized(0, 0, vec![1.0], Vec::new()),
            Err(PriceGridError::InvalidIndexRange)
        );
        assert_eq!(
            PriceGrid::from_quantized(0, 1, vec![1.0, 2.0], vec![1.5, 1.7]),
            Err(PriceGridError::InvalidCount)
        );
        assert_eq!(
            PriceGrid::from_quantized(0, 1, vec![1.0, 1.0], vec![1.0]),
            Err(PriceGridError::NotStrictlyIncreasing)
        );
        assert_eq!(
            PriceGrid::from_quantized(0, 1, vec![1.0, 2.0], vec![2.0]),
            Err(PriceGridError::RepresentativeOutsideBin)
        );
    }

    #[test]
    fn representative_is_the_middle_of_its_signed_bin() {
        let grid = grid();
        assert_eq!(grid.representative(-2), Some(0.375));
        assert_eq!(grid.boundary(-2), Some(0.25));
        assert_eq!(grid.boundary(2), Some(4.0));
        assert_eq!(grid.representative(2), None);
        assert_eq!(grid.storage_position(-3), None);
    }

    #[test]
    fn anchored_builder_supports_negative_indices_and_anchor_outside_range() {
        let quantizer = PriceQuantizer::new(10_000).expect("scale");
        let grid = PriceGrid::build_anchored(-1, 2, 1.0, 1.0025, quantizer).expect("grid");
        assert_eq!(grid.boundary(-1), Some(0.9975));
        assert_eq!(grid.boundary(0), Some(1.0));
        assert_eq!(grid.boundary(1), Some(1.0025));
        assert_eq!(grid.boundary(2), Some(1.005));
        assert!(grid.boundary(-1) < grid.boundary(0));

        let below =
            PriceGrid::build_anchored(-3, -1, 1.0, 1.0025, quantizer).expect("below-anchor grid");
        assert_eq!(below.boundary(-3), Some(0.9925));
        assert_eq!(below.boundary(-1), Some(0.9975));
        assert_eq!(below.boundary(0), None);
    }

    #[test]
    fn anchored_boundaries_follow_the_direct_contract_formula() {
        let quantizer = PriceQuantizer::new(10_000).expect("scale");
        let grid = PriceGrid::build_anchored(-6, 6, 1.0, 1.0025, quantizer).expect("grid");
        assert_eq!(grid.boundary(5), Some(1.0126));
        assert_eq!(grid.boundary(6), Some(1.0151));
        assert_eq!(grid.boundary(-5), Some(0.9876));
        assert_eq!(grid.boundary(-6), Some(0.9851));
    }

    #[test]
    fn anchored_builder_rejects_a_small_span_far_from_the_anchor() {
        let quantizer = PriceQuantizer::new(10_000).expect("scale");
        assert_eq!(
            PriceGrid::build_anchored(
                2_000_000_000,
                2_000_000_010,
                100.0,
                1.0000000000000002,
                quantizer,
            ),
            Err(PriceGridError::TooManyBoundaries)
        );
        assert_eq!(
            PriceGrid::build_anchored(
                -2_000_000_010,
                -2_000_000_000,
                100.0,
                1.0000000000000002,
                quantizer,
            ),
            Err(PriceGridError::TooManyBoundaries)
        );
    }

    #[test]
    fn quantization_must_keep_adjacent_boundaries_distinct() {
        let quantizer = PriceQuantizer::new(100).expect("scale");
        assert_eq!(
            PriceGrid::build_anchored(-1, 1, 1.0, 1.0025, quantizer),
            Err(PriceGridError::NotStrictlyIncreasing)
        );
    }

    #[test]
    fn anchored_builder_rejects_invalid_specification() {
        let quantizer = PriceQuantizer::new(100).expect("scale");
        assert_eq!(
            PriceGrid::build_anchored(0, 1, 1.0, 1.0, quantizer),
            Err(PriceGridError::InvalidSpecification)
        );
        assert_eq!(
            PriceGrid::build_anchored(1, 1, 1.0, 1.0025, quantizer),
            Err(PriceGridError::InvalidIndexRange)
        );
    }

    #[test]
    fn anchored_builder_rejects_an_unbounded_index_range() {
        let quantizer = PriceQuantizer::new(100).expect("scale");
        assert_eq!(
            PriceGrid::build_anchored(i32::MIN, i32::MAX, 1.0, 1.0025, quantizer),
            Err(PriceGridError::TooManyBoundaries)
        );
    }
}
