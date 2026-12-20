//! The flat per-timeframe indicator/event report.
//!
//! This projection is the flat per-timeframe view: readings, discrete states,
//! confirmed levels, events, progression, and context. It carries no axis value, no
//! consensus, and no cross-timeframe aggregate. The report is a pure projection
//! of a completed [`crate::run::ModelRun`]; it never recomputes a reading or an
//! event.

use crate::calendar::TradingCalendar;
use crate::elpm::{ElpmBarOutput, OUT_OF_RANGE_COUNT, READING_COUNT};
use crate::events::{EventRecord, EventType};
use crate::levels::ConfirmedLevel;
use crate::progression::{ProgressionBar, ProgressionLeg};
use crate::readings::{PivotKind, PivotScale};
use crate::run::ModelRun;
use crate::timeframe::TimeframeModel;

/// The flat report across the configured ladder.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatReport {
    /// One timeframe report per ladder member, ascending in seconds.
    pub timeframes: Vec<FlatTimeframe>,
}

/// The ELPM latest-bar summary carried by an ELPM model report.
///
/// It carries the fixed readings and accounting fields plus a reference to the
/// separate distribution artifact, never the full sparse distribution inline.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatElpm {
    /// The ELPM report variant schema token.
    pub schema: &'static str,
    /// The as-of bar index.
    pub as_of_bar_index: usize,
    /// The as-of bar timestamp.
    pub as_of_timestamp: i64,
    /// Whether the complete source window was evaluated.
    pub available: bool,
    /// Stable numeric unavailable reason code, or none when available.
    pub unavailable_reason_code: Option<u8>,
    /// Stable numeric destination coverage code, or none when unavailable.
    pub distribution_coverage_code: Option<u8>,
    /// Completed-bar reference close when available.
    pub reference_close: Option<f64>,
    /// First source-window bar index when available.
    pub window_start_bar_index: Option<usize>,
    /// Last source-window bar index when available.
    pub window_end_bar_index: Option<usize>,
    /// The 70 fixed band readings; null unavailable, never zero.
    pub readings: [Option<u128>; READING_COUNT],
    /// The 10 fixed out-of-range accounting fields.
    pub out_of_range: [Option<u128>; OUT_OF_RANGE_COUNT],
    /// Relative reference to the separate distribution artifact.
    pub distribution_reference: &'static str,
}

/// The ELPM flat report schema token.
///
/// It is distinct from the shared reporting API view schema
/// (`quantrule.elpm-report/v1`) because the flat summary carries arrays of
/// mass strings and a distribution artifact reference, while the reporting
/// view carries named fields and the in-grid distribution rows.
pub const ELPM_FLAT_REPORT_SCHEMA: &str = "quantrule.elpm-flat-report/v1";

/// One timeframe's flat report.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatTimeframe {
    /// The source timeframe in seconds.
    pub timeframe_secs: u64,
    /// The number of closed bars.
    pub bars: usize,
    /// The expected bars over the closed span.
    pub expected_bars: usize,
    /// The missing bars over the closed span.
    pub missing_bars: usize,
    /// `bars / expected_bars` in `0..=1`, or `None`.
    pub coverage_share: Option<f64>,
    /// The expected bars inside the declared trading session, or zero.
    pub session_expected_bars: usize,
    /// The missing bars inside the declared trading session, or zero.
    pub session_missing_bars: usize,
    /// `bars / session_expected_bars` in `0..=1`, or `None`.
    pub session_coverage_share: Option<f64>,
    /// The first closed bar's open time, or `None`.
    pub first_open_time: Option<i64>,
    /// The last closed bar's open time, or `None`.
    pub last_open_time: Option<i64>,
    /// The latest published reading/state/context snapshot, or `None`.
    pub latest: Option<FlatLatest>,
    /// Every confirmed level, in confirmation order.
    pub levels: Vec<FlatLevel>,
    /// Event counts and the most recent records.
    pub events: FlatEventSeries,
    /// The latest progression leg at each scale.
    pub progression: Option<FlatProgression>,
    /// The ELPM latest-bar summary for an ELPM-scoped run.
    pub elpm: Option<FlatElpm>,
}

/// The latest flat snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatLatest {
    /// The zero-based bar position.
    pub bar_index: usize,
    /// The bar's UTC open time.
    pub open_time: i64,
    /// The scalar readings.
    pub readings: FlatReadings,
    /// The discrete indicator states.
    pub states: FlatStates,
    /// Volatility and participation context.
    pub context: FlatContext,
}

/// The scalar readings at the latest bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatReadings {
    /// The fast EMA.
    pub ema_fast: Option<f64>,
    /// The middle EMA.
    pub ema_mid: Option<f64>,
    /// The slow EMA.
    pub ema_slow: Option<f64>,
    /// The RSI.
    pub rsi: Option<f64>,
    /// The ATR.
    pub atr: Option<f64>,
    /// The relative volume.
    pub rvol: Option<f64>,
    /// The MACD line.
    pub macd_line: Option<f64>,
    /// The MACD signal.
    pub macd_signal: Option<f64>,
    /// The MACD histogram.
    pub macd_histogram: Option<f64>,
    /// Average Directional Index.
    pub adx: Option<f64>,
    /// Positive directional indicator.
    pub di_plus: Option<f64>,
    /// Negative directional indicator.
    pub di_minus: Option<f64>,
    /// Rate of change over the momentum window.
    pub roc: Option<f64>,
    /// ATR-normalized momentum.
    pub momentum_atr: Option<f64>,
    /// Change in ATR-normalized momentum over the slope window.
    pub momentum_atr_slope: Option<f64>,
    /// Upward share of the absolute close-to-close movement.
    pub upside_share: Option<f64>,
    /// `upside_share - 0.5`.
    pub volatility_asymmetry: Option<f64>,
    /// Mean adverse close-to-close move in ATR units.
    pub downside_risk: Option<f64>,
}

/// The discrete indicator states at the latest bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatStates {
    /// +1 fast > mid > slow, -1 fast < mid < slow, 0 otherwise.
    pub ema_stack: Option<i8>,
    /// -1 rsi < 30, +1 rsi > 70, 0 otherwise.
    pub rsi_zone: Option<i8>,
    /// +1 line > signal, -1 line < signal, 0 equal.
    pub macd_state: Option<i8>,
    /// +1 histogram > 0, -1 histogram < 0, 0 equal.
    pub macd_histogram_state: Option<i8>,
    /// 1 ADX at or above its threshold, 0 below, null unavailable.
    pub adx_regime: Option<i8>,
    /// Sign of the ADX change over the configured lookback.
    pub adx_slope: Option<i8>,
    /// Sign of `+DI - -DI`.
    pub di_state: Option<i8>,
    /// Relative-volume regime: -1 below 1.4, 0 from 1.4 to 2.0, +1 at or above 2.0.
    pub rvol_regime: Option<i8>,
    /// Volatility regime: 0 compressed, 1 normal, 2 expanded.
    pub vol_regime: Option<i8>,
    /// Confirmed structure at the configured pivot scale: +1 higher highs and
    /// higher lows, -1 lower highs and lower lows, 0 mixed or unavailable.
    pub structure_state: Option<i8>,
    /// Downside-risk regime: 1 low, 2 normal, 3 high.
    pub risk_regime: Option<i8>,
}

/// The volatility and participation context.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatContext {
    /// ATR / SMA(ATR, 20).
    pub atr_ratio: Option<f64>,
    /// Volume / SMA(volume, 20).
    pub rvol_ratio: Option<f64>,
    /// 1 expanding, 2 coiling, 3 settling, 4 high-range/low-participation.
    pub context_code: Option<u8>,
}

/// One confirmed level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatLevel {
    /// The stable reference code.
    pub reference_code: u32,
    /// 1 minor, 2 major.
    pub scale_code: u8,
    /// +1 swing high, -1 swing low.
    pub kind_code: i8,
    /// The level price.
    pub price: f64,
    /// The bar the extreme occurred on.
    pub occurred_bar_index: usize,
    /// The first bar the level became knowable.
    pub available_bar_index: usize,
    /// `(latest close - level) / latest ATR`, or `None`.
    pub distance_atr: Option<f64>,
}

/// Event counts and the most recent event records.
///
/// The core counts cover the v4 event domain (`source_code < 19`). The extended
/// counts cover the extended-source events that `events.csv` publishes in the
/// same bundle, so a reader can see both domains without changing the historical
/// core bins.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatEventSeries {
    /// The core event count (`source_code < 19`). `report.json` publishes the
    /// explicit `core_total` key and keeps `total` as the legacy key.
    pub total: usize,
    /// Counts by type in Level, Divergence, Signal order.
    pub by_type: [usize; 3],
    /// Counts by subtype.
    pub by_subtype: FlatSubtypeCounts,
    /// The latest event per type and subtype, sorted by type then subtype.
    pub latest: Vec<FlatEvent>,
    /// The most recent records, oldest first.
    pub recent: Vec<FlatEvent>,
    /// The extended event count (`source_code >= 19`).
    pub extended_total: usize,
    /// Extended counts by type in Level, Divergence, Signal order.
    pub extended_by_type: [usize; 3],
    /// Extended counts by source code, ascending.
    pub extended_by_source: Vec<FlatSourceCount>,
}

/// One extended-source event count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlatSourceCount {
    /// The stable source code.
    pub source_code: u16,
    /// The number of extended events from that source.
    pub count: usize,
}

/// Counts by event subtype.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlatSubtypeCounts {
    /// Level subtypes 1..3: test, cross, break.
    pub level: [usize; 3],
    /// Divergence subtypes 1..4.
    pub divergence: [usize; 4],
    /// Signal subtype counts, indexed by `subtype_code - 1`. The known v4
    /// subtypes 1..=9 and 24 have their own bins; codes 10..=23 are reserved for
    /// the extended families and remain zero in the v4 report domain.
    pub signal: [usize; 24],
    /// A record with an unknown subtype.
    pub other: usize,
}

/// One flat event record.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatEvent {
    /// The event type code.
    pub event_type_code: u8,
    /// The event subtype code.
    pub subtype_code: u8,
    /// The stable source code.
    pub source_code: u16,
    /// The source timeframe in seconds.
    pub timeframe_secs: u64,
    /// The bar the relationship describes.
    pub occurred_bar_index: usize,
    /// The first bar the event became knowable.
    pub available_bar_index: usize,
    /// -1 bearish, 0 neutral, +1 bullish.
    pub direction_code: i8,
    /// The level or series reference, when applicable.
    pub reference_code: Option<u32>,
    /// The main measured value.
    pub primary_value: Option<f64>,
    /// The compared value.
    pub reference_value: Option<f64>,
    /// Fraction of the event's required measured values that are present.
    pub data_completeness: Option<f64>,
}

/// The latest progression leg at each scale.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatProgression {
    /// The published leg's progress.
    pub progress: Option<f64>,
    /// The published leg's stage.
    pub stage_code: Option<i8>,
    /// The published leg's direction.
    pub leg_direction: Option<i8>,
    /// The published leg's scale.
    pub leg_scale_code: Option<u8>,
    /// The published leg.
    pub published: Option<FlatLeg>,
    /// The minor leg.
    pub minor: Option<FlatLeg>,
    /// The major leg.
    pub major: Option<FlatLeg>,
}

/// One progression leg.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatLeg {
    /// The creation-order identifier.
    pub leg_id: u64,
    /// The timeframe in seconds.
    pub timeframe_secs: Option<u64>,
    /// 1 minor, 2 major.
    pub scale_code: u8,
    /// The origin price.
    pub origin_price: f64,
    /// The origin bar.
    pub origin_occurred_at: usize,
    /// The origin availability bar.
    pub origin_available_at: Option<usize>,
    /// 1 when the origin is confirmed.
    pub origin_confirmed_code: u8,
    /// +1 upward, -1 downward.
    pub direction_code: i8,
    /// The target price.
    pub target_price: Option<f64>,
    /// 1 structural, 2 ATR fallback.
    pub target_basis_code: Option<u8>,
    /// The target revision count.
    pub target_version: u32,
    /// 1 when the target is stable.
    pub target_stable_code: u8,
    /// The progress fraction.
    pub progress: Option<f64>,
    /// The price displacement.
    pub displacement_price: Option<f64>,
    /// The ATR displacement.
    pub displacement_atr: Option<f64>,
    /// 0 forming, 1 active, 2 completed, 3 invalidated, 4 superseded.
    pub lifecycle_code: u8,
    /// The ordinal stage.
    pub stage_code: Option<i8>,
    /// 1 when the target was reached.
    pub target_reached_code: Option<u8>,
}

/// The maximum number of recent events kept in the JSON report.
pub const RECENT_EVENT_LIMIT: usize = 200;

impl FlatElpm {
    /// Builds the latest-bar summary from one ELPM output.
    fn from_output(bar_index: usize, timestamp: i64, output: &ElpmBarOutput) -> Self {
        match output {
            ElpmBarOutput::Unavailable(reason) => Self {
                schema: ELPM_FLAT_REPORT_SCHEMA,
                as_of_bar_index: bar_index,
                as_of_timestamp: timestamp,
                available: false,
                unavailable_reason_code: Some(reason.code()),
                distribution_coverage_code: None,
                reference_close: None,
                window_start_bar_index: None,
                window_end_bar_index: None,
                readings: [None; READING_COUNT],
                out_of_range: [None; OUT_OF_RANGE_COUNT],
                distribution_reference: "distribution.ndjson",
            },
            ElpmBarOutput::Available(result) => Self {
                schema: ELPM_FLAT_REPORT_SCHEMA,
                as_of_bar_index: bar_index,
                as_of_timestamp: timestamp,
                available: true,
                unavailable_reason_code: None,
                distribution_coverage_code: Some(result.pressure.coverage.code()),
                reference_close: Some(result.reference_close),
                window_start_bar_index: Some(result.window_start_bar_index),
                window_end_bar_index: Some(result.window_end_bar_index),
                readings: std::array::from_fn(|index| Some(result.pressure.readings[index])),
                out_of_range: std::array::from_fn(|index| {
                    Some(result.pressure.out_of_range[index])
                }),
                distribution_reference: "distribution.ndjson",
            },
        }
    }
}

impl FlatReport {
    /// Projects a completed model run onto the flat report with a 24×7 calendar.
    #[must_use]
    pub fn compute(run: &ModelRun, ladder: &[u64]) -> Self {
        Self::compute_with_session(run, ladder, &TradingCalendar::always())
    }

    /// Projects a completed model run onto the flat report with a declared calendar.
    #[must_use]
    pub fn compute_with_session(
        run: &ModelRun,
        ladder: &[u64],
        calendar: &TradingCalendar,
    ) -> Self {
        let mut ladder = ladder.to_vec();
        ladder.sort_unstable();
        ladder.dedup();
        let timeframes = ladder
            .iter()
            .map(|&timeframe_secs| {
                run.timeframe(timeframe_secs).map_or_else(
                    || FlatTimeframe::absent(timeframe_secs),
                    |timeframe| FlatTimeframe::compute(timeframe, calendar),
                )
            })
            .collect();
        Self { timeframes }
    }
}

impl FlatTimeframe {
    fn compute(timeframe: &TimeframeModel, calendar: &TradingCalendar) -> Self {
        let bars = timeframe.len();
        let first_open_time = timeframe.candle(0).map(|candle| candle.timestamp());
        let last_open_time = timeframe
            .candle(bars.saturating_sub(1))
            .map(|candle| candle.timestamp());
        let (expected_bars, missing_bars, coverage_share) = coverage(
            bars,
            first_open_time,
            last_open_time,
            timeframe.timeframe_secs(),
        );
        let (session_expected_bars, session_missing_bars, session_coverage_share) =
            session_coverage(
                bars,
                first_open_time,
                last_open_time,
                timeframe.timeframe_secs(),
                calendar,
            );
        let latest = bars.checked_sub(1).and_then(|bar| {
            let candle = timeframe.candle(bar)?;
            let readings = timeframe.readings();
            let extended = timeframe.extended();
            let context = timeframe.context().get(bar)?;
            let macd = timeframe.macd();
            let adx = timeframe.adx();
            let adx_state = timeframe.adx_state(bar);
            Some(FlatLatest {
                bar_index: bar,
                open_time: candle.timestamp(),
                readings: FlatReadings {
                    ema_fast: readings.ema20.get(bar),
                    ema_mid: readings.ema50.get(bar),
                    ema_slow: readings.ema200.get(bar),
                    rsi: readings.rsi14.get(bar),
                    atr: readings.atr14.get(bar),
                    rvol: readings.rvol20.get(bar),
                    macd_line: macd.line.get(bar),
                    macd_signal: macd.signal.get(bar),
                    macd_histogram: macd.histogram.get(bar),
                    adx: adx.adx.get(bar),
                    di_plus: adx.di_plus.get(bar),
                    di_minus: adx.di_minus.get(bar),
                    roc: extended.roc.get(bar),
                    momentum_atr: extended.momentum_atr.get(bar),
                    momentum_atr_slope: extended.momentum_atr_slope.get(bar),
                    upside_share: extended.upside_share.get(bar),
                    volatility_asymmetry: extended.volatility_asymmetry.get(bar),
                    downside_risk: extended.downside_risk.get(bar),
                },
                states: FlatStates {
                    ema_stack: ema_stack(
                        readings.ema20.get(bar),
                        readings.ema50.get(bar),
                        readings.ema200.get(bar),
                    ),
                    rsi_zone: readings.rsi14.get(bar).map(rsi_zone),
                    macd_state: macd_stack(macd.line.get(bar), macd.signal.get(bar)),
                    macd_histogram_state: macd.histogram.get(bar).map(sign_state),
                    adx_regime: adx_state.adx_regime,
                    adx_slope: adx_state.adx_slope,
                    di_state: adx_state.di_state,
                    rvol_regime: timeframe
                        .states_at(bar)
                        .and_then(|states| states.rvol_regime),
                    vol_regime: timeframe
                        .states_at(bar)
                        .and_then(|states| states.vol_regime),
                    structure_state: timeframe
                        .states_at(bar)
                        .and_then(|states| states.structure_state),
                    risk_regime: extended.risk_regime.get(bar).map(|value| value as i8),
                },
                context: FlatContext {
                    atr_ratio: context.atr_ratio,
                    rvol_ratio: context.rvol_ratio,
                    context_code: context.context_code,
                },
            })
        });
        let latest_close = latest.as_ref().and_then(|latest| {
            timeframe
                .candle(latest.bar_index)
                .map(|candle| candle.close())
        });
        let latest_atr = latest.as_ref().and_then(|latest| latest.readings.atr);
        let levels = timeframe
            .levels()
            .iter()
            .map(|level| FlatLevel::from_level(level, latest_close, latest_atr))
            .collect();
        // The core bins stay the v4 event domain; the extended sources (19+)
        // are counted in their own block so `total` is never presented as the
        // whole event set. DI, trend, and compression events stay in the core.
        let core: Vec<EventRecord> = timeframe
            .events()
            .iter()
            .filter(|event| event.source_code < 19)
            .copied()
            .collect();
        let events = FlatEventSeries::compute(&core, timeframe.extended_events().events());
        let progression = bars
            .checked_sub(1)
            .and_then(|bar| timeframe.progression().get(bar))
            .map(FlatProgression::from);
        let elpm = timeframe.elpm_outputs().and_then(|outputs| {
            let bar = bars.checked_sub(1)?;
            let output = outputs.get(bar)?;
            let timestamp = timeframe.candle(bar)?.timestamp();
            Some(FlatElpm::from_output(bar, timestamp, output))
        });
        Self {
            timeframe_secs: timeframe.timeframe_secs(),
            bars,
            expected_bars,
            missing_bars,
            coverage_share,
            session_expected_bars,
            session_missing_bars,
            session_coverage_share,
            first_open_time,
            last_open_time,
            latest,
            levels,
            events,
            progression,
            elpm,
        }
    }

    fn absent(timeframe_secs: u64) -> Self {
        Self {
            timeframe_secs,
            bars: 0,
            expected_bars: 0,
            missing_bars: 0,
            coverage_share: None,
            session_expected_bars: 0,
            session_missing_bars: 0,
            session_coverage_share: None,
            first_open_time: None,
            last_open_time: None,
            latest: None,
            levels: Vec::new(),
            events: FlatEventSeries::empty(),
            progression: None,
            elpm: None,
        }
    }
}

impl FlatLevel {
    fn from_level(level: &ConfirmedLevel, close: Option<f64>, atr: Option<f64>) -> Self {
        let distance_atr = match (close, atr) {
            (Some(close), Some(atr)) if atr > 0.0 => Some((close - level.price) / atr),
            _ => None,
        };
        Self {
            reference_code: level.reference_code,
            scale_code: match level.scale {
                PivotScale::Minor => 1,
                PivotScale::Major => 2,
            },
            kind_code: match level.kind {
                PivotKind::High => 1,
                PivotKind::Low => -1,
            },
            price: level.price,
            occurred_bar_index: level.occurred_at,
            available_bar_index: level.available_at,
            distance_atr,
        }
    }
}

impl FlatEventSeries {
    fn compute(core: &[EventRecord], extended: &[EventRecord]) -> Self {
        let mut by_type = [0_usize; 3];
        let mut by_subtype = FlatSubtypeCounts {
            level: [0; 3],
            divergence: [0; 4],
            signal: [0; 24],
            other: 0,
        };
        let mut latest: std::collections::BTreeMap<(u8, u8), FlatEvent> =
            std::collections::BTreeMap::new();
        for event in core {
            let type_code = event.event_type.code();
            if let Some(count) = by_type.get_mut(usize::from(type_code).saturating_sub(1)) {
                *count += 1;
            }
            let subtype = usize::from(event.event_subtype_code).saturating_sub(1);
            match event.event_type {
                EventType::Level => {
                    if let Some(count) = by_subtype.level.get_mut(subtype) {
                        *count += 1;
                    } else {
                        by_subtype.other += 1;
                    }
                }
                EventType::Divergence => {
                    if let Some(count) = by_subtype.divergence.get_mut(subtype) {
                        *count += 1;
                    } else {
                        by_subtype.other += 1;
                    }
                }
                EventType::Signal => {
                    if let Some(count) = by_subtype.signal.get_mut(subtype) {
                        *count += 1;
                    } else {
                        by_subtype.other += 1;
                    }
                }
            }
            latest.insert(
                (type_code, event.event_subtype_code),
                FlatEvent::from_record(event),
            );
        }
        let recent = core
            .iter()
            .rev()
            .take(RECENT_EVENT_LIMIT)
            .rev()
            .map(FlatEvent::from_record)
            .collect();
        let mut extended_by_type = [0_usize; 3];
        let mut by_source: std::collections::BTreeMap<u16, usize> =
            std::collections::BTreeMap::new();
        for event in extended {
            if let Some(count) =
                extended_by_type.get_mut(usize::from(event.event_type.code()).saturating_sub(1))
            {
                *count += 1;
            }
            *by_source.entry(event.source_code).or_default() += 1;
        }
        Self {
            total: core.len(),
            by_type,
            by_subtype,
            latest: latest.into_values().collect(),
            recent,
            extended_total: extended.len(),
            extended_by_type,
            extended_by_source: by_source
                .into_iter()
                .map(|(source_code, count)| FlatSourceCount { source_code, count })
                .collect(),
        }
    }

    fn empty() -> Self {
        Self {
            total: 0,
            by_type: [0; 3],
            by_subtype: FlatSubtypeCounts {
                level: [0; 3],
                divergence: [0; 4],
                signal: [0; 24],
                other: 0,
            },
            latest: Vec::new(),
            recent: Vec::new(),
            extended_total: 0,
            extended_by_type: [0; 3],
            extended_by_source: Vec::new(),
        }
    }
}

impl FlatEvent {
    fn from_record(event: &EventRecord) -> Self {
        let required = match event.event_type {
            EventType::Level | EventType::Divergence => 2_u8,
            EventType::Signal => 1_u8,
        };
        let present =
            u8::from(event.primary_value.is_some()) + u8::from(event.reference_value.is_some());
        Self {
            event_type_code: event.event_type.code(),
            subtype_code: event.event_subtype_code,
            source_code: event.source_code,
            timeframe_secs: event.timeframe_secs,
            occurred_bar_index: event.occurred_bar_index,
            available_bar_index: event.available_bar_index,
            direction_code: event.direction_code,
            reference_code: event.reference_code,
            primary_value: event.primary_value,
            reference_value: event.reference_value,
            data_completeness: Some(f64::from(present.min(required)) / f64::from(required)),
        }
    }
}

impl FlatProgression {
    fn from(bar: ProgressionBar) -> Self {
        Self {
            progress: bar.progress,
            stage_code: bar.stage_code,
            leg_direction: bar.leg_direction,
            leg_scale_code: bar.leg_scale_code,
            published: bar.published_leg.map(FlatLeg::from),
            minor: bar.minor_leg.map(FlatLeg::from),
            major: bar.major_leg.map(FlatLeg::from),
        }
    }
}

impl From<ProgressionLeg> for FlatLeg {
    fn from(leg: ProgressionLeg) -> Self {
        Self {
            leg_id: leg.leg_id,
            timeframe_secs: leg.timeframe_secs,
            scale_code: leg.scale_code,
            origin_price: leg.origin_price,
            origin_occurred_at: leg.origin_occurred_at,
            origin_available_at: leg.origin_available_at,
            origin_confirmed_code: leg.origin_confirmed_code,
            direction_code: leg.direction_code,
            target_price: leg.target_price,
            target_basis_code: leg.target_basis_code,
            target_version: leg.target_version,
            target_stable_code: leg.target_stable_code,
            progress: leg.progress,
            displacement_price: leg.displacement_price,
            displacement_atr: leg.displacement_atr,
            lifecycle_code: leg.lifecycle_code,
            stage_code: leg.stage_code,
            target_reached_code: leg.target_reached_code,
        }
    }
}

/// Counts expected bars, missing bars, and coverage over the closed span.
fn coverage(
    bars: usize,
    first_open_time: Option<i64>,
    last_open_time: Option<i64>,
    timeframe_secs: u64,
) -> (usize, usize, Option<f64>) {
    let (Some(first), Some(last)) = (first_open_time, last_open_time) else {
        return (0, 0, None);
    };
    if timeframe_secs == 0 {
        return (0, 0, None);
    }
    let span = i128::from(last) - i128::from(first);
    let steps = span / i128::from(timeframe_secs);
    let expected_bars = if steps < 0 {
        1
    } else {
        usize::try_from(steps + 1).unwrap_or(usize::MAX).max(1)
    };
    let missing_bars = expected_bars.saturating_sub(bars);
    let coverage_share = if expected_bars == 0 {
        None
    } else {
        Some((bars as f64 / expected_bars as f64).min(1.0))
    };
    (expected_bars, missing_bars, coverage_share)
}

/// Counts the bars expected inside the declared trading session.
fn session_coverage(
    bars: usize,
    first_open_time: Option<i64>,
    last_open_time: Option<i64>,
    timeframe_secs: u64,
    calendar: &TradingCalendar,
) -> (usize, usize, Option<f64>) {
    let (Some(first), Some(last)) = (first_open_time, last_open_time) else {
        return (0, 0, None);
    };
    if timeframe_secs == 0 {
        return (0, 0, None);
    }
    let expected = calendar.expected_bars(first, last, timeframe_secs);
    if expected == 0 {
        return (0, 0, None);
    }
    let missing = expected.saturating_sub(bars);
    let share = Some((bars as f64 / expected as f64).min(1.0));
    (expected, missing, share)
}

fn ema_stack(fast: Option<f64>, mid: Option<f64>, slow: Option<f64>) -> Option<i8> {
    let (fast, mid, slow) = (fast?, mid?, slow?);
    if fast > mid && mid > slow {
        Some(1)
    } else if fast < mid && mid < slow {
        Some(-1)
    } else {
        Some(0)
    }
}

fn macd_stack(line: Option<f64>, signal: Option<f64>) -> Option<i8> {
    let (line, signal) = (line?, signal?);
    if line > signal {
        Some(1)
    } else if line < signal {
        Some(-1)
    } else {
        Some(0)
    }
}

fn sign_state(value: f64) -> i8 {
    if value > 0.0 {
        1
    } else if value < 0.0 {
        -1
    } else {
        0
    }
}

fn rsi_zone(rsi: f64) -> i8 {
    if rsi < 30.0 {
        -1
    } else if rsi > 70.0 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{FlatEventSeries, FlatSourceCount, coverage, session_coverage};
    use crate::calendar::TradingCalendar;
    use crate::events::{EventRecord, EventType};

    fn signal_event(subtype: u8) -> EventRecord {
        EventRecord {
            event_code: u16::from(subtype),
            event_type: EventType::Signal,
            event_subtype_code: subtype,
            source_code: 5,
            timeframe_secs: 300,
            occurred_bar_index: usize::from(subtype),
            available_bar_index: usize::from(subtype),
            direction_code: 0,
            reference_code: None,
            primary_value: Some(1.0),
            reference_value: None,
        }
    }

    #[test]
    fn known_v4_signal_subtypes_have_their_own_counts() {
        let events: Vec<EventRecord> = [6_u8, 7, 8, 9, 24].into_iter().map(signal_event).collect();
        let counts = FlatEventSeries::compute(&events, &[]);
        assert_eq!(counts.total, 5);
        assert_eq!(counts.extended_total, 0);
        assert!(counts.extended_by_source.is_empty());
        assert_eq!(counts.by_type, [0, 0, 5]);
        assert_eq!(counts.by_subtype.signal[5], 1, "subtype 6");
        assert_eq!(counts.by_subtype.signal[6], 1, "subtype 7");
        assert_eq!(counts.by_subtype.signal[7], 1, "subtype 8");
        assert_eq!(counts.by_subtype.signal[8], 1, "subtype 9");
        assert_eq!(counts.by_subtype.signal[23], 1, "subtype 24");
        assert_eq!(counts.by_subtype.other, 0);

        let mut with_unknown = events;
        with_unknown.push(signal_event(25));
        let counts = FlatEventSeries::compute(&with_unknown, &[]);
        assert_eq!(counts.by_subtype.other, 1);
        assert_eq!(counts.by_subtype.signal[5], 1);
    }

    #[test]
    fn extended_events_are_counted_separately() {
        let core = vec![signal_event(1)];
        let mut extended = signal_event(1);
        extended.event_code = 151;
        extended.source_code = 58;
        let counts = FlatEventSeries::compute(&core, &[extended]);
        assert_eq!(counts.total, 1);
        assert_eq!(counts.extended_total, 1);
        assert_eq!(counts.extended_by_type, [0, 0, 1]);
        assert_eq!(
            counts.extended_by_source,
            [FlatSourceCount {
                source_code: 58,
                count: 1,
            }]
        );
    }

    #[test]
    fn span_coverage_is_inclusive() {
        assert_eq!(coverage(2, Some(0), Some(3_600), 3_600), (2, 0, Some(1.0)));
        assert_eq!(coverage(1, Some(0), Some(3_600), 3_600), (2, 1, Some(0.5)));
        assert_eq!(coverage(0, None, None, 3_600), (0, 0, None));
    }

    #[test]
    fn session_coverage_excludes_closed_bars() {
        let sunday_2200 = 1_704_664_800;
        let monday_0000 = sunday_2200 + 2 * 3_600;
        let calendar =
            TradingCalendar::weekly(0, 22 * 60, 5, 21 * 60, Vec::new()).expect("a valid calendar");
        assert_eq!(
            session_coverage(3, Some(sunday_2200), Some(monday_0000), 3_600, &calendar),
            (3, 0, Some(1.0))
        );
        assert_eq!(
            session_coverage(2, Some(sunday_2200), Some(monday_0000), 3_600, &calendar),
            (3, 1, Some(2.0 / 3.0))
        );
        let saturday = sunday_2200 + 5 * 86_400 + 14 * 3_600;
        assert_eq!(
            session_coverage(1, Some(saturday), Some(saturday), 3_600, &calendar),
            (0, 0, None)
        );
    }

    #[test]
    fn a_24x7_session_matches_the_span() {
        let calendar = TradingCalendar::always();
        assert_eq!(
            session_coverage(2, Some(0), Some(3_600), 3_600, &calendar),
            (2, 0, Some(1.0))
        );
    }
}
