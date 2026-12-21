//! Extended OHLCV readings by family.
//!
//! The aggregate covers VWAP, volume profile, participation, volume flow,
//! volatility/structure, Fibonacci, horizontal bands, and candle anatomy/path.
//! These readings are computed from closed candles only. They are pure: no I/O,
//! no clock, no randomness. A missing denominator publishes `None`, never zero.
//!
//! The v4 readings remain the base contract surface; this module is the
//! indicator-completeness batch beyond them. Configuration, the published
//! output type, and computation live in child modules; this root keeps the
//! module boundary and shared imports used by the family modules.

use quantrule_data::Candle;

use crate::levels::ConfirmedLevelRegistry;

use super::{PivotKind, PivotScale, Readings, atr, ema};

mod anatomy;
mod band;
mod bollinger;
mod chaikin_volatility;
mod config;
mod domain_extra;
mod engine;
mod fibonacci;
mod flow;
mod ichimoku;
mod oscillators;
mod participation;
mod profile;
mod readings;
mod shared;
mod structure;
mod supertrend;
mod vwap;

pub use self::config::ExtendedConfig;
pub use self::readings::ExtendedReadings;

#[cfg(test)]
mod tests;
