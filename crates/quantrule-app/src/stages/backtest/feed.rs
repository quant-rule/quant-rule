//! Model feeds for the coupled and staged backtest runners.
//!
//! The coupled runner reads a completed model run; the staged runner reads a
//! published model bundle. Both expose the same bar, candle, ATR, and strategy
//! snapshot contract so the stage loop cannot drift between the two inputs.

use quantrule_backtest::strategy::EventStrategyInput;
use quantrule_data::{Candle, TimestampConvention};
use quantrule_model::timeframe::TimeframeModel;

use crate::stages::strategy::{BarRow, ModelBundle};

/// The model values the shared stage loop reads.
///
/// The coupled runner projects them from a completed [`ModelRun`]; the staged
/// runner projects the same values from a published model bundle. The loop is
/// one implementation so the two inputs cannot drift.
pub(in crate::stages) trait BacktestFeed {
    /// The number of execution bars.
    fn len(&self) -> usize;

    /// The execution candle at a position.
    fn candle(&self, position: usize) -> Option<Candle>;

    /// The published bar index at a position.
    fn bar_index(&self, position: usize) -> Option<usize>;

    /// The declared timestamp convention of the feed.
    fn timestamp_convention(&self) -> TimestampConvention;

    /// The published ATR(14) at a position.
    fn atr(&self, position: usize) -> Option<f64>;

    /// The as-of strategy snapshot at a position.
    fn input(
        &self,
        position: usize,
        window_bars: usize,
        context_timeframes: &[u64],
        claims: &[quantrule_backtest::strategy::ClaimRequest],
    ) -> Result<Option<EventStrategyInput>, String>;
}

/// The coupled model-run feed.
pub(in crate::stages) struct RunFeed<'a> {
    pub(super) run: &'a quantrule_model::run::ModelRun,
    pub(super) timeframe: &'a TimeframeModel,
    pub(super) execution: u64,
    pub(super) timestamp_convention: TimestampConvention,
}

impl BacktestFeed for RunFeed<'_> {
    fn len(&self) -> usize {
        self.timeframe.candles().len()
    }

    fn candle(&self, position: usize) -> Option<Candle> {
        self.timeframe.candles().get(position).copied()
    }

    fn bar_index(&self, position: usize) -> Option<usize> {
        (position < self.len()).then_some(position)
    }

    fn timestamp_convention(&self) -> TimestampConvention {
        self.timestamp_convention
    }

    fn atr(&self, position: usize) -> Option<f64> {
        self.timeframe
            .bar(position)
            .and_then(|bar| bar.readings.atr14)
    }

    fn input(
        &self,
        position: usize,
        window_bars: usize,
        context_timeframes: &[u64],
        claims: &[quantrule_backtest::strategy::ClaimRequest],
    ) -> Result<Option<EventStrategyInput>, String> {
        let Some(candle) = self.candle(position) else {
            return Ok(None);
        };
        let mut input =
            EventStrategyInput::from_model_run(self.run, self.execution, position, window_bars);
        for timeframe_secs in context_timeframes {
            let Some(context_timeframe) = self.run.timeframe(*timeframe_secs) else {
                continue;
            };
            let execution_interval = i64::try_from(self.execution).unwrap_or(i64::MAX);
            let execution_close = self
                .timestamp_convention
                .bar_end(candle.timestamp(), execution_interval);
            let open_times = context_timeframe.open_times();
            let context_interval = i64::try_from(*timeframe_secs).unwrap_or(i64::MAX);
            let context_position = open_times.partition_point(|open| {
                self.timestamp_convention.bar_end(*open, context_interval) <= execution_close
            });
            if context_position == 0 {
                continue;
            }
            input = input.with_view(self.run, *timeframe_secs, context_position - 1, window_bars);
        }
        let execution_interval = i64::try_from(self.execution).unwrap_or(i64::MAX);
        input.execution_open_time = self
            .timestamp_convention
            .bar_start(candle.timestamp(), execution_interval);
        for view in &mut input.timeframes {
            if let Some(interval) = i64::try_from(view.timeframe_secs).ok()
                && let Some(raw_open) = self
                    .run
                    .timeframe(view.timeframe_secs)
                    .and_then(|timeframe| timeframe.open_times().get(view.bar_index))
                    .copied()
            {
                view.open_time = self.timestamp_convention.bar_start(raw_open, interval);
            }
            for request in claims {
                if request.timeframe_secs != view.timeframe_secs {
                    continue;
                }
                let claim = request.claim;
                let Some(column) = claim.source_column else {
                    return Err(format!(
                        "claim {} has no source_column for projection",
                        claim.claim_id
                    ));
                };
                let Some(timeframe) = self.run.timeframe(view.timeframe_secs) else {
                    return Err(format!(
                        "claim {} needs timeframe {}s, which the model does not publish",
                        claim.claim_id, view.timeframe_secs
                    ));
                };
                if quantrule_backtest::strategy::registry::measurement_column_index(column)
                    .is_none()
                {
                    return Err(format!(
                        "claim {} requires reading column '{column}', which the model does not publish",
                        claim.claim_id
                    ));
                }
                let value = timeframe.reading_column(column, view.bar_index);
                view.measurements
                    .push(quantrule_backtest::strategy::TypedMeasurement {
                        claim_id: claim.claim_id,
                        subject: claim.subject,
                        source_column: column,
                        units: claim.units,
                        timeframes: claim.timeframes,
                        horizon_bars: claim.horizon_bars,
                        model_version: claim.model_version,
                        source_version: claim.source_version,
                        definition_sha256: claim.definition_sha256,
                        timeframe_secs: view.timeframe_secs,
                        value,
                        availability_bar_index: view.bar_index,
                    });
            }
        }
        Ok(Some(input))
    }
}

/// The staged published-bundle feed.
pub(in crate::stages) struct BundleFeed<'a> {
    bundle: &'a ModelBundle,
    execution: u64,
}

impl<'a> BundleFeed<'a> {
    /// A feed over one execution timeframe of a published model bundle.
    pub(in crate::stages) fn new(bundle: &'a ModelBundle, execution: u64) -> Self {
        Self { bundle, execution }
    }

    fn bars(&self) -> Option<&[BarRow]> {
        self.bundle.bars(self.execution)
    }
}

impl BacktestFeed for BundleFeed<'_> {
    fn len(&self) -> usize {
        self.bars().map_or(0, <[BarRow]>::len)
    }

    fn candle(&self, position: usize) -> Option<Candle> {
        self.bars()?.get(position).map(|row| row.candle)
    }

    fn bar_index(&self, position: usize) -> Option<usize> {
        self.bars()?.get(position).map(|row| row.bar)
    }

    fn timestamp_convention(&self) -> TimestampConvention {
        self.bundle.timestamp_convention()
    }

    fn atr(&self, position: usize) -> Option<f64> {
        self.bars()?.get(position).and_then(|row| row.atr)
    }

    fn input(
        &self,
        position: usize,
        window_bars: usize,
        context_timeframes: &[u64],
        claims: &[quantrule_backtest::strategy::ClaimRequest],
    ) -> Result<Option<EventStrategyInput>, String> {
        let Some(row) = self.bars().and_then(|bars| bars.get(position)) else {
            return Ok(None);
        };
        self.bundle
            .input_with_claims(
                self.execution,
                row.bar,
                window_bars,
                context_timeframes,
                claims,
            )
            .map_err(|error| error.to_string())
    }
}
