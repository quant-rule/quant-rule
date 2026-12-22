//! Error vocabulary for the coupled backtest runner.
//!
//! Every stage failure keeps its typed source so callers can distinguish a
//! config, model, execution, ledger, artifact, or writer error without parsing
//! a message.

use std::fmt;
use std::io;
use std::path::PathBuf;

use quantrule_backtest::execution::ExecutionError;
use quantrule_backtest::portfolio::PortfolioLedgerError;

use crate::artifact::render_report::BundleWriteError;
use crate::artifact::write::AtomicWriteError;
use crate::config::ConfigError;
use crate::pipeline::PipelineError;
use crate::stages::execution::ExecutionRunError;
use crate::stages::portfolio::PortfolioRunError;
use crate::stages::signal_replay::SignalReplayError;
use crate::stages::strategy::StrategyContextError;

/// The backtest command failed.
#[derive(Debug)]
pub enum BacktestRunError {
    /// The run configuration is invalid.
    Config(ConfigError),
    /// The strategy configuration is invalid.
    StrategyConfig(ConfigError),
    /// The model stage failed.
    Pipeline(PipelineError),
    /// The strategy's timeframes do not fit the model and run.
    Context(StrategyContextError),
    /// The model bundle could not be read or written.
    Model(String),
    /// A strategy artifact could not be encoded.
    StrategyArtifact(crate::stages::strategy::StrategyRunError),
    /// The execution engine rejected a caller invariant.
    Execution(ExecutionError),
    /// The portfolio ledger rejected a fill or a mark.
    Ledger(PortfolioLedgerError),
    /// The execution bundle could not be written.
    ExecutionBundle(ExecutionRunError),
    /// The portfolio replay failed.
    Portfolio(PortfolioRunError),
    /// The signal artifact could not be replayed against the model bars.
    SignalReplay(SignalReplayError),
    /// A stage bundle could not be written.
    Bundle(BundleWriteError),
    /// A manifest file could not be written.
    Export(AtomicWriteError),
    /// The manifest could not be encoded.
    Json(serde_json::Error),
    /// A stage provenance could not be read.
    Manifest {
        /// The artifact path.
        path: PathBuf,
        /// What is wrong.
        message: String,
    },
    /// The execution timeframe is absent from the model.
    MissingTimeframe {
        /// The timeframe in seconds.
        timeframe_secs: u64,
    },
    /// A strategy names an event the model bundle does not publish.
    MissingEvent {
        /// The source timeframe in seconds.
        timeframe_secs: u64,
        /// The stable event code.
        event_code: u16,
    },
    /// The model bundle and the run config name different data identities.
    DataIdentity {
        /// The config's data version.
        expected: String,
        /// The model bundle's data version.
        found: String,
    },
    /// The writer failed.
    Output(io::Error),
}

impl fmt::Display for BacktestRunError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(error) => error.fmt(formatter),
            Self::StrategyConfig(error) => error.fmt(formatter),
            Self::Pipeline(PipelineError::Source(error)) => error.fmt(formatter),
            Self::Pipeline(PipelineError::EmptyPeriod) => {
                formatter.write_str("the requested period selected no candle")
            }
            Self::Pipeline(PipelineError::Metadata(message)) => {
                write!(formatter, "invalid canonical metadata: {message}")
            }
            Self::Context(error) => error.fmt(formatter),
            Self::Model(message) => formatter.write_str(message),
            Self::StrategyArtifact(error) => error.fmt(formatter),
            Self::Execution(error) => error.fmt(formatter),
            Self::Ledger(error) => error.fmt(formatter),
            Self::ExecutionBundle(error) => error.fmt(formatter),
            Self::Portfolio(error) => error.fmt(formatter),
            Self::SignalReplay(error) => error.fmt(formatter),
            Self::Bundle(error) => error.fmt(formatter),
            Self::Export(error) => error.fmt(formatter),
            Self::Json(error) => write!(formatter, "cannot encode the backtest artifact: {error}"),
            Self::Manifest { path, message } => {
                write!(formatter, "cannot read {}: {message}", path.display())
            }
            Self::MissingTimeframe { timeframe_secs } => write!(
                formatter,
                "the model does not publish the execution timeframe {timeframe_secs}s"
            ),
            Self::MissingEvent {
                timeframe_secs,
                event_code,
            } => write!(
                formatter,
                "the model bundle does not publish event {event_code} on the {timeframe_secs}s timeframe"
            ),
            Self::DataIdentity { expected, found } => write!(
                formatter,
                "the model bundle data version {found} does not match the run config {expected}"
            ),
            Self::Output(error) => write!(formatter, "cannot write output: {error}"),
        }
    }
}

impl std::error::Error for BacktestRunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(error) | Self::StrategyConfig(error) => Some(error),
            Self::Pipeline(PipelineError::Source(error)) => Some(error),
            Self::Pipeline(PipelineError::EmptyPeriod | PipelineError::Metadata(_)) => None,
            Self::Context(error) => Some(error),
            Self::Model(_) => None,
            Self::StrategyArtifact(error) => Some(error),
            Self::Execution(error) => Some(error),
            Self::Ledger(error) => Some(error),
            Self::ExecutionBundle(error) => Some(error),
            Self::Portfolio(error) => Some(error),
            Self::SignalReplay(error) => Some(error),
            Self::Bundle(error) => Some(error),
            Self::Export(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Manifest { .. }
            | Self::MissingTimeframe { .. }
            | Self::MissingEvent { .. }
            | Self::DataIdentity { .. } => None,
            Self::Output(error) => Some(error),
        }
    }
}
