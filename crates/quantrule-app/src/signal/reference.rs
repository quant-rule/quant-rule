//! The deterministic reference position for signal mode.
//!
//! Signal mode has no execution and no portfolio. The strategy still needs a
//! position to decide from, so this module owns one fixed, deterministic
//! reference position: a market entry scheduled on bar `N` opens at bar `N + 1`
//! at that bar's open; a two-sided bracket is live on the next bar and the
//! first boundary reached chooses the side; an open position carries the pack's
//! ATR stop and reward target, evaluated from the entry bar onward for a
//! market or gap entry and from the next bar onward for an intrabar bracket
//! trigger, with the stop-first tie rule; an exit scheduled on bar `N` closes at
//! bar `N + 1` at that bar's open.
//!
//! The reference is deliberately not a fill simulator. It records no price,
//! quantity, fee, or P&L, and it never reads an execution or portfolio pack.
//! A reference entry or bracket requires a tradable, contiguous bar; an exit is
//! a state transition and is applied at the next open even when that bar cannot
//! trade. That difference keeps the signal series complete when the market is
//! closed while still refusing to invent an entry on a zero-volume or gapped
//! bar.
//!
//! The module is pure: it reads the published model bar and the strategy
//! snapshot and returns one [`SignalRow`]. It performs no I/O, reads no clock,
//! and uses no randomness.

use quantrule_backtest::intent::{
    BracketIntent, StopSpec, StrategyPosition, TargetSpec, TradeIntent,
};
use quantrule_backtest::side::Side;
use quantrule_backtest::strategy::{Decision, EventStrategyInput, ExitReason};
use quantrule_data::Candle;
use serde_json::Value;

use crate::config::StrategyConfig;
use crate::stages::strategy::{BarRow, decision_evidence};

use super::artifact::{SignalAction, SignalIntent, SignalReason, SignalRow, SignalSide};
use super::error::SignalError;

/// The open reference position.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ReferencePosition {
    side: Side,
    entry_position: usize,
    entry_price: f64,
    entry_atr: Option<f64>,
    stop_price: f64,
    target_price: f64,
    entry_intrabar: bool,
    mfe_atr: f64,
    mae_atr: f64,
}

/// An action scheduled by the previous bar.
#[derive(Debug, Clone)]
enum PendingAction {
    Enter {
        side: Side,
        intent: TradeIntent,
        atr: Option<f64>,
        decision_position: usize,
    },
    Exit,
    Bracket {
        intent: BracketIntent,
        atr: Option<f64>,
        evidence: Vec<Value>,
        remaining_bars: u32,
    },
}

/// A reference event detected on one bar.
#[derive(Debug, Default)]
struct BarEvents {
    entry_rejected: bool,
    bracket_rejected: bool,
    bracket_expired: bool,
    bracket_fill: Option<BracketFill>,
    reference_exit: Option<ReferenceExit>,
}

#[derive(Debug)]
struct BracketFill {
    side: Side,
    intent: BracketIntent,
    evidence: Vec<Value>,
}

#[derive(Debug)]
struct ReferenceExit {
    side: Side,
    reason: SignalReason,
}

enum BracketResolution {
    Fill {
        side: Side,
        price: f64,
        intrabar: bool,
    },
    Ambiguous,
    None,
}

/// The reference-position state machine for one signal-mode pack.
pub(crate) struct ReferenceMachine<'a> {
    config: &'a StrategyConfig,
    position: Option<ReferencePosition>,
    pending: Option<PendingAction>,
}

impl<'a> ReferenceMachine<'a> {
    /// Starts flat with no pending action.
    pub(crate) const fn new(config: &'a StrategyConfig) -> Self {
        Self {
            config,
            position: None,
            pending: None,
        }
    }

    /// Processes one published execution bar and returns its signal row.
    ///
    /// # Errors
    ///
    /// Returns [`SignalError::GivebackUnsupported`] if the engine produces the
    /// fold-only giveback exit. The signal pack parser already refuses a
    /// non-null giveback, so this is a defensive check rather than a reachable
    /// configuration.
    pub(crate) fn step(
        &mut self,
        position: usize,
        row: &BarRow,
        contiguous: bool,
        input: &EventStrategyInput,
    ) -> Result<SignalRow, SignalError> {
        let mut events = BarEvents::default();
        self.advance(position, &row.candle, contiguous, &mut events);
        let strategy_position = self.strategy_position(position, &row.candle);
        let decision = self.config.decide(input, strategy_position);
        let evidence = decision_evidence(self.config, input, decision);

        // A pending order from a previous bar is resolved before the decision.
        // The current pack schema limits a bracket to one bar, so this branch
        // is unreachable today; it keeps a future wider window deterministic
        // instead of silently replacing the live bracket.
        let decision = if self.pending.is_some() && !matches!(decision, Decision::Hold) {
            Decision::Hold
        } else {
            decision
        };

        let (action, side, intent, reason, row_evidence) = match decision {
            Decision::Enter(entry) => {
                self.pending = Some(PendingAction::Enter {
                    side: entry.side(),
                    intent: entry.intent,
                    atr: row.atr,
                    decision_position: position,
                });
                (
                    SignalAction::Enter,
                    Some(SignalSide::from_side(entry.side())),
                    Some(SignalIntent::Trade(entry.intent)),
                    Some(SignalReason::Entry),
                    evidence,
                )
            }
            Decision::Exit(exit) => {
                let reason = match exit.reason {
                    ExitReason::EventCondition => SignalReason::EventCondition,
                    ExitReason::TimeStop => SignalReason::TimeStop,
                    ExitReason::Giveback => return Err(SignalError::GivebackUnsupported),
                };
                self.pending = Some(PendingAction::Exit);
                (
                    SignalAction::Exit,
                    Some(SignalSide::from_side(exit.side)),
                    Some(SignalIntent::Exit),
                    Some(reason),
                    evidence,
                )
            }
            Decision::EnterBracket(entry) => {
                self.pending = Some(PendingAction::Bracket {
                    intent: entry.intent,
                    atr: row.atr,
                    evidence: evidence.clone(),
                    remaining_bars: entry.intent.valid_for_bars,
                });
                (
                    SignalAction::Bracket,
                    None,
                    Some(SignalIntent::Bracket(entry.intent)),
                    Some(SignalReason::BracketEntry),
                    evidence,
                )
            }
            Decision::Hold => hold_row(events),
        };

        Ok(SignalRow {
            bar_index: row.bar,
            open_time: input.execution_open_time,
            available_bar_index: row.bar,
            action,
            side,
            intent,
            reason,
            evidence: row_evidence,
        })
    }

    fn advance(
        &mut self,
        position: usize,
        candle: &Candle,
        contiguous: bool,
        events: &mut BarEvents,
    ) {
        if let Some(pending) = self.pending.take() {
            match pending {
                PendingAction::Enter {
                    side,
                    intent,
                    atr,
                    decision_position,
                } => {
                    if !contiguous
                        || !tradable(candle)
                        || !market_fill_allowed(&intent, decision_position)
                    {
                        events.entry_rejected = true;
                    } else if let Some((stop_price, target_price)) =
                        reference_levels(side, candle.open(), atr, intent.stop, intent.target)
                    {
                        self.position = Some(ReferencePosition {
                            side,
                            entry_position: position,
                            entry_price: candle.open(),
                            entry_atr: atr,
                            stop_price,
                            target_price,
                            entry_intrabar: false,
                            mfe_atr: 0.0,
                            mae_atr: 0.0,
                        });
                    } else {
                        events.entry_rejected = true;
                    }
                }
                PendingAction::Exit => {
                    // A reference exit is a target state, not a fill. It is
                    // applied even on an untradable bar so the signal is flat
                    // when the rule says flat.
                    self.position = None;
                }
                PendingAction::Bracket {
                    intent,
                    atr,
                    evidence,
                    remaining_bars,
                } => {
                    if !contiguous || !tradable(candle) {
                        events.bracket_rejected = true;
                    } else {
                        match bracket_trigger(&intent, candle) {
                            BracketResolution::Fill {
                                side,
                                price,
                                intrabar,
                            } => {
                                if let Some((stop_price, target_price)) =
                                    reference_levels(side, price, atr, intent.stop, intent.target)
                                {
                                    self.position = Some(ReferencePosition {
                                        side,
                                        entry_position: position,
                                        entry_price: price,
                                        entry_atr: atr,
                                        stop_price,
                                        target_price,
                                        entry_intrabar: intrabar,
                                        mfe_atr: 0.0,
                                        mae_atr: 0.0,
                                    });
                                    events.bracket_fill = Some(BracketFill {
                                        side,
                                        intent,
                                        evidence,
                                    });
                                } else {
                                    events.bracket_rejected = true;
                                }
                            }
                            BracketResolution::Ambiguous => {
                                // OHLC cannot order two intrabar triggers from
                                // an open between them; the fold rejects the
                                // bracket for the same reason.
                                events.bracket_rejected = true;
                            }
                            BracketResolution::None => {
                                if remaining_bars <= 1 {
                                    events.bracket_expired = true;
                                } else {
                                    self.pending = Some(PendingAction::Bracket {
                                        intent,
                                        atr,
                                        evidence,
                                        remaining_bars: remaining_bars - 1,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        if let Some(open) = &self.position
            && tradable(candle)
            && let Some(reason) = bracket_hit(open, position, candle)
        {
            events.reference_exit = Some(ReferenceExit {
                side: open.side,
                reason,
            });
            self.position = None;
        }

        if let Some(open) = self.position.as_mut() {
            // An intrabar stop entry did not exist before its trigger; OHLC
            // cannot order the trigger against the entry bar's range, so its
            // excursion measurement starts on the next bar, matching the
            // execution engine.
            let entry_bar_intrabar = open.entry_intrabar && position == open.entry_position;
            if !entry_bar_intrabar {
                update_excursions(open, candle);
            }
        }
    }

    fn strategy_position(&self, position: usize, candle: &Candle) -> StrategyPosition {
        let Some(open) = &self.position else {
            return StrategyPosition::flat();
        };
        StrategyPosition {
            side: Some(open.side),
            entry_bar: Some(open.entry_position),
            bars_held: position.saturating_sub(open.entry_position) as u64,
            entry_price: Some(open.entry_price),
            entry_atr: open.entry_atr,
            unrealized_atr: unrealized_atr(open, candle),
            mfe_atr: Some(open.mfe_atr),
            mae_atr: Some(open.mae_atr),
        }
    }
}

fn hold_row(
    events: BarEvents,
) -> (
    SignalAction,
    Option<SignalSide>,
    Option<SignalIntent>,
    Option<SignalReason>,
    Vec<Value>,
) {
    if let Some(exit) = events.reference_exit {
        return (
            SignalAction::Exit,
            Some(SignalSide::from_side(exit.side)),
            Some(SignalIntent::Exit),
            Some(exit.reason),
            Vec::new(),
        );
    }
    if let Some(fill) = events.bracket_fill {
        return (
            SignalAction::Enter,
            Some(SignalSide::from_side(fill.side)),
            Some(SignalIntent::Bracket(fill.intent)),
            Some(SignalReason::BracketFill),
            fill.evidence,
        );
    }
    if events.bracket_rejected {
        return (
            SignalAction::Exit,
            None,
            Some(SignalIntent::Exit),
            Some(SignalReason::BracketRejected),
            Vec::new(),
        );
    }
    if events.bracket_expired {
        return (
            SignalAction::Exit,
            None,
            Some(SignalIntent::Exit),
            Some(SignalReason::BracketExpired),
            Vec::new(),
        );
    }
    if events.entry_rejected {
        return (
            SignalAction::Exit,
            None,
            Some(SignalIntent::Exit),
            Some(SignalReason::EntryRejected),
            Vec::new(),
        );
    }
    (SignalAction::Hold, None, None, None, Vec::new())
}

fn market_fill_allowed(intent: &TradeIntent, decision_position: usize) -> bool {
    // `valid_until` is the last decision bar the intent is valid for, as in
    // execution's submit check; the fill happens on the following bar.
    intent.entry.is_market_next_open()
        && intent
            .valid_until
            .is_none_or(|valid_until| decision_position <= valid_until)
}

/// Resolves the ATR stop and reward target the pack's risk policy produces.
///
/// Only the ATR-multiple stop and the reward-to-risk target are supported in
/// signal mode. A price stop or price target has no signal-mode caller; the
/// reference rejects it rather than inventing a fill the signal cannot express.
fn reference_levels(
    side: Side,
    entry: f64,
    atr: Option<f64>,
    stop: StopSpec,
    target: TargetSpec,
) -> Option<(f64, f64)> {
    let (StopSpec::AtrMultiple { multiple }, TargetSpec::RewardToRisk { multiple: reward }) =
        (stop, target)
    else {
        return None;
    };
    if !entry.is_finite() || entry <= 0.0 {
        return None;
    }
    let atr = atr.filter(|value| value.is_finite() && *value > 0.0)?;
    if !multiple.is_finite() || multiple <= 0.0 || !reward.is_finite() || reward <= 0.0 {
        return None;
    }
    let stop_price = match side {
        Side::Long => entry - multiple * atr,
        Side::Short => entry + multiple * atr,
    };
    let stop_distance = (entry - stop_price).abs();
    let target_price = match side {
        Side::Long => entry + stop_distance * reward,
        Side::Short => entry - stop_distance * reward,
    };
    if !stop_price.is_finite()
        || stop_price <= 0.0
        || !target_price.is_finite()
        || target_price <= 0.0
    {
        return None;
    }
    let valid = match side {
        Side::Long => stop_price < entry && entry < target_price,
        Side::Short => target_price < entry && entry < stop_price,
    };
    valid.then_some((stop_price, target_price))
}

fn bracket_trigger(intent: &BracketIntent, candle: &Candle) -> BracketResolution {
    let upper = intent.upper_price;
    let lower = intent.lower_price;
    let open = candle.open();
    if open >= upper {
        return BracketResolution::Fill {
            side: Side::Long,
            price: open,
            intrabar: false,
        };
    }
    if open <= lower {
        return BracketResolution::Fill {
            side: Side::Short,
            price: open,
            intrabar: false,
        };
    }
    let long_hit = candle.high() >= upper;
    let short_hit = candle.low() <= lower;
    match (long_hit, short_hit) {
        (true, true) => BracketResolution::Ambiguous,
        (true, false) => BracketResolution::Fill {
            side: Side::Long,
            price: upper,
            intrabar: true,
        },
        (false, true) => BracketResolution::Fill {
            side: Side::Short,
            price: lower,
            intrabar: true,
        },
        (false, false) => BracketResolution::None,
    }
}

fn bracket_hit(
    position: &ReferencePosition,
    bar_position: usize,
    candle: &Candle,
) -> Option<SignalReason> {
    let entry_bar = bar_position == position.entry_position;
    if entry_bar && position.entry_intrabar {
        return None;
    }
    match position.side {
        Side::Long => {
            if entry_bar {
                if candle.low() <= position.stop_price {
                    return Some(SignalReason::StopLoss);
                }
                if candle.high() >= position.target_price {
                    return Some(SignalReason::TakeProfit);
                }
                return None;
            }
            if candle.open() <= position.stop_price {
                return Some(SignalReason::StopLoss);
            }
            if candle.open() >= position.target_price {
                return Some(SignalReason::TakeProfit);
            }
            if candle.low() <= position.stop_price {
                return Some(SignalReason::StopLoss);
            }
            if candle.high() >= position.target_price {
                return Some(SignalReason::TakeProfit);
            }
            None
        }
        Side::Short => {
            if entry_bar {
                if candle.high() >= position.stop_price {
                    return Some(SignalReason::StopLoss);
                }
                if candle.low() <= position.target_price {
                    return Some(SignalReason::TakeProfit);
                }
                return None;
            }
            if candle.open() >= position.stop_price {
                return Some(SignalReason::StopLoss);
            }
            if candle.open() <= position.target_price {
                return Some(SignalReason::TakeProfit);
            }
            if candle.high() >= position.stop_price {
                return Some(SignalReason::StopLoss);
            }
            if candle.low() <= position.target_price {
                return Some(SignalReason::TakeProfit);
            }
            None
        }
    }
}

fn unrealized_atr(position: &ReferencePosition, candle: &Candle) -> Option<f64> {
    let atr = position
        .entry_atr
        .filter(|value| value.is_finite() && *value > 0.0)?;
    Some((candle.close() - position.entry_price) / atr * f64::from(position.side.code()))
}

fn update_excursions(position: &mut ReferencePosition, candle: &Candle) {
    let Some(atr) = position
        .entry_atr
        .filter(|value| value.is_finite() && *value > 0.0)
    else {
        return;
    };
    let (favorable, adverse) = match position.side {
        Side::Long => (
            (candle.high() - position.entry_price) / atr,
            (position.entry_price - candle.low()) / atr,
        ),
        Side::Short => (
            (position.entry_price - candle.low()) / atr,
            (candle.high() - position.entry_price) / atr,
        ),
    };
    position.mfe_atr = position.mfe_atr.max(favorable.max(0.0));
    position.mae_atr = position.mae_atr.max(adverse.max(0.0));
}

fn tradable(candle: &Candle) -> bool {
    // An absent volume is not zero: the source did not supply it, so the bar is
    // treated as tradable rather than as an empty one.
    candle.volume() != Some(0.0)
}

#[cfg(test)]
mod tests {
    use quantrule_backtest::execution::{ExecutionConfig, ExecutionEngine, OrderIntent};
    use quantrule_backtest::intent::RiskPolicy;
    use quantrule_backtest::strategy::{EventStrategyInput, EventTimeframeView, EventView};
    use quantrule_model::timeframe::ModelStates;
    use serde_json::json;

    use crate::config::StrategyConfig;
    use crate::stages::strategy::BarRow;

    use super::*;

    const TIMEFRAME: u64 = 300;

    fn states() -> ModelStates {
        ModelStates {
            ema_stack: None,
            rsi_zone: None,
            macd_state: None,
            macd_histogram_state: None,
            adx_regime: None,
            adx_slope: None,
            di_state: None,
            rvol_regime: None,
            vol_regime: None,
            structure_state: None,
        }
    }

    fn config() -> StrategyConfig {
        crate::config::parse_strategy(
            &json!({
                "schema": "quantrule.strategy/v1",
                "engine": "event_composite",
                "execution_timeframe": "5m",
                "context_timeframes": [],
                "event_window_bars": 1,
                "time_stop_bars": 0,
                "require_contiguous": true,
                "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5},
                "entry": [
                    {"kind": "event", "timeframe": "5m", "event_type": 3, "subtype": 1,
                     "source": 4, "direction": 1}
                ],
                "exit": []
            }),
            "strategy.json",
        )
        .expect("the test strategy is valid")
    }

    fn row(index: usize, open: f64, high: f64, low: f64, close: f64, atr: f64) -> BarRow {
        let timestamp = index as i64 * TIMEFRAME as i64;
        let candle = Candle::new(index as u64, timestamp, open, high, low, close, Some(10.0))
            .expect("the test candle is valid");
        BarRow {
            timeframe_secs: TIMEFRAME,
            bar: index,
            timestamp,
            candle,
            states: states(),
            progression_stage: None,
            progression_leg_direction: None,
            atr: Some(atr),
            projected: Vec::new(),
        }
    }

    fn input(index: usize, events: Vec<EventView>) -> EventStrategyInput {
        let open_time = index as i64 * TIMEFRAME as i64;
        EventStrategyInput {
            execution_timeframe_secs: TIMEFRAME,
            execution_bar_index: index,
            execution_open_time: open_time,
            execution_contiguous: true,
            timeframes: vec![EventTimeframeView {
                timeframe_secs: TIMEFRAME,
                bar_index: index,
                open_time,
                states: states(),
                progression_stage: None,
                progression_leg_direction: None,
                events,
                measurements: Vec::new(),
            }],
        }
    }

    fn entry_event(bar: usize) -> EventView {
        let event_code = quantrule_backtest::strategy::registry::lookup(3, 1, 4)
            .expect("the test event is registered")
            .event_code;
        EventView {
            event_code,
            event_type: 3,
            subtype: 1,
            source: 4,
            direction: 1,
            occurred_bar_index: bar,
            available_bar_index: bar,
            reference_code: None,
            primary_value: Some(100.0),
            reference_value: None,
        }
    }

    fn approx(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-12,
            "expected {expected}, got {actual}"
        );
    }

    fn approx_option(actual: Option<f64>, expected: Option<f64>) {
        match (actual, expected) {
            (Some(left), Some(right)) => approx(left, right),
            (None, None) => {}
            other => panic!("expected {expected:?}, got {other:?}"),
        }
    }

    fn assert_parity(left: StrategyPosition, right: StrategyPosition) {
        assert_eq!(left.side, right.side);
        assert_eq!(left.entry_bar, right.entry_bar);
        assert_eq!(left.bars_held, right.bars_held);
        assert_eq!(left.entry_atr, right.entry_atr);
        approx_option(left.entry_price, right.entry_price);
        approx_option(left.unrealized_atr, right.unrealized_atr);
        approx_option(left.mfe_atr, right.mfe_atr);
        approx_option(left.mae_atr, right.mae_atr);
    }

    fn execution_engine() -> ExecutionEngine {
        ExecutionEngine::new(ExecutionConfig::new(0.0, 0.0).expect("zero costs are valid"))
            .expect("the engine is valid")
    }

    #[test]
    fn reference_excursions_accumulate_like_execution() {
        let config = config();
        let mut reference = ReferenceMachine::new(&config);
        let bars = [
            row(0, 100.0, 101.0, 99.0, 100.0, 10.0),
            row(1, 100.0, 103.0, 97.0, 102.0, 10.0),
            row(2, 102.0, 106.0, 100.0, 101.0, 10.0),
            row(3, 101.0, 104.0, 95.0, 98.0, 10.0),
        ];

        let first = reference
            .step(0, &bars[0], true, &input(0, vec![entry_event(0)]))
            .expect("bar 0");
        assert_eq!(first.action, SignalAction::Enter);

        let mut engine = execution_engine();
        engine.advance(&bars[0].candle, true).expect("bar 0");
        let intent = RiskPolicy::new(
            config.risk.stop_atr_multiple(),
            config.risk.reward_to_risk(),
        )
        .expect("the risk policy is valid")
        .intent(Side::Long);
        engine
            .submit(
                OrderIntent::Enter {
                    intent,
                    bar_index: 0,
                    open_time: 0,
                    max_notional: None,
                },
                Some(1.0),
                Some(10.0),
            )
            .expect("the entry submits");

        for (index, bar) in bars.iter().enumerate().skip(1) {
            reference
                .step(index, bar, true, &input(index, Vec::new()))
                .expect("a hold bar");
            engine.advance(&bar.candle, true).expect("advance");
            assert_parity(
                reference.strategy_position(index, &bars[index].candle),
                engine.position_view(),
            );
        }
        let view = reference.strategy_position(3, &bars[3].candle);
        approx(view.mfe_atr.expect("mfe"), 0.6);
        approx(view.mae_atr.expect("mae"), 0.5);
    }

    #[test]
    fn valid_until_is_checked_at_the_decision_bar_like_execution() {
        let config = config();
        let bars = [
            row(0, 100.0, 101.0, 99.0, 100.0, 10.0),
            row(1, 100.0, 102.0, 98.0, 101.0, 10.0),
            row(2, 100.0, 104.0, 99.0, 103.0, 10.0),
        ];
        let mut intent = RiskPolicy::default().intent(Side::Long);
        intent.valid_until = Some(1);

        let mut reference = ReferenceMachine::new(&config);
        reference.pending = Some(PendingAction::Enter {
            side: Side::Long,
            intent,
            atr: Some(10.0),
            decision_position: 1,
        });
        let signal_row = reference
            .step(2, &bars[2], true, &input(2, Vec::new()))
            .expect("bar 2");
        assert_eq!(signal_row.action, SignalAction::Hold);
        assert!(reference.position.is_some());

        let mut engine = execution_engine();
        engine.advance(&bars[0].candle, true).expect("bar 0");
        engine.advance(&bars[1].candle, true).expect("bar 1");
        engine
            .submit(
                OrderIntent::Enter {
                    intent,
                    bar_index: 1,
                    open_time: TIMEFRAME as i64,
                    max_notional: None,
                },
                Some(1.0),
                Some(10.0),
            )
            .expect("the last valid decision bar submits");
        engine.advance(&bars[2].candle, true).expect("bar 2");
        assert_eq!(engine.position_view().entry_bar, Some(2));
        assert_parity(
            reference.strategy_position(2, &bars[2].candle),
            engine.position_view(),
        );
    }

    #[test]
    fn a_pending_entry_past_valid_until_is_rejected() {
        let config = config();
        let bar = row(2, 100.0, 104.0, 99.0, 103.0, 10.0);
        let mut intent = RiskPolicy::default().intent(Side::Long);
        intent.valid_until = Some(0);

        let mut reference = ReferenceMachine::new(&config);
        reference.pending = Some(PendingAction::Enter {
            side: Side::Long,
            intent,
            atr: Some(10.0),
            decision_position: 1,
        });
        let signal_row = reference
            .step(2, &bar, true, &input(2, Vec::new()))
            .expect("bar 2");
        assert_eq!(signal_row.action, SignalAction::Exit);
        assert_eq!(signal_row.reason, Some(SignalReason::EntryRejected));
        assert!(reference.position.is_none());
    }
}
