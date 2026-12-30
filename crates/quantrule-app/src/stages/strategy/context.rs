//! Strategy timeframe and context validation shared by the stage commands.
//!
//! The standalone strategy commands and the coupled backtest runner read the
//! same strategy configuration but discover the published timeframes from
//! different artifacts: the model bundle in one path, the in-memory model run in
//! the other. This module owns the one validation rule so the two paths cannot
//! disagree about the execution timeframe or the condition context.

use std::fmt;

use quantrule_backtest::strategy::{ClaimCondition, Condition, StateField, registry};

use super::bundle::ModelBundle;
use crate::config::StrategyConfig;

/// The strategy configuration does not fit the published model timeframes or
/// the published event/state/measurement columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrategyContextError {
    /// The model does not publish a required timeframe.
    MissingTimeframe {
        /// The timeframe in seconds.
        timeframe_secs: u64,
    },
    /// A condition names a timeframe outside execution plus context.
    ConditionTimeframeNotInContext {
        /// The condition timeframe in seconds.
        timeframe_secs: u64,
    },
    /// A condition names an event the model bundle does not publish.
    MissingEvent {
        /// The source timeframe in seconds.
        timeframe_secs: u64,
        /// The stable event code.
        event_code: u16,
    },
    /// A code-less or bracket condition names an event identity the model
    /// bundle does not publish.
    MissingEventIdentity {
        /// The source timeframe in seconds.
        timeframe_secs: u64,
        /// Event type code.
        event_type: u8,
        /// Event subtype code.
        subtype: u8,
        /// Event source code.
        source: u16,
    },
    /// A condition names a state column the model bundle does not publish.
    MissingState {
        /// The source timeframe in seconds.
        timeframe_secs: u64,
        /// The state field.
        field: StateField,
    },
    /// A typed condition names a measurement the model bundle cannot project.
    MissingMeasurement {
        /// The source timeframe in seconds.
        timeframe_secs: u64,
        /// The claim identity.
        claim_id: &'static str,
    },
    /// The strategy declares a different execution timeframe than the run.
    ExecutionTimeframeMismatch {
        /// The strategy's declared execution timeframe.
        strategy: u64,
        /// The run's execution timeframe.
        run: u64,
    },
}

impl fmt::Display for StrategyContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingTimeframe { timeframe_secs } => write!(
                formatter,
                "the model does not publish the timeframe {timeframe_secs}s"
            ),
            Self::ConditionTimeframeNotInContext { timeframe_secs } => write!(
                formatter,
                "a strategy condition names {timeframe_secs}s, but it is not the execution timeframe or a configured context timeframe"
            ),
            Self::MissingEvent {
                timeframe_secs,
                event_code,
            } => write!(
                formatter,
                "the model bundle does not publish event {event_code} on the {timeframe_secs}s timeframe"
            ),
            Self::MissingEventIdentity {
                timeframe_secs,
                event_type,
                subtype,
                source,
            } => write!(
                formatter,
                "the model bundle does not publish the event identity type={event_type} subtype={subtype} source={source} on the {timeframe_secs}s timeframe"
            ),
            Self::MissingState {
                timeframe_secs,
                field,
            } => write!(
                formatter,
                "the model bundle does not publish the state {} on the {timeframe_secs}s timeframe",
                field.code()
            ),
            Self::MissingMeasurement {
                timeframe_secs,
                claim_id,
            } => write!(
                formatter,
                "the model bundle does not publish the measurement for {claim_id} on the {timeframe_secs}s timeframe"
            ),
            Self::ExecutionTimeframeMismatch { strategy, run } => write!(
                formatter,
                "the strategy declares execution timeframe {strategy}s, but the run's execution timeframe is {run}s"
            ),
        }
    }
}

impl std::error::Error for StrategyContextError {}

/// Validates the strategy's execution and context timeframes.
///
/// `expected_execution` is `Some` in the coupled runner, where the run config
/// owns the execution timeframe; it is `None` in the standalone strategy
/// commands, where the strategy owns it. `published` reports whether the model
/// publishes one timeframe.
///
/// # Errors
///
/// Returns [`StrategyContextError`] when the declared execution timeframe
/// differs from the run's, a required timeframe is not published, or a
/// condition names a timeframe outside execution plus context.
pub fn validate_context(
    config: &StrategyConfig,
    expected_execution: Option<u64>,
    published: impl Fn(u64) -> bool,
) -> Result<(), StrategyContextError> {
    let execution = u64::from(config.execution_timeframe.seconds());
    if let Some(expected) = expected_execution
        && execution != expected
    {
        return Err(StrategyContextError::ExecutionTimeframeMismatch {
            strategy: execution,
            run: expected,
        });
    }
    if !published(execution) {
        return Err(StrategyContextError::MissingTimeframe {
            timeframe_secs: execution,
        });
    }
    let mut allowed = vec![execution];
    for timeframe in &config.context_timeframes {
        let seconds = u64::from(timeframe.seconds());
        if !published(seconds) {
            return Err(StrategyContextError::MissingTimeframe {
                timeframe_secs: seconds,
            });
        }
        allowed.push(seconds);
    }
    for timeframe in config.condition_timeframes() {
        if !allowed.contains(&timeframe) {
            return Err(StrategyContextError::ConditionTimeframeNotInContext {
                timeframe_secs: timeframe,
            });
        }
    }
    Ok(())
}

/// Validates that every event, state, and measurement the strategy names is
/// published by the model bundle before any bar is evaluated.
///
/// # Errors
///
/// Returns [`StrategyContextError`] naming the first unpublished event, state,
/// or measurement column.
pub fn validate_availability(
    config: &StrategyConfig,
    bundle: &ModelBundle,
) -> Result<(), StrategyContextError> {
    for condition in config
        .entry_conditions()
        .iter()
        .chain(config.exit_conditions())
    {
        match *condition {
            Condition::Event {
                timeframe_secs,
                event_type,
                subtype,
                source,
                event_code,
                ..
            } => {
                let timeframe_secs = u64::from(timeframe_secs);
                validate_event(
                    bundle,
                    timeframe_secs,
                    event_type,
                    subtype,
                    u16::from(source),
                    event_code,
                )?;
            }
            Condition::State {
                timeframe_secs,
                field,
                ..
            } => {
                let timeframe_secs = u64::from(timeframe_secs);
                if !bundle.contains_state(timeframe_secs, field) {
                    return Err(StrategyContextError::MissingState {
                        timeframe_secs,
                        field,
                    });
                }
            }
        }
    }
    for condition in config
        .claim_entry_conditions()
        .iter()
        .chain(config.claim_exit_conditions())
    {
        match *condition {
            ClaimCondition::Event(event) => {
                let timeframe_secs = u64::from(event.timeframe_secs);
                if !bundle.contains_event(timeframe_secs, event.event_code) {
                    return Err(StrategyContextError::MissingEvent {
                        timeframe_secs,
                        event_code: event.event_code,
                    });
                }
            }
            ClaimCondition::State {
                timeframe_secs,
                field,
                ..
            } => {
                let timeframe_secs = u64::from(timeframe_secs);
                if !bundle.contains_state(timeframe_secs, field) {
                    return Err(StrategyContextError::MissingState {
                        timeframe_secs,
                        field,
                    });
                }
            }
            ClaimCondition::Measurement(measurement) => {
                let timeframe_secs = u64::from(measurement.timeframe_secs);
                let projected = registry::claim(measurement.claim_id)
                    .and_then(|claim| claim.source_column)
                    .is_some_and(|column| bundle.contains_measurement(column));
                if !projected {
                    return Err(StrategyContextError::MissingMeasurement {
                        timeframe_secs,
                        claim_id: measurement.claim_id,
                    });
                }
            }
        }
    }
    if let Some((timeframe_secs, event_type, subtype, source)) = config.compression_event() {
        validate_event(bundle, timeframe_secs, event_type, subtype, source, None)?;
    }
    Ok(())
}

fn validate_event(
    bundle: &ModelBundle,
    timeframe_secs: u64,
    event_type: u8,
    subtype: u8,
    source: u16,
    event_code: Option<u16>,
) -> Result<(), StrategyContextError> {
    if let Some(event_code) = event_code {
        if !bundle.contains_event(timeframe_secs, event_code) {
            return Err(StrategyContextError::MissingEvent {
                timeframe_secs,
                event_code,
            });
        }
        return Ok(());
    }
    let identities = registry::identities(event_type, subtype, source);
    if identities.is_empty()
        || !identities
            .iter()
            .any(|identity| bundle.contains_event(timeframe_secs, identity.event_code))
    {
        return Err(StrategyContextError::MissingEventIdentity {
            timeframe_secs,
            event_type,
            subtype,
            source,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{StrategyContextError, validate_context};
    use crate::config::StrategyConfig;
    use serde_json::json;

    fn config(context: &[&str], entry_timeframe: &str) -> StrategyConfig {
        crate::config::parse_strategy(
            &json!({
                "schema": "quantrule.strategy/v1",
                "id": "strategy:ctx@2026-12-12",
                "engine": "event_composite",
                "execution_timeframe": "5m",
                "context_timeframes": context,
                "event_window_bars": 1,
                "time_stop_bars": 0,
                "require_contiguous": true,
                "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
                "entry": [
                    { "kind": "event", "timeframe": entry_timeframe, "event_type": 3, "subtype": 1, "source": 4, "direction": 1 }
                ],
                "exit": []
            }),
            "strategy.json",
        )
        .expect("the test strategy is valid")
    }

    #[test]
    fn a_missing_execution_timeframe_is_rejected() {
        let error = validate_context(&config(&[], "5m"), None, |timeframe| timeframe != 300)
            .expect_err("the execution timeframe is not published");
        assert_eq!(
            error,
            StrategyContextError::MissingTimeframe {
                timeframe_secs: 300
            }
        );
    }

    #[test]
    fn a_missing_context_timeframe_is_rejected() {
        let error = validate_context(&config(&["15m", "1h"], "5m"), None, |timeframe| {
            timeframe != 3_600
        })
        .expect_err("the context timeframe is not published");
        assert_eq!(
            error,
            StrategyContextError::MissingTimeframe {
                timeframe_secs: 3_600
            }
        );
    }

    #[test]
    fn a_declared_execution_timeframe_mismatch_is_rejected() {
        let error = validate_context(&config(&[], "5m"), Some(900), |_| true)
            .expect_err("the strategy and run execution timeframes differ");
        assert_eq!(
            error,
            StrategyContextError::ExecutionTimeframeMismatch {
                strategy: 300,
                run: 900
            }
        );
    }

    #[test]
    fn a_condition_outside_execution_and_context_is_rejected() {
        let error = validate_context(&config(&["1h"], "15m"), None, |_| true)
            .expect_err("the condition timeframe is not in context");
        assert_eq!(
            error,
            StrategyContextError::ConditionTimeframeNotInContext {
                timeframe_secs: 900
            }
        );
    }
}

#[cfg(test)]
mod availability_tests {
    use super::{StrategyContextError, validate_availability};
    use crate::config::StrategyConfig;
    use crate::stages::strategy::ModelBundle;
    use quantrule_backtest::strategy::StateField;
    use serde_json::json;

    fn fixture() -> ModelBundle {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/signal/model");
        ModelBundle::load(&root).expect("the fixture bundle loads")
    }

    fn config(entry: serde_json::Value, exit: serde_json::Value) -> StrategyConfig {
        crate::config::parse_strategy(
            &json!({
                "schema": "quantrule.strategy/v1",
                "id": "strategy:availability@2026-12-30",
                "engine": "event_composite",
                "execution_timeframe": "5m",
                "context_timeframes": [],
                "event_window_bars": 1,
                "time_stop_bars": 0,
                "require_contiguous": true,
                "risk": { "stop_atr_multiple": 2.0, "reward_to_risk": 1.5 },
                "entry": entry,
                "exit": exit
            }),
            "strategy.json",
        )
        .expect("the test strategy is valid")
    }

    fn event() -> serde_json::Value {
        json!({"kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 1, "source": 4, "direction": 1})
    }

    #[test]
    fn a_missing_event_fails_before_any_bar() {
        let config = config(json!([event()]), json!([]));
        let mut bundle = fixture();
        validate_availability(&config, &bundle).expect("the fixture publishes event 8");
        bundle.active_event_codes = Some(std::collections::BTreeSet::new());
        let error = validate_availability(&config, &bundle).expect_err("missing event must fail");
        assert_eq!(
            error,
            StrategyContextError::MissingEvent {
                timeframe_secs: 300,
                event_code: 8,
            }
        );
    }

    #[test]
    fn a_missing_state_fails_before_any_bar() {
        let config = config(
            json!([
                event(),
                {"kind": "state", "timeframe": "5m", "field": "ema_stack", "value": 1}
            ]),
            json!([]),
        );
        let mut bundle = fixture();
        validate_availability(&config, &bundle).expect("the fixture publishes ema_stack");
        bundle.published_state_fields.remove(&StateField::EmaStack);
        let error = validate_availability(&config, &bundle).expect_err("missing state must fail");
        assert_eq!(
            error,
            StrategyContextError::MissingState {
                timeframe_secs: 300,
                field: StateField::EmaStack,
            }
        );
    }
}
