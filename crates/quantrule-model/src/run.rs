//! The per-timeframe model run orchestration.
//!
//! A [`ModelRun`] computes each timeframe once and keeps the per-timeframe
//! series. It is the single orchestration for the shell; the shell only selects
//! a display tail and renders it.
//!
//! The run publishes per-timeframe results only. It does not publish a
//! cross-timeframe aggregate or a consensus vote: those were the retired
//! composite architecture. The module is pure: it reads the candles and
//! configuration it is given. It performs no I/O, reads no clock, and uses no
//! randomness.

use crate::input::{MarketStateConfig, TimeframeInput};
use crate::scope::ComputeScope;
use crate::timeframe::{ModelBar, TimeframeModel};

/// The model run stopped at a caller's cancellation check.
///
/// Cancellation is a control-plane signal, not a market input: it never changes
/// a published value. The run returns no partial result, so a cancelled
/// computation cannot be mistaken for a complete one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the model run was cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// The complete model run across the timeframe ladder.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelRun {
    timeframes: Vec<TimeframeModel>,
}

impl ModelRun {
    /// Computes every non-empty timeframe once.
    #[must_use]
    pub fn compute(inputs: &[TimeframeInput<'_>], config: &MarketStateConfig) -> Self {
        Self::compute_until(inputs, config, &|| false).0
    }

    /// Computes every non-empty timeframe restricted to a bound closure.
    #[must_use]
    pub fn compute_scoped(
        inputs: &[TimeframeInput<'_>],
        config: &MarketStateConfig,
        scope: &ComputeScope,
    ) -> Self {
        let mut timeframes = Vec::with_capacity(inputs.len());
        for input in inputs {
            if let Some(model) = TimeframeModel::compute_scoped(input, config, scope) {
                timeframes.push(model);
            }
        }
        timeframes.sort_by_key(TimeframeModel::timeframe_secs);
        Self { timeframes }
    }

    /// Computes the run restricted to a bound closure, stopping before the next
    /// timeframe when `cancelled`.
    ///
    /// # Errors
    ///
    /// Returns [`Cancelled`] when the caller's check asks to stop.
    pub fn compute_scoped_with_cancel(
        inputs: &[TimeframeInput<'_>],
        config: &MarketStateConfig,
        scope: &ComputeScope,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, Cancelled> {
        let mut timeframes = Vec::with_capacity(inputs.len());
        for input in inputs {
            if cancelled() {
                return Err(Cancelled);
            }
            if let Some(model) = TimeframeModel::compute_scoped(input, config, scope) {
                timeframes.push(model);
            }
        }
        timeframes.sort_by_key(TimeframeModel::timeframe_secs);
        Ok(Self { timeframes })
    }

    /// Computes the run, stopping before the next timeframe when `cancelled`.
    ///
    /// The check runs once before each timeframe. A timeframe already in
    /// progress is not interrupted, because the model engine is a pure
    /// synchronous computation. A cancelled run returns no partial model.
    ///
    /// # Errors
    ///
    /// Returns [`Cancelled`] when the caller's check asks to stop.
    pub fn compute_with_cancel(
        inputs: &[TimeframeInput<'_>],
        config: &MarketStateConfig,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, Cancelled> {
        let (run, stopped) = Self::compute_until(inputs, config, cancelled);
        if stopped { Err(Cancelled) } else { Ok(run) }
    }

    fn compute_until(
        inputs: &[TimeframeInput<'_>],
        config: &MarketStateConfig,
        cancelled: &dyn Fn() -> bool,
    ) -> (Self, bool) {
        let mut timeframes = Vec::with_capacity(inputs.len());
        for input in inputs {
            if cancelled() {
                return (Self { timeframes }, true);
            }
            if let Some(model) = TimeframeModel::compute(input, config) {
                timeframes.push(model);
            }
        }
        timeframes.sort_by_key(TimeframeModel::timeframe_secs);
        (Self { timeframes }, false)
    }

    /// The per-timeframe models, fastest first.
    #[must_use]
    pub fn timeframes(&self) -> &[TimeframeModel] {
        &self.timeframes
    }

    /// One timeframe, or `None` when it is absent.
    #[must_use]
    pub fn timeframe(&self, timeframe_secs: u64) -> Option<&TimeframeModel> {
        self.timeframes
            .iter()
            .find(|timeframe| timeframe.timeframe_secs() == timeframe_secs)
    }

    /// The latest complete bars across the ladder, fastest first.
    #[must_use]
    pub fn latest_bars(&self) -> Vec<ModelBar> {
        self.timeframes
            .iter()
            .filter_map(TimeframeModel::latest_bar)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::ModelRun;
    use crate::input::{MarketStateConfig, TimeframeInput};
    use quantrule_data::Candle;

    fn candles(count: usize, secs: u64, step: f64) -> Vec<Candle> {
        (0..count)
            .map(|index| {
                let close = 100.0 + index as f64 * step;
                Candle::new(
                    index as u64,
                    index as i64 * secs as i64,
                    close,
                    close + 1.0,
                    close - 1.0,
                    close,
                    Some(1.0),
                )
                .expect("the test candle is valid")
            })
            .collect()
    }

    #[test]
    fn a_selected_timeframe_is_independent_of_the_model_ladder() {
        let m1 = candles(600, 60, 0.01);
        let h1 = candles(300, 3_600, 0.5);
        let full = ModelRun::compute(
            &[
                TimeframeInput::new(60, &m1),
                TimeframeInput::new(3_600, &h1),
            ],
            &MarketStateConfig::default(),
        );
        let selected = ModelRun::compute(
            &[TimeframeInput::new(3_600, &h1)],
            &MarketStateConfig::default(),
        );
        assert_eq!(full.timeframe(3_600), selected.timeframe(3_600));
    }

    #[test]
    fn cancellation_stops_before_the_next_timeframe() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        let m1 = candles(600, 60, 0.01);
        let m5 = candles(600, 300, 0.05);
        let checks = AtomicUsize::new(0);
        let result = ModelRun::compute_with_cancel(
            &[TimeframeInput::new(60, &m1), TimeframeInput::new(300, &m5)],
            &MarketStateConfig::default(),
            &|| checks.fetch_add(1, Ordering::SeqCst) + 1 >= 2,
        );
        assert!(result.is_err());
        assert_eq!(checks.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_non_cancelled_run_equals_the_plain_run() {
        let m1 = candles(600, 60, 0.01);
        let m5 = candles(600, 300, 0.05);
        let inputs = [TimeframeInput::new(60, &m1), TimeframeInput::new(300, &m5)];
        let plain = ModelRun::compute(&inputs, &MarketStateConfig::default());
        let unchecked =
            ModelRun::compute_with_cancel(&inputs, &MarketStateConfig::default(), &|| false)
                .expect("an always-false check cannot cancel");
        assert_eq!(plain, unchecked);
    }
}
