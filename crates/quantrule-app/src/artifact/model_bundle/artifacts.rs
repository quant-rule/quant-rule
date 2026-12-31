//! Exhaustive model-bundle CSV artifacts.
//!
//! The JSON report is a summary and latest snapshot. These CSV files carry the
//! full per-bar readings, the full event batch, every confirmed level, and the
//! retained progression legs. The module formats numbers; it computes no
//! indicator and applies no rule.

use std::fmt::Write as _;

use quantrule_model::events::{EventRecord, EventType};

pub(super) use super::cross_asset::cross_asset_readings_csv;
pub(super) use super::event_csv::{
    domain_events_csv, domain_spec_events_csv, events_csv, spec_events_csv,
};
use quantrule_model::panel::PanelReadings;
use quantrule_model::readings::{PivotKind, PivotScale};
use quantrule_model::run::ModelRun;
use quantrule_model::sessions::SessionReadings;

const READINGS_HEADER: &str = "timeframe_secs,bar,timestamp,open,high,low,close,volume,ema_fast,ema_mid,ema_slow,rsi,atr,rvol,macd_line,macd_signal,macd_histogram,adx,di_plus,di_minus,ema_stack,rsi_zone,macd_state,macd_histogram_state,adx_regime,adx_slope,di_state,rvol_regime,progression_stage_code,progression_leg_direction,atr_ratio,rvol_ratio,context_code,vwap,vwap_distance_atr,vwap_slope,vwap_band_upper,vwap_band_lower,poc,vah,val,poc_distance_atr,va_position,profile_skew,profile_concentration,poc_migration,profile_hvn_nearest,profile_lvn_nearest,profile_hvn_count,profile_lvn_count,session_profile_poc,session_profile_vah,session_profile_val,session_profile_va_position,session_profile_poc_distance_atr,session_profile_poc_migration,session_profile_ready,composite_poc,composite_vah,composite_val,composite_va_position,composite_poc_distance_atr,naked_poc_above,naked_poc_below,naked_poc_above_distance_atr,naked_poc_below_distance_atr,naked_poc_count,rvol_fast,rvol_slow,extended_rvol_ratio,volume_oscillator,climax_flag,climax_direction,climax_strength,absorption_flag,absorption_direction,absorption_strength,obv,obv_ma,obv_slope,cmf,cmf_slope,mfi,ad_line,ad_ma,extended_atr_ratio,atr_slope,vol_regime,range_expansion,mar_fast,mar_slow,mar_ratio,keltner_upper,keltner_lower,keltner_position,donchian_upper,donchian_lower,donchian_position,structure_state,lower_high_count,lower_low_count,higher_high_count,higher_low_count,fib_direction,fib_low,fib_high,fib_236,fib_382,fib_500,fib_618,fib_786,fib_position,fib_nearest_ratio,fib_nearest_atr,fib_leg_state,fib_leg_age_bars,fib_origin,fib_1272,fib_1618,fib_2618,fib_nearest_extension_ratio,fib_nearest_extension_atr,fib_secondary_direction,fib_secondary_low,fib_secondary_high,fib_secondary_236,fib_secondary_382,fib_secondary_500,fib_secondary_618,fib_secondary_786,fib_secondary_position,fib_secondary_nearest_ratio,fib_confluence_price,fib_confluence_count,fib_confluence_distance_atr,band_upper,band_lower,band_center,band_touches,band_age,band_width_atr,band_position,last_pivot_high,last_pivot_low,level_touches,level_age,aroon_up,aroon_down,aroon_osc,body_ratio,upper_wick_ratio,lower_wick_ratio,close_position,pattern_code,pattern_direction,gap_atr,gap_filled,path_efficiency,direction_changes,bars_since_high,bars_since_low,drawdown_atr,range_position,roc,momentum_atr,momentum_atr_slope,upside_share,volatility_asymmetry,downside_risk,risk_regime,balance_price,balance_price_displacement_atr,balance_price_reclaim_signal,balance_price_migration_atr,balance_price_compression_atr,abs_balance_price_displacement_atr,balance_price_upper_stretch_atr,balance_price_poc_relation";

/// Domain-only columns appended after the legacy readings header.
///
/// The legacy `price-core` artifact keeps its exact bytes. A domain model
/// artifact can bind these published progression and session values without
/// changing the legacy bundle schema.
const DOMAIN_EXTRA_HEADER: &str = "progress,leg_direction,progression_lifecycle_code,session_code,session_age,session_vwap,opening_range_high,opening_range_low,opening_range_atr,overnight_return,intraday_return,session_range_atr,calendar_bucket,supertrend,supertrend_direction,ichimoku_tenkan,ichimoku_kijun,ichimoku_cloud_upper,ichimoku_cloud_lower,bollinger_middle,bollinger_upper,bollinger_lower,bollinger_bandwidth,chaikin_volatility,stochastic_k,stochastic_d,cci,tsi,force_index,chaikin_oscillator,historical_extreme_range_ratio,adverse_close_streak,anchored_vwap,rvol_time_of_day,close_location_volume_pressure,price_impact_proxy,volume_per_range,confirmed_pivot_rejection,equal_highs_lows_flag,equal_highs_lows_level,measured_move_target,measured_move_target_state,chart_pattern_code,chart_pattern_direction,high_activity_limited_progress_flag,high_activity_limited_progress_direction,run_length,pullback_depth,bar_overlap_ratio,range_compression_ratio,choppiness_index,time_of_day_baseline,session_opening_gap,session_overlap,opening_range_extension,calendar_seasonality_baseline";

/// The per-bar readings and states for every ladder timeframe.
pub(super) fn readings_csv(run: &ModelRun, ladder: &[u64]) -> String {
    readings_csv_inner(run, ladder, false, "open")
}

/// Adds a row's canonical availability timestamp from its open timestamp.
pub(super) fn available_at_timestamp(
    timestamp: i64,
    timeframe_secs: u64,
    timestamp_convention: &str,
) -> i64 {
    if timestamp_convention == "close" {
        timestamp
    } else {
        timestamp.saturating_add(i64::try_from(timeframe_secs).unwrap_or(i64::MAX))
    }
}

/// The per-bar readings with the domain-only progression and session columns.
pub(super) fn domain_readings_csv(
    run: &ModelRun,
    ladder: &[u64],
    timestamp_convention: &str,
) -> String {
    readings_csv_inner(run, ladder, true, timestamp_convention)
}

fn readings_csv_inner(
    run: &ModelRun,
    ladder: &[u64],
    domain_columns: bool,
    timestamp_convention: &str,
) -> String {
    let mut csv = String::from(READINGS_HEADER);
    if domain_columns {
        csv.push(',');
        csv.push_str(DOMAIN_EXTRA_HEADER);
        super::elpm_csv::append_header(&mut csv);
        csv.push_str(",available_at");
    }
    csv.push('\n');
    for &timeframe_secs in ladder {
        let Some(timeframe) = run.timeframe(timeframe_secs) else {
            continue;
        };
        let readings = timeframe.readings();
        let extended = timeframe.extended();
        let macd = timeframe.macd();
        let adx = timeframe.adx();
        let session = timeframe.session_readings();
        for bar in 0..timeframe.len() {
            let Some(candle) = timeframe.candle(bar) else {
                continue;
            };
            let ema_fast = readings.ema20.get(bar);
            let ema_mid = readings.ema50.get(bar);
            let ema_slow = readings.ema200.get(bar);
            let rsi = readings.rsi14.get(bar);
            let macd_line = macd.line.get(bar);
            let macd_signal = macd.signal.get(bar);
            let progression = timeframe.progression().get(bar);
            let adx_state = timeframe.adx_state(bar);
            let states = timeframe.states_at(bar);
            let context = timeframe.context().get(bar);
            let values = [
                timeframe_secs.to_string(),
                bar.to_string(),
                candle.timestamp().to_string(),
                candle.open().to_string(),
                candle.high().to_string(),
                candle.low().to_string(),
                candle.close().to_string(),
                optional(candle.volume()),
                optional(ema_fast),
                optional(ema_mid),
                optional(ema_slow),
                optional(rsi),
                optional(readings.atr14.get(bar)),
                optional(readings.rvol20.get(bar)),
                optional(macd_line),
                optional(macd_signal),
                optional(macd.histogram.get(bar)),
                optional(adx.adx.get(bar)),
                optional(adx.di_plus.get(bar)),
                optional(adx.di_minus.get(bar)),
                optional(states.and_then(|states| states.ema_stack).map(f64::from)),
                optional(states.and_then(|states| states.rsi_zone).map(f64::from)),
                optional(states.and_then(|states| states.macd_state).map(f64::from)),
                optional(
                    states
                        .and_then(|states| states.macd_histogram_state)
                        .map(f64::from),
                ),
                optional(adx_state.adx_regime.map(f64::from)),
                optional(adx_state.adx_slope.map(f64::from)),
                optional(adx_state.di_state.map(f64::from)),
                optional(states.and_then(|states| states.rvol_regime).map(f64::from)),
                optional(progression.and_then(|bar| bar.stage_code).map(f64::from)),
                optional(progression.and_then(|bar| bar.leg_direction).map(f64::from)),
                optional(context.and_then(|bar| bar.atr_ratio)),
                optional(context.and_then(|bar| bar.rvol_ratio)),
                optional(context.and_then(|bar| bar.context_code).map(f64::from)),
                optional(extended.vwap.get(bar)),
                optional(extended.vwap_distance_atr.get(bar)),
                optional(extended.vwap_slope.get(bar)),
                optional(extended.vwap_band_upper.get(bar)),
                optional(extended.vwap_band_lower.get(bar)),
                optional(extended.poc.get(bar)),
                optional(extended.vah.get(bar)),
                optional(extended.val.get(bar)),
                optional(extended.poc_distance_atr.get(bar)),
                optional(extended.va_position.get(bar)),
                optional(extended.profile_skew.get(bar)),
                optional(extended.profile_concentration.get(bar)),
                optional(extended.poc_migration.get(bar)),
                optional(extended.profile_hvn_nearest.get(bar)),
                optional(extended.profile_lvn_nearest.get(bar)),
                optional(extended.profile_hvn_count.get(bar)),
                optional(extended.profile_lvn_count.get(bar)),
                optional(extended.session_profile_poc.get(bar)),
                optional(extended.session_profile_vah.get(bar)),
                optional(extended.session_profile_val.get(bar)),
                optional(extended.session_profile_va_position.get(bar)),
                optional(extended.session_profile_poc_distance_atr.get(bar)),
                optional(extended.session_profile_poc_migration.get(bar)),
                optional(extended.session_profile_ready.get(bar)),
                optional(extended.composite_poc.get(bar)),
                optional(extended.composite_vah.get(bar)),
                optional(extended.composite_val.get(bar)),
                optional(extended.composite_va_position.get(bar)),
                optional(extended.composite_poc_distance_atr.get(bar)),
                optional(extended.naked_poc_above.get(bar)),
                optional(extended.naked_poc_below.get(bar)),
                optional(extended.naked_poc_above_distance_atr.get(bar)),
                optional(extended.naked_poc_below_distance_atr.get(bar)),
                optional(extended.naked_poc_count.get(bar)),
                optional(extended.rvol_fast.get(bar)),
                optional(extended.rvol_slow.get(bar)),
                optional(extended.rvol_ratio.get(bar)),
                optional(extended.volume_oscillator.get(bar)),
                optional(extended.climax_flag.get(bar)),
                optional(extended.climax_direction.get(bar)),
                optional(extended.climax_strength.get(bar)),
                optional(extended.absorption_flag.get(bar)),
                optional(extended.absorption_direction.get(bar)),
                optional(extended.absorption_strength.get(bar)),
                optional(extended.obv.get(bar)),
                optional(extended.obv_ma.get(bar)),
                optional(extended.obv_slope.get(bar)),
                optional(extended.cmf.get(bar)),
                optional(extended.cmf_slope.get(bar)),
                optional(extended.mfi.get(bar)),
                optional(extended.ad_line.get(bar)),
                optional(extended.ad_ma.get(bar)),
                optional(extended.atr_ratio.get(bar)),
                optional(extended.atr_slope.get(bar)),
                optional(states.and_then(|states| states.vol_regime).map(f64::from)),
                optional(extended.range_expansion.get(bar)),
                optional(extended.mar_fast.get(bar)),
                optional(extended.mar_slow.get(bar)),
                optional(extended.mar_ratio.get(bar)),
                optional(extended.keltner_upper.get(bar)),
                optional(extended.keltner_lower.get(bar)),
                optional(extended.keltner_position.get(bar)),
                optional(extended.donchian_upper.get(bar)),
                optional(extended.donchian_lower.get(bar)),
                optional(extended.donchian_position.get(bar)),
                optional(
                    states
                        .and_then(|states| states.structure_state)
                        .map(f64::from),
                ),
                optional(extended.lower_high_count.get(bar)),
                optional(extended.lower_low_count.get(bar)),
                optional(extended.higher_high_count.get(bar)),
                optional(extended.higher_low_count.get(bar)),
                optional(extended.fib_direction.get(bar)),
                optional(extended.fib_low.get(bar)),
                optional(extended.fib_high.get(bar)),
                optional(extended.fib_236.get(bar)),
                optional(extended.fib_382.get(bar)),
                optional(extended.fib_500.get(bar)),
                optional(extended.fib_618.get(bar)),
                optional(extended.fib_786.get(bar)),
                optional(extended.fib_position.get(bar)),
                optional(extended.fib_nearest_ratio.get(bar)),
                optional(extended.fib_nearest_atr.get(bar)),
                optional(extended.fib_leg_state.get(bar)),
                optional(extended.fib_leg_age_bars.get(bar)),
                optional(extended.fib_origin.get(bar)),
                optional(extended.fib_1272.get(bar)),
                optional(extended.fib_1618.get(bar)),
                optional(extended.fib_2618.get(bar)),
                optional(extended.fib_nearest_extension_ratio.get(bar)),
                optional(extended.fib_nearest_extension_atr.get(bar)),
                optional(extended.fib_secondary_direction.get(bar)),
                optional(extended.fib_secondary_low.get(bar)),
                optional(extended.fib_secondary_high.get(bar)),
                optional(extended.fib_secondary_236.get(bar)),
                optional(extended.fib_secondary_382.get(bar)),
                optional(extended.fib_secondary_500.get(bar)),
                optional(extended.fib_secondary_618.get(bar)),
                optional(extended.fib_secondary_786.get(bar)),
                optional(extended.fib_secondary_position.get(bar)),
                optional(extended.fib_secondary_nearest_ratio.get(bar)),
                optional(extended.fib_confluence_price.get(bar)),
                optional(extended.fib_confluence_count.get(bar)),
                optional(extended.fib_confluence_distance_atr.get(bar)),
                optional(extended.band_upper.get(bar)),
                optional(extended.band_lower.get(bar)),
                optional(extended.band_center.get(bar)),
                optional(extended.band_touches.get(bar)),
                optional(extended.band_age.get(bar)),
                optional(extended.band_width_atr.get(bar)),
                optional(extended.band_position.get(bar)),
                optional(extended.last_pivot_high.get(bar)),
                optional(extended.last_pivot_low.get(bar)),
                optional(extended.level_touches.get(bar)),
                optional(extended.level_age.get(bar)),
                optional(extended.aroon_up.get(bar)),
                optional(extended.aroon_down.get(bar)),
                optional(extended.aroon_osc.get(bar)),
                optional(extended.body_ratio.get(bar)),
                optional(extended.upper_wick_ratio.get(bar)),
                optional(extended.lower_wick_ratio.get(bar)),
                optional(extended.close_position.get(bar)),
                optional(extended.pattern_code.get(bar)),
                optional(extended.pattern_direction.get(bar)),
                optional(extended.gap_atr.get(bar)),
                optional(extended.gap_filled.get(bar)),
                optional(extended.path_efficiency.get(bar)),
                optional(extended.direction_changes.get(bar)),
                optional(extended.bars_since_high.get(bar)),
                optional(extended.bars_since_low.get(bar)),
                optional(extended.drawdown_atr.get(bar)),
                optional(extended.range_position.get(bar)),
                optional(extended.roc.get(bar)),
                optional(extended.momentum_atr.get(bar)),
                optional(extended.momentum_atr_slope.get(bar)),
                optional(extended.upside_share.get(bar)),
                optional(extended.volatility_asymmetry.get(bar)),
                optional(extended.downside_risk.get(bar)),
                optional(extended.risk_regime.get(bar)),
                optional(extended.balance_price.get(bar)),
                optional(extended.balance_price_displacement_atr.get(bar)),
                optional(extended.balance_price_reclaim_signal.get(bar)),
                optional(extended.balance_price_migration_atr.get(bar)),
                optional(extended.balance_price_compression_atr.get(bar)),
                optional(extended.abs_balance_price_displacement_atr.get(bar)),
                optional(extended.balance_price_upper_stretch_atr.get(bar)),
                optional(extended.balance_price_poc_relation.get(bar)),
            ];
            csv.push_str(&values.join(","));
            if domain_columns {
                let progress = progression;
                let extra = [
                    optional(progress.and_then(|bar| bar.progress)),
                    optional(progress.and_then(|bar| bar.leg_direction.map(f64::from))),
                    optional(
                        progress
                            .and_then(|bar| bar.published_leg)
                            .map(|leg| f64::from(leg.lifecycle_code)),
                    ),
                    optional(session.session_code.get(bar)),
                    optional(session.session_age.get(bar)),
                    optional(session.session_vwap.get(bar)),
                    optional(session.opening_range_high.get(bar)),
                    optional(session.opening_range_low.get(bar)),
                    optional(session.opening_range_atr.get(bar)),
                    optional(session.overnight_return.get(bar)),
                    optional(session.intraday_return.get(bar)),
                    optional(session.session_range_atr.get(bar)),
                    optional(session.calendar_bucket.get(bar)),
                    optional(extended.supertrend.get(bar)),
                    optional(extended.supertrend_direction.get(bar)),
                    optional(extended.ichimoku_tenkan.get(bar)),
                    optional(extended.ichimoku_kijun.get(bar)),
                    optional(extended.ichimoku_cloud_upper.get(bar)),
                    optional(extended.ichimoku_cloud_lower.get(bar)),
                    optional(extended.bollinger_middle.get(bar)),
                    optional(extended.bollinger_upper.get(bar)),
                    optional(extended.bollinger_lower.get(bar)),
                    optional(extended.bollinger_bandwidth.get(bar)),
                    optional(extended.chaikin_volatility.get(bar)),
                    optional(extended.stochastic_k.get(bar)),
                    optional(extended.stochastic_d.get(bar)),
                    optional(extended.cci.get(bar)),
                    optional(extended.tsi.get(bar)),
                    optional(extended.force_index.get(bar)),
                    optional(extended.chaikin_oscillator.get(bar)),
                    optional(extended.historical_extreme_range_ratio.get(bar)),
                    optional(extended.adverse_close_streak.get(bar)),
                    optional(extended.anchored_vwap.get(bar)),
                    optional(extended.rvol_time_of_day.get(bar)),
                    optional(extended.close_location_volume_pressure.get(bar)),
                    optional(extended.price_impact_proxy.get(bar)),
                    optional(extended.volume_per_range.get(bar)),
                    optional(extended.confirmed_pivot_rejection.get(bar)),
                    optional(extended.equal_highs_lows_flag.get(bar)),
                    optional(extended.equal_highs_lows_level.get(bar)),
                    optional(extended.measured_move_target.get(bar)),
                    optional(extended.measured_move_target_state.get(bar)),
                    optional(extended.chart_pattern_code.get(bar)),
                    optional(extended.chart_pattern_direction.get(bar)),
                    optional(extended.high_activity_limited_progress_flag.get(bar)),
                    optional(extended.high_activity_limited_progress_direction.get(bar)),
                    optional(extended.run_length.get(bar)),
                    optional(extended.pullback_depth.get(bar)),
                    optional(extended.bar_overlap_ratio.get(bar)),
                    optional(extended.range_compression_ratio.get(bar)),
                    optional(extended.choppiness_index.get(bar)),
                    optional(session.time_of_day_baseline.get(bar)),
                    optional(session.session_opening_gap.get(bar)),
                    optional(session.session_overlap.get(bar)),
                    optional(session.opening_range_extension.get(bar)),
                    optional(session.calendar_seasonality_baseline.get(bar)),
                ];
                csv.push(',');
                csv.push_str(&extra.join(","));
                let elpm_values = super::elpm_csv::domain_values(
                    timeframe,
                    bar,
                    candle.timestamp(),
                    timeframe_secs,
                    timestamp_convention,
                );
                csv.push(',');
                csv.push_str(&elpm_values.join(","));
            }
            csv.push('\n');
        }
    }
    csv
}

/// The causal v2 prediction for the evaluation timeframe.
pub(super) fn prediction_csv(run: &quantrule_model::spec::v2::SpecRun) -> String {
    let mut csv = String::from("timeframe_secs,bar,timestamp,prediction,long_votes,short_votes\n");
    let Some(timeframe) = run.base().timeframe(run.evaluation_timeframe_secs()) else {
        return csv;
    };
    let prediction = run.prediction();
    for bar in 0..prediction.len() {
        let Some(timestamp) = timeframe.open_times().get(bar) else {
            continue;
        };
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{}",
            run.evaluation_timeframe_secs(),
            bar,
            timestamp,
            prediction.value(bar).unwrap_or_default(),
            prediction.long_votes.get(bar).copied().unwrap_or_default(),
            prediction.short_votes.get(bar).copied().unwrap_or_default(),
        );
    }
    csv
}

/// The panel readings, one row per common timestamp and instrument.
pub(super) fn panel_csv(
    readings: &PanelReadings,
    leader: &str,
    timeframe_secs: u64,
    timestamp_convention: &str,
) -> String {
    let mut csv = String::from(
        "timestamp,instrument,is_leader,available_at,staleness_secs,relative_strength,leader_return,lead_lag,breadth,co_movement,dispersion,relative_strength_slope,leadership_rotation,cross_asset_spread\n",
    );
    for (position, timestamp) in readings.timestamps.iter().enumerate() {
        let available_at = if timestamp_convention == "close" {
            *timestamp
        } else {
            timestamp.saturating_add(i64::try_from(timeframe_secs).unwrap_or(i64::MAX))
        };
        for (instrument, series) in &readings.instruments {
            let staleness = readings
                .staleness_secs
                .get(instrument)
                .and_then(|values| values.get(position))
                .copied()
                .flatten()
                .map_or_else(String::new, |value| value.to_string());
            let _ = writeln!(
                csv,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                timestamp,
                instrument,
                u8::from(instrument == leader),
                available_at,
                staleness,
                optional(series.relative_strength.get(position).copied().flatten()),
                optional(series.leader_return.get(position).copied().flatten()),
                optional(series.lead_lag.get(position).copied().flatten()),
                optional(series.breadth.get(position).copied().flatten()),
                optional(series.co_movement.get(position).copied().flatten()),
                optional(series.dispersion.get(position).copied().flatten()),
                optional(
                    series
                        .relative_strength_slope
                        .get(position)
                        .copied()
                        .flatten()
                ),
                optional(series.leadership_rotation.get(position).copied().flatten()),
                optional(series.cross_asset_spread.get(position).copied().flatten()),
            );
        }
    }
    csv
}

/// The session readings for the evaluation timeframe.
pub(super) fn session_csv(
    candles: &[quantrule_data::Candle],
    sessions: &SessionReadings,
) -> String {
    let mut csv = String::from(
        "bar,timestamp,session_code,session_age,opening_range_high,opening_range_low,opening_range_atr,session_range_atr,session_vwap,overnight_return,intraday_return,calendar_bucket\n",
    );
    for (bar, candle) in candles.iter().enumerate() {
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{},{},{},{},{},{}",
            bar,
            candle.timestamp(),
            optional(sessions.session_code.get(bar)),
            optional(sessions.session_age.get(bar)),
            optional(sessions.opening_range_high.get(bar)),
            optional(sessions.opening_range_low.get(bar)),
            optional(sessions.opening_range_atr.get(bar)),
            optional(sessions.session_range_atr.get(bar)),
            optional(sessions.session_vwap.get(bar)),
            optional(sessions.overnight_return.get(bar)),
            optional(sessions.intraday_return.get(bar)),
            optional(sessions.calendar_bucket.get(bar)),
        );
    }
    csv
}

/// Every confirmed level for every ladder timeframe.
pub(super) fn levels_csv(run: &ModelRun, ladder: &[u64]) -> String {
    let mut csv = String::from(
        "timeframe_secs,reference_code,scale_code,kind_code,price,occurred_bar_index,available_bar_index,distance_atr\n",
    );
    for &timeframe_secs in ladder {
        let Some(timeframe) = run.timeframe(timeframe_secs) else {
            continue;
        };
        let latest = timeframe.len().saturating_sub(1);
        let close = timeframe.candle(latest).map(|candle| candle.close());
        let atr = timeframe.readings().atr14.get(latest);
        for level in timeframe.levels() {
            let distance = match (close, atr) {
                (Some(close), Some(atr)) if atr > 0.0 => Some((close - level.price) / atr),
                _ => None,
            };
            let kind = match level.kind {
                PivotKind::High => 1.0,
                PivotKind::Low => -1.0,
            };
            let scale = match level.scale {
                PivotScale::Minor => 1.0,
                PivotScale::Major => 2.0,
            };
            let _ = writeln!(
                csv,
                "{},{},{},{},{},{},{},{}",
                timeframe_secs,
                level.reference_code,
                scale,
                kind,
                level.price,
                level.occurred_at,
                level.available_at,
                optional(distance),
            );
        }
    }
    csv
}

/// Every retained progression leg for every ladder timeframe.
pub(super) fn legs_csv(run: &ModelRun, ladder: &[u64]) -> String {
    let mut csv = String::from(
        "timeframe_secs,leg_id,scale_code,origin_price,origin_occurred_at,origin_available_at,origin_confirmed_code,direction_code,target_price,target_basis_code,target_version,target_stable_code,progress,displacement_price,displacement_atr,lifecycle_code,stage_code,target_reached_code\n",
    );
    for &timeframe_secs in ladder {
        let Some(timeframe) = run.timeframe(timeframe_secs) else {
            continue;
        };
        for leg in timeframe.legs() {
            let _ = writeln!(
                csv,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                timeframe_secs,
                leg.leg_id,
                leg.scale_code,
                leg.origin_price,
                leg.origin_occurred_at,
                optional(leg.origin_available_at.map(|value| value as f64)),
                leg.origin_confirmed_code,
                leg.direction_code,
                optional(leg.target_price),
                optional(leg.target_basis_code.map(f64::from)),
                leg.target_version,
                leg.target_stable_code,
                optional(leg.progress),
                optional(leg.displacement_price),
                optional(leg.displacement_atr),
                leg.lifecycle_code,
                optional(leg.stage_code.map(f64::from)),
                optional(leg.target_reached_code.map(f64::from)),
            );
        }
    }
    csv
}

pub(super) fn optional(value: Option<f64>) -> String {
    value.map_or_else(String::new, |value| value.to_string())
}

/// Keep only the named columns from a CSV artifact, preserving header order.
///
/// A missing requested column is an error rather than a silent omission, so a
/// domain model artifact cannot silently lose a bound output.
///
/// # Errors
///
/// Returns the missing column name when the artifact does not publish it.
pub(super) fn filter_csv_columns(csv: &str, keep: &[&str]) -> Result<String, String> {
    let mut lines = csv.lines();
    let header = lines
        .next()
        .ok_or_else(|| "the artifact is empty".to_owned())?;
    let names: Vec<&str> = header.split(',').collect();
    let mut indices = Vec::with_capacity(keep.len());
    for column in keep {
        let index = names
            .iter()
            .position(|name| name == column)
            .ok_or_else(|| format!("the artifact has no column {column}"))?;
        indices.push(index);
    }
    indices.sort_unstable();
    indices.dedup();
    let mut out = String::new();
    out.push_str(
        &indices
            .iter()
            .map(|index| names[*index])
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push('\n');
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != names.len() {
            return Err("the artifact has a row with the wrong number of fields".to_owned());
        }
        out.push_str(
            &indices
                .iter()
                .map(|index| fields[*index])
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    Ok(out)
}

/// Keep only event rows whose stable `event_code` is owned by a domain model.
///
/// # Errors
///
/// Returns a message when the artifact is not shaped like an event CSV.
pub(super) fn filter_events_csv(csv: &str, keep_codes: &[u16]) -> Result<String, String> {
    let mut lines = csv.lines();
    let header = lines
        .next()
        .ok_or_else(|| "the artifact is empty".to_owned())?;
    let names: Vec<&str> = header.split(',').collect();
    let code_index = names
        .iter()
        .position(|name| *name == "event_code")
        .ok_or_else(|| "the event artifact has no event_code column".to_owned())?;
    let mut out = String::from(header);
    out.push('\n');
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != names.len() {
            return Err("the event artifact has a row with the wrong number of fields".to_owned());
        }
        let code: u16 = fields[code_index]
            .parse()
            .map_err(|_| "an event code is not an unsigned integer".to_owned())?;
        if keep_codes.contains(&code) {
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok(out)
}

pub(super) fn event_completeness(event: &EventRecord) -> Option<f64> {
    let required = match event.event_type {
        EventType::Level | EventType::Divergence => 2_u8,
        EventType::Signal => 1_u8,
    };
    let present =
        u8::from(event.primary_value.is_some()) + u8::from(event.reference_value.is_some());
    Some(f64::from(present.min(required)) / f64::from(required))
}

/// The per-bar condition values for a spec run.
pub(super) fn conditions_csv(
    evaluation: &quantrule_model::spec::SpecEvaluation,
    run: &ModelRun,
) -> String {
    let mut csv = String::from("condition_id,timeframe_secs,bar,timestamp,value\n");
    let Some(timeframe) = run.timeframe(evaluation.evaluation_timeframe_secs) else {
        return csv;
    };
    for condition in &evaluation.conditions {
        for (bar, value) in condition.values.iter().enumerate() {
            let Some(timestamp) = timeframe.open_times().get(bar) else {
                continue;
            };
            let _ = writeln!(
                csv,
                "{},{},{},{},{}",
                condition.id,
                evaluation.evaluation_timeframe_secs,
                bar,
                timestamp,
                u8::from(*value),
            );
        }
    }
    csv
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use quantrule_data::Candle;
    use quantrule_model::input::{MarketStateConfig, TimeframeInput};
    use quantrule_model::panel::{PanelInstrumentReadings, PanelReadings};
    use quantrule_model::readings::ReadingSeries;
    use quantrule_model::run::ModelRun;
    use quantrule_model::sessions::SessionReadings;

    use super::{
        domain_readings_csv, events_csv, filter_csv_columns, filter_events_csv, legs_csv,
        levels_csv, panel_csv, readings_csv, session_csv,
    };
    #[test]
    fn csv_column_filter_preserves_order_and_fails_on_missing_column() {
        let csv = "a,b,c\n1,2,3\n4,5,6\n";
        assert_eq!(
            filter_csv_columns(csv, &["c", "a"]).expect("selected columns"),
            "a,c\n1,3\n4,6\n"
        );
        let error = filter_csv_columns(csv, &["missing"]).expect_err("missing column");
        assert!(error.contains("missing"), "{error}");
    }
    #[test]
    fn event_filter_keeps_only_owned_codes() {
        let csv = "timeframe_secs,event_index,event_code,event_type_code\n60,0,9,3\n60,1,42,2\n";
        assert_eq!(
            filter_events_csv(csv, &[9]).expect("owned event"),
            "timeframe_secs,event_index,event_code,event_type_code\n60,0,9,3\n"
        );
        let error = filter_events_csv("a,b\n1,2\n", &[9]).expect_err("missing event_code column");
        assert!(error.contains("event_code"), "{error}");
    }

    fn candles() -> Vec<Candle> {
        (0..90)
            .map(|index| {
                let close = 100.0 + (index as f64 * 0.37).sin() * 3.0;
                Candle::new(
                    index as u64,
                    index as i64 * 300,
                    close,
                    close + 1.0,
                    close - 1.0,
                    close,
                    Some(1.0 + index as f64),
                )
                .expect("the test candle is valid")
            })
            .collect()
    }
    #[test]
    fn panel_csv_is_sorted_and_marks_the_leader() {
        let series = |relative: Option<f64>, lag: Option<f64>| PanelInstrumentReadings {
            relative_strength: vec![relative],
            leader_return: vec![lag],
            lead_lag: vec![lag.map(|value| -value)],
            breadth: vec![Some(2.0 / 3.0)],
            co_movement: vec![Some(1.0)],
            dispersion: vec![Some(0.0)],
            relative_strength_slope: vec![Some(0.0)],
            leadership_rotation: vec![Some(0.0)],
            cross_asset_spread: vec![Some(0.0)],
        };
        let mut instruments = BTreeMap::new();
        instruments.insert(String::from("ETH"), series(Some(-0.5), Some(1.0)));
        instruments.insert(String::from("BTC"), series(Some(0.5), Some(1.0)));
        let readings = PanelReadings {
            timestamps: vec![100],
            instruments,
            staleness_secs: BTreeMap::from([
                (String::from("ETH"), vec![Some(0)]),
                (String::from("BTC"), vec![Some(0)]),
            ]),
        };
        let csv = panel_csv(&readings, "BTC", 300, "open");
        assert_eq!(
            csv,
            "timestamp,instrument,is_leader,available_at,staleness_secs,relative_strength,leader_return,lead_lag,breadth,co_movement,dispersion,relative_strength_slope,leadership_rotation,cross_asset_spread\n\
             100,BTC,1,400,0,0.5,1,-1,0.6666666666666666,1,0,0,0,0\n\
             100,ETH,0,400,0,-0.5,1,-1,0.6666666666666666,1,0,0,0,0\n"
        );
    }
    #[test]
    fn session_csv_publishes_the_calendar_bucket() {
        let candles = candles()[..3].to_vec();
        let series = |values: [Option<f64>; 3]| ReadingSeries::new(values.to_vec());
        let sessions = SessionReadings {
            session_code: series([Some(1.0), Some(1.0), Some(0.0)]),
            session_age: series([Some(0.0), Some(1.0), None]),
            opening_range_high: series([Some(101.0), Some(101.0), None]),
            opening_range_low: series([Some(99.0), Some(99.0), None]),
            opening_range_atr: series([Some(2.0), Some(2.0), None]),
            session_range_atr: series([Some(2.0), Some(2.0), None]),
            session_vwap: series([Some(100.0), Some(100.0), None]),
            overnight_return: series([None, None, None]),
            intraday_return: series([Some(0.0), Some(0.5), None]),
            calendar_bucket: series([Some(301.0), Some(301.0), Some(301.0)]),
            time_of_day_baseline: series([None, None, None]),
            session_opening_gap: series([None, None, None]),
            session_overlap: series([None, None, None]),
            opening_range_extension: series([None, None, None]),
            calendar_seasonality_baseline: series([None, None, None]),
        };
        let csv = session_csv(&candles, &sessions);
        assert_eq!(csv.lines().count(), 4);
        assert!(csv.starts_with("bar,timestamp,session_code,session_age"));
        assert!(csv.lines().last().expect("last row").ends_with(",301"));
        assert!(csv.contains("0,0,1,0,101,99,2,2,100,,0,301"));
    }

    #[test]
    fn the_model_artifacts_have_headers_and_rows() {
        let candles = candles();
        let run = ModelRun::compute(
            &[TimeframeInput::new(300, &candles)],
            &MarketStateConfig::default(),
        );
        let ladder = [300_u64];

        let readings = readings_csv(&run, &ladder);
        assert!(readings.starts_with("timeframe_secs,bar,timestamp"));
        assert_eq!(readings.lines().count(), 91);
        let header: Vec<&str> = readings
            .lines()
            .next()
            .expect("readings header")
            .split(',')
            .collect();
        assert!(
            readings
                .lines()
                .skip(1)
                .all(|line| line.split(',').count() == header.len())
        );
        let fib_state = header
            .iter()
            .position(|column| *column == "fib_leg_state")
            .expect("fib_leg_state column");
        assert!(readings.lines().skip(1).any(|line| {
            line.split(',')
                .nth(fib_state)
                .is_some_and(|value| !value.is_empty())
        }));

        let events = events_csv(&run, &ladder);
        assert!(events.starts_with("timeframe_secs,event_index,event_code,event_type_code"));
        let timeframe = run.timeframe(300).expect("the timeframe");
        assert_eq!(events.lines().count(), timeframe.all_events().len() + 1);

        let levels = levels_csv(&run, &ladder);
        assert!(levels.starts_with("timeframe_secs,reference_code,scale_code"));
        assert_eq!(
            levels.lines().count(),
            run.timeframe(300).expect("the timeframe").levels().len() + 1
        );

        let legs = legs_csv(&run, &ladder);
        assert!(legs.starts_with("timeframe_secs,leg_id,scale_code"));
        assert_eq!(
            legs.lines().count(),
            run.timeframe(300).expect("the timeframe").legs().len() + 1
        );
        for csv in [readings, events, levels, legs] {
            assert!(!csv.contains("NaN"), "a CSV contains NaN");
        }
    }

    #[test]
    fn readings_csv_headers_are_unique() {
        let candles = candles();
        let run = ModelRun::compute(
            &[TimeframeInput::new(300, &candles)],
            &MarketStateConfig::default(),
        );
        let readings = readings_csv(&run, &[300]);
        let header = readings.lines().next().expect("the header");
        let columns: Vec<&str> = header.split(',').collect();
        let unique: std::collections::BTreeSet<&str> = columns.iter().copied().collect();
        assert_eq!(columns.len(), unique.len(), "duplicate reading header");
        assert!(unique.contains("atr_ratio"));
        assert!(unique.contains("extended_atr_ratio"));
        assert!(unique.contains("rvol_ratio"));
        assert!(unique.contains("extended_rvol_ratio"));
        assert!(unique.contains("macd_histogram_state"));
        assert!(unique.contains("balance_price"));
        assert!(unique.contains("balance_price_displacement_atr"));
        assert!(unique.contains("balance_price_reclaim_signal"));
        assert!(unique.contains("balance_price_migration_atr"));
        assert!(unique.contains("balance_price_compression_atr"));
        assert!(unique.contains("abs_balance_price_displacement_atr"));
        assert!(unique.contains("balance_price_upper_stretch_atr"));
        assert!(unique.contains("balance_price_poc_relation"));
        for column in "profile_hvn_nearest profile_lvn_nearest profile_hvn_count \
            profile_lvn_count session_profile_poc session_profile_vah session_profile_val \
            session_profile_va_position session_profile_poc_distance_atr \
            session_profile_poc_migration session_profile_ready composite_poc composite_vah \
            composite_val composite_va_position composite_poc_distance_atr naked_poc_above \
            naked_poc_below naked_poc_above_distance_atr naked_poc_below_distance_atr \
            naked_poc_count fib_leg_state fib_leg_age_bars fib_origin fib_1272 fib_1618 \
            fib_2618 fib_nearest_extension_ratio fib_nearest_extension_atr \
            fib_secondary_direction fib_secondary_low fib_secondary_high fib_secondary_236 \
            fib_secondary_382 fib_secondary_500 fib_secondary_618 fib_secondary_786 \
            fib_secondary_position fib_secondary_nearest_ratio fib_confluence_price \
            fib_confluence_count fib_confluence_distance_atr"
            .split_whitespace()
        {
            assert!(unique.contains(column), "missing new column {column}");
        }
        for extra in [
            "progress",
            "leg_direction",
            "session_code",
            "calendar_bucket",
        ] {
            assert!(!unique.contains(extra), "legacy header gained {extra}");
        }
    }
    #[test]
    fn domain_readings_add_only_declared_progression_and_session_columns() {
        let candles = candles();
        let run = ModelRun::compute(
            &[TimeframeInput::new(300, &candles)],
            &MarketStateConfig::default(),
        );
        let legacy = readings_csv(&run, &[300]);
        let domain = domain_readings_csv(&run, &[300], "open");
        let legacy_header: Vec<&str> = legacy.lines().next().expect("header").split(',').collect();
        let domain_header: Vec<&str> = domain.lines().next().expect("header").split(',').collect();
        assert_eq!(
            &domain_header[..legacy_header.len()],
            legacy_header.as_slice()
        );
        let extras = &domain_header[legacy_header.len()..];
        let mut expected = vec![
            "progress",
            "leg_direction",
            "progression_lifecycle_code",
            "session_code",
            "session_age",
            "session_vwap",
            "opening_range_high",
            "opening_range_low",
            "opening_range_atr",
            "overnight_return",
            "intraday_return",
            "session_range_atr",
            "calendar_bucket",
            "supertrend",
            "supertrend_direction",
            "ichimoku_tenkan",
            "ichimoku_kijun",
            "ichimoku_cloud_upper",
            "ichimoku_cloud_lower",
            "bollinger_middle",
            "bollinger_upper",
            "bollinger_lower",
            "bollinger_bandwidth",
            "chaikin_volatility",
            "stochastic_k",
            "stochastic_d",
            "cci",
            "tsi",
            "force_index",
            "chaikin_oscillator",
            "historical_extreme_range_ratio",
            "adverse_close_streak",
            "anchored_vwap",
            "rvol_time_of_day",
            "close_location_volume_pressure",
            "price_impact_proxy",
            "volume_per_range",
            "confirmed_pivot_rejection",
            "equal_highs_lows_flag",
            "equal_highs_lows_level",
            "measured_move_target",
            "measured_move_target_state",
            "chart_pattern_code",
            "chart_pattern_direction",
            "high_activity_limited_progress_flag",
            "high_activity_limited_progress_direction",
            "run_length",
            "pullback_depth",
            "bar_overlap_ratio",
            "range_compression_ratio",
            "choppiness_index",
            "time_of_day_baseline",
            "session_opening_gap",
            "session_overlap",
            "opening_range_extension",
            "calendar_seasonality_baseline",
        ];
        expected.extend(crate::artifact::model_bundle::elpm_csv::ELPM_DOMAIN_HEADER.split(','));
        let pressure_fields = quantrule_model::elpm_artifact::pressure_field_names();
        expected.extend(pressure_fields.iter().map(String::as_str));
        let accounting_fields = quantrule_model::elpm_artifact::out_of_range_field_names();
        expected.extend(accounting_fields.iter().map(String::as_str));
        expected.push("available_at");
        assert_eq!(extras, expected.as_slice());
        let first_domain_row: Vec<&str> = domain.lines().nth(1).expect("row").split(',').collect();
        let expected_available_at = (candles[0].timestamp() + 300).to_string();
        assert_eq!(
            first_domain_row.last().copied(),
            Some(expected_available_at.as_str())
        );
        let unique: std::collections::BTreeSet<&str> = domain_header.iter().copied().collect();
        assert_eq!(domain_header.len(), unique.len());
        for line in domain.lines().skip(1) {
            assert_eq!(line.split(',').count(), domain_header.len());
        }
        for line in legacy.lines().skip(1) {
            assert_eq!(line.split(',').count(), legacy_header.len());
        }
    }
}
