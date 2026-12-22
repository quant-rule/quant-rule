//! Canonical OHLCV series metadata and availability arithmetic.
//!
//! Every admitted dataset names its instrument and denominations, exact bar
//! interval, timestamp convention, adjustment policy, source version, session
//! calendar, and instrument-universe version. The completed candle's
//! `available_at` is derived from the declared convention, never from an
//! undocumented display coordinate.

use std::fmt;

/// The declared meaning of a candle timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimestampConvention {
    /// The timestamp is the bar's opening time.
    Open,
    /// The timestamp is the bar's closing time.
    Close,
}

impl TimestampConvention {
    /// Parses `open` or `close`.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "open" => Some(Self::Open),
            "close" => Some(Self::Close),
            _ => None,
        }
    }

    /// The canonical token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Close => "close",
        }
    }

    /// The start of a bar with this canonical timestamp and interval.
    #[must_use]
    pub fn bar_start(self, timestamp: i64, interval_secs: i64) -> i64 {
        match self {
            Self::Open => timestamp,
            Self::Close => timestamp.saturating_sub(interval_secs),
        }
    }

    /// The end (and availability time) of a bar with this canonical timestamp.
    #[must_use]
    pub fn bar_end(self, timestamp: i64, interval_secs: i64) -> i64 {
        match self {
            Self::Open => timestamp.saturating_add(interval_secs),
            Self::Close => timestamp,
        }
    }

    /// The canonical timestamp of a bar that starts at `bar_start`.
    #[must_use]
    pub fn bar_timestamp(self, bar_start: i64, interval_secs: i64) -> i64 {
        match self {
            Self::Open => bar_start,
            Self::Close => bar_start.saturating_add(interval_secs),
        }
    }
}

/// The declared price-adjustment treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjustmentPolicy {
    /// Raw unadjusted observations.
    Raw,
    /// Split-adjusted observations.
    Split,
    /// Back-adjusted observations.
    Back,
    /// Continuous-contract observations.
    Continuous,
}

impl AdjustmentPolicy {
    /// Parses a policy token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "raw" => Some(Self::Raw),
            "split" => Some(Self::Split),
            "back" => Some(Self::Back),
            "continuous" => Some(Self::Continuous),
            _ => None,
        }
    }

    /// The canonical token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Split => "split",
            Self::Back => "back",
            Self::Continuous => "continuous",
        }
    }
}

/// Why canonical series metadata is invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetadataError {
    /// A required metadata field is empty.
    EmptyField(&'static str),
    /// The bar interval is not positive.
    ZeroBarInterval,
    /// The timestamp convention is not `open` or `close`.
    InvalidTimestampConvention(String),
    /// The adjustment policy is not a supported token.
    InvalidAdjustmentPolicy(String),
}

impl fmt::Display for MetadataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyField(field) => {
                write!(formatter, "canonical metadata field {field} is empty")
            }
            Self::ZeroBarInterval => formatter.write_str("bar interval must be positive"),
            Self::InvalidTimestampConvention(value) => {
                write!(
                    formatter,
                    "timestamp convention {value:?} is not open or close"
                )
            }
            Self::InvalidAdjustmentPolicy(value) => {
                write!(formatter, "adjustment policy {value:?} is invalid")
            }
        }
    }
}

impl std::error::Error for MetadataError {}

/// Canonical metadata for one OHLCV dataset or panel source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalMetadata {
    /// Stable instrument identity.
    pub instrument_id: String,
    /// Price quotation/denomination.
    pub price_denomination: String,
    /// Volume denomination; never interchangeable across venues.
    pub volume_denomination: String,
    /// Exact source bar interval in seconds.
    pub bar_interval_secs: u32,
    /// Declared timestamp convention.
    pub timestamp_convention: TimestampConvention,
    /// Declared adjustment policy.
    pub adjustment_policy: AdjustmentPolicy,
    /// Immutable source or catalog version identity.
    pub source_version: String,
    /// Applicable session calendar and timezone description.
    pub session_calendar: String,
    /// Frozen instrument-universe membership version.
    pub universe_version: String,
}

impl CanonicalMetadata {
    /// Builds and validates canonical metadata.
    ///
    /// # Errors
    ///
    /// Returns [`MetadataError`] when a required field is empty, the interval
    /// is zero, or the convention/policy token is invalid.
    // The constructor mirrors the metadata fields one-for-one; a builder would
    // add a parallel type without enforcing a new invariant.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        instrument_id: &str,
        price_denomination: &str,
        volume_denomination: &str,
        bar_interval_secs: u32,
        timestamp_convention: &str,
        adjustment_policy: &str,
        source_version: &str,
        session_calendar: &str,
        universe_version: &str,
    ) -> Result<Self, MetadataError> {
        for (field, value) in [
            ("instrument_id", instrument_id),
            ("price_denomination", price_denomination),
            ("volume_denomination", volume_denomination),
            ("source_version", source_version),
            ("session_calendar", session_calendar),
            ("universe_version", universe_version),
        ] {
            if value.trim().is_empty() {
                return Err(MetadataError::EmptyField(field));
            }
        }
        if bar_interval_secs == 0 {
            return Err(MetadataError::ZeroBarInterval);
        }
        let timestamp_convention =
            TimestampConvention::parse(timestamp_convention).ok_or_else(|| {
                MetadataError::InvalidTimestampConvention(timestamp_convention.to_owned())
            })?;
        let adjustment_policy = AdjustmentPolicy::parse(adjustment_policy)
            .ok_or_else(|| MetadataError::InvalidAdjustmentPolicy(adjustment_policy.to_owned()))?;
        Ok(Self {
            instrument_id: instrument_id.to_owned(),
            price_denomination: price_denomination.to_owned(),
            volume_denomination: volume_denomination.to_owned(),
            bar_interval_secs,
            timestamp_convention,
            adjustment_policy,
            source_version: source_version.to_owned(),
            session_calendar: session_calendar.to_owned(),
            universe_version: universe_version.to_owned(),
        })
    }

    /// The explicit `bar_start` and `bar_end` for a bar timestamp.
    #[must_use]
    pub fn bar_bounds(&self, timestamp: i64) -> (i64, i64) {
        let interval = i64::from(self.bar_interval_secs);
        (
            self.timestamp_convention.bar_start(timestamp, interval),
            self.timestamp_convention.bar_end(timestamp, interval),
        )
    }

    /// The earliest timestamp at which the completed candle is usable.
    #[must_use]
    pub fn available_at(&self, timestamp: i64) -> i64 {
        self.timestamp_convention
            .bar_end(timestamp, i64::from(self.bar_interval_secs))
    }

    /// Whether a consumer at `as_of` may read the bar at `timestamp`.
    #[must_use]
    pub fn is_available(&self, timestamp: i64, as_of: i64) -> bool {
        self.available_at(timestamp) <= as_of
    }
}

#[cfg(test)]
mod tests {
    use super::{CanonicalMetadata, MetadataError, TimestampConvention};

    fn metadata(convention: &str) -> CanonicalMetadata {
        CanonicalMetadata::new(
            "BTCUSDT",
            "USDT",
            "BTC",
            3600,
            convention,
            "raw",
            "sha256:data",
            "utc-24x7",
            "universe-1",
        )
        .expect("valid metadata")
    }

    #[test]
    fn open_timestamp_bars_are_available_at_bar_end() {
        let meta = metadata("open");
        assert_eq!(meta.bar_bounds(1_000), (1_000, 4_600));
        assert_eq!(meta.available_at(1_000), 4_600);
        assert!(meta.is_available(1_000, 4_600));
        assert!(!meta.is_available(1_000, 4_599));
    }

    #[test]
    fn close_timestamp_bars_are_available_at_the_timestamp() {
        let meta = metadata("close");
        assert_eq!(meta.timestamp_convention, TimestampConvention::Close);
        assert_eq!(meta.bar_bounds(1_000), (-2_600, 1_000));
        assert_eq!(meta.available_at(1_000), 1_000);
        assert!(meta.is_available(1_000, 1_000));
    }

    #[test]
    fn invalid_metadata_is_rejected() {
        assert!(matches!(
            CanonicalMetadata::new("", "USDT", "BTC", 3600, "open", "raw", "v1", "utc", "u1"),
            Err(MetadataError::EmptyField("instrument_id"))
        ));
        assert!(matches!(
            CanonicalMetadata::new("BTC", "USDT", "BTC", 0, "open", "raw", "v1", "utc", "u1"),
            Err(MetadataError::ZeroBarInterval)
        ));
        assert!(matches!(
            CanonicalMetadata::new("BTC", "USDT", "BTC", 3600, "mid", "raw", "v1", "utc", "u1"),
            Err(MetadataError::InvalidTimestampConvention(_))
        ));
        assert!(matches!(
            CanonicalMetadata::new(
                "BTC", "USDT", "BTC", 3600, "open", "fitted", "v1", "utc", "u1"
            ),
            Err(MetadataError::InvalidAdjustmentPolicy(_))
        ));
    }
}
