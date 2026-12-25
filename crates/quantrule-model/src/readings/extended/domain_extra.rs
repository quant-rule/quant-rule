//! Additional deterministic OHLCV readings used by the candidate domain models.
//!
//! Every value is causal: it uses closed bars and confirmed pivots available at
//! the current bar. Missing denominators publish `None`, never zero.

use super::oscillators::{cci, chaikin_oscillator, force_index, log10_fixed, stochastic, tsi};
use super::shared::{mean_volume, typical_price, volume};
use super::{Candle, ExtendedConfig, PivotKind, PivotScale, Readings};
use crate::readings::Pivot;
use crate::scope::ComputeScope;

/// Additional readings for momentum, risk, flow, liquidity, structure,
/// progression, path, and participation.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct DomainExtraReadings {
    pub(super) stochastic_k: Vec<Option<f64>>,
    pub(super) stochastic_d: Vec<Option<f64>>,
    pub(super) cci: Vec<Option<f64>>,
    pub(super) tsi: Vec<Option<f64>>,
    pub(super) force_index: Vec<Option<f64>>,
    pub(super) chaikin_oscillator: Vec<Option<f64>>,
    pub(super) historical_extreme_range_ratio: Vec<Option<f64>>,
    pub(super) adverse_close_streak: Vec<Option<f64>>,
    pub(super) anchored_vwap: Vec<Option<f64>>,
    pub(super) rvol_time_of_day: Vec<Option<f64>>,
    pub(super) close_location_volume_pressure: Vec<Option<f64>>,
    pub(super) price_impact_proxy: Vec<Option<f64>>,
    pub(super) volume_per_range: Vec<Option<f64>>,
    pub(super) confirmed_pivot_rejection: Vec<Option<f64>>,
    pub(super) equal_highs_lows_flag: Vec<Option<f64>>,
    pub(super) equal_highs_lows_level: Vec<Option<f64>>,
    pub(super) measured_move_target: Vec<Option<f64>>,
    pub(super) measured_move_target_state: Vec<Option<f64>>,
    pub(super) chart_pattern_code: Vec<Option<f64>>,
    pub(super) chart_pattern_direction: Vec<Option<f64>>,
    pub(super) high_activity_limited_progress_flag: Vec<Option<f64>>,
    pub(super) high_activity_limited_progress_direction: Vec<Option<f64>>,
    pub(super) run_length: Vec<Option<f64>>,
    pub(super) pullback_depth: Vec<Option<f64>>,
    pub(super) bar_overlap_ratio: Vec<Option<f64>>,
    pub(super) range_compression_ratio: Vec<Option<f64>>,
    pub(super) choppiness_index: Vec<Option<f64>>,
}

impl DomainExtraReadings {
    pub(super) fn empty(len: usize) -> Self {
        let null = || vec![None; len];
        Self {
            stochastic_k: null(),
            stochastic_d: null(),
            cci: null(),
            tsi: null(),
            force_index: null(),
            chaikin_oscillator: null(),
            historical_extreme_range_ratio: null(),
            adverse_close_streak: null(),
            anchored_vwap: null(),
            rvol_time_of_day: null(),
            close_location_volume_pressure: null(),
            price_impact_proxy: null(),
            volume_per_range: null(),
            confirmed_pivot_rejection: null(),
            equal_highs_lows_flag: null(),
            equal_highs_lows_level: null(),
            measured_move_target: null(),
            measured_move_target_state: null(),
            chart_pattern_code: null(),
            chart_pattern_direction: null(),
            high_activity_limited_progress_flag: null(),
            high_activity_limited_progress_direction: null(),
            run_length: null(),
            pullback_depth: null(),
            bar_overlap_ratio: null(),
            range_compression_ratio: null(),
            choppiness_index: null(),
        }
    }

    pub(super) fn compute(
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        scope: &ComputeScope,
    ) -> Self {
        let len = candles.len();
        let null = || vec![None; len];
        let need_stochastic = scope.needs_indicator("stochastic");
        let need_cci = scope.needs_indicator("cci");
        let need_tsi = scope.needs_indicator("tsi");
        let need_force_index = scope.needs_indicator("force_index");
        let need_chaikin_oscillator = scope.needs_indicator("chaikin_oscillator");
        let need_historical = scope.needs_indicator("historical_extreme_range_ratio");
        let need_adverse = scope.needs_indicator("adverse_close_streak");
        let need_anchored = scope.needs_indicator("anchored_vwap");
        let need_rvol_time_of_day = scope.needs_indicator("rvol_time_of_day");
        let need_close_location = scope.needs_indicator("close_location_volume_pressure");
        let need_price_impact = scope.needs_indicator("price_impact_proxy");
        let need_volume_per_range = scope.needs_indicator("volume_per_range");
        let need_confirmed_rejection = scope.needs_indicator("confirmed_pivot_rejection");
        let need_equal_highs_lows = scope.needs_indicator("equal_highs_lows");
        let need_measured_move = scope.needs_indicator("measured_move_targets");
        let need_chart_pattern = scope.needs_indicator("chart_pattern");
        let need_high_activity = scope.needs_indicator("high_activity_limited_progress");
        let need_run_length = scope.needs_indicator("run_length");
        let need_pullback_depth = scope.needs_indicator("pullback_depth");
        let need_bar_overlap = scope.needs_indicator("bar_overlap_ratio");
        let need_range_compression = scope.needs_indicator("range_compression_ratio");
        let need_choppiness = scope.needs_indicator("choppiness_index");
        let need_confirmed = need_confirmed_rejection
            || need_equal_highs_lows
            || need_measured_move
            || need_chart_pattern;
        let (stochastic_k, stochastic_d) = if need_stochastic {
            stochastic(candles, config.stochastic_window, config.stochastic_smooth)
        } else {
            (null(), null())
        };
        let cci = if need_cci {
            cci(candles, config.cci_window)
        } else {
            null()
        };
        let tsi = if need_tsi {
            tsi(candles, config.tsi_long, config.tsi_short)
        } else {
            null()
        };
        let force_index = if need_force_index {
            force_index(candles, config.force_window)
        } else {
            null()
        };
        let chaikin_oscillator = if need_chaikin_oscillator {
            chaikin_oscillator(candles)
        } else {
            null()
        };

        let mut historical_extreme_range_ratio = null();
        if need_historical {
            let window = config.extreme_range_window.max(1);
            for bar in 0..len {
                if bar + 1 < window {
                    continue;
                }
                let start = bar + 1 - window;
                let max_range = candles[start..=bar]
                    .iter()
                    .map(|candle| candle.high() - candle.low())
                    .fold(0.0_f64, f64::max);
                if max_range > 0.0 {
                    historical_extreme_range_ratio[bar] =
                        Some((candles[bar].high() - candles[bar].low()) / max_range);
                }
            }
        }

        let mut adverse_close_streak = null();
        if need_adverse {
            let mut streak = 0_i64;
            for bar in 0..len {
                if bar == 0 {
                    adverse_close_streak[bar] = Some(0.0);
                    continue;
                }
                if candles[bar].close() < candles[bar - 1].close() {
                    streak += 1;
                } else {
                    streak = 0;
                }
                adverse_close_streak[bar] = Some(streak as f64);
            }
        }

        let mut anchored_vwap = null();
        let mut rvol_time_of_day = null();
        let mut slot_volumes: std::collections::BTreeMap<i64, Vec<f64>> =
            std::collections::BTreeMap::new();
        let mut close_location_volume_pressure = null();
        let mut price_impact_proxy = null();
        let mut volume_per_range = null();
        let mut confirmed_pivot_rejection = null();
        let mut equal_highs_lows_flag = null();
        let mut equal_highs_lows_level = null();
        let mut measured_move_target = null();
        let mut measured_move_target_state = null();
        let mut active_measured_move: Option<ActiveMeasuredMove> = None;
        let mut chart_pattern_code = null();
        let mut chart_pattern_direction = null();
        let mut high_activity_limited_progress_flag = null();
        let mut high_activity_limited_progress_direction = null();
        let mut run_length = null();
        let mut pullback_depth = null();
        let mut bar_overlap_ratio = null();
        let mut range_compression_ratio = null();
        let mut choppiness_index = null();

        let mut streak_direction = 0_i64;
        let mut streak_length = 0_i64;
        for bar in 0..len {
            let candle = candles[bar];
            let range = candle.high() - candle.low();
            let atr = readings.atr14.get(bar).filter(|atr| *atr > 0.0);
            if need_anchored
                && let Some(pivot) = readings
                    .pivots
                    .confirmed_as_of(PivotScale::Major, bar)
                    .last()
            {
                let mut weighted = 0.0;
                let mut total = 0.0;
                let mut complete = true;
                for prior in &candles[pivot.occurred_at..=bar] {
                    let Some(volume) = volume(prior) else {
                        complete = false;
                        break;
                    };
                    weighted += typical_price(prior) * volume;
                    total += volume;
                }
                if complete && total > 0.0 {
                    anchored_vwap[bar] = Some(weighted / total);
                }
            }
            if need_rvol_time_of_day && let Some(volume) = volume(&candle) {
                let slot = candle.timestamp().rem_euclid(86_400);
                let history = slot_volumes.entry(slot).or_default();
                if history.len() >= config.time_of_day_min {
                    let window = config.time_of_day_window.max(1);
                    let start = history.len().saturating_sub(window);
                    let mean =
                        history[start..].iter().sum::<f64>() / (history.len() - start) as f64;
                    if mean > 0.0 {
                        rvol_time_of_day[bar] = Some(volume / mean);
                    }
                }
                history.push(volume);
            }
            if (need_close_location || need_price_impact)
                && let Some(volume) = volume(&candle)
                && let Some(mean) = mean_volume(candles, bar, config.rvol_fast)
                && mean > 0.0
            {
                if range > 0.0 && need_close_location {
                    let location = (candle.close() - candle.low()) / range;
                    close_location_volume_pressure[bar] =
                        Some((2.0 * location - 1.0) * volume / mean);
                }
                if need_price_impact
                    && volume > 0.0
                    && let Some(atr) = atr
                    && bar > 0
                {
                    let displacement = if range > 0.0 {
                        ((candle.close() - candles[bar - 1].close()).abs() / atr) / (volume / mean)
                    } else {
                        0.0
                    };
                    price_impact_proxy[bar] = Some(displacement);
                }
            }
            if need_volume_per_range
                && let Some(volume) = volume(&candle)
                && range > 0.0
            {
                volume_per_range[bar] = Some(volume / range);
            }
            if need_confirmed_rejection
                && let Some(atr) = atr
                && let Some(pivot) = readings
                    .pivots
                    .confirmed_as_of(PivotScale::Major, bar)
                    .last()
            {
                match pivot.kind {
                    PivotKind::High
                        if candle.high() > pivot.price
                            && candle.close() < pivot.price
                            && candle.close() >= pivot.price - atr =>
                    {
                        confirmed_pivot_rejection[bar] = Some(-1.0);
                    }
                    PivotKind::Low
                        if candle.low() < pivot.price
                            && candle.close() > pivot.price
                            && candle.close() <= pivot.price + atr =>
                    {
                        confirmed_pivot_rejection[bar] = Some(1.0);
                    }
                    _ => {}
                }
            }
            let confirmed: Vec<_> = if need_confirmed {
                readings
                    .pivots
                    .confirmed_as_of(PivotScale::Major, bar)
                    .filter(|pivot| pivot.available_at <= bar)
                    .collect()
            } else {
                Vec::new()
            };
            if need_equal_highs_lows && let (Some(atr), true) = (atr, confirmed.len() >= 2) {
                let tolerance = config.band_atr * atr;
                let highs: Vec<f64> = confirmed
                    .iter()
                    .filter(|pivot| pivot.kind == PivotKind::High)
                    .map(|pivot| pivot.price)
                    .collect();
                let lows: Vec<f64> = confirmed
                    .iter()
                    .filter(|pivot| pivot.kind == PivotKind::Low)
                    .map(|pivot| pivot.price)
                    .collect();
                if let Some((cluster, count)) = closest_cluster(&highs, tolerance)
                    && count >= 2
                {
                    equal_highs_lows_flag[bar] = Some(1.0);
                    equal_highs_lows_level[bar] = Some(cluster);
                } else if let Some((cluster, count)) = closest_cluster(&lows, tolerance)
                    && count >= 2
                {
                    equal_highs_lows_flag[bar] = Some(-1.0);
                    equal_highs_lows_level[bar] = Some(cluster);
                }
            }
            if (need_measured_move || need_chart_pattern) && confirmed.len() >= 2 {
                if need_measured_move {
                    let last = *confirmed[confirmed.len() - 1];
                    let prior = *confirmed[confirmed.len() - 2];
                    let (origin, extreme, direction) = match (prior.kind, last.kind) {
                        (PivotKind::Low, PivotKind::High) => (prior.price, last.price, 1_i8),
                        (PivotKind::High, PivotKind::Low) => (prior.price, last.price, -1_i8),
                        _ => (0.0, 0.0, 0),
                    };
                    if direction != 0 {
                        let target = extreme + direction as f64 * (extreme - origin).abs();
                        let observed = measured_move_state(direction, candle, target, origin);
                        // A resolved state belongs to the target identity, not
                        // to one candle. Keep it sticky until a new confirmed
                        // pivot pair defines a different target.
                        let state = match active_measured_move {
                            Some(active) if active.prior == prior && active.last == last => {
                                if active.state == 0.0 {
                                    observed
                                } else {
                                    active.state
                                }
                            }
                            _ => observed,
                        };
                        active_measured_move = Some(ActiveMeasuredMove { prior, last, state });
                        measured_move_target[bar] = Some(target);
                        measured_move_target_state[bar] = Some(state);
                    } else {
                        active_measured_move = None;
                    }
                }
                if need_chart_pattern && let (Some(atr), true) = (atr, confirmed.len() >= 3) {
                    let tolerance = config.band_atr * atr;
                    let highs: Vec<_> = confirmed
                        .iter()
                        .filter(|pivot| pivot.kind == PivotKind::High)
                        .collect();
                    let lows: Vec<_> = confirmed
                        .iter()
                        .filter(|pivot| pivot.kind == PivotKind::Low)
                        .collect();
                    if highs.len() >= 2 {
                        let last_high = highs[highs.len() - 1].price;
                        let prior_high = highs[highs.len() - 2].price;
                        if (last_high - prior_high).abs() <= tolerance
                            && let Some(neckline) = lows
                                .iter()
                                .rev()
                                .find(|low| {
                                    low.occurred_at > highs[highs.len() - 2].occurred_at
                                        && low.occurred_at < highs[highs.len() - 1].occurred_at
                                })
                                .map(|low| low.price)
                            && candle.close() < neckline
                        {
                            chart_pattern_code[bar] = Some(1.0);
                            chart_pattern_direction[bar] = Some(-1.0);
                        }
                    }
                    if highs.len() >= 3 {
                        let right = highs[highs.len() - 1].price;
                        let head = highs[highs.len() - 2].price;
                        let left = highs[highs.len() - 3].price;
                        if head > left
                            && head > right
                            && (left - right).abs() <= tolerance
                            && let Some(neckline) = lows
                                .iter()
                                .rev()
                                .filter(|low| {
                                    low.occurred_at > highs[highs.len() - 3].occurred_at
                                        && low.occurred_at < highs[highs.len() - 1].occurred_at
                                })
                                .map(|low| low.price)
                                .fold(None, |acc: Option<f64>, value| {
                                    Some(acc.map_or(value, |best| best.min(value)))
                                })
                            && candle.close() < neckline
                        {
                            chart_pattern_code[bar] = Some(2.0);
                            chart_pattern_direction[bar] = Some(-1.0);
                        }
                    }
                    if lows.len() >= 2 {
                        let last_low = lows[lows.len() - 1].price;
                        let prior_low = lows[lows.len() - 2].price;
                        if (last_low - prior_low).abs() <= tolerance
                            && let Some(neckline) = highs
                                .iter()
                                .rev()
                                .find(|high| {
                                    high.occurred_at > lows[lows.len() - 2].occurred_at
                                        && high.occurred_at < lows[lows.len() - 1].occurred_at
                                })
                                .map(|high| high.price)
                            && candle.close() > neckline
                        {
                            chart_pattern_code[bar] = Some(-1.0);
                            chart_pattern_direction[bar] = Some(1.0);
                        }
                    }
                    if lows.len() >= 3 {
                        let right = lows[lows.len() - 1].price;
                        let head = lows[lows.len() - 2].price;
                        let left = lows[lows.len() - 3].price;
                        if head < left
                            && head < right
                            && (left - right).abs() <= tolerance
                            && let Some(neckline) = highs
                                .iter()
                                .rev()
                                .filter(|high| {
                                    high.occurred_at > lows[lows.len() - 3].occurred_at
                                        && high.occurred_at < lows[lows.len() - 1].occurred_at
                                })
                                .map(|high| high.price)
                                .fold(None, |acc: Option<f64>, value| {
                                    Some(acc.map_or(value, |best| best.max(value)))
                                })
                            && candle.close() > neckline
                        {
                            chart_pattern_code[bar] = Some(-2.0);
                            chart_pattern_direction[bar] = Some(1.0);
                        }
                    }
                }
            }
            if need_high_activity
                && let (Some(volume), Some(fast_mean)) =
                    (volume(&candle), mean_volume(candles, bar, config.rvol_fast))
                && fast_mean > 0.0
            {
                let relative = volume / fast_mean;
                if let Some(atr) = atr
                    && relative >= config.absorption_volume
                    && range / atr <= config.absorption_range_atr
                {
                    high_activity_limited_progress_flag[bar] = Some(1.0);
                    let location = if range > 0.0 {
                        (candle.close() - candle.low()) / range
                    } else {
                        0.5
                    };
                    high_activity_limited_progress_direction[bar] =
                        Some(if location >= 0.5 { 1.0 } else { -1.0 });
                }
            }
            if need_run_length && bar > 0 {
                let change = candle.close() - candles[bar - 1].close();
                let direction = if change > 0.0 {
                    1
                } else if change < 0.0 {
                    -1
                } else {
                    0
                };
                if direction != 0 && direction == streak_direction {
                    streak_length += 1;
                } else if direction != 0 {
                    streak_direction = direction;
                    streak_length = 1;
                } else {
                    streak_direction = 0;
                    streak_length = 0;
                }
                run_length[bar] = Some((streak_direction * streak_length) as f64);
            }
            if need_bar_overlap && bar > 0 {
                let previous = candles[bar - 1];
                let union = previous.high().max(candle.high()) - previous.low().min(candle.low());
                let overlap = (previous.high().min(candle.high())
                    - previous.low().max(candle.low()))
                .max(0.0);
                if union > 0.0 {
                    bar_overlap_ratio[bar] = Some(overlap / union);
                }
            }
            let path_window = config.path_window.max(1);
            if (need_pullback_depth || need_range_compression) && bar + 1 >= path_window {
                let start = bar + 1 - path_window;
                let mut high = f64::NEG_INFINITY;
                let mut low = f64::INFINITY;
                let mut range_sum = 0.0;
                for prior in &candles[start..=bar] {
                    high = high.max(prior.high());
                    low = low.min(prior.low());
                    range_sum += prior.high() - prior.low();
                }
                if need_pullback_depth && high > low {
                    pullback_depth[bar] = Some((high - candle.close()) / (high - low));
                }
                if need_range_compression {
                    let mean_range = range_sum / path_window as f64;
                    if mean_range > 0.0 {
                        range_compression_ratio[bar] = Some(range / mean_range);
                    }
                }
            }
            if need_choppiness {
                let chop_window = config.choppiness_window.max(2);
                if bar + 1 >= chop_window {
                    let start = bar + 1 - chop_window;
                    let mut high = f64::NEG_INFINITY;
                    let mut low = f64::INFINITY;
                    for prior in &candles[start..=bar] {
                        high = high.max(prior.high());
                        low = low.min(prior.low());
                    }
                    let mut tr = 0.0;
                    for index in start..=bar {
                        let true_range = if index == 0 {
                            candles[index].high() - candles[index].low()
                        } else {
                            let prior = candles[index - 1].close();
                            (candles[index].high() - candles[index].low())
                                .max((candles[index].high() - prior).abs())
                                .max((candles[index].low() - prior).abs())
                        };
                        tr += true_range;
                    }
                    let span = high - low;
                    if span > 0.0
                        && tr > 0.0
                        && let (Some(numerator), Some(denominator)) =
                            (log10_fixed(tr / span), log10_fixed(chop_window as f64))
                        && denominator.abs() > 0.0
                    {
                        choppiness_index[bar] = Some(100.0 * numerator / denominator);
                    }
                }
            }
        }
        // Pullback depth also uses the up-leg convention; prefer depth from the
        // path low for upward movement and keep the range-normalized reading.
        Self {
            stochastic_k,
            stochastic_d,
            cci,
            tsi,
            force_index,
            chaikin_oscillator,
            historical_extreme_range_ratio,
            adverse_close_streak,
            anchored_vwap,
            rvol_time_of_day,
            close_location_volume_pressure,
            price_impact_proxy,
            volume_per_range,
            confirmed_pivot_rejection,
            equal_highs_lows_flag,
            equal_highs_lows_level,
            measured_move_target,
            measured_move_target_state,
            chart_pattern_code,
            chart_pattern_direction,
            high_activity_limited_progress_flag,
            high_activity_limited_progress_direction,
            run_length,
            pullback_depth,
            bar_overlap_ratio,
            range_compression_ratio,
            choppiness_index,
        }
    }
}

/// The measured-move target currently tracked across bars.
///
/// The confirmed pivot pair is the target identity: a new pivot pair resets
/// the state, while the same pair keeps its first resolved state.
#[derive(Clone, Copy)]
struct ActiveMeasuredMove {
    prior: Pivot,
    last: Pivot,
    state: f64,
}

/// Classifies a measured-move target bar.
///
/// A bar that touches both the target and the invalidation origin cannot
/// establish which occurred first from OHLCV alone. The contract requires an
/// explicit ambiguous code rather than assuming the favourable target-first
/// sequence; `2.0` is that ambiguous code.
pub(super) fn measured_move_state(direction: i8, candle: Candle, target: f64, origin: f64) -> f64 {
    let target_hit = if direction > 0 {
        candle.high() >= target
    } else {
        candle.low() <= target
    };
    let invalidated = if direction > 0 {
        candle.low() <= origin
    } else {
        candle.high() >= origin
    };
    match (target_hit, invalidated) {
        (true, true) => 2.0,
        (true, false) => 1.0,
        (false, true) => -1.0,
        (false, false) => 0.0,
    }
}

fn closest_cluster(values: &[f64], tolerance: f64) -> Option<(f64, usize)> {
    let mut best: Option<(f64, usize)> = None;
    for (index, value) in values.iter().enumerate() {
        let mut count = 0_usize;
        let mut sum = 0.0;
        for other in values.iter().skip(index) {
            if (other - value).abs() <= tolerance {
                count += 1;
                sum += other;
            }
        }
        if count >= 2 {
            let center = sum / count as f64;
            if best.is_none_or(|(_, best_count)| count > best_count) {
                best = Some((center, count));
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::{ExtendedConfig, measured_move_state};
    use crate::readings::{Candle, ExtendedReadings, Readings};

    fn candle(high: f64, low: f64) -> Candle {
        Candle::new(
            0,
            0,
            (high + low) / 2.0,
            high,
            low,
            (high + low) / 2.0,
            Some(1.0),
        )
        .expect("valid candle")
    }

    #[test]
    fn measured_move_state_is_ambiguous_when_one_bar_touches_target_and_origin() {
        // Up target at 110, origin 100: the bar touches both sides.
        assert_eq!(
            measured_move_state(1, candle(111.0, 99.0), 110.0, 100.0),
            2.0
        );
        // Down target at 90, origin 100: the bar touches both sides.
        assert_eq!(
            measured_move_state(-1, candle(101.0, 89.0), 90.0, 100.0),
            2.0
        );
        // Equality at the invalidation origin is also a touch.
        assert_eq!(
            measured_move_state(1, candle(111.0, 100.0), 110.0, 100.0),
            2.0
        );
        assert_eq!(
            measured_move_state(-1, candle(100.0, 89.0), 90.0, 100.0),
            2.0
        );
    }

    #[test]
    fn measured_move_state_keeps_unambiguous_target_invalidation_and_pending_codes() {
        assert_eq!(
            measured_move_state(1, candle(111.0, 100.5), 110.0, 100.0),
            1.0
        );
        assert_eq!(
            measured_move_state(1, candle(109.0, 99.0), 110.0, 100.0),
            -1.0
        );
        assert_eq!(
            measured_move_state(1, candle(109.0, 100.5), 110.0, 100.0),
            0.0
        );
        assert_eq!(
            measured_move_state(-1, candle(99.5, 89.0), 90.0, 100.0),
            1.0
        );
        assert_eq!(
            measured_move_state(-1, candle(101.0, 91.0), 90.0, 100.0),
            -1.0
        );
    }

    #[test]
    fn rvol_time_of_day_groups_by_utc_slot_and_requires_ten_prior_observations() {
        let mut candles = Vec::new();
        for day in 0..10_i64 {
            let timestamp = 1_704_067_200 + day * 86_400 + 3_600;
            candles.push(
                Candle::new(day as u64, timestamp, 100.0, 101.0, 99.0, 100.5, Some(2.0))
                    .expect("valid candle"),
            );
        }
        // Bar 10 is a different UTC slot; bar 11 returns to the first slot.
        let other_slot = Candle::new(
            10,
            1_704_067_200 + 10 * 86_400 + 7_200,
            100.0,
            101.0,
            99.0,
            100.5,
            Some(2.0),
        )
        .expect("valid other-slot candle");
        let returning = Candle::new(
            11,
            1_704_067_200 + 11 * 86_400 + 3_600,
            100.0,
            101.0,
            99.0,
            100.5,
            Some(2.0),
        )
        .expect("valid returning candle");
        candles.push(other_slot);
        candles.push(returning);
        let readings = Readings::compute(&candles);
        let extended = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
        assert_eq!(extended.rvol_time_of_day.get(9), None);
        assert_eq!(extended.rvol_time_of_day.get(10), None);
        let value = extended
            .rvol_time_of_day
            .get(11)
            .expect("ten prior bars in the same UTC slot");
        assert!((value - 1.0).abs() < 1e-12, "value = {value}");
    }
}
