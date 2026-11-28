//! Replay a computed signal artifact as the fold's decision source.
//!
//! A signal row is a reference-position report. A market entry, a bracket, and
//! an event or time exit are orders for the next bar; a bracket fill, a
//! protective stop or target, and a rejected or expired bracket are reports
//! that execution has already resolved. Replaying the reports as new orders
//! would double-count a fill, so the replay maps only the order rows and keeps
//! the fold's actual position state.
//!
//! The module is pure: rows, bar identity, and the execution position are the
//! only inputs. It reads no file, clock, or random source.

use std::fmt;

use quantrule_backtest::intent::StrategyPosition;
use quantrule_backtest::strategy::{
    BracketEntry, Decision, Entry, Exit, ExitReason, StrategyInput,
};

use crate::signal::artifact::{SignalAction, SignalIntent, SignalReason, SignalRow};

/// A signal row could not be replayed against the model bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignalReplayError {
    /// The artifact has no row for the execution bar.
    MissingRow {
        /// The zero-based execution bar.
        bar: usize,
    },
    /// The row names another bar or open time.
    BarMismatch {
        /// The zero-based execution bar.
        bar: usize,
        /// The expected open time.
        open_time: i64,
        /// The row's bar.
        row_bar: usize,
        /// The row's open time.
        row_open_time: i64,
    },
    /// A row is not knowable until a later bar.
    AvailableLater {
        /// The zero-based execution bar.
        bar: usize,
        /// The row's first knowable bar.
        available_bar_index: usize,
    },
    /// A row action carries an intent the contract does not allow.
    InvalidRow {
        /// The zero-based execution bar.
        bar: usize,
        /// Why the row is not replayable.
        reason: &'static str,
    },
}

impl std::error::Error for SignalReplayError {}

impl fmt::Display for SignalReplayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingRow { bar } => {
                write!(formatter, "the signal artifact has no row for bar {bar}")
            }
            Self::BarMismatch {
                bar,
                open_time,
                row_bar,
                row_open_time,
            } => write!(
                formatter,
                "the signal row at bar {bar} ({open_time}) is for bar {row_bar} ({row_open_time})"
            ),
            Self::AvailableLater {
                bar,
                available_bar_index,
            } => write!(
                formatter,
                "the signal row at bar {bar} is not knowable until bar {available_bar_index}"
            ),
            Self::InvalidRow { bar, reason } => {
                write!(
                    formatter,
                    "the signal row at bar {bar} is not replayable: {reason}"
                )
            }
        }
    }
}

/// Maps one signal row to the fold's decision for the same bar.
///
/// Returns a `Hold` when the row is a report or when the actual position has
/// already diverged, so a rejected fill does not turn a valid run into a
/// failure. A malformed row is an error.
pub(super) fn decision(
    rows: &[SignalRow],
    position: usize,
    bar: usize,
    open_time: i64,
    timeframe_secs: u64,
    position_state: StrategyPosition,
) -> Result<Decision, SignalReplayError> {
    let row = rows
        .get(position)
        .ok_or(SignalReplayError::MissingRow { bar })?;
    if row.bar_index != bar || row.open_time != open_time {
        return Err(SignalReplayError::BarMismatch {
            bar,
            open_time,
            row_bar: row.bar_index,
            row_open_time: row.open_time,
        });
    }
    if row.available_bar_index > bar {
        return Err(SignalReplayError::AvailableLater {
            bar,
            available_bar_index: row.available_bar_index,
        });
    }
    let bar_input = StrategyInput::new(timeframe_secs, bar, open_time);
    let flat = position_state.side.is_none();
    let decision = match row.action {
        SignalAction::Hold => Decision::Hold,
        SignalAction::Enter => match (row.intent, row.side) {
            (Some(SignalIntent::Trade(intent)), Some(_)) if flat => Decision::Enter(Entry {
                bar: bar_input,
                intent,
            }),
            // A bracket-fill row reports the bracket that was placed on an
            // earlier bar; execution has already filled it.
            (Some(SignalIntent::Bracket(_)), Some(_)) => Decision::Hold,
            (Some(SignalIntent::Trade(_)), None) => {
                return Err(SignalReplayError::InvalidRow {
                    bar,
                    reason: "a market entry without a side",
                });
            }
            _ => Decision::Hold,
        },
        SignalAction::Bracket => match row.intent {
            Some(SignalIntent::Bracket(intent)) if flat => Decision::EnterBracket(BracketEntry {
                bar: bar_input,
                intent,
            }),
            Some(SignalIntent::Bracket(_)) => Decision::Hold,
            _ => {
                return Err(SignalReplayError::InvalidRow {
                    bar,
                    reason: "a bracket without a bracket intent",
                });
            }
        },
        SignalAction::Exit => {
            let Some(side) = row.side else {
                // Rejected/expired reports carry no position side.
                return Ok(Decision::Hold);
            };
            if !flat && Some(side.to_side()) == position_state.side {
                match row.reason {
                    Some(SignalReason::EventCondition) => Decision::Exit(Exit {
                        side: side.to_side(),
                        bar: bar_input,
                        reason: ExitReason::EventCondition,
                    }),
                    Some(SignalReason::TimeStop) => Decision::Exit(Exit {
                        side: side.to_side(),
                        bar: bar_input,
                        reason: ExitReason::TimeStop,
                    }),
                    // Stop/target exits are resolved by execution on this bar.
                    Some(SignalReason::StopLoss | SignalReason::TakeProfit) => Decision::Hold,
                    _ => {
                        return Err(SignalReplayError::InvalidRow {
                            bar,
                            reason: "an exit with an unknown reason",
                        });
                    }
                }
            } else {
                Decision::Hold
            }
        }
    };
    Ok(decision)
}

#[cfg(test)]
mod tests {
    use quantrule_backtest::intent::{RiskPolicy, StrategyPosition};
    use quantrule_backtest::side::Side;
    use quantrule_backtest::strategy::Decision;

    use super::super::signal_replay::decision;
    use crate::signal::artifact::{
        SignalAction, SignalIntent, SignalReason, SignalRow, SignalSide,
    };

    fn row(
        action: SignalAction,
        side: Option<SignalSide>,
        intent: Option<SignalIntent>,
    ) -> SignalRow {
        SignalRow {
            bar_index: 0,
            open_time: 1_700_000_000,
            available_bar_index: 0,
            action,
            side,
            intent,
            reason: match action {
                SignalAction::Enter => Some(SignalReason::Entry),
                SignalAction::Exit => Some(SignalReason::EventCondition),
                SignalAction::Bracket => Some(SignalReason::BracketEntry),
                SignalAction::Hold => None,
            },
            evidence: Vec::new(),
        }
    }

    #[test]
    fn a_market_entry_becomes_an_enter_decision() {
        let intent = RiskPolicy::default().intent(Side::Long);
        let rows = [row(
            SignalAction::Enter,
            Some(SignalSide::Long),
            Some(SignalIntent::Trade(intent)),
        )];
        let decision = decision(&rows, 0, 0, 1_700_000_000, 300, StrategyPosition::flat())
            .expect("the row replays");
        assert!(matches!(decision, Decision::Enter(entry) if entry.side() == Side::Long));
    }

    #[test]
    fn a_bracket_fill_report_is_not_a_second_entry() {
        let intent = RiskPolicy::default().intent(Side::Long);
        let rows = [row(
            SignalAction::Enter,
            Some(SignalSide::Long),
            Some(SignalIntent::Bracket(
                quantrule_backtest::intent::BracketIntent {
                    upper_price: 101.0,
                    lower_price: 99.0,
                    stop: intent.stop,
                    target: intent.target,
                    valid_for_bars: 1,
                    max_slippage_bps: None,
                },
            )),
        )];
        let decision = decision(
            &rows,
            0,
            0,
            1_700_000_000,
            300,
            StrategyPosition::with_side(Side::Long),
        )
        .expect("the row replays");
        assert_eq!(decision, Decision::Hold);
    }

    #[test]
    fn a_stop_exit_report_is_not_a_new_order() {
        let mut row = row(
            SignalAction::Exit,
            Some(SignalSide::Long),
            Some(SignalIntent::Exit),
        );
        row.reason = Some(SignalReason::StopLoss);
        let rows = [row];
        let decision = decision(
            &rows,
            0,
            0,
            1_700_000_000,
            300,
            StrategyPosition::with_side(Side::Long),
        )
        .expect("the row replays");
        assert_eq!(decision, Decision::Hold);
    }

    #[test]
    fn a_mismatched_bar_fails_closed() {
        let rows = [row(SignalAction::Hold, None, None)];
        let error = decision(&rows, 0, 1, 1_700_000_300, 300, StrategyPosition::flat())
            .expect_err("the bar mismatch is refused");
        assert!(error.to_string().contains("bar 1"));
    }

    #[test]
    fn a_row_that_becomes_knowable_later_is_refused() {
        let mut row = row(SignalAction::Hold, None, None);
        row.available_bar_index = 1;
        let rows = [row];
        let error = decision(&rows, 0, 0, 1_700_000_000, 300, StrategyPosition::flat())
            .expect_err("a later-known row cannot drive an earlier bar");
        assert!(error.to_string().contains("not knowable until bar 1"));
    }
}
