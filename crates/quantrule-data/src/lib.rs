//! The data engine.
//!
//! The engine owns candle validation, normalization, source-cadence validation,
//! the bounded window of recent candles, and construction of M5, M15, H1, and
//! H4 from M1. It is pure: it reads no file, no clock, and no random source.
//! The application service performs local source access and the shell performs
//! explicit fetch; both hand raw fields to this crate.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod bucket;
mod candle;
mod ladder;
mod metadata;
pub mod partition;
mod source_cadence;
mod time;
mod timeframe;
mod timeframe_set;
mod window;

pub use candle::{Candle, CandleError, RawCandle};
pub use ladder::{LadderEmission, LadderSummary, LadderWriter, TimeframeCoverage};
pub use metadata::{AdjustmentPolicy, CanonicalMetadata, MetadataError, TimestampConvention};
pub use source_cadence::SourceCadence;
pub use time::{
    MAX_TIMESTAMP_MILLISECONDS, MAX_TIMESTAMP_SECONDS, MIN_TIMESTAMP_SECONDS, TimestampError,
    format_utc_timestamp, is_supported_timestamp, parse_utc_timestamp,
};
pub use timeframe::Timeframe;
pub use timeframe_set::{Gap, PartialBucket, TimeframeError, TimeframeSeries, TimeframeSet};
pub use window::{
    CandleValues, CandleWindow, DEFAULT_WINDOW, EXTENDED_SERIES, MAX_SERIES, WindowError,
};
