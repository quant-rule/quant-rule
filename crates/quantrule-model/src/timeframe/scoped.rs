//! Scoped timeframe computation.
//!
//! The scoped path computes only the readings, series, and event detectors
//! needed by a model closure. A full scope keeps the legacy computation exact.

use std::num::NonZeroU64;

use quantrule_data::Candle;

use crate::activity::{ActivityInput, ActivityOutput};
use crate::context::ContextSeries;
use crate::elpm_pressure::LiquidationPressureReadings;
use crate::events::codes;
use crate::events::compression::{
    CompressionBreakoutConfig, CompressionBreakoutSeries, CompressionRangeConfig,
    CompressionRangeOnsetSeries, CompressionRangeSeries,
};
use crate::events::divergence::{DivergenceConfig, DivergenceEventSeries};
use crate::events::dmi::{DmiConfig, DmiEventSeries};
use crate::events::elpm::liquidation_pressure_events;
use crate::events::extended::{ExtendedEventConfig, ExtendedEventSeries};
use crate::events::level::{LevelEventConfig, LevelEventSeries};
use crate::events::retest::BreakoutRetestHoldSeries;
use crate::events::session::SessionEventSeries;
use crate::events::signal::{SignalConfig, SignalEventSeries};
use crate::events::trend::{TrendContinuationConfig, TrendContinuationSeries};
use crate::events::{EventRecord, EventType};
use crate::input::{MarketStateConfig, TimeframeInput};
use crate::levels::{ConfirmedLevel, ConfirmedLevelRegistry};
use crate::progression::{ProgressionConfig, ProgressionSeries};
use crate::readings::{AdxSeries, ExtendedReadings, MacdSeries, Readings};
use crate::retention::{EventBatch, EventHistory};
use crate::scope::ComputeScope;
use crate::sessions::{SessionConfig, SessionReadings};
use crate::timeframe::TimeframeModel;

pub(super) fn compute(
    input: &TimeframeInput<'_>,
    config: &MarketStateConfig,
    scope: &ComputeScope,
) -> Option<TimeframeModel> {
    let timeframe_secs = NonZeroU64::new(input.timeframe_secs)?;
    if input.candles.is_empty() {
        return None;
    }

    let owns_level =
        scope.needs_any_event(&[codes::LEVEL_TEST, codes::LEVEL_CROSS, codes::LEVEL_BREAK]);
    let owns_rsi_divergence = scope.needs_any_event(&[
        codes::DIVERGENCE_RSI_REGULAR_BULLISH,
        codes::DIVERGENCE_RSI_REGULAR_BEARISH,
        codes::DIVERGENCE_RSI_HIDDEN_BULLISH,
        codes::DIVERGENCE_RSI_HIDDEN_BEARISH,
    ]);
    let owns_signal = scope.needs_any_event(&[
        codes::SIGNAL_RSI_THRESHOLD,
        codes::SIGNAL_EMA_PAIR_CROSS,
        codes::SIGNAL_EMA_STACK_CHANGE,
        codes::SIGNAL_RSI_ZONE_CHANGE,
        codes::SIGNAL_MACD_LINE_SIGNAL_CROSS,
        codes::SIGNAL_MACD_HISTOGRAM_SLOPE_FLIP,
        codes::SIGNAL_MACD_ZERO_CROSS,
    ]);
    let owns_dmi = scope.needs_event(codes::SIGNAL_DI_CROSS);
    let owns_trend_continuation = scope.needs_event(codes::SIGNAL_TREND_CONTINUATION);
    let owns_compression = scope.needs_any_event(&[
        codes::SIGNAL_COMPRESSION_BREAKOUT,
        codes::SIGNAL_BREAKOUT_RETEST_HOLD,
    ]);
    let owns_retest = scope.needs_event(codes::SIGNAL_BREAKOUT_RETEST_HOLD);
    let owns_range = scope.needs_event(codes::SIGNAL_COMPRESSION_RANGE);
    let owns_onset = scope.needs_event(codes::SIGNAL_COMPRESSION_RANGE_ONSET);
    let owns_opening_range = scope.needs_any_event(&[
        codes::SIGNAL_OPENING_RANGE_BREAKOUT,
        codes::SIGNAL_OPENING_RANGE_FADE,
        codes::SIGNAL_OPENING_RANGE_EXTENSION,
    ]);
    let panel_events = [86_u16, 87, 88, 89, 90, 91, 126, 127, 128, 129, 130, 177];
    let has_single_series_events = scope.needs_any_event_except(&panel_events);
    let owns_level_or_divergence_type = has_single_series_events
        && (scope.owns_event_type(EventType::Level.code())
            || scope.owns_event_type(EventType::Divergence.code()));
    let needs_ema = scope.needs_indicator("ema") || owns_level;
    let needs_rsi = scope.needs_indicator("rsi");
    let needs_atr = scope.needs_indicator("atr") || owns_level_or_divergence_type;
    let needs_rvol = scope.needs_indicator("rvol");
    let needs_adx = scope.needs_indicator("adx") || scope.needs_indicator("dmi");
    let needs_macd = scope.needs_indicator("macd");
    let needs_pivots = scope.needs_indicator("pivots") || owns_level_or_divergence_type;
    let needs_context = scope.needs_indicator("context")
        || owns_compression
        || owns_retest
        || owns_range
        || owns_onset;
    let needs_session = owns_opening_range
        || scope.needs_any_indicator(&[
            "session",
            "opening_range",
            "overnight_intraday",
            "session_range",
            "calendar_bucket",
            "time_of_day_baseline",
            "session_opening_gap",
            "session_overlap",
            "opening_range_extension",
            "calendar_seasonality_baseline",
        ]);

    let mut readings_config = config.readings_for(input.timeframe_secs);
    readings_config.ema_active &= needs_ema;
    readings_config.rsi_active &= needs_rsi;
    readings_config.atr_active &= needs_atr;
    readings_config.rvol_active &= needs_rvol;
    readings_config.adx_active &= needs_adx;
    let readings = Readings::compute_with_scope(input.candles, &readings_config, needs_pivots);
    let extended = ExtendedReadings::compute_with_scope_convention(
        input.candles,
        &readings,
        &config.extended(),
        config.structure_scale,
        scope,
        input.timeframe_secs,
        config.timestamp_convention(),
    );
    let event_settings = config.events_for(input.timeframe_secs);
    let progression_settings = config.progression_for(input.timeframe_secs);
    let macd = if needs_macd && config.macd_enabled_for(input.timeframe_secs) {
        MacdSeries::compute(
            input.candles,
            readings_config.macd_fast,
            readings_config.macd_slow,
            readings_config.macd_signal,
        )
    } else {
        MacdSeries::empty(input.candles.len())
    };
    let adx = if needs_adx && readings_config.adx_active {
        AdxSeries::compute(input.candles, readings_config.adx)
    } else {
        AdxSeries::empty(input.candles.len())
    };
    let progression = if scope.needs_indicator("progression") {
        ProgressionSeries::compute_with_config(
            input.candles,
            &readings,
            ProgressionConfig::with_settings(
                input.timeframe_secs,
                progression_settings.target_atr,
                progression_settings.stability_bars,
                progression_settings.invalidation_atr,
                progression_settings.min_target_atr,
            ),
        )
    } else {
        ProgressionSeries::empty(input.candles.len())
    };
    let context = if needs_context {
        ContextSeries::compute(&readings)
    } else {
        ContextSeries::empty(input.candles.len())
    };

    // The coupled model publishes the owned opening-range family, including
    // the registered signal extension event; unrelated spec-only session
    // diagnostics remain out of the coupled event batch.
    let session_config = SessionConfig::london();
    let timestamp_convention = config.timestamp_convention();
    let session_readings = if needs_session {
        SessionReadings::compute_with_convention(
            input.candles,
            &readings,
            &session_config,
            input.timeframe_secs,
            timestamp_convention,
        )
    } else {
        SessionReadings::empty(input.candles.len())
    };
    let session_events: Vec<EventRecord> = if owns_opening_range {
        SessionEventSeries::compute(
            input.candles,
            &readings,
            &session_readings,
            &session_config,
            input.timeframe_secs,
        )
        .events()
        .iter()
        .filter(|event| {
            scope.needs_event(event.event_code)
                && matches!(
                    event.event_code,
                    codes::SIGNAL_OPENING_RANGE_BREAKOUT
                        | codes::SIGNAL_OPENING_RANGE_FADE
                        | codes::SIGNAL_OPENING_RANGE_EXTENSION
                )
        })
        .copied()
        .collect()
    } else {
        Vec::new()
    };

    let level_events = if owns_level {
        LevelEventSeries::compute(
            input.candles,
            &readings,
            &LevelEventConfig::with_settings(timeframe_secs, event_settings.level),
        )
    } else {
        LevelEventSeries::empty()
    };
    let divergence_events = if owns_rsi_divergence {
        DivergenceEventSeries::compute(
            &readings,
            &DivergenceConfig::with_window(
                timeframe_secs,
                event_settings.divergence.scale,
                event_settings.divergence.window,
            ),
        )
    } else {
        DivergenceEventSeries::empty()
    };
    let signal_events = if owns_signal {
        SignalEventSeries::compute(
            &readings,
            &macd,
            &SignalConfig::with_settings(timeframe_secs, event_settings.signal).with_ema_periods([
                readings_config.ema_fast,
                readings_config.ema_mid,
                readings_config.ema_slow,
            ]),
        )
    } else {
        SignalEventSeries::empty()
    };
    let dmi_events = if owns_dmi && event_settings.signal.di_cross {
        DmiEventSeries::compute(&adx, &DmiConfig::new(timeframe_secs))
    } else {
        DmiEventSeries::empty()
    };
    let trend_events = if owns_trend_continuation && event_settings.signal.trend_continuation {
        TrendContinuationSeries::compute(
            &readings,
            &macd,
            &adx,
            &TrendContinuationConfig::new(
                timeframe_secs,
                event_settings.signal.trend_adx_threshold,
                event_settings.signal.trend_adx_slope_bars,
            ),
        )
    } else {
        TrendContinuationSeries::empty()
    };
    let compression_events = if owns_compression && event_settings.signal.compression_breakout {
        CompressionBreakoutSeries::compute(
            input.candles,
            &readings,
            &context,
            &CompressionBreakoutConfig::with_settings(
                timeframe_secs,
                event_settings.signal.compression_coiling_bars,
                event_settings.signal.compression_break_atr,
                event_settings.signal.compression_rvol_min,
            ),
        )
    } else {
        CompressionBreakoutSeries::empty()
    };
    let retest_events = if owns_retest
        && event_settings.signal.compression_breakout
        && !compression_events.is_empty()
    {
        BreakoutRetestHoldSeries::compute(input.candles, &readings, &compression_events)
    } else {
        BreakoutRetestHoldSeries::empty()
    };

    let range_events = if owns_range && event_settings.signal.compression_range {
        CompressionRangeSeries::compute(
            input.candles,
            &context,
            &CompressionRangeConfig::with_coiling_bars(
                timeframe_secs,
                event_settings.signal.compression_range_coiling_bars,
            ),
        )
    } else {
        CompressionRangeSeries::empty()
    };

    let onset_events = if owns_onset && event_settings.signal.compression_range_onset {
        CompressionRangeOnsetSeries::compute(
            input.candles,
            &context,
            &CompressionRangeConfig::with_coiling_bars(
                timeframe_secs,
                event_settings.signal.compression_range_onset_coiling_bars,
            ),
        )
    } else {
        CompressionRangeOnsetSeries::empty()
    };
    let base_handled = [
        codes::LEVEL_TEST,
        codes::LEVEL_CROSS,
        codes::LEVEL_BREAK,
        codes::DIVERGENCE_RSI_REGULAR_BULLISH,
        codes::DIVERGENCE_RSI_REGULAR_BEARISH,
        codes::DIVERGENCE_RSI_HIDDEN_BULLISH,
        codes::DIVERGENCE_RSI_HIDDEN_BEARISH,
        codes::SIGNAL_RSI_THRESHOLD,
        codes::SIGNAL_EMA_PAIR_CROSS,
        codes::SIGNAL_EMA_STACK_CHANGE,
        codes::SIGNAL_RSI_ZONE_CHANGE,
        codes::SIGNAL_MACD_LINE_SIGNAL_CROSS,
        codes::SIGNAL_MACD_HISTOGRAM_SLOPE_FLIP,
        codes::SIGNAL_MACD_ZERO_CROSS,
        codes::SIGNAL_DI_CROSS,
        codes::SIGNAL_TREND_CONTINUATION,
        codes::SIGNAL_COMPRESSION_BREAKOUT,
        codes::SIGNAL_COMPRESSION_RANGE,
        codes::SIGNAL_COMPRESSION_RANGE_ONSET,
        codes::SIGNAL_BREAKOUT_RETEST_HOLD,
        codes::SIGNAL_OPENING_RANGE_BREAKOUT,
        codes::SIGNAL_OPENING_RANGE_FADE,
        codes::SIGNAL_LIQUIDATION_PRESSURE_IMBALANCE,
        // Panel events are computed by SpecRun over the panel readings.
        86,
        87,
        88,
        89,
        90,
        91,
        126,
        127,
        128,
        129,
        130,
        177,
    ];
    let extended_events = if scope.needs_any_event_except(&base_handled) {
        ExtendedEventSeries::compute_with_scope(
            input.candles,
            &readings,
            &extended,
            &ExtendedEventConfig::new(timeframe_secs)
                .with_path_window(config.extended().path_window)
                .with_fib_test_atr(config.extended().fib_test_atr)
                .with_profile_test_atr(config.extended().profile_test_atr)
                .with_profile_acceptance_bars(config.extended().profile_acceptance_bars)
                .with_fib_reaction_bars(config.extended().fib_reaction_bars)
                .with_fib_reaction_atr(config.extended().fib_reaction_atr)
                .with_fib_break_atr(config.extended().fib_break_atr)
                .with_fib_confluence_atr(config.extended().fib_confluence_atr)
                .with_band_atr(config.extended().band_atr)
                .with_candle_body(config.extended().candle_body)
                .with_candle_wick(config.extended().candle_wick)
                .with_candle_close(config.extended().candle_close)
                .with_cmf_threshold(config.extended().cmf_threshold)
                .with_gap_atr(config.extended().gap_atr)
                .with_structure_scale(config.structure_scale)
                .with_high_activity_response_bars(config.extended().high_activity_response_bars)
                .with_measured_move_test_atr(config.extended().measured_move_test_atr)
                .with_absorption_level_atr(config.extended().absorption_level_atr)
                .with_balance_price_test_atr(config.extended().balance_price_test_atr),
            scope,
        )
    } else {
        ExtendedEventSeries::empty()
    };

    let (anchored_price_activity, elpm) = if scope.needs_elpm() {
        match config.elpm() {
            Some(settings) => {
                let bars: Vec<ActivityInput> = input
                    .candles
                    .iter()
                    .map(ActivityInput::from_candle)
                    .collect();
                match settings.series_config_for(input.timeframe_secs) {
                    Ok(Some(series)) => {
                        let activity: Vec<ActivityOutput> = series.activity().compute_series(&bars);
                        let elpm = series.compute_with_activity(&bars, &activity);
                        (Some(activity), Some(elpm))
                    }
                    Ok(None) | Err(_) => (None, None),
                }
            }
            None => (None, None),
        }
    } else {
        (None, None)
    };

    let mut events: Vec<EventRecord> = level_events
        .events()
        .iter()
        .chain(divergence_events.events())
        .chain(signal_events.events())
        .chain(dmi_events.events())
        .chain(trend_events.events())
        .chain(compression_events.events())
        .chain(retest_events.events())
        .chain(range_events.events())
        .chain(onset_events.events())
        .copied()
        .collect();
    if scope.needs_event(codes::SIGNAL_LIQUIDATION_PRESSURE_IMBALANCE) {
        let pressure: Vec<LiquidationPressureReadings> = elpm
            .as_deref()
            .map(|outputs| {
                outputs
                    .iter()
                    .map(|output| LiquidationPressureReadings::from_output(Some(output)))
                    .collect()
            })
            .unwrap_or_default();
        events.extend(liquidation_pressure_events(&pressure, input.timeframe_secs));
    }
    events.retain(|event| scope.needs_event(event.event_code));
    // Keep the detector append order within one availability/occurrence bar;
    // the contract fixes the level reference order and the signal detector order.
    events.sort_by_key(|event| (event.available_bar_index, event.occurred_bar_index));

    let mut merged_events =
        Vec::with_capacity(events.len() + extended_events.len() + session_events.len());
    merged_events.extend_from_slice(&events);
    merged_events.extend_from_slice(extended_events.events());
    merged_events.extend_from_slice(&session_events);
    merged_events.sort_by_key(|event| (event.available_bar_index, event.occurred_bar_index));

    let all_events = EventBatch::new(merged_events);
    let event_history = EventHistory::from_batch(&all_events);
    let events = EventBatch::new(events);
    let registry = ConfirmedLevelRegistry::from_pivots(&readings.pivots);
    let levels: Vec<ConfirmedLevel> = registry.levels().to_vec();

    let open_times = input.candles.iter().map(Candle::timestamp).collect();

    Some(TimeframeModel {
        timeframe_secs: input.timeframe_secs,
        timestamp_convention,
        candles: input.candles.to_vec(),
        open_times,
        readings,
        readings_config,
        extended,
        macd,
        adx,
        adx_threshold: readings_config.adx_threshold,
        adx_slope_bars: readings_config.adx_slope_bars,
        progression,
        context,
        events,
        extended_events,
        session_events,
        session: session_readings,
        all_events,
        event_history,
        levels,
        anchored_price_activity,
        elpm,
    })
}
