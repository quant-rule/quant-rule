//! Typed claim-composite strategy engine (`quantrule.strategy/v11`).
//!
//! An entry is the conjunction of typed event, measurement, and state
//! conditions. Only an eligible accepted `direction` claim on a registered
//! `signal` event may choose a side. Magnitude, risk, context, structure, and
//! measurement conditions may filter a decision but never choose side.
//!
//! The module is pure: it reads the projected claim snapshot and the position
//! it is given. It performs no I/O, reads no clock, and uses no randomness.

use crate::intent::{RiskPolicy, StrategyPosition};
use crate::side::Side;

use super::decision::{Decision, Entry, Exit, ExitReason};
use super::event::StateField;
use super::event_input::{EventStrategyInput, EventTimeframeView, TypedMeasurement};
use super::registry::{ClaimMeta, EventRole, claim as registered_claim, lookup_key};

/// The maximum number of conditions in one entry or exit list.
pub const MAX_CONDITIONS: usize = super::event::MAX_CONDITIONS;

/// One claim and timeframe requested from the model bundle projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimRequest {
    /// The compiled immutable claim metadata.
    pub claim: &'static ClaimMeta,
    /// The condition's source timeframe in seconds.
    pub timeframe_secs: u64,
}

/// A bounded comparison on one published measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    /// Less than.
    Lt,
    /// Less than or equal.
    Lte,
    /// Exactly equal.
    Eq,
    /// Greater than or equal.
    Gte,
    /// Greater than.
    Gt,
}

impl Comparison {
    /// Parse the wire operator.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "lt" => Some(Self::Lt),
            "lte" => Some(Self::Lte),
            "eq" => Some(Self::Eq),
            "gte" => Some(Self::Gte),
            "gt" => Some(Self::Gt),
            _ => None,
        }
    }

    /// The wire operator.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lt => "lt",
            Self::Lte => "lte",
            Self::Eq => "eq",
            Self::Gte => "gte",
            Self::Gt => "gt",
        }
    }

    fn matches(self, value: f64, threshold: f64) -> bool {
        match self {
            Self::Lt => value < threshold,
            Self::Lte => value <= threshold,
            Self::Eq => value == threshold,
            Self::Gte => value >= threshold,
            Self::Gt => value > threshold,
        }
    }
}

/// One typed event condition naming a registered claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedEventCondition {
    /// Stable claim identity.
    pub claim_id: &'static str,
    /// Source timeframe in seconds.
    pub timeframe_secs: u32,
    /// Event type code.
    pub event_type: u8,
    /// Event subtype code.
    pub subtype: u8,
    /// Event source code.
    pub source: u16,
    /// Stable event code.
    pub event_code: u16,
    /// Required direction; zero takes the matched event's side on a direction claim.
    pub direction: i8,
    /// Whether a direction side is inverted.
    pub contrarian: bool,
}

/// One measurement condition naming a registered claim.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeasurementCondition {
    /// Stable claim identity.
    pub claim_id: &'static str,
    /// Source timeframe in seconds.
    pub timeframe_secs: u32,
    /// Comparison operator.
    pub operator: Comparison,
    /// Literal threshold in the claim's units.
    pub threshold: f64,
}

/// One typed condition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClaimCondition {
    /// A registered event claim, directional or filter-only.
    Event(TypedEventCondition),
    /// A v3 discrete state.
    State {
        /// Source timeframe in seconds.
        timeframe_secs: u32,
        /// The state field.
        field: StateField,
        /// Required exact value.
        value: i8,
    },
    /// A registered continuous measurement claim, filter-only.
    Measurement(MeasurementCondition),
}

impl ClaimCondition {
    fn claim_id(self) -> Option<&'static str> {
        match self {
            Self::Event(event) => Some(event.claim_id),
            Self::Measurement(measurement) => Some(measurement.claim_id),
            Self::State { .. } => None,
        }
    }

    fn timeframe_secs(self) -> u64 {
        match self {
            Self::Event(event) => u64::from(event.timeframe_secs),
            Self::State { timeframe_secs, .. } => u64::from(timeframe_secs),
            Self::Measurement(measurement) => u64::from(measurement.timeframe_secs),
        }
    }

    /// Whether this condition matches the as-of snapshot.
    #[must_use]
    pub fn matches(self, input: &EventStrategyInput) -> bool {
        let Some(view) = input.timeframe(self.timeframe_secs()) else {
            return false;
        };
        match self {
            Self::Event(event) => view.events.iter().any(|candidate| {
                candidate.event_type == event.event_type
                    && candidate.subtype == event.subtype
                    && candidate.source == event.source
                    && candidate.event_code == event.event_code
                    && (event.direction == 0 || candidate.direction == event.direction)
                    && (event.direction != 0
                        || candidate.direction != 0
                        || !is_direction_claim(event.claim_id))
            }),
            Self::State { field, value, .. } => state_value(field, view) == Some(value),
            Self::Measurement(measurement) => measurement_matches(measurement, view),
        }
    }

    fn matched_event_directions(self, input: &EventStrategyInput) -> Vec<i8> {
        let Self::Event(event) = self else {
            return Vec::new();
        };
        let Some(meta) = registered_claim(event.claim_id) else {
            return Vec::new();
        };
        if meta.claim_type != "direction" {
            return Vec::new();
        }
        let Some(view) = input.timeframe(self.timeframe_secs()) else {
            return Vec::new();
        };
        view.events
            .iter()
            .filter(|candidate| {
                candidate.event_type == event.event_type
                    && candidate.subtype == event.subtype
                    && candidate.source == event.source
                    && candidate.event_code == event.event_code
                    && candidate.direction != 0
                    && (event.direction == 0 || candidate.direction == event.direction)
            })
            .map(|candidate| {
                if event.contrarian {
                    -candidate.direction
                } else {
                    candidate.direction
                }
            })
            .collect()
    }
}

fn is_direction_claim(claim_id: &'static str) -> bool {
    registered_claim(claim_id).is_some_and(|meta| meta.claim_type == "direction")
}

fn state_value(field: StateField, view: &EventTimeframeView) -> Option<i8> {
    match field {
        StateField::EmaStack => view.states.ema_stack,
        StateField::RsiZone => view.states.rsi_zone,
        StateField::MacdState => view.states.macd_state,
        StateField::MacdHistogramState => view.states.macd_histogram_state,
        StateField::AdxRegime => view.states.adx_regime,
        StateField::AdxSlope => view.states.adx_slope,
        StateField::DiState => view.states.di_state,
        StateField::RvolRegime => view.states.rvol_regime,
        StateField::VolRegime => view.states.vol_regime,
        StateField::StructureState => view.states.structure_state,
        StateField::ProgressionStage => view.progression_stage,
        StateField::ProgressionLegDirection => view.progression_leg_direction,
    }
}

fn measurement_matches(condition: MeasurementCondition, view: &EventTimeframeView) -> bool {
    let Some(meta) = registered_claim(condition.claim_id) else {
        return false;
    };
    let Some(measurement) = view
        .measurements
        .iter()
        .find(|measurement| measurement.claim_id == condition.claim_id)
    else {
        return false;
    };
    if !measurement_matches_meta(measurement, meta) {
        return false;
    }
    if measurement.timeframe_secs != u64::from(condition.timeframe_secs) {
        return false;
    }
    // Bar indices are timeframe-local: a context view and the execution view
    // count bars on different grids. Availability is causal against the view
    // the measurement was published in; comparing it with the execution bar
    // index would reject every faster context measurement.
    if measurement.availability_bar_index > view.bar_index {
        return false;
    }
    let Some(value) = measurement.value else {
        return false;
    };
    condition.operator.matches(value, condition.threshold)
}

/// Whether a projected measurement agrees with the immutable registry metadata.
#[must_use]
pub fn measurement_matches_meta(measurement: &TypedMeasurement, meta: &ClaimMeta) -> bool {
    measurement.claim_id == meta.claim_id
        && measurement.subject == meta.subject
        && meta
            .source_column
            .is_some_and(|column| measurement.source_column == column)
        && measurement.units == meta.units
        && measurement.timeframes == meta.timeframes
        && measurement.horizon_bars == meta.horizon_bars
        && measurement.model_version == meta.model_version
        && measurement.source_version == meta.source_version
        && measurement.definition_sha256 == meta.definition_sha256
}

/// The typed claim-composite strategy configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClaimCompositeConfig {
    window_bars: usize,
    time_stop_bars: u64,
    entry: [ClaimCondition; MAX_CONDITIONS],
    entry_len: usize,
    exit: [ClaimCondition; MAX_CONDITIONS],
    exit_len: usize,
    giveback_atr: Option<f64>,
    giveback_arm_atr: f64,
}

impl ClaimCompositeConfig {
    /// Builds a bounded typed claim strategy.
    ///
    /// # Errors
    ///
    /// Returns [`super::config::StrategyConfigError`] when a condition names an
    /// unregistered, ineligible, diagnostic, or grade-D claim; when an event
    /// claim does not match the event identity; when a non-direction claim
    /// tries to select a side; when a claim is duplicated; or when the bounded
    /// grammar is exceeded.
    pub fn new(
        window_bars: usize,
        time_stop_bars: u64,
        entry: &[ClaimCondition],
        exit: &[ClaimCondition],
    ) -> Result<Self, super::config::StrategyConfigError> {
        Self::new_with_lookup(window_bars, time_stop_bars, entry, exit, &|claim_id| {
            registered_claim(claim_id)
        })
    }

    /// Builds a typed strategy against an explicit claim lookup.
    ///
    /// Production callers use [`Self::new`], which reads the compiled registry.
    /// The parser shares this constructor so its claim lookup is the same one
    /// used to resolve the configuration.
    ///
    /// # Errors
    ///
    /// Returns [`super::config::StrategyConfigError`] when a condition is
    /// invalid or not side-authorized.
    pub fn new_with_lookup(
        window_bars: usize,
        time_stop_bars: u64,
        entry: &[ClaimCondition],
        exit: &[ClaimCondition],
        lookup: &dyn Fn(&str) -> Option<&'static ClaimMeta>,
    ) -> Result<Self, super::config::StrategyConfigError> {
        use super::config::StrategyConfigError;

        if window_bars == 0 {
            return Err(StrategyConfigError::EventWindowBars);
        }
        if entry.is_empty() {
            return Err(StrategyConfigError::EventEmptyEntry);
        }
        if entry.len() > MAX_CONDITIONS || exit.len() > MAX_CONDITIONS {
            return Err(StrategyConfigError::EventTooManyConditions);
        }
        let mut entry_conditions = [ClaimCondition::State {
            timeframe_secs: 1,
            field: StateField::EmaStack,
            value: 0,
        }; MAX_CONDITIONS];
        let mut exit_conditions = entry_conditions;
        let mut entry_claims = Vec::new();
        let mut entry_side = 0_i8;
        let mut direction_events = 0_usize;
        for (index, condition) in entry.iter().copied().enumerate() {
            let condition = validate_condition(condition, lookup)?;
            if let Some(claim_id) = condition.claim_id() {
                if entry_claims.contains(&claim_id) {
                    return Err(StrategyConfigError::DuplicateClaim);
                }
                entry_claims.push(claim_id);
            }
            if entry_conditions[..index].contains(&condition) {
                return Err(StrategyConfigError::EventDuplicateCondition);
            }
            if let ClaimCondition::Event(event) = condition {
                let meta = lookup(event.claim_id).ok_or(StrategyConfigError::ClaimUnregistered)?;
                if meta.claim_type == "direction" {
                    direction_events += 1;
                    // Runtime inversion is applied to the matched event, so the
                    // conflict check must compare the effective side, not the raw
                    // filter direction.
                    let effective = if event.contrarian {
                        -event.direction
                    } else {
                        event.direction
                    };
                    if effective != 0 {
                        if entry_side == 0 {
                            entry_side = effective;
                        } else if entry_side != effective {
                            return Err(StrategyConfigError::EventDirectionConflict);
                        }
                    }
                }
            }
            entry_conditions[index] = condition;
        }
        if direction_events == 0 {
            return Err(StrategyConfigError::NonDirectionSideSelector);
        }
        let mut exit_claims = Vec::new();
        for (index, condition) in exit.iter().copied().enumerate() {
            let condition = validate_condition(condition, lookup)?;
            if let Some(claim_id) = condition.claim_id() {
                if exit_claims.contains(&claim_id) {
                    return Err(StrategyConfigError::DuplicateClaim);
                }
                exit_claims.push(claim_id);
            }
            if exit_conditions[..index].contains(&condition) {
                return Err(StrategyConfigError::EventDuplicateCondition);
            }
            exit_conditions[index] = condition;
        }
        Ok(Self {
            window_bars,
            time_stop_bars,
            entry: entry_conditions,
            entry_len: entry.len(),
            exit: exit_conditions,
            exit_len: exit.len(),
            giveback_atr: None,
            giveback_arm_atr: 0.0,
        })
    }

    /// Enables the giveback exit.
    ///
    /// # Errors
    ///
    /// Returns [`super::config::StrategyConfigError::GivebackAtr`] when the
    /// threshold or arm is invalid.
    pub fn with_giveback_atr(
        mut self,
        giveback_atr: f64,
        giveback_arm_atr: f64,
    ) -> Result<Self, super::config::StrategyConfigError> {
        use super::config::StrategyConfigError;
        if !giveback_atr.is_finite()
            || giveback_atr <= 0.0
            || !giveback_arm_atr.is_finite()
            || giveback_arm_atr < 0.0
        {
            return Err(StrategyConfigError::GivebackAtr);
        }
        self.giveback_atr = Some(giveback_atr);
        self.giveback_arm_atr = giveback_arm_atr;
        Ok(self)
    }

    /// The event window in bars.
    #[must_use]
    pub const fn window_bars(self) -> usize {
        self.window_bars
    }

    /// The maximum holding period in execution bars; zero disables it.
    #[must_use]
    pub const fn time_stop_bars(self) -> u64 {
        self.time_stop_bars
    }

    /// The entry conditions.
    #[must_use]
    pub fn entry_conditions(&self) -> &[ClaimCondition] {
        &self.entry[..self.entry_len]
    }

    /// The exit conditions.
    #[must_use]
    pub fn exit_conditions(&self) -> &[ClaimCondition] {
        &self.exit[..self.exit_len]
    }

    /// The giveback threshold, when enabled.
    #[must_use]
    pub const fn giveback_atr(self) -> Option<f64> {
        self.giveback_atr
    }

    /// The favorable excursion required before the giveback exit can fire.
    #[must_use]
    pub const fn giveback_arm_atr(self) -> f64 {
        self.giveback_arm_atr
    }
}

fn validate_condition(
    condition: ClaimCondition,
    lookup: &dyn Fn(&str) -> Option<&'static ClaimMeta>,
) -> Result<ClaimCondition, super::config::StrategyConfigError> {
    use super::config::StrategyConfigError;

    match condition {
        ClaimCondition::Event(event) => {
            if event.timeframe_secs == 0 {
                return Err(StrategyConfigError::EventTimeframe);
            }
            if !(1..=3).contains(&event.event_type) || event.subtype == 0 {
                return Err(StrategyConfigError::EventType);
            }
            if !(-1..=1).contains(&event.direction) {
                return Err(StrategyConfigError::EventDirection);
            }
            let meta = lookup(event.claim_id).ok_or(StrategyConfigError::ClaimUnregistered)?;
            validate_claim_eligibility(meta)?;
            if meta.kind != "event" {
                return Err(StrategyConfigError::ClaimKindMismatch);
            }
            let identity = lookup_key(
                event.event_type,
                event.subtype,
                event.source,
                event.event_code,
            )
            .ok_or(StrategyConfigError::EventNotRegistered)?;
            if meta.subject != event_subject(identity.event_code) {
                return Err(StrategyConfigError::ClaimSubjectMismatch);
            }
            if identity.role == EventRole::Diagnostic {
                return Err(StrategyConfigError::EventDiagnostic);
            }
            if meta.claim_type == "direction" {
                if identity.role != EventRole::Signal {
                    return Err(StrategyConfigError::NonDirectionSideSelector);
                }
            } else {
                if event.direction != 0 || event.contrarian {
                    return Err(StrategyConfigError::NonDirectionSideSelector);
                }
            }
            Ok(ClaimCondition::Event(TypedEventCondition {
                event_code: identity.event_code,
                ..event
            }))
        }
        ClaimCondition::State {
            timeframe_secs,
            field,
            value,
        } => {
            if timeframe_secs == 0 {
                return Err(StrategyConfigError::EventTimeframe);
            }
            if !field.accepts(value) {
                return Err(StrategyConfigError::EventStateValue);
            }
            Ok(ClaimCondition::State {
                timeframe_secs,
                field,
                value,
            })
        }
        ClaimCondition::Measurement(measurement) => {
            if measurement.timeframe_secs == 0 {
                return Err(StrategyConfigError::EventTimeframe);
            }
            if !measurement.threshold.is_finite() {
                return Err(StrategyConfigError::MeasurementThreshold);
            }
            let meta =
                lookup(measurement.claim_id).ok_or(StrategyConfigError::ClaimUnregistered)?;
            validate_claim_eligibility(meta)?;
            if meta.kind != "indicator" {
                return Err(StrategyConfigError::ClaimKindMismatch);
            }
            if meta.claim_type == "direction" {
                return Err(StrategyConfigError::NonDirectionSideSelector);
            }
            if meta.source_column.is_none() {
                return Err(StrategyConfigError::ClaimKindMismatch);
            }
            let code = timeframe_code(u64::from(measurement.timeframe_secs))
                .ok_or(StrategyConfigError::ClaimTimeframeMismatch)?;
            if !meta.timeframes.contains(&code) {
                return Err(StrategyConfigError::ClaimTimeframeMismatch);
            }
            Ok(ClaimCondition::Measurement(measurement))
        }
    }
}

fn validate_claim_eligibility(meta: &ClaimMeta) -> Result<(), super::config::StrategyConfigError> {
    use super::config::StrategyConfigError;
    match meta.trust_grade {
        Some("C") => return Err(StrategyConfigError::ClaimDiagnosticOnly),
        Some("D") => return Err(StrategyConfigError::ClaimGradeD),
        _ => {}
    }
    if meta.claim_type == "legacy" || meta.claim_type == "diagnostic" {
        return Err(StrategyConfigError::ClaimIneligible);
    }
    if meta.acceptance_status != "accepted" || meta.predictive_status != "pass" || !meta.eligible {
        return Err(StrategyConfigError::ClaimIneligible);
    }
    Ok(())
}

fn event_subject(code: u16) -> &'static str {
    super::registry::event_id(code).unwrap_or("")
}

fn timeframe_code(seconds: u64) -> Option<&'static str> {
    ["1m", "5m", "15m", "1h"].into_iter().find(|code| {
        quantrule_data::Timeframe::from_code(code)
            .is_some_and(|timeframe| u64::from(timeframe.seconds()) == seconds)
    })
}

/// The typed claim-composite strategy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClaimCompositeStrategy {
    config: ClaimCompositeConfig,
    risk: RiskPolicy,
    require_contiguous: bool,
}

impl ClaimCompositeStrategy {
    /// Builds the strategy.
    #[must_use]
    pub const fn new(
        config: ClaimCompositeConfig,
        risk: RiskPolicy,
        require_contiguous: bool,
    ) -> Self {
        Self {
            config,
            risk,
            require_contiguous,
        }
    }

    /// The configuration.
    #[must_use]
    pub const fn config(&self) -> ClaimCompositeConfig {
        self.config
    }

    /// Decides for one closed execution bar.
    #[must_use]
    pub fn decide(&self, input: &EventStrategyInput, position: StrategyPosition) -> Decision {
        if position.is_open() {
            if self.config.time_stop_bars() > 0
                && position.bars_held >= self.config.time_stop_bars()
            {
                let Some(side) = position.side else {
                    return Decision::Hold;
                };
                return Decision::Exit(Exit {
                    side,
                    bar: identity(input),
                    reason: ExitReason::TimeStop,
                });
            }
            if let Some(threshold) = self.config.giveback_atr
                && position
                    .mfe_atr
                    .is_some_and(|mfe| mfe >= self.config.giveback_arm_atr)
                && position
                    .giveback_atr()
                    .is_some_and(|giveback| giveback >= threshold)
            {
                let Some(side) = position.side else {
                    return Decision::Hold;
                };
                return Decision::Exit(Exit {
                    side,
                    bar: identity(input),
                    reason: ExitReason::Giveback,
                });
            }
            if self
                .config
                .exit_conditions()
                .iter()
                .any(|condition| condition.matches(input))
            {
                let Some(side) = position.side else {
                    return Decision::Hold;
                };
                return Decision::Exit(Exit {
                    side,
                    bar: identity(input),
                    reason: ExitReason::EventCondition,
                });
            }
            return Decision::Hold;
        }
        if self.require_contiguous && !input.execution_contiguous {
            return Decision::Hold;
        }
        if !self
            .config
            .entry_conditions()
            .iter()
            .all(|condition| condition.matches(input))
        {
            return Decision::Hold;
        }
        let mut side = None;
        for condition in self.config.entry_conditions() {
            for direction in condition.matched_event_directions(input) {
                let candidate = if direction > 0 {
                    Side::Long
                } else {
                    Side::Short
                };
                match side {
                    None => side = Some(candidate),
                    Some(existing) if existing != candidate => return Decision::Hold,
                    Some(_) => {}
                }
            }
        }
        let Some(side) = side else {
            return Decision::Hold;
        };
        Decision::Enter(Entry {
            bar: identity(input),
            intent: self.risk.intent(side),
        })
    }
}

fn identity(input: &EventStrategyInput) -> super::input::StrategyInput {
    let execution = input.timeframe(input.execution_timeframe_secs);
    super::input::StrategyInput::new(
        input.execution_timeframe_secs,
        input.execution_bar_index,
        input.execution_open_time,
    )
    .with_progression(
        execution.and_then(|view| view.progression_leg_direction),
        execution.and_then(|view| view.progression_stage),
    )
    .with_contiguous(input.execution_contiguous)
}

#[cfg(test)]
mod tests;
