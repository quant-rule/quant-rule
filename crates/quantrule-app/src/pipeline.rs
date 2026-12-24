//! The application-service composition pipeline.
//!
//! One module owns the source-to-engine path: read the M1 CSV into the data
//! engine's timeframe set, copy the selected ladder's series into the model
//! input shape, and run the model. Command families parse arguments and render
//! the result; they do not rebuild the ladder or the inputs.
//!
//! The module performs I/O because the application service owns local source access. It does not
//! compute an indicator, a rule, a fill, or an accounting value.

use std::path::Path;

use quantrule_api::{Identity, IdentityKind};
use quantrule_data::{Candle, Timeframe, TimeframeSet, TimestampConvention};
use quantrule_model::input::{MarketStateConfig, TimeframeInput};
use quantrule_model::run::{Cancelled, ModelRun};
use quantrule_model::scope::ComputeScope;

use crate::config::RunConfig;
use crate::csv::{self, SourceError};
use crate::date::DateBounds;

/// The input window shared by the model analysis commands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WindowMode {
    /// Use the full supported series, up to the dataset cap.
    #[default]
    Full,
    /// Use the last [`quantrule_data::DEFAULT_WINDOW`] candles per timeframe.
    Latest,
}

impl WindowMode {
    /// Parses the command-facing window code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "full" => Some(Self::Full),
            "latest" => Some(Self::Latest),
            _ => None,
        }
    }
}

/// The configured ladder in seconds, fastest first.
#[must_use]
pub fn ladder_secs_for(timeframes: &[Timeframe]) -> Vec<u64> {
    timeframes
        .iter()
        .map(|timeframe| u64::from(timeframe.seconds()))
        .collect()
}

/// The owned candle series for the selected ladder.
///
/// `TimeframeInput` borrows a slice, so the vectors must outlive the inputs.
/// This type keeps that ownership in one place and exposes the borrowed view.
pub struct ModelInputs {
    series: Vec<(Timeframe, Vec<Candle>)>,
}

impl ModelInputs {
    /// Copies the selected ladder's series out of a loaded set.
    #[must_use]
    pub fn from_set_with_ladder(set: &TimeframeSet, ladder: &[Timeframe]) -> Self {
        let series = ladder
            .iter()
            .map(|timeframe| (*timeframe, set.series(*timeframe).iter().copied().collect()))
            .collect();
        Self { series }
    }

    /// The model inputs, in ladder order.
    #[must_use]
    pub fn as_inputs(&self) -> Vec<TimeframeInput<'_>> {
        self.series
            .iter()
            .map(|(timeframe, candles)| TimeframeInput {
                timeframe_secs: u64::from(timeframe.seconds()),
                candles,
            })
            .collect()
    }
}

/// The pipeline failed before a command could render a result.
#[derive(Debug)]
pub enum PipelineError {
    /// The source or the data engine rejected the candles.
    Source(SourceError),
    /// The requested period selected no M1 candle.
    EmptyPeriod,
    /// The configured canonical metadata is invalid.
    Metadata(String),
}

impl std::fmt::Display for PipelineError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Source(error) => write!(formatter, "{error}"),
            Self::EmptyPeriod => write!(formatter, "the selected period contains no M1 candle"),
            Self::Metadata(message) => write!(formatter, "invalid canonical metadata: {message}"),
        }
    }
}

impl std::error::Error for PipelineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Source(error) => Some(error),
            Self::EmptyPeriod | Self::Metadata(_) => None,
        }
    }
}

/// Loads a full or latest-window set from one CSV.
pub fn load_set(path: &Path, window: WindowMode) -> Result<TimeframeSet, SourceError> {
    match window {
        WindowMode::Full => csv::load_full_timeframes(path),
        WindowMode::Latest => csv::load_timeframes(path),
    }
}

/// Loads a set bounded by a date range and a refusal limit.
pub fn load_set_with_limit(
    path: &Path,
    bounds: DateBounds,
    limit: usize,
) -> Result<TimeframeSet, SourceError> {
    csv::load_timeframes_with_limit(path, bounds, limit)
}

/// Loads a set bounded by a date range, a refusal limit, and an explicit
/// timestamp convention.
pub fn load_set_with_limit_and_convention(
    path: &Path,
    bounds: DateBounds,
    limit: usize,
    convention: TimestampConvention,
) -> Result<TimeframeSet, SourceError> {
    csv::load_timeframes_with_limit_and_convention(path, bounds, limit, convention)
}

/// Builds a model run from an already loaded set and an explicit configuration.
#[must_use]
pub fn model_run_from_set(set: &TimeframeSet, config: &MarketStateConfig) -> ModelRun {
    model_run_from_set_with_ladder(set, &Timeframe::DEFAULT_LADDER, config)
}

/// Builds a model run over an explicit ladder.
#[must_use]
pub fn model_run_from_set_with_ladder(
    set: &TimeframeSet,
    ladder: &[Timeframe],
    config: &MarketStateConfig,
) -> ModelRun {
    let inputs = ModelInputs::from_set_with_ladder(set, ladder);
    ModelRun::compute(&inputs.as_inputs(), config)
}

/// Builds a model run over an explicit ladder restricted to a bound closure.
#[must_use]
pub fn model_run_from_set_with_ladder_scoped(
    set: &TimeframeSet,
    ladder: &[Timeframe],
    config: &MarketStateConfig,
    scope: &ComputeScope,
) -> ModelRun {
    let inputs = ModelInputs::from_set_with_ladder(set, ladder);
    ModelRun::compute_scoped(&inputs.as_inputs(), config, scope)
}

/// Builds a scoped model run over an explicit ladder with cancellation.
///
/// # Errors
///
/// Returns [`Cancelled`] when the caller's check asks to stop.
pub fn model_run_from_set_with_ladder_scoped_cancellable(
    set: &TimeframeSet,
    ladder: &[Timeframe],
    config: &MarketStateConfig,
    scope: &ComputeScope,
    cancelled: &dyn Fn() -> bool,
) -> Result<ModelRun, Cancelled> {
    let inputs = ModelInputs::from_set_with_ladder(set, ladder);
    ModelRun::compute_scoped_with_cancel(&inputs.as_inputs(), config, scope, cancelled)
}

/// The bound computation scope for one model identity, when one of the sixteen
/// domain models owns the run. Legacy lines keep the full computation.
#[must_use]
pub fn model_scope_for_model_id(model_id: Option<&str>) -> Option<ComputeScope> {
    let identity = Identity::parse(model_id?).ok()?;
    if identity.kind() != IdentityKind::Model {
        return None;
    }
    ComputeScope::for_model(identity.line())
}

/// The bound computation scope for a configured model line, when one of the
/// sixteen domain models owns the run. Legacy lines keep the full computation.
#[must_use]
pub fn model_scope(config: &RunConfig) -> Option<ComputeScope> {
    model_scope_for_model_id(config.model_id.as_deref())
}

/// Apply the model-line compatibility gates to one effective model config.
///
/// `model:price-core@2026-12-13` stays on its frozen legacy formula gate: the
/// additive wave-one/wave-two readings and detectors are disabled even on the
/// model-service and spec adapter paths.
pub fn apply_model_config_gates(config: &RunConfig, model: &mut MarketStateConfig) {
    if let Some(model_id) = config.model_id.as_deref()
        && let Ok(identity) = Identity::parse(model_id)
        && identity.kind() == IdentityKind::Model
        && identity.line() == "price-core"
    {
        let mut extended = model.extended();
        extended.premise_wave1 = false;
        model.set_extended(extended);
    }
}

/// The effective model configuration for a run, including compatibility gates.
#[must_use]
pub fn model_config_for_run(config: &RunConfig) -> MarketStateConfig {
    let mut model = config.model;
    apply_model_config_gates(config, &mut model);
    if let Ok(convention) = config.data.canonical_timestamp_convention() {
        model.set_timestamp_convention(convention);
    }
    model
}

/// Build a model run over an explicit ladder, stopping between timeframes when
/// the caller asks to cancel.
///
/// Cancellation is a control-plane signal; the returned values are unchanged
/// when the caller never cancels.
///
/// # Errors
///
/// Returns [`Cancelled`] when the caller's check asks to stop.
pub fn model_run_from_set_with_ladder_cancellable(
    set: &TimeframeSet,
    ladder: &[Timeframe],
    config: &MarketStateConfig,
    cancelled: &dyn Fn() -> bool,
) -> Result<ModelRun, Cancelled> {
    let inputs = ModelInputs::from_set_with_ladder(set, ladder);
    ModelRun::compute_with_cancel(&inputs.as_inputs(), config, cancelled)
}

/// Loads the configured run and computes its model over the active ladder.
pub fn run_model(config: &RunConfig) -> Result<ModelRun, PipelineError> {
    let ladder: &[Timeframe] = match &config.model_ladder {
        Some(ladder) => ladder,
        None => &config.data.available_timeframes,
    };
    run_model_with_ladder(config, ladder)
}

/// Loads the configured run and computes its model over an explicit ladder.
///
/// The spec engine uses this to run only the timeframes the spec declares.
pub fn run_model_with_ladder(
    config: &RunConfig,
    ladder: &[Timeframe],
) -> Result<ModelRun, PipelineError> {
    let metadata = config
        .data
        .canonical_metadata()
        .map_err(|error| PipelineError::Metadata(error.to_string()))?;
    let convention = metadata.timestamp_convention;
    let mut set = load_set_with_limit_and_convention(
        &config.data.source.path,
        config.data.bounds,
        config.data.max_candles,
        convention,
    )
    .map_err(PipelineError::Source)?;
    set.attach_metadata(metadata);
    if set.series(Timeframe::M1).is_empty() {
        return Err(PipelineError::EmptyPeriod);
    }
    let model = model_config_for_run(config);
    match model_scope(config) {
        Some(scope) => Ok(model_run_from_set_with_ladder_scoped(
            &set, ladder, &model, &scope,
        )),
        None => Ok(model_run_from_set_with_ladder(&set, ladder, &model)),
    }
}
