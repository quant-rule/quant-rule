//! Causal Fibonacci retracement, extension, and confluence readings.
//!
//! The primary leg is the latest confirmed major pivot and the most recent
//! confirmed major pivot of the opposite kind before it. The secondary leg
//! applies the same rule to minor pivots. A candidate pivot never changes a
//! level, and the confirmation delay is inherited from the pivot series.

use super::{Candle, ExtendedConfig, PivotKind, PivotScale, Readings};

const RATIOS: [f64; 5] = [0.236, 0.382, 0.5, 0.618, 0.786];
const EXTENSIONS: [f64; 3] = [1.272, 1.618, 2.618];

pub(super) struct FibonacciReadings {
    pub(super) direction: Vec<Option<f64>>,
    pub(super) low: Vec<Option<f64>>,
    pub(super) high: Vec<Option<f64>>,
    pub(super) level_236: Vec<Option<f64>>,
    pub(super) level_382: Vec<Option<f64>>,
    pub(super) level_500: Vec<Option<f64>>,
    pub(super) level_618: Vec<Option<f64>>,
    pub(super) level_786: Vec<Option<f64>>,
    pub(super) position: Vec<Option<f64>>,
    pub(super) nearest_ratio: Vec<Option<f64>>,
    pub(super) nearest_atr: Vec<Option<f64>>,
    pub(super) leg_state: Vec<Option<f64>>,
    pub(super) leg_age_bars: Vec<Option<f64>>,
    pub(super) origin: Vec<Option<f64>>,
    pub(super) level_1272: Vec<Option<f64>>,
    pub(super) level_1618: Vec<Option<f64>>,
    pub(super) level_2618: Vec<Option<f64>>,
    pub(super) nearest_extension_ratio: Vec<Option<f64>>,
    pub(super) nearest_extension_atr: Vec<Option<f64>>,
    pub(super) secondary_direction: Vec<Option<f64>>,
    pub(super) secondary_low: Vec<Option<f64>>,
    pub(super) secondary_high: Vec<Option<f64>>,
    pub(super) secondary_236: Vec<Option<f64>>,
    pub(super) secondary_382: Vec<Option<f64>>,
    pub(super) secondary_500: Vec<Option<f64>>,
    pub(super) secondary_618: Vec<Option<f64>>,
    pub(super) secondary_786: Vec<Option<f64>>,
    pub(super) secondary_position: Vec<Option<f64>>,
    pub(super) secondary_nearest_ratio: Vec<Option<f64>>,
    pub(super) confluence_price: Vec<Option<f64>>,
    pub(super) confluence_count: Vec<Option<f64>>,
    pub(super) confluence_distance_atr: Vec<Option<f64>>,
    pub(super) leg_ids: Vec<Option<u64>>,
    pub(super) leg_directions: Vec<Option<i8>>,
    pub(super) leg_origins: Vec<Option<f64>>,
}

impl FibonacciReadings {
    pub(super) fn empty(len: usize) -> Self {
        let null = || vec![None; len];
        Self {
            direction: null(),
            low: null(),
            high: null(),
            level_236: null(),
            level_382: null(),
            level_500: null(),
            level_618: null(),
            level_786: null(),
            position: null(),
            nearest_ratio: null(),
            nearest_atr: null(),
            leg_state: null(),
            leg_age_bars: null(),
            origin: null(),
            level_1272: null(),
            level_1618: null(),
            level_2618: null(),
            nearest_extension_ratio: null(),
            nearest_extension_atr: null(),
            secondary_direction: null(),
            secondary_low: null(),
            secondary_high: null(),
            secondary_236: null(),
            secondary_382: null(),
            secondary_500: null(),
            secondary_618: null(),
            secondary_786: null(),
            secondary_position: null(),
            secondary_nearest_ratio: null(),
            confluence_price: null(),
            confluence_count: null(),
            confluence_distance_atr: null(),
            leg_ids: vec![None; len],
            leg_directions: vec![None; len],
            leg_origins: null(),
        }
    }
}

#[derive(Clone, Copy)]
struct Leg {
    id: u64,
    low: f64,
    high: f64,
    direction: f64,
    created_bar: usize,
    invalidated: bool,
}

struct LegTracker {
    last_high: Option<f64>,
    last_low: Option<f64>,
    leg: Option<Leg>,
    next_id: u64,
}

impl LegTracker {
    fn new() -> Self {
        Self {
            last_high: None,
            last_low: None,
            leg: None,
            next_id: 1,
        }
    }

    fn next_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn update(&mut self, kind: PivotKind, price: f64, bar: usize) {
        match kind {
            PivotKind::High => {
                self.last_high = Some(price);
                if let Some(low) = self.last_low {
                    self.leg = if price > low {
                        Some(Leg {
                            id: self.next_id(),
                            low,
                            high: price,
                            direction: 1.0,
                            created_bar: bar,
                            invalidated: false,
                        })
                    } else {
                        None
                    };
                }
            }
            PivotKind::Low => {
                self.last_low = Some(price);
                if let Some(high) = self.last_high {
                    self.leg = if high > price {
                        Some(Leg {
                            id: self.next_id(),
                            low: price,
                            high,
                            direction: -1.0,
                            created_bar: bar,
                            invalidated: false,
                        })
                    } else {
                        None
                    };
                }
            }
        }
    }

    fn invalidate_if_beyond_origin(&mut self, close: f64) {
        if let Some(leg) = self.leg.as_mut()
            && !leg.invalidated
        {
            let broken = if leg.direction > 0.0 {
                close < leg.low
            } else {
                close > leg.high
            };
            if broken {
                leg.invalidated = true;
            }
        }
    }
}

fn retracement_levels(leg: Leg) -> [f64; 5] {
    let span = leg.high - leg.low;
    if leg.direction > 0.0 {
        [
            leg.high - RATIOS[0] * span,
            leg.high - RATIOS[1] * span,
            leg.high - RATIOS[2] * span,
            leg.high - RATIOS[3] * span,
            leg.high - RATIOS[4] * span,
        ]
    } else {
        [
            leg.low + RATIOS[0] * span,
            leg.low + RATIOS[1] * span,
            leg.low + RATIOS[2] * span,
            leg.low + RATIOS[3] * span,
            leg.low + RATIOS[4] * span,
        ]
    }
}

fn extension_levels(leg: Leg) -> [f64; 3] {
    let span = leg.high - leg.low;
    if leg.direction > 0.0 {
        [
            leg.low + EXTENSIONS[0] * span,
            leg.low + EXTENSIONS[1] * span,
            leg.low + EXTENSIONS[2] * span,
        ]
    } else {
        [
            leg.high - EXTENSIONS[0] * span,
            leg.high - EXTENSIONS[1] * span,
            leg.high - EXTENSIONS[2] * span,
        ]
    }
}

fn nearest(values: &[f64], ratios: &[f64], target: f64) -> (f64, f64) {
    let mut best = (f64::INFINITY, ratios[0], values[0]);
    for (ratio, value) in ratios.iter().zip(values) {
        let distance = (target - value).abs();
        if distance < best.0 || (distance == best.0 && *ratio < best.1) {
            best = (distance, *ratio, *value);
        }
    }
    (best.1, best.0)
}

pub(super) fn fibonacci_series(
    candles: &[Candle],
    readings: &Readings,
    config: &ExtendedConfig,
) -> FibonacciReadings {
    let len = candles.len();
    let null = || vec![None; len];
    let mut result = FibonacciReadings {
        direction: null(),
        low: null(),
        high: null(),
        level_236: null(),
        level_382: null(),
        level_500: null(),
        level_618: null(),
        level_786: null(),
        position: null(),
        nearest_ratio: null(),
        nearest_atr: null(),
        leg_state: null(),
        leg_age_bars: null(),
        origin: null(),
        level_1272: null(),
        level_1618: null(),
        level_2618: null(),
        nearest_extension_ratio: null(),
        nearest_extension_atr: null(),
        secondary_direction: null(),
        secondary_low: null(),
        secondary_high: null(),
        secondary_236: null(),
        secondary_382: null(),
        secondary_500: null(),
        secondary_618: null(),
        secondary_786: null(),
        secondary_position: null(),
        secondary_nearest_ratio: null(),
        confluence_price: null(),
        confluence_count: null(),
        confluence_distance_atr: null(),
        leg_ids: vec![None; len],
        leg_directions: vec![None; len],
        leg_origins: null(),
    };
    if len == 0 {
        return result;
    }
    let mut primary = LegTracker::new();
    let mut secondary = LegTracker::new();
    for (bar, candle) in candles.iter().enumerate() {
        for scale in [PivotScale::Major, PivotScale::Minor] {
            if let Some(pivot) = readings.pivots.confirmed_at(scale, bar) {
                match scale {
                    PivotScale::Major => primary.update(pivot.kind, pivot.price, bar),
                    PivotScale::Minor => secondary.update(pivot.kind, pivot.price, bar),
                }
            }
        }
        let close = candle.close();
        primary.invalidate_if_beyond_origin(close);
        secondary.invalidate_if_beyond_origin(close);
        let atr = readings.atr14.get(bar).filter(|atr| *atr > 0.0);

        let mut active_levels: Vec<f64> = Vec::new();
        let mut primary_active = false;
        if let Some(leg) = primary.leg {
            let origin = if leg.direction > 0.0 {
                leg.low
            } else {
                leg.high
            };
            result.leg_age_bars[bar] = Some((bar - leg.created_bar) as f64);
            result.leg_ids[bar] = Some(leg.id);
            result.leg_directions[bar] = Some(if leg.direction > 0.0 { 1 } else { -1 });
            result.leg_origins[bar] = Some(origin);
            if leg.invalidated {
                result.leg_state[bar] = Some(2.0);
            } else {
                primary_active = true;
                result.leg_state[bar] = Some(1.0);
                result.origin[bar] = Some(origin);
                let levels = retracement_levels(leg);
                let extensions = extension_levels(leg);
                let span = leg.high - leg.low;
                result.direction[bar] = Some(leg.direction);
                result.low[bar] = Some(leg.low);
                result.high[bar] = Some(leg.high);
                result.level_236[bar] = Some(levels[0]);
                result.level_382[bar] = Some(levels[1]);
                result.level_500[bar] = Some(levels[2]);
                result.level_618[bar] = Some(levels[3]);
                result.level_786[bar] = Some(levels[4]);
                result.level_1272[bar] = Some(extensions[0]);
                result.level_1618[bar] = Some(extensions[1]);
                result.level_2618[bar] = Some(extensions[2]);
                result.position[bar] = Some(if leg.direction > 0.0 {
                    (close - leg.low) / span
                } else {
                    (leg.high - close) / span
                });
                let (ratio, distance) = nearest(&levels, &RATIOS, close);
                result.nearest_ratio[bar] = Some(ratio);
                if let Some(atr) = atr {
                    result.nearest_atr[bar] = Some(distance / atr);
                }
                let (ratio, distance) = nearest(&extensions, &EXTENSIONS, close);
                result.nearest_extension_ratio[bar] = Some(ratio);
                if let Some(atr) = atr {
                    result.nearest_extension_atr[bar] = Some(distance / atr);
                }
                active_levels.extend(levels);
                active_levels.extend(extensions);
            }
        } else {
            result.leg_state[bar] = Some(0.0);
        }

        if let Some(leg) = secondary.leg
            && !leg.invalidated
        {
            let levels = retracement_levels(leg);
            let span = leg.high - leg.low;
            result.secondary_direction[bar] = Some(leg.direction);
            result.secondary_low[bar] = Some(leg.low);
            result.secondary_high[bar] = Some(leg.high);
            result.secondary_236[bar] = Some(levels[0]);
            result.secondary_382[bar] = Some(levels[1]);
            result.secondary_500[bar] = Some(levels[2]);
            result.secondary_618[bar] = Some(levels[3]);
            result.secondary_786[bar] = Some(levels[4]);
            result.secondary_position[bar] = Some(if leg.direction > 0.0 {
                (close - leg.low) / span
            } else {
                (leg.high - close) / span
            });
            let (ratio, _) = nearest(&levels, &RATIOS, close);
            result.secondary_nearest_ratio[bar] = Some(ratio);
            active_levels.extend(levels);
        }

        if primary_active
            && let Some(atr) = atr
            && !active_levels.is_empty()
        {
            let tolerance = config.fib_confluence_atr * atr;
            let cluster = confluence(&active_levels, tolerance);
            if let Some((price, count)) = nearest_cluster(&cluster, close) {
                result.confluence_price[bar] = Some(price);
                result.confluence_count[bar] = Some(count as f64);
                result.confluence_distance_atr[bar] = Some((close - price).abs() / atr);
            }
        }
    }
    result
}

fn confluence(levels: &[f64], tolerance: f64) -> Vec<(f64, usize)> {
    let mut sorted = levels.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let mut clusters = Vec::new();
    let mut index = 0;
    while index < sorted.len() {
        let start = index;
        let mut total = sorted[index];
        let mut count = 1_usize;
        index += 1;
        while index < sorted.len() && sorted[index] - sorted[index - 1] <= tolerance {
            total += sorted[index];
            count += 1;
            index += 1;
        }
        if count >= 2 {
            clusters.push((total / count as f64, count));
        }
        let _ = start;
    }
    clusters
}

fn nearest_cluster(clusters: &[(f64, usize)], target: f64) -> Option<(f64, usize)> {
    let mut best: Option<(f64, usize, f64)> = None;
    for (price, count) in clusters {
        let distance = (*price - target).abs();
        let better = match best {
            None => true,
            Some((current_price, _, current_distance)) => {
                distance < current_distance
                    || (distance == current_distance && *price < current_price)
            }
        };
        if better {
            best = Some((*price, *count, distance));
        }
    }
    best.map(|(price, count, _)| (price, count))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg(low: f64, high: f64, direction: f64) -> Leg {
        Leg {
            id: 1,
            low,
            high,
            direction,
            created_bar: 0,
            invalidated: false,
        }
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1e-12,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn retracement_and_extension_formulas_match_up_and_down_legs() {
        let up = leg(10.0, 20.0, 1.0);
        let retracements = retracement_levels(up);
        assert_close(retracements[0], 17.64);
        assert_close(retracements[1], 16.18);
        assert_close(retracements[2], 15.0);
        assert_close(retracements[3], 13.82);
        assert_close(retracements[4], 12.14);
        let extensions = extension_levels(up);
        assert_close(extensions[0], 22.72);
        assert_close(extensions[1], 26.18);
        assert_close(extensions[2], 36.18);

        let down = leg(10.0, 20.0, -1.0);
        let retracements = retracement_levels(down);
        assert_close(retracements[0], 12.36);
        assert_close(retracements[1], 13.82);
        assert_close(retracements[2], 15.0);
        assert_close(retracements[3], 16.18);
        assert_close(retracements[4], 17.86);
        let extensions = extension_levels(down);
        assert_close(extensions[0], 7.28);
        assert_close(extensions[1], 3.82);
        assert_close(extensions[2], -6.18);
    }

    #[test]
    fn confluence_is_single_linkage_with_exact_tolerance_mean_and_minimum_two() {
        let clusters = confluence(&[12.0, 10.0, 10.5, 10.25], 0.25);
        assert_eq!(clusters.len(), 1);
        assert_close(clusters[0].0, 10.25);
        assert_eq!(clusters[0].1, 3);

        let just_outside = confluence(&[10.0, 10.26], 0.25);
        assert!(just_outside.is_empty());

        let singleton = confluence(&[10.0, 10.25, 20.0], 0.25);
        assert_eq!(singleton.len(), 1);
        assert_eq!(singleton[0].1, 2);
    }

    #[test]
    fn nearest_cluster_breaks_distance_ties_toward_lower_price() {
        let clusters = vec![(20.0, 2), (10.0, 3)];
        let picked = nearest_cluster(&clusters, 15.0).expect("cluster");
        assert_eq!(picked, (10.0, 3));
        let closer_upper = nearest_cluster(&clusters, 16.0).expect("cluster");
        assert_eq!(closer_upper, (20.0, 2));
    }
}
