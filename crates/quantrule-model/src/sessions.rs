//! DST-aware session and calendar readings.
//!
//! The calendar uses explicit London and New York DST rules, not an ambient
//! timezone. London uses the last Sunday of March and October at 01:00 UTC; New
//! York uses the second Sunday of March at 07:00 UTC and the first Sunday of
//! November at 06:00 UTC. The UTC zone has no DST. The module is pure.

use std::collections::BTreeMap;

use quantrule_data::{Candle, TimestampConvention};

use crate::readings::{ReadingSeries, Readings};

/// Why a session configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionConfigError {
    /// The local session hours are outside `start < end <= 24`.
    InvalidHours {
        /// Local start hour.
        start_hour: u32,
        /// Local end hour.
        end_hour: u32,
    },
    /// The opening range must contain at least one bar.
    ZeroOpeningRangeBars,
    /// A rolling baseline window must be positive.
    ZeroWindow(&'static str),
    /// A minimum observation count must be positive.
    ZeroMinimum(&'static str),
    /// A threshold must be finite and non-negative.
    InvalidThreshold(&'static str),
}

impl std::fmt::Display for SessionConfigError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidHours {
                start_hour,
                end_hour,
            } => write!(
                formatter,
                "session hours must satisfy start_hour < end_hour <= 24, got {start_hour}..{end_hour}"
            ),
            Self::ZeroOpeningRangeBars => {
                formatter.write_str("session opening_range_bars must be positive")
            }
            Self::ZeroWindow(field) => write!(formatter, "session {field} must be positive"),
            Self::ZeroMinimum(field) => write!(formatter, "session {field} must be positive"),
            Self::InvalidThreshold(field) => {
                write!(formatter, "session {field} must be finite and non-negative")
            }
        }
    }
}

impl std::error::Error for SessionConfigError {}

/// A session zone with explicit DST rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionZone {
    /// UTC, no DST.
    Utc,
    /// Europe/London, BST from the last Sunday of March to the last Sunday of October.
    London,
    /// America/New_York, EDT from the second Sunday of March to the first Sunday of November.
    NewYork,
}

/// The session configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SessionConfig {
    /// The zone.
    pub zone: SessionZone,
    /// Local session start hour, inclusive.
    pub start_hour: u32,
    /// Local session end hour, exclusive.
    pub end_hour: u32,
    /// Bars in the opening range.
    pub opening_range_bars: usize,
    /// Minimum sweep beyond the opening range, in ATR units.
    pub sweep_atr: f64,
    /// Same-time-of-day baseline window.
    pub time_of_day_window: usize,
    /// Minimum same-slot observations.
    pub time_of_day_min: usize,
    /// Calendar-seasonality baseline window.
    pub seasonality_window: usize,
    /// Minimum same-bucket observations.
    pub seasonality_min: usize,
    /// Opening-range extension threshold in ATR.
    pub opening_range_extension_atr: f64,
}

impl SessionConfig {
    /// Validates the session configuration before use.
    ///
    /// # Errors
    ///
    /// Returns [`SessionConfigError`] when the hours, opening-range length,
    /// baseline windows, minimum observation counts, or thresholds are invalid.
    pub fn validate(&self) -> Result<(), SessionConfigError> {
        if self.start_hour >= self.end_hour || self.end_hour > 24 {
            return Err(SessionConfigError::InvalidHours {
                start_hour: self.start_hour,
                end_hour: self.end_hour,
            });
        }
        if self.opening_range_bars == 0 {
            return Err(SessionConfigError::ZeroOpeningRangeBars);
        }
        if self.time_of_day_window == 0 {
            return Err(SessionConfigError::ZeroWindow("time_of_day_window"));
        }
        if self.time_of_day_min == 0 {
            return Err(SessionConfigError::ZeroMinimum("time_of_day_min"));
        }
        if self.seasonality_window == 0 {
            return Err(SessionConfigError::ZeroWindow("seasonality_window"));
        }
        if self.seasonality_min == 0 {
            return Err(SessionConfigError::ZeroMinimum("seasonality_min"));
        }
        if !self.sweep_atr.is_finite() || self.sweep_atr < 0.0 {
            return Err(SessionConfigError::InvalidThreshold("sweep_atr"));
        }
        if !self.opening_range_extension_atr.is_finite() || self.opening_range_extension_atr < 0.0 {
            return Err(SessionConfigError::InvalidThreshold(
                "opening_range_extension_atr",
            ));
        }
        Ok(())
    }

    /// London 08:00–16:00 local, two-bar opening range.
    #[must_use]
    pub const fn london() -> Self {
        Self {
            zone: SessionZone::London,
            start_hour: 8,
            end_hour: 16,
            opening_range_bars: 2,
            sweep_atr: 0.0,
            time_of_day_window: 20,
            time_of_day_min: 10,
            seasonality_window: 20,
            seasonality_min: 10,
            opening_range_extension_atr: 1.0,
        }
    }

    /// New York 09:00–16:00 local, two-bar opening range.
    #[must_use]
    pub const fn new_york() -> Self {
        Self {
            zone: SessionZone::NewYork,
            start_hour: 9,
            end_hour: 16,
            opening_range_bars: 2,
            sweep_atr: 0.0,
            time_of_day_window: 20,
            time_of_day_min: 10,
            seasonality_window: 20,
            seasonality_min: 10,
            opening_range_extension_atr: 1.0,
        }
    }

    /// The UTC day 00:00–24:00, two-bar opening range.
    #[must_use]
    pub const fn utc() -> Self {
        Self {
            zone: SessionZone::Utc,
            start_hour: 0,
            end_hour: 24,
            opening_range_bars: 2,
            sweep_atr: 0.0,
            time_of_day_window: 20,
            time_of_day_min: 10,
            seasonality_window: 20,
            seasonality_min: 10,
            opening_range_extension_atr: 1.0,
        }
    }
}

/// The session and calendar readings for one bar.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionReadings {
    /// One inside the session, zero outside.
    pub session_code: ReadingSeries,
    /// Bars since the session start.
    pub session_age: ReadingSeries,
    /// The opening-range high.
    pub opening_range_high: ReadingSeries,
    /// The opening-range low.
    pub opening_range_low: ReadingSeries,
    /// The opening-range width in ATR.
    pub opening_range_atr: ReadingSeries,
    /// The session range so far in ATR.
    pub session_range_atr: ReadingSeries,
    /// The session-anchored VWAP.
    pub session_vwap: ReadingSeries,
    /// The overnight return in ATR.
    pub overnight_return: ReadingSeries,
    /// The intraday return in ATR.
    pub intraday_return: ReadingSeries,
    /// `day of week * 100 + month`.
    pub calendar_bucket: ReadingSeries,
    /// Same-time-of-day rolling range baseline in ATR.
    pub time_of_day_baseline: ReadingSeries,
    /// Opening gap in ATR at the session open, carried for the session.
    pub session_opening_gap: ReadingSeries,
    /// Overlap of the current and previous session ranges.
    pub session_overlap: ReadingSeries,
    /// Signed excursion beyond the opening range in ATR.
    pub opening_range_extension: ReadingSeries,
    /// Same-calendar-bucket rolling range baseline in ATR.
    pub calendar_seasonality_baseline: ReadingSeries,
}

impl SessionReadings {
    /// An all-null session/calendar reading batch of the given length.
    #[must_use]
    pub fn empty(len: usize) -> Self {
        let series = || ReadingSeries::new(vec![None; len]);
        Self {
            session_code: series(),
            session_age: series(),
            opening_range_high: series(),
            opening_range_low: series(),
            opening_range_atr: series(),
            session_range_atr: series(),
            session_vwap: series(),
            overnight_return: series(),
            intraday_return: series(),
            calendar_bucket: series(),
            time_of_day_baseline: series(),
            session_opening_gap: series(),
            session_overlap: series(),
            opening_range_extension: series(),
            calendar_seasonality_baseline: series(),
        }
    }

    /// Computes the session and calendar readings under the open convention.
    #[must_use]
    pub fn compute(candles: &[Candle], readings: &Readings, config: &SessionConfig) -> Self {
        Self::compute_with_convention(candles, readings, config, 0, TimestampConvention::Open)
    }

    /// Computes the session and calendar readings under an explicit timestamp
    /// convention.
    ///
    /// `timeframe_secs` is the bar interval; a close-convention timestamp is
    /// converted to the bar start before the local session clock is derived,
    /// so open- and close-convention copies of the same bars select the same
    /// session membership and baselines.
    #[must_use]
    pub fn compute_with_convention(
        candles: &[Candle],
        readings: &Readings,
        config: &SessionConfig,
        timeframe_secs: u64,
        convention: TimestampConvention,
    ) -> Self {
        let len = candles.len();
        if config.validate().is_err() {
            return Self::empty(len);
        }
        let interval = i64::try_from(timeframe_secs).unwrap_or(i64::MAX);
        let mut session_code = vec![Some(0.0); len];
        let mut session_age = vec![None; len];
        let mut opening_range_high = vec![None; len];
        let mut opening_range_low = vec![None; len];
        let mut opening_range_atr = vec![None; len];
        let mut session_range_atr = vec![None; len];
        let mut session_vwap = vec![None; len];
        let mut overnight_return = vec![None; len];
        let mut intraday_return = vec![None; len];
        let mut calendar_bucket = vec![None; len];
        let mut time_of_day_baseline = vec![None; len];
        let mut session_opening_gap = vec![None; len];
        let mut session_overlap = vec![None; len];
        let mut opening_range_extension = vec![None; len];
        let mut calendar_seasonality_baseline = vec![None; len];
        let mut days: BTreeMap<i64, DayState> = BTreeMap::new();
        let mut last_session_close: Option<f64> = None;
        let mut previous_day_range: Option<(f64, f64)> = None;
        let mut last_day: Option<i64> = None;
        let mut slot_ranges: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
        let mut bucket_ranges: BTreeMap<i64, Vec<f64>> = BTreeMap::new();
        for bar in 0..len {
            let candle = candles[bar];
            let bar_start = convention.bar_start(candle.timestamp(), interval);
            let local = bar_start + offset_seconds(bar_start, config.zone);
            let day = local.div_euclid(86_400);
            let hour = (local.rem_euclid(86_400) / 3_600) as u32;
            let (_, month, _) = civil_from_days(day);
            let weekday = (day + 4).rem_euclid(7) as f64;
            let bucket = (weekday * 100.0 + month as f64) as i64;
            calendar_bucket[bar] = Some(weekday * 100.0 + month as f64);
            let atr = readings.atr14.get(bar).filter(|atr| *atr > 0.0);
            if let Some(atr) = atr {
                let range_atr = (candle.high() - candle.low()) / atr;
                let slot = local.rem_euclid(86_400);
                let slot_history = slot_ranges.entry(slot).or_default();
                if slot_history.len() >= config.time_of_day_min {
                    let window = config.time_of_day_window.max(1);
                    let start = slot_history.len().saturating_sub(window);
                    let count = slot_history.len() - start;
                    if count > 0 {
                        let sum: f64 = slot_history[start..].iter().sum();
                        time_of_day_baseline[bar] = Some(sum / count as f64);
                    }
                }
                slot_history.push(range_atr);
                let bucket_history = bucket_ranges.entry(bucket).or_default();
                if bucket_history.len() >= config.seasonality_min {
                    let window = config.seasonality_window.max(1);
                    let start = bucket_history.len().saturating_sub(window);
                    let count = bucket_history.len() - start;
                    if count > 0 {
                        let sum: f64 = bucket_history[start..].iter().sum();
                        calendar_seasonality_baseline[bar] = Some(sum / count as f64);
                    }
                }
                bucket_history.push(range_atr);
            }
            if hour < config.start_hour || hour >= config.end_hour {
                continue;
            }
            if last_day != Some(day) {
                if let Some(prior_day) = last_day
                    && let Some(prior) = days.get(&prior_day)
                {
                    previous_day_range = Some((prior.low, prior.high));
                }
                last_day = Some(day);
            }
            let state = days.entry(day).or_insert_with(|| DayState {
                open: candle.open(),
                high: candle.high(),
                low: candle.low(),
                opening_high: f64::NEG_INFINITY,
                opening_low: f64::INFINITY,
                bars: 0,
                overnight: None,
                opening_gap: None,
                vwap_weighted: 0.0,
                vwap_volume: 0.0,
                volume_complete: true,
            });
            if state.bars == 0 {
                state.open = candle.open();
                state.high = candle.high();
                state.low = candle.low();
                if let (Some(previous), Some(atr)) = (last_session_close, atr) {
                    state.overnight = Some((candle.open() - previous) / atr);
                    state.opening_gap = Some((candle.open() - previous) / atr);
                }
            }
            if state.bars < config.opening_range_bars {
                state.opening_high = state.opening_high.max(candle.high());
                state.opening_low = state.opening_low.min(candle.low());
            }
            state.high = state.high.max(candle.high());
            state.low = state.low.min(candle.low());
            state.bars = state.bars.saturating_add(1);
            // A missing volume is not a zero volume. Once the session has one
            // missing bar, the anchored VWAP is unavailable for the rest of the
            // session rather than being built from a fabricated zero.
            let typical = (candle.high() + candle.low() + candle.close()) / 3.0;
            if let Some(volume) = candle.volume() {
                state.vwap_weighted += typical * volume;
                state.vwap_volume += volume;
            } else {
                state.volume_complete = false;
            }
            let values = result_values(state, candle, atr);
            session_code[bar] = Some(1.0);
            session_age[bar] = values.age;
            opening_range_high[bar] = values.opening_high;
            opening_range_low[bar] = values.opening_low;
            opening_range_atr[bar] = values.opening_atr;
            session_range_atr[bar] = values.session_atr;
            if state.volume_complete && state.vwap_volume > 0.0 {
                session_vwap[bar] = Some(state.vwap_weighted / state.vwap_volume);
            }
            overnight_return[bar] = state.overnight;
            intraday_return[bar] = values.intraday;
            session_opening_gap[bar] = state.opening_gap;
            if let Some((prev_low, prev_high)) = previous_day_range {
                let overlap = (state.high.min(prev_high) - state.low.max(prev_low)).max(0.0);
                let smaller = (state.high - state.low).min(prev_high - prev_low);
                if smaller > 0.0 {
                    session_overlap[bar] = Some(overlap / smaller);
                }
            }
            // The extension is defined against a completed opening range. Age
            // is the zero-based session bar, so the first available bar is the
            // one whose age reaches `opening_range_bars`.
            let opening_range_complete = state.bars.saturating_sub(1) >= config.opening_range_bars;
            if opening_range_complete
                && let (Some(open_high), Some(open_low), Some(atr)) =
                    (values.opening_high, values.opening_low, atr)
            {
                let extension = if candle.close() > open_high {
                    (candle.close() - open_high) / atr
                } else if candle.close() < open_low {
                    (candle.close() - open_low) / atr
                } else {
                    0.0
                };
                opening_range_extension[bar] = Some(extension);
            }
            last_session_close = Some(candle.close());
        }
        Self {
            session_code: ReadingSeries::new(session_code),
            session_age: ReadingSeries::new(session_age),
            opening_range_high: ReadingSeries::new(opening_range_high),
            opening_range_low: ReadingSeries::new(opening_range_low),
            opening_range_atr: ReadingSeries::new(opening_range_atr),
            session_range_atr: ReadingSeries::new(session_range_atr),
            session_vwap: ReadingSeries::new(session_vwap),
            overnight_return: ReadingSeries::new(overnight_return),
            intraday_return: ReadingSeries::new(intraday_return),
            calendar_bucket: ReadingSeries::new(calendar_bucket),
            time_of_day_baseline: ReadingSeries::new(time_of_day_baseline),
            session_opening_gap: ReadingSeries::new(session_opening_gap),
            session_overlap: ReadingSeries::new(session_overlap),
            opening_range_extension: ReadingSeries::new(opening_range_extension),
            calendar_seasonality_baseline: ReadingSeries::new(calendar_seasonality_baseline),
        }
    }
}

struct DayState {
    open: f64,
    high: f64,
    low: f64,
    opening_high: f64,
    opening_low: f64,
    bars: usize,
    overnight: Option<f64>,
    opening_gap: Option<f64>,
    vwap_weighted: f64,
    vwap_volume: f64,
    volume_complete: bool,
}

struct Values {
    age: Option<f64>,
    opening_high: Option<f64>,
    opening_low: Option<f64>,
    opening_atr: Option<f64>,
    session_atr: Option<f64>,
    intraday: Option<f64>,
}

fn result_values(state: &DayState, candle: Candle, atr: Option<f64>) -> Values {
    // The age is bars since the session opened, so a 15-minute series and an
    // hourly series both count bars rather than clock hours.
    let age = Some(state.bars.saturating_sub(1) as f64);
    let opening_high = state.opening_high.is_finite().then_some(state.opening_high);
    let opening_low = state.opening_low.is_finite().then_some(state.opening_low);
    let opening_atr = opening_high
        .zip(opening_low)
        .zip(atr)
        .map(|((high, low), atr)| (high - low) / atr);
    let session_atr = atr.map(|atr| (state.high - state.low) / atr);
    let intraday = atr.map(|atr| (candle.close() - state.open) / atr);
    Values {
        age,
        opening_high,
        opening_low,
        opening_atr,
        session_atr,
        intraday,
    }
}

/// Returns the local session day containing a bar timestamp, or `None`
/// outside the configured session hours.
///
/// The volume-profile session scope uses this shared calendar rule so its
/// session boundaries agree with the session readings.
pub(crate) fn session_bucket(timestamp: i64, config: &SessionConfig) -> Option<i64> {
    let local = timestamp + offset_seconds(timestamp, config.zone);
    let hour = (local.rem_euclid(86_400) / 3_600) as u32;
    if hour < config.start_hour || hour >= config.end_hour {
        return None;
    }
    Some(local.div_euclid(86_400))
}

fn offset_seconds(timestamp: i64, zone: SessionZone) -> i64 {
    match zone {
        SessionZone::Utc => 0,
        SessionZone::London => {
            let day = timestamp.div_euclid(86_400);
            let (year, _, _) = civil_from_days(day);
            let start = days_from_civil(year, 3, last_sunday(year, 3)) * 86_400 + 3_600;
            let end = days_from_civil(year, 10, last_sunday(year, 10)) * 86_400 + 3_600;
            if timestamp >= start && timestamp < end {
                3_600
            } else {
                0
            }
        }
        SessionZone::NewYork => {
            let day = timestamp.div_euclid(86_400);
            let (year, _, _) = civil_from_days(day);
            let start = days_from_civil(year, 3, nth_sunday(year, 3, 2)) * 86_400 + 7 * 3_600;
            let end = days_from_civil(year, 11, nth_sunday(year, 11, 1)) * 86_400 + 6 * 3_600;
            if timestamp >= start && timestamp < end {
                -4 * 3_600
            } else {
                -5 * 3_600
            }
        }
    }
}

fn last_sunday(year: i64, month: u32) -> u32 {
    let last = days_in_month(year, month);
    let day = days_from_civil(year, month, last);
    let weekday = (day + 4).rem_euclid(7) as u32;
    last - weekday
}

fn nth_sunday(year: i64, month: u32, n: u32) -> u32 {
    let first = days_from_civil(year, month, 1);
    let weekday = (first + 4).rem_euclid(7) as u32;
    let offset = (7 - weekday) % 7;
    1 + offset + 7 * (n - 1)
}

fn days_in_month(year: i64, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let days = days_from_civil(next_year, next_month, 1) - days_from_civil(year, month, 1);
    days as u32
}

pub(crate) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (year + i64::from(month <= 2), month, day)
}

pub(crate) fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = (year - era * 400) as u64;
    let mp = if month > 2 { month - 3 } else { month + 9 } as u64;
    let doy = (153 * mp + 2) / 5 + day as u64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

#[cfg(test)]
mod tests {
    use super::{SessionConfig, SessionReadings, SessionZone, days_from_civil, offset_seconds};
    use crate::readings::{Readings, ReadingsConfig};
    use quantrule_data::{Candle, TimestampConvention};

    fn timestamp(year: i64, month: u32, day: u32, hour: u32) -> i64 {
        days_from_civil(year, month, day) * 86_400 + i64::from(hour) * 3_600
    }

    fn candle(index: usize, ts: i64, open: f64, high: f64, low: f64, close: f64) -> Candle {
        Candle::new(index as u64, ts, open, high, low, close, Some(10.0)).expect("candle")
    }

    #[test]
    fn london_dst_starts_and_ends_at_the_right_utc_hour() {
        assert_eq!(
            offset_seconds(timestamp(2024, 3, 31, 0), SessionZone::London),
            0
        );
        assert_eq!(
            offset_seconds(timestamp(2024, 3, 31, 1), SessionZone::London),
            3_600
        );
        assert_eq!(
            offset_seconds(timestamp(2024, 10, 27, 0), SessionZone::London),
            3_600
        );
        assert_eq!(
            offset_seconds(timestamp(2024, 10, 27, 1), SessionZone::London),
            0
        );
    }

    #[test]
    fn new_york_dst_starts_and_ends_at_the_right_utc_hour() {
        assert_eq!(
            offset_seconds(timestamp(2024, 3, 10, 6), SessionZone::NewYork),
            -5 * 3_600
        );
        assert_eq!(
            offset_seconds(timestamp(2024, 3, 10, 7), SessionZone::NewYork),
            -4 * 3_600
        );
        assert_eq!(
            offset_seconds(timestamp(2024, 11, 3, 5), SessionZone::NewYork),
            -4 * 3_600
        );
        assert_eq!(
            offset_seconds(timestamp(2024, 11, 3, 6), SessionZone::NewYork),
            -5 * 3_600
        );
    }

    #[test]
    fn london_session_and_opening_range() {
        let mut candles = Vec::new();
        for hour in 8..12 {
            let ts = timestamp(2024, 1, 15, hour);
            candles.push(candle(
                candles.len(),
                ts,
                100.0 + f64::from(hour - 8),
                101.0 + f64::from(hour - 8),
                99.0 + f64::from(hour - 8),
                100.5 + f64::from(hour - 8),
            ));
        }
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let readings = SessionReadings::compute(&candles, &readings, &SessionConfig::london());
        assert_eq!(readings.session_code.get(0), Some(1.0));
        assert_eq!(readings.session_age.get(0), Some(0.0));
        assert_eq!(
            readings.session_vwap.get(0),
            Some((101.0 + 99.0 + 100.5) / 3.0)
        );
        assert_eq!(readings.opening_range_high.get(1), Some(102.0));
        assert!(readings.session_range_atr.get(3).is_none());
        assert_eq!(readings.calendar_bucket.get(0), Some(101.0));
    }

    fn two_day_series() -> Vec<Candle> {
        let mut candles = Vec::new();
        let mut previous: f64 = 100.0;
        for index in 0..48 {
            let close = 100.0 + index as f64 * 0.5;
            let open = previous;
            let high = open.max(close) + 0.5;
            let low = open.min(close) - 0.5;
            candles.push(candle(
                index,
                timestamp(2024, 1, 15, 0) + index as i64 * 3_600,
                open,
                high,
                low,
                close,
            ));
            previous = close;
        }
        candles
    }

    #[test]
    fn a_missing_volume_makes_the_session_vwap_unavailable() {
        let mut candles = two_day_series();
        let source = candles[10];
        candles[10] = Candle::new(
            source.series_index(),
            source.timestamp(),
            source.open(),
            source.high(),
            source.low(),
            source.close(),
            None,
        )
        .expect("the no-volume candle is valid");
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let sessions = SessionReadings::compute(&candles, &readings, &SessionConfig::london());

        assert!(
            sessions.session_vwap.get(9).is_some(),
            "the VWAP is available before the missing bar"
        );
        assert_eq!(sessions.session_vwap.get(10), None);
        assert_eq!(sessions.session_vwap.get(15), None);
        assert!(
            sessions.session_vwap.get(32).is_some(),
            "the next session starts a fresh VWAP"
        );
    }

    #[test]
    fn outside_session_is_zero_and_inside_is_one() {
        let candles = two_day_series();
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let sessions = SessionReadings::compute(&candles, &readings, &SessionConfig::london());
        assert_eq!(sessions.session_code.get(0), Some(0.0));
        assert_eq!(sessions.session_code.get(8), Some(1.0));
    }

    #[test]
    fn overnight_and_intraday_returns_read_the_session() {
        let candles = two_day_series();
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let sessions = SessionReadings::compute(&candles, &readings, &SessionConfig::london());
        let overnight = sessions
            .overnight_return
            .get(32)
            .expect("day two overnight return");
        assert!(overnight > 0.0, "overnight {overnight}");
        let intraday = sessions
            .intraday_return
            .get(39)
            .expect("day two intraday return");
        let atr = readings.atr14.get(39).expect("ATR at the session close");
        let expected = (candles[39].close() - candles[32].open()) / atr;
        assert!((intraday - expected).abs() < 1e-9);
    }

    #[test]
    fn session_range_reads_the_session_high_low() {
        let candles = two_day_series();
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let sessions = SessionReadings::compute(&candles, &readings, &SessionConfig::london());
        let value = sessions
            .session_range_atr
            .get(39)
            .expect("day two session range");
        let high = (32..=39)
            .map(|bar| candles[bar].high())
            .fold(f64::NEG_INFINITY, f64::max);
        let low = (32..=39)
            .map(|bar| candles[bar].low())
            .fold(f64::INFINITY, f64::min);
        let atr = readings.atr14.get(39).expect("ATR at the session close");
        assert!((value - (high - low) / atr).abs() < 1e-9);
    }

    #[test]
    fn time_of_day_baseline_uses_the_session_local_clock_across_dst() {
        // Before the London DST change, local noon is 12:00 UTC; after it,
        // local noon is 11:00 UTC. A UTC-slot implementation would see no
        // prior 11:00 UTC observations and return None on the final bar.
        let base = timestamp(2024, 2, 20, 0);
        let dst = timestamp(2024, 3, 31, 0);
        let mut candles = Vec::new();
        for day in 0..42_i64 {
            let day_start = base + day * 86_400;
            let hour = if day_start >= dst { 11 } else { 12 };
            let ts = day_start + hour * 3_600;
            candles.push(candle(candles.len(), ts, 100.0, 101.0, 99.0, 100.5));
        }
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let sessions = SessionReadings::compute(&candles, &readings, &SessionConfig::london());
        let last = candles.len() - 1;
        assert!(
            sessions.time_of_day_baseline.get(last).is_some(),
            "the local-noon baseline must publish after the DST shift"
        );
    }

    #[test]
    fn invalid_session_config_is_rejected_and_computes_nulls_without_nan() {
        let mut zero_range = SessionConfig::london();
        assert_eq!(zero_range.validate(), Ok(()));
        zero_range.opening_range_bars = 0;
        assert!(zero_range.validate().is_err());
        let mut zero_min = SessionConfig::london();
        zero_min.time_of_day_min = 0;
        assert!(zero_min.validate().is_err());
        let mut zero_seasonality = SessionConfig::london();
        zero_seasonality.seasonality_min = 0;
        assert!(zero_seasonality.validate().is_err());
        let mut bad_hours = SessionConfig::london();
        bad_hours.start_hour = 16;
        bad_hours.end_hour = 8;
        assert!(bad_hours.validate().is_err());
        let mut nan_sweep = SessionConfig::london();
        nan_sweep.sweep_atr = f64::NAN;
        assert!(nan_sweep.validate().is_err());

        let candles = vec![candle(
            0,
            timestamp(2024, 1, 15, 8),
            100.0,
            101.0,
            99.0,
            100.5,
        )];
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        for config in [zero_range, zero_min, zero_seasonality, bad_hours] {
            let sessions = SessionReadings::compute(&candles, &readings, &config);
            for series in [
                &sessions.session_code,
                &sessions.session_age,
                &sessions.time_of_day_baseline,
                &sessions.calendar_seasonality_baseline,
                &sessions.session_vwap,
            ] {
                assert_eq!(series.len(), 1);
                assert!(
                    series.get(0).is_none_or(f64::is_finite),
                    "an invalid session config published a non-finite value"
                );
            }
            assert_eq!(sessions.session_code.get(0), None);
        }
    }

    #[test]
    fn close_convention_session_readings_match_open_convention() {
        let start = timestamp(2024, 1, 15, 0);
        let mut open_candles = Vec::new();
        let mut close_candles = Vec::new();
        for index in 0..72_usize {
            let open = 100.0 + (index as f64 * 0.2).sin();
            let close = open + 0.25;
            let high = open.max(close) + 0.4;
            let low = open.min(close) - 0.4;
            let ts = start + index as i64 * 3_600;
            open_candles.push(candle(index, ts, open, high, low, close));
            close_candles.push(candle(index, ts + 3_600, open, high, low, close));
        }
        let open_readings = Readings::compute_with_config(&open_candles, &ReadingsConfig::DEFAULT);
        let close_readings =
            Readings::compute_with_config(&close_candles, &ReadingsConfig::DEFAULT);
        let open_sessions = SessionReadings::compute_with_convention(
            &open_candles,
            &open_readings,
            &SessionConfig::london(),
            3_600,
            TimestampConvention::Open,
        );
        let close_sessions = SessionReadings::compute_with_convention(
            &close_candles,
            &close_readings,
            &SessionConfig::london(),
            3_600,
            TimestampConvention::Close,
        );
        assert_eq!(open_sessions, close_sessions);
    }
}
