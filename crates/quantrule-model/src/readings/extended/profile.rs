//! Volume-profile readings.
//!
//! The rolling profile reconstructs volume-at-price from OHLCV bars by
//! spreading each bar's volume uniformly over every price bin its high-low
//! range intersects. Session, developing, composite, node, and naked-POC
//! readings share that allocation rule. Everything is deterministic,
//! rule-pure arithmetic over closed candles.

use crate::sessions::{SessionConfig, session_bucket};
use quantrule_data::TimestampConvention;

use super::shared::{typical_price, volume};
use super::{Candle, ExtendedConfig, Readings};

pub(super) struct ProfileSeries {
    pub(super) poc: Vec<Option<f64>>,
    pub(super) vah: Vec<Option<f64>>,
    pub(super) val: Vec<Option<f64>>,
    pub(super) poc_distance_atr: Vec<Option<f64>>,
    pub(super) va_position: Vec<Option<f64>>,
    pub(super) skew: Vec<Option<f64>>,
    pub(super) concentration: Vec<Option<f64>>,
    pub(super) poc_migration: Vec<Option<f64>>,
    pub(super) hvn_nearest: Vec<Option<f64>>,
    pub(super) lvn_nearest: Vec<Option<f64>>,
    pub(super) hvn_count: Vec<Option<f64>>,
    pub(super) lvn_count: Vec<Option<f64>>,
    pub(super) session_profile_poc: Vec<Option<f64>>,
    pub(super) session_profile_vah: Vec<Option<f64>>,
    pub(super) session_profile_val: Vec<Option<f64>>,
    pub(super) session_profile_va_position: Vec<Option<f64>>,
    pub(super) session_profile_poc_distance_atr: Vec<Option<f64>>,
    pub(super) session_profile_poc_migration: Vec<Option<f64>>,
    pub(super) session_profile_ready: Vec<Option<f64>>,
    pub(super) composite_poc: Vec<Option<f64>>,
    pub(super) composite_vah: Vec<Option<f64>>,
    pub(super) composite_val: Vec<Option<f64>>,
    pub(super) composite_va_position: Vec<Option<f64>>,
    pub(super) composite_poc_distance_atr: Vec<Option<f64>>,
    pub(super) naked_poc_above: Vec<Option<f64>>,
    pub(super) naked_poc_below: Vec<Option<f64>>,
    pub(super) naked_poc_above_distance_atr: Vec<Option<f64>>,
    pub(super) naked_poc_below_distance_atr: Vec<Option<f64>>,
    pub(super) naked_poc_count: Vec<Option<f64>>,
    pub(super) naked_poc_tests: Vec<(usize, f64)>,
    pub(super) session_ids: Vec<Option<u64>>,
    pub(super) balance_price: Vec<Option<f64>>,
    pub(super) balance_price_displacement_atr: Vec<Option<f64>>,
    pub(super) balance_price_reclaim_signal: Vec<Option<f64>>,
    pub(super) balance_price_migration_atr: Vec<Option<f64>>,
    pub(super) balance_price_compression_atr: Vec<Option<f64>>,
    pub(super) abs_balance_price_displacement_atr: Vec<Option<f64>>,
    pub(super) balance_price_upper_stretch_atr: Vec<Option<f64>>,
    pub(super) balance_price_poc_relation: Vec<Option<f64>>,
}

impl ProfileSeries {
    pub(super) fn empty(len: usize) -> Self {
        let null = || vec![None; len];
        Self {
            poc: null(),
            vah: null(),
            val: null(),
            poc_distance_atr: null(),
            va_position: null(),
            skew: null(),
            concentration: null(),
            poc_migration: null(),
            hvn_nearest: null(),
            lvn_nearest: null(),
            hvn_count: null(),
            lvn_count: null(),
            session_profile_poc: null(),
            session_profile_vah: null(),
            session_profile_val: null(),
            session_profile_va_position: null(),
            session_profile_poc_distance_atr: null(),
            session_profile_poc_migration: null(),
            session_profile_ready: null(),
            composite_poc: null(),
            composite_vah: null(),
            composite_val: null(),
            composite_va_position: null(),
            composite_poc_distance_atr: null(),
            naked_poc_above: null(),
            naked_poc_below: null(),
            naked_poc_above_distance_atr: null(),
            naked_poc_below_distance_atr: null(),
            naked_poc_count: null(),
            naked_poc_tests: Vec::new(),
            session_ids: vec![None; len],
            balance_price: null(),
            balance_price_displacement_atr: null(),
            balance_price_reclaim_signal: null(),
            balance_price_migration_atr: null(),
            balance_price_compression_atr: null(),
            abs_balance_price_displacement_atr: null(),
            balance_price_upper_stretch_atr: null(),
            balance_price_poc_relation: null(),
        }
    }

    pub(super) fn compute_with_convention(
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        timeframe_secs: u64,
        convention: TimestampConvention,
    ) -> Self {
        let len = candles.len();
        let null = || vec![None; len];
        let mut series = Self {
            poc: null(),
            vah: null(),
            val: null(),
            poc_distance_atr: null(),
            va_position: null(),
            skew: null(),
            concentration: null(),
            poc_migration: null(),
            hvn_nearest: null(),
            lvn_nearest: null(),
            hvn_count: null(),
            lvn_count: null(),
            session_profile_poc: null(),
            session_profile_vah: null(),
            session_profile_val: null(),
            session_profile_va_position: null(),
            session_profile_poc_distance_atr: null(),
            session_profile_poc_migration: null(),
            session_profile_ready: null(),
            composite_poc: null(),
            composite_vah: null(),
            composite_val: null(),
            composite_va_position: null(),
            composite_poc_distance_atr: null(),
            naked_poc_above: null(),
            naked_poc_below: null(),
            naked_poc_above_distance_atr: null(),
            naked_poc_below_distance_atr: null(),
            naked_poc_count: null(),
            naked_poc_tests: Vec::new(),
            session_ids: vec![None; len],
            balance_price: null(),
            balance_price_displacement_atr: null(),
            balance_price_reclaim_signal: null(),
            balance_price_migration_atr: null(),
            balance_price_compression_atr: null(),
            abs_balance_price_displacement_atr: null(),
            balance_price_upper_stretch_atr: null(),
            balance_price_poc_relation: null(),
        };
        let window = config.profile_window;
        let bins = config.profile_bins;
        if window == 0 || bins == 0 || len == 0 || config.profile_value_area <= 0.0 {
            return series;
        }
        series.compute_rolling(candles, readings, config);
        series.compute_scoped(candles, readings, config, timeframe_secs, convention);
        series
    }

    fn compute_rolling(
        &mut self,
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
    ) {
        let len = candles.len();
        let window = config.profile_window;
        if len < window {
            return;
        }
        for bar in (window - 1)..len {
            let start = bar + 1 - window;
            let indices: Vec<usize> = (start..=bar).collect();
            if let Some(stats) = profile_stats(candles, &indices, config) {
                self.poc[bar] = Some(stats.poc);
                self.vah[bar] = Some(stats.vah);
                self.val[bar] = Some(stats.val);
                self.skew[bar] = Some(stats.skew);
                self.concentration[bar] = Some(stats.concentration);
                if bar >= window
                    && let Some(previous) = self.poc[bar - window]
                {
                    self.poc_migration[bar] = Some(stats.poc - previous);
                }
                let close = candles[bar].close();
                if let Some(atr) = readings.atr14.get(bar).filter(|atr| *atr > 0.0) {
                    self.poc_distance_atr[bar] = Some((close - stats.poc) / atr);
                }
                if stats.vah > stats.val {
                    self.va_position[bar] = Some((close - stats.val) / (stats.vah - stats.val));
                }
                if let Some((price, _)) = nearest_price(&stats.hvn, close) {
                    self.hvn_nearest[bar] = Some(price);
                }
                if let Some((price, _)) = nearest_price(&stats.lvn, close) {
                    self.lvn_nearest[bar] = Some(price);
                }
                self.hvn_count[bar] = Some(stats.hvn.len() as f64);
                self.lvn_count[bar] = Some(stats.lvn.len() as f64);
            }
            self.compute_balance_price(candles, readings, config, bar, start);
        }
    }

    /// Preserves the existing balance-price median calculation and its
    /// derived readings, which are a separate registered indicator.
    fn compute_balance_price(
        &mut self,
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        bar: usize,
        start: usize,
    ) {
        let bins = config.profile_bins;
        let window = config.profile_window;
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for candle in &candles[start..=bar] {
            low = low.min(candle.low());
            high = high.max(candle.high());
        }
        if !low.is_finite() || !high.is_finite() || high <= low {
            return;
        }
        let width = (high - low) / bins as f64;
        let mut buckets = vec![0.0; bins];
        let mut total = 0.0;
        for candle in &candles[start..=bar] {
            let Some(volume) = volume(candle) else {
                return;
            };
            if volume <= 0.0 {
                continue;
            }
            let index = (((typical_price(candle) - low) / width) as usize).min(bins - 1);
            buckets[index] += volume;
            total += volume;
        }
        if total <= 0.0 {
            return;
        }
        let half = total / 2.0;
        let mut cumulative = 0.0;
        let mut balance_index = 0;
        for (index, bucket) in buckets.iter().enumerate() {
            cumulative += *bucket;
            if cumulative >= half {
                balance_index = index;
                break;
            }
        }
        let balance_price = low + (balance_index as f64 + 0.5) * width;
        self.balance_price[bar] = Some(balance_price);
        // The relation is defined against the published rolling POC, not a
        // separate histogram; leave it null when either input is unavailable.
        if let Some(published_poc) = self.poc[bar] {
            self.balance_price_poc_relation[bar] =
                Some(crate::kernel::sign(published_poc - balance_price));
        }
        let atr = readings.atr14.get(bar).filter(|atr| *atr > 0.0);
        if bar > 0
            && let (Some(previous_balance), Some(previous_candle)) =
                (self.balance_price[bar - 1], candles.get(bar - 1))
        {
            let previous_close = previous_candle.close();
            if previous_close <= previous_balance && candles[bar].close() > balance_price {
                self.balance_price_reclaim_signal[bar] = Some(1.0);
            } else if previous_close >= previous_balance && candles[bar].close() < balance_price {
                self.balance_price_reclaim_signal[bar] = Some(-1.0);
            }
        }
        if let Some(atr) = atr {
            let displacement = (candles[bar].close() - balance_price) / atr;
            self.balance_price_displacement_atr[bar] = Some(displacement);
            self.abs_balance_price_displacement_atr[bar] = Some(displacement.abs());
            self.balance_price_upper_stretch_atr[bar] = Some(displacement.max(0.0));
            let migration_bars = config.balance_price_migration_bars;
            if bar >= migration_bars
                && let Some(previous) = self.balance_price[bar - migration_bars]
            {
                self.balance_price_migration_atr[bar] = Some((balance_price - previous) / atr);
            }
            let compression_bars = config.balance_price_migration_bars;
            if bar >= compression_bars
                && let Some(previous) = self.balance_price[bar - compression_bars]
            {
                self.balance_price_compression_atr[bar] =
                    Some(-(balance_price - previous).abs() / atr);
            }
        }
        let _ = window;
    }

    fn compute_scoped(
        &mut self,
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        timeframe_secs: u64,
        convention: TimestampConvention,
    ) {
        let len = candles.len();
        let session_config = SessionConfig::london();
        let interval = i64::try_from(timeframe_secs).unwrap_or(i64::MAX);
        let ranges = session_ranges(candles, &session_config, interval, convention);
        let mut range_of_bar = vec![None; len];
        for (index, range) in ranges.iter().enumerate() {
            for (slot, session) in range_of_bar[range.start..=range.end]
                .iter_mut()
                .zip(self.session_ids[range.start..=range.end].iter_mut())
            {
                *slot = Some((index, range.start));
                *session = Some(index as u64);
            }
        }
        for (bar, candle) in candles.iter().enumerate() {
            let Some((range_index, range_start)) = range_of_bar[bar] else {
                continue;
            };
            let indices: Vec<usize> = (range_start..=bar).collect();
            if let Some(stats) = profile_stats(candles, &indices, config) {
                let close = candle.close();
                self.session_profile_poc[bar] = Some(stats.poc);
                self.session_profile_vah[bar] = Some(stats.vah);
                self.session_profile_val[bar] = Some(stats.val);
                self.session_profile_ready[bar] = Some(1.0);
                if stats.vah > stats.val {
                    self.session_profile_va_position[bar] =
                        Some((close - stats.val) / (stats.vah - stats.val));
                }
                if let Some(atr) = readings.atr14.get(bar).filter(|atr| *atr > 0.0) {
                    self.session_profile_poc_distance_atr[bar] = Some((close - stats.poc) / atr);
                }
                if bar > range_start
                    && let Some(previous) = self.session_profile_poc[bar - 1]
                {
                    self.session_profile_poc_migration[bar] = Some(stats.poc - previous);
                }
            }
            let composite_sessions = config.profile_composite_sessions.max(1);
            if range_index + 1 >= composite_sessions {
                let first = range_index + 1 - composite_sessions;
                let mut indices = Vec::new();
                for range in &ranges[first..range_index] {
                    indices.extend(range.start..=range.end);
                }
                indices.extend(range_start..=bar);
                if let Some(stats) = profile_stats(candles, &indices, config) {
                    let close = candle.close();
                    self.composite_poc[bar] = Some(stats.poc);
                    self.composite_vah[bar] = Some(stats.vah);
                    self.composite_val[bar] = Some(stats.val);
                    if stats.vah > stats.val {
                        self.composite_va_position[bar] =
                            Some((close - stats.val) / (stats.vah - stats.val));
                    }
                    if let Some(atr) = readings.atr14.get(bar).filter(|atr| *atr > 0.0) {
                        self.composite_poc_distance_atr[bar] = Some((close - stats.poc) / atr);
                    }
                }
            }
        }
        self.compute_naked_pocs(candles, readings, config, &ranges);
    }

    fn compute_naked_pocs(
        &mut self,
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        ranges: &[SessionRange],
    ) {
        let session_pocs: Vec<Option<f64>> = ranges
            .iter()
            .map(|range| {
                let indices: Vec<usize> = (range.start..=range.end).collect();
                profile_stats(candles, &indices, config).map(|stats| stats.poc)
            })
            .collect();
        let mut pending: Vec<(usize, f64)> = Vec::new();
        let mut next_finalize = 0;
        let retention = config.profile_naked_poc_retention.max(1);
        for (bar, candle) in candles.iter().enumerate() {
            while next_finalize < ranges.len() && ranges[next_finalize].end < bar {
                if let Some(Some(poc)) = session_pocs.get(next_finalize) {
                    let first_kept = next_finalize.saturating_sub(retention.saturating_sub(1));
                    if next_finalize >= first_kept {
                        pending.push((next_finalize, *poc));
                    }
                }
                next_finalize += 1;
                let first_kept = next_finalize.saturating_sub(retention);
                pending.retain(|(session, _)| *session >= first_kept);
            }
            let atr = readings.atr14.get(bar).filter(|atr| *atr > 0.0);
            if let Some(atr) = atr {
                let tolerance = config.profile_naked_poc_tolerance_atr * atr;
                let mut touched = Vec::new();
                pending.retain(|(_, poc)| {
                    let hit = candle.high() >= *poc - tolerance && candle.low() <= *poc + tolerance;
                    if hit {
                        touched.push(*poc);
                    }
                    !hit
                });
                touched.sort_by(|a, b| a.total_cmp(b));
                for poc in touched {
                    self.naked_poc_tests.push((bar, poc));
                }
            }
            // Bars are visited in order and each bar's touches are appended in
            // ascending price order, so the test vector stays sorted by
            // `(bar, price)` without a per-bar resort.
            self.naked_poc_count[bar] = Some(pending.len() as f64);
            if pending.is_empty() {
                continue;
            }
            let close = candle.close();
            let above = pending
                .iter()
                .map(|(_, poc)| *poc)
                .filter(|poc| *poc >= close)
                .min_by(|a, b| a.total_cmp(b));
            let below = pending
                .iter()
                .map(|(_, poc)| *poc)
                .filter(|poc| *poc <= close)
                .max_by(|a, b| a.total_cmp(b));
            if let Some(price) = above {
                self.naked_poc_above[bar] = Some(price);
                if let Some(atr) = atr {
                    self.naked_poc_above_distance_atr[bar] = Some((price - close) / atr);
                }
            }
            if let Some(price) = below {
                self.naked_poc_below[bar] = Some(price);
                if let Some(atr) = atr {
                    self.naked_poc_below_distance_atr[bar] = Some((close - price) / atr);
                }
            }
        }
    }
}

struct SessionRange {
    start: usize,
    end: usize,
}

fn session_ranges(
    candles: &[Candle],
    config: &SessionConfig,
    interval_secs: i64,
    convention: TimestampConvention,
) -> Vec<SessionRange> {
    let mut ranges: Vec<SessionRange> = Vec::new();
    let mut current: Option<(i64, usize)> = None;
    for (bar, candle) in candles.iter().enumerate() {
        let bar_start = convention.bar_start(candle.timestamp(), interval_secs);
        let bucket = session_bucket(bar_start, config);
        match (current, bucket) {
            (Some((id, start)), Some(next)) if id == next => {
                if let Some(range) = ranges.last_mut() {
                    range.end = bar;
                } else {
                    current = Some((next, start));
                }
            }
            (Some((_, _)), _) => {
                current = None;
                if let Some(next) = bucket {
                    ranges.push(SessionRange {
                        start: bar,
                        end: bar,
                    });
                    current = Some((next, bar));
                }
            }
            (None, Some(next)) => {
                ranges.push(SessionRange {
                    start: bar,
                    end: bar,
                });
                current = Some((next, bar));
            }
            (None, None) => {}
        }
    }
    ranges
}

struct ProfileStats {
    poc: f64,
    vah: f64,
    val: f64,
    skew: f64,
    concentration: f64,
    hvn: Vec<f64>,
    lvn: Vec<f64>,
}

struct ProfileAllocation {
    low: f64,
    width: f64,
    buckets: Vec<f64>,
    total: f64,
}

fn allocate_profile(
    candles: &[Candle],
    indices: &[usize],
    bins: usize,
) -> Option<ProfileAllocation> {
    if bins == 0 || indices.is_empty() {
        return None;
    }
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for &index in indices {
        let candle = &candles[index];
        low = low.min(candle.low());
        high = high.max(candle.high());
    }
    if !low.is_finite() || !high.is_finite() || high <= low {
        return None;
    }
    let width = (high - low) / bins as f64;
    let mut buckets = vec![0.0; bins];
    let mut total = 0.0;
    for &index in indices {
        let candle = &candles[index];
        let volume = volume(candle)?;
        if volume <= 0.0 {
            continue;
        }
        let span = candle.high() - candle.low();
        if span <= 0.0 {
            let price = typical_price(candle);
            let position = ((price - low) / width).floor();
            let bin = if position.is_finite() {
                (position as usize).min(bins - 1)
            } else {
                0
            };
            buckets[bin] += volume;
        } else {
            for (bin, bucket) in buckets.iter_mut().enumerate() {
                let band_low = low + bin as f64 * width;
                let band_high = low + (bin as f64 + 1.0) * width;
                let overlap = candle.high().min(band_high) - candle.low().max(band_low);
                if overlap > 0.0 {
                    *bucket += volume * overlap / span;
                }
            }
        }
        total += volume;
    }
    if total <= 0.0 {
        return None;
    }
    Some(ProfileAllocation {
        low,
        width,
        buckets,
        total,
    })
}

fn profile_stats(
    candles: &[Candle],
    indices: &[usize],
    config: &ExtendedConfig,
) -> Option<ProfileStats> {
    let allocation = allocate_profile(candles, indices, config.profile_bins)?;
    let bins = allocation.buckets.len();
    let low = allocation.low;
    let width = allocation.width;
    let buckets = &allocation.buckets;
    let total = allocation.total;
    let mut poc_index = 0;
    for index in 1..bins {
        if buckets[index] > buckets[poc_index] {
            poc_index = index;
        }
    }
    let poc = low + (poc_index as f64 + 0.5) * width;
    let (lower, upper) = value_area(buckets, poc_index, total * config.profile_value_area);
    let vah = low + (upper as f64 + 1.0) * width;
    let val = low + lower as f64 * width;
    let above: f64 = buckets[poc_index + 1..].iter().sum();
    let below: f64 = buckets[..poc_index].iter().sum();
    let mean = total / bins as f64;
    let mut hvn = Vec::new();
    let mut lvn = Vec::new();
    for (index, bucket) in buckets.iter().enumerate() {
        let left = index.checked_sub(1).and_then(|i| buckets.get(i)).copied();
        let right = buckets.get(index + 1).copied();
        let local_high =
            left.is_none_or(|value| *bucket >= value) && right.is_none_or(|value| *bucket >= value);
        let local_low =
            left.is_none_or(|value| *bucket <= value) && right.is_none_or(|value| *bucket <= value);
        let price = low + (index as f64 + 0.5) * width;
        if *bucket >= config.profile_hvn_ratio * mean && local_high {
            hvn.push(price);
        }
        if *bucket > 0.0 && *bucket <= config.profile_lvn_ratio * mean && local_low {
            lvn.push(price);
        }
    }
    Some(ProfileStats {
        poc,
        vah,
        val,
        skew: (above - below) / total,
        concentration: buckets[poc_index] / total,
        hvn,
        lvn,
    })
}

fn nearest_price(prices: &[f64], target: f64) -> Option<(f64, f64)> {
    let mut best: Option<(f64, f64)> = None;
    for price in prices {
        let distance = (*price - target).abs();
        match best {
            None => best = Some((*price, distance)),
            Some((current_price, current_distance))
                if distance < current_distance
                    || (distance == current_distance && *price < current_price) =>
            {
                best = Some((*price, distance));
            }
            _ => {}
        }
    }
    best
}

fn value_area(buckets: &[f64], poc: usize, target: f64) -> (usize, usize) {
    let mut lower = poc;
    let mut upper = poc;
    let mut accumulated = buckets[poc];
    while accumulated < target && (lower > 0 || upper + 1 < buckets.len()) {
        let lower_volume = if lower > 0 { buckets[lower - 1] } else { -1.0 };
        let upper_volume = if upper + 1 < buckets.len() {
            buckets[upper + 1]
        } else {
            -1.0
        };
        if upper_volume > lower_volume {
            upper += 1;
            accumulated += upper_volume;
        } else if lower_volume >= 0.0 {
            lower -= 1;
            accumulated += lower_volume;
        } else {
            break;
        }
    }
    (lower, upper)
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_data::Candle;

    fn candle(high: f64, low: f64, close: f64, volume: Option<f64>) -> Candle {
        Candle::new(0, 0, close, high, low, close, volume).expect("valid candle")
    }

    #[test]
    fn allocation_conserves_total_volume() {
        let candles = vec![
            Candle::new(0, 0, 101.0, 102.0, 100.0, 101.0, Some(10.0)).expect("valid candle"),
            Candle::new(1, 60, 100.5, 101.0, 100.0, 101.0, Some(6.0)).expect("valid candle"),
            candle(100.5, 100.5, 100.5, Some(4.0)),
        ];
        for bins in [1, 2, 3, 7, 24] {
            let allocation = allocate_profile(&candles, &[0, 1, 2], bins).expect("allocation");
            let sum: f64 = allocation.buckets.iter().sum();
            assert!((sum - 20.0).abs() <= 1e-9, "bins={bins} sum={sum}");
            assert!((allocation.total - 20.0).abs() <= 1e-9);
        }
    }

    #[test]
    fn zero_range_bar_allocates_full_volume_to_its_typical_price_bin() {
        let candles = vec![
            Candle::new(0, 0, 101.0, 102.0, 100.0, 101.0, Some(10.0)).expect("valid candle"),
            Candle::new(1, 60, 100.75, 100.75, 100.75, 100.75, Some(5.0)).expect("valid candle"),
        ];
        let allocation = allocate_profile(&candles, &[0, 1], 4).expect("allocation");
        assert_eq!(allocation.buckets[0], 2.5);
        assert_eq!(allocation.buckets[1], 7.5);
        assert_eq!(allocation.buckets[2], 2.5);
        assert_eq!(allocation.buckets[3], 2.5);
    }

    #[test]
    fn poc_can_qualify_as_hvn_and_positive_low_bin_as_lvn() {
        let candles = vec![
            Candle::new(0, 0, 10.5, 11.0, 10.0, 10.5, Some(9.0)).expect("valid candle"),
            Candle::new(1, 60, 11.5, 12.0, 11.0, 11.5, Some(2.0)).expect("valid candle"),
        ];
        let config = ExtendedConfig {
            profile_window: 2,
            profile_bins: 2,
            ..ExtendedConfig::DEFAULT
        };
        let stats = profile_stats(&candles, &[0, 1], &config).expect("profile");
        assert_eq!(stats.poc, 10.5);
        assert_eq!(stats.hvn, vec![10.5]);
        assert_eq!(stats.lvn, vec![11.5]);
    }
}
