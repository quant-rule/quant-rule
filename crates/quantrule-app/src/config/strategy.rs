//! `strategy.json`: the human-owned strategy rule for the strategy stage.
//!
//! The file names one of the generic engines in `quantrule-backtest`, the
//! execution timeframe, optional context timeframes, the risk policy, and the
//! engine-specific conditions. The parser validates the file before a model
//! bundle is read. It reads no candle, model value, clock, or account state.
//!
//! The schema is `quantrule.strategy/v1`. It is separate from `run.json`: the
//! run composition root keeps its `quantrule.run/v2` shape, and the strategy
//! command takes this file explicitly.

use std::path::Path;

use quantrule_api::{Identity, IdentityKind};
use quantrule_backtest::intent::{RiskPolicy, RiskPolicyError};
use quantrule_backtest::strategy::{
    ClaimCompositeConfig, ClaimCompositeStrategy, ClaimCondition, ClaimMeta, ClaimRequest,
    CompressionBracketConfig, CompressionBracketInput, CompressionBracketStrategy, Condition,
    Decision, EventCompositeConfig, EventCompositeStrategy, EventStrategyInput, StateField,
};
use quantrule_backtest::{intent::StrategyPosition, side::Side};
use quantrule_data::Timeframe;
use serde_json::{Map, Value};

use super::error::ConfigError;
use super::read::{self, ROOT};

/// The strategy configuration schema.
pub const SCHEMA: &str = "quantrule.strategy/v1";

/// The typed claim-consumption strategy schema.
pub const SCHEMA_TYPED: &str = "quantrule.strategy/v11";

/// The multi-model claim-consumption strategy schema.
pub const SCHEMA_TYPED_MODELS: &str = "quantrule.strategy/v12";

mod typed;

use self::typed::parse_v2;

/// One validated strategy configuration.
#[derive(Debug, Clone)]
pub struct StrategyConfig {
    /// The optional human label, recorded in the decision summary.
    pub id: Option<String>,
    /// The timeframe whose closed bars produce decisions.
    pub execution_timeframe: Timeframe,
    /// The context timeframes read at each execution bar, ascending.
    pub context_timeframes: Vec<Timeframe>,
    /// The generic engine and its validated conditions.
    engine: StrategyEngine,
    /// The ATR stop and reward-to-risk policy attached to an entry.
    pub risk: RiskPolicy,
    /// Whether a decision requires the next execution bar to be contiguous.
    pub require_contiguous: bool,
    /// Selected domain-model identities for `quantrule.strategy/v12`.
    model_selection: Vec<String>,
}

/// The generic strategy engine selected by the configuration.
#[derive(Debug, Clone)]
pub enum StrategyEngine {
    /// The bounded event/state conjunction engine.
    ///
    /// Boxed so one parsed strategy does not carry the large condition arrays
    /// inline in every `StrategyEngine` value.
    EventComposite(Box<EventCompositeConfig>),
    /// The typed claim-composite engine.
    ClaimComposite(Box<ClaimCompositeConfig>),
    /// The two-sided compression-range bracket engine.
    CompressionBracket(CompressionBracketConfig),
}

impl StrategyEngine {
    /// Parses the engine-specific fields at `path`.
    ///
    /// The caller owns the allowed-field list and the common fields. Sharing
    /// this parser between the run strategy file and a strategy pack keeps the
    /// registered-event and engine validation in one place.
    pub(crate) fn parse(
        file: &str,
        path: &str,
        object: &Map<String, Value>,
        execution_timeframe: Timeframe,
    ) -> Result<Self, ConfigError> {
        let engine = read::string(
            file,
            &read::child(path, "engine"),
            read::field(file, path, object, "engine")?,
        )?;
        match engine {
            "event_composite" => {
                let event_window_bars = optional_u64(file, path, object, "event_window_bars", 1)?;
                let event_window_bars = usize::try_from(event_window_bars).map_err(|_| {
                    ConfigError::range(
                        file,
                        &read::child(path, "event_window_bars"),
                        "a representable bar count",
                        &event_window_bars.to_string(),
                    )
                })?;
                let time_stop_bars = optional_u64(file, path, object, "time_stop_bars", 0)?;
                let entry_path = read::child(path, "entry");
                let exit_path = read::child(path, "exit");
                let entry =
                    parse_conditions(file, &entry_path, read::field(file, path, object, "entry")?)?;
                let exit = object
                    .get("exit")
                    .map(|value| parse_conditions(file, &exit_path, value))
                    .transpose()?
                    .unwrap_or_default();
                let mut config =
                    EventCompositeConfig::new(event_window_bars, time_stop_bars, &entry, &exit)
                        .map_err(|error| {
                            ConfigError::range(
                                file,
                                path,
                                "a valid event-composite strategy",
                                &error.to_string(),
                            )
                        })?;
                if let Some(value) = object.get("giveback_atr") {
                    let giveback_atr =
                        read::number(file, &read::child(path, "giveback_atr"), value)?;
                    let arm = match object.get("giveback_arm_atr") {
                        Some(value) => {
                            read::number(file, &read::child(path, "giveback_arm_atr"), value)?
                        }
                        None => 0.0,
                    };
                    config = config
                        .with_giveback_atr(giveback_atr, arm)
                        .map_err(|error| {
                            ConfigError::range(
                                file,
                                &read::child(path, "giveback_atr"),
                                "a valid giveback exit",
                                &error.to_string(),
                            )
                        })?;
                }
                Ok(Self::EventComposite(Box::new(config)))
            }
            "compression_bracket" => {
                let event_path = read::child(path, "event");
                let event =
                    read::object(file, &event_path, read::field(file, path, object, "event")?)?;
                read::check_fields(
                    file,
                    &event_path,
                    event,
                    &["timeframe", "event_type", "subtype", "source"],
                )?;
                let event_timeframe = parse_timeframe(
                    file,
                    &read::child(&event_path, "timeframe"),
                    read::field(file, &event_path, event, "timeframe")?,
                )?;
                if event_timeframe != execution_timeframe {
                    return Err(ConfigError::inconsistent(
                        file,
                        &read::child(&event_path, "timeframe"),
                        "the execution timeframe",
                        event_timeframe.code(),
                    ));
                }
                let event_type = integer_u8(
                    file,
                    &read::child(&event_path, "event_type"),
                    read::field(file, &event_path, event, "event_type")?,
                )?;
                let subtype = integer_u8(
                    file,
                    &read::child(&event_path, "subtype"),
                    read::field(file, &event_path, event, "subtype")?,
                )?;
                let source = integer_u16(
                    file,
                    &read::child(&event_path, "source"),
                    read::field(file, &event_path, event, "source")?,
                )?;
                let entry_valid_bars = integer_u32(
                    file,
                    &read::child(path, "entry_valid_bars"),
                    read::field(file, path, object, "entry_valid_bars")?,
                )?;
                let time_stop_bars = read::u64(
                    file,
                    &read::child(path, "time_stop_bars"),
                    read::field(file, path, object, "time_stop_bars")?,
                )?;
                let config = CompressionBracketConfig::new(
                    u64::from(event_timeframe.seconds()),
                    event_type,
                    subtype,
                    source,
                    entry_valid_bars,
                    time_stop_bars,
                )
                .map_err(|error| {
                    ConfigError::range(
                        file,
                        path,
                        "a valid compression-bracket strategy",
                        &error.to_string(),
                    )
                })?;
                Ok(Self::CompressionBracket(config))
            }
            other => Err(ConfigError::range(
                file,
                &read::child(path, "engine"),
                "event_composite or compression_bracket",
                other,
            )),
        }
    }
}

impl StrategyConfig {
    /// Builds a validated pipeline strategy from its parts.
    ///
    /// The run parser and the strategy-pack parser share this constructor so
    /// both produce the same pipeline value and the engine field stays private.
    pub(crate) fn from_parts(
        id: Option<String>,
        execution_timeframe: Timeframe,
        context_timeframes: Vec<Timeframe>,
        engine: StrategyEngine,
        risk: RiskPolicy,
        require_contiguous: bool,
    ) -> Self {
        Self {
            id,
            execution_timeframe,
            context_timeframes,
            engine,
            risk,
            require_contiguous,
            model_selection: Vec::new(),
        }
    }

    /// Records the selected domain-model identities.
    pub(crate) fn with_model_selection(mut self, selection: Vec<String>) -> Self {
        self.model_selection = selection;
        self
    }

    /// Selected domain-model identities for a v12 strategy.
    #[must_use]
    pub fn model_selection(&self) -> &[String] {
        &self.model_selection
    }

    /// The engine name recorded in the summary and provenance.
    #[must_use]
    pub fn engine_name(&self) -> &'static str {
        match &self.engine {
            StrategyEngine::EventComposite(_) | StrategyEngine::ClaimComposite(_) => {
                "event_composite"
            }
            StrategyEngine::CompressionBracket(_) => "compression_bracket",
        }
    }

    /// The configured giveback threshold, when the engine has one.
    ///
    /// The standalone strategy stage cannot provide the entry and excursion
    /// fields this exit needs, so the stage refuses a config that sets it.
    #[must_use]
    pub fn giveback_atr(&self) -> Option<f64> {
        match &self.engine {
            StrategyEngine::EventComposite(config) => config.giveback_atr(),
            StrategyEngine::ClaimComposite(config) => config.giveback_atr(),
            StrategyEngine::CompressionBracket(_) => None,
        }
    }

    /// The event window in bars used to build the per-bar snapshot.
    #[must_use]
    pub fn event_window_bars(&self) -> usize {
        match &self.engine {
            StrategyEngine::EventComposite(config) => config.window_bars(),
            StrategyEngine::ClaimComposite(config) => config.window_bars(),
            // The bracket reads only the event that became knowable on the
            // current execution bar.
            StrategyEngine::CompressionBracket(_) => 1,
        }
    }

    /// The entry conditions for the event-composite engine.
    #[must_use]
    pub fn entry_conditions(&self) -> &[Condition] {
        match &self.engine {
            StrategyEngine::EventComposite(config) => config.entry_conditions(),
            StrategyEngine::ClaimComposite(_) | StrategyEngine::CompressionBracket(_) => &[],
        }
    }

    /// The exit conditions for the event-composite engine.
    #[must_use]
    pub fn exit_conditions(&self) -> &[Condition] {
        match &self.engine {
            StrategyEngine::EventComposite(config) => config.exit_conditions(),
            StrategyEngine::ClaimComposite(_) | StrategyEngine::CompressionBracket(_) => &[],
        }
    }

    /// The timeframes named by the event-composite conditions.
    #[must_use]
    pub fn condition_timeframes(&self) -> Vec<u64> {
        match &self.engine {
            StrategyEngine::ClaimComposite(config) => {
                let mut timeframes = Vec::new();
                for condition in config
                    .entry_conditions()
                    .iter()
                    .chain(config.exit_conditions())
                {
                    let timeframe = match condition {
                        ClaimCondition::Event(event) => u64::from(event.timeframe_secs),
                        ClaimCondition::State { timeframe_secs, .. } => u64::from(*timeframe_secs),
                        ClaimCondition::Measurement(measurement) => {
                            u64::from(measurement.timeframe_secs)
                        }
                    };
                    if !timeframes.contains(&timeframe) {
                        timeframes.push(timeframe);
                    }
                }
                timeframes
            }
            _ => {
                let mut timeframes = Vec::new();
                for condition in self.entry_conditions().iter().chain(self.exit_conditions()) {
                    let timeframe = match condition {
                        Condition::Event { timeframe_secs, .. }
                        | Condition::State { timeframe_secs, .. } => u64::from(*timeframe_secs),
                    };
                    if !timeframes.contains(&timeframe) {
                        timeframes.push(timeframe);
                    }
                }
                timeframes
            }
        }
    }

    /// The typed entry conditions for a `quantrule.strategy/v11` strategy.
    #[must_use]
    pub fn claim_entry_conditions(&self) -> &[ClaimCondition] {
        match &self.engine {
            StrategyEngine::ClaimComposite(config) => config.entry_conditions(),
            _ => &[],
        }
    }

    /// The typed exit conditions for a `quantrule.strategy/v11` strategy.
    #[must_use]
    pub fn claim_exit_conditions(&self) -> &[ClaimCondition] {
        match &self.engine {
            StrategyEngine::ClaimComposite(config) => config.exit_conditions(),
            _ => &[],
        }
    }

    /// Whether this strategy uses the typed v2 engine.
    #[must_use]
    pub fn is_typed(&self) -> bool {
        matches!(self.engine, StrategyEngine::ClaimComposite(_))
    }

    /// The claims and timeframes the bundle projection must carry.
    #[must_use]
    pub fn measurement_requests(&self) -> Vec<ClaimRequest> {
        let StrategyEngine::ClaimComposite(config) = &self.engine else {
            return Vec::new();
        };
        let mut requests = Vec::new();
        for condition in config
            .entry_conditions()
            .iter()
            .chain(config.exit_conditions())
        {
            let ClaimCondition::Measurement(measurement) = condition else {
                continue;
            };
            let Some(claim) = quantrule_backtest::strategy::registry::claim(measurement.claim_id)
            else {
                continue;
            };
            let timeframe_secs = u64::from(measurement.timeframe_secs);
            if requests.iter().any(|request: &ClaimRequest| {
                request.claim.claim_id == claim.claim_id && request.timeframe_secs == timeframe_secs
            }) {
                continue;
            }
            requests.push(ClaimRequest {
                claim,
                timeframe_secs,
            });
        }
        requests
    }

    /// The immutable claim metadata referenced by a typed strategy.
    #[must_use]
    pub fn referenced_claims(&self) -> Vec<&'static ClaimMeta> {
        let StrategyEngine::ClaimComposite(config) = &self.engine else {
            return Vec::new();
        };
        let mut claims = Vec::new();
        for condition in config
            .entry_conditions()
            .iter()
            .chain(config.exit_conditions())
        {
            let claim_id = match condition {
                ClaimCondition::Event(event) => Some(event.claim_id),
                ClaimCondition::Measurement(measurement) => Some(measurement.claim_id),
                ClaimCondition::State { .. } => None,
            };
            if let Some(claim_id) = claim_id
                && let Some(claim) = quantrule_backtest::strategy::registry::claim(claim_id)
                && !claims
                    .iter()
                    .any(|existing: &&ClaimMeta| existing.claim_id == claim.claim_id)
            {
                claims.push(claim);
            }
        }
        claims
    }

    /// Rebuilds the event-composite engine with new conditions.
    ///
    /// Test-only: production code never mutates a validated strategy.
    #[cfg(test)]
    pub(crate) fn replace_conditions_for_test(
        &mut self,
        entry: Vec<Condition>,
        exit: Vec<Condition>,
    ) {
        let StrategyEngine::EventComposite(config) = &self.engine else {
            return;
        };
        let mut rebuilt =
            EventCompositeConfig::new(config.window_bars(), config.time_stop_bars(), &entry, &exit)
                .expect("the test conditions are valid");
        if let Some(giveback) = config.giveback_atr() {
            rebuilt = rebuilt
                .with_giveback_atr(giveback, config.giveback_arm_atr())
                .expect("the test giveback is valid");
        }
        self.engine = StrategyEngine::EventComposite(Box::new(rebuilt));
    }

    /// The compression event identity for the bracket engine.
    #[must_use]
    pub fn compression_event(&self) -> Option<(u64, u8, u8, u16)> {
        match &self.engine {
            StrategyEngine::EventComposite(_) | StrategyEngine::ClaimComposite(_) => None,
            StrategyEngine::CompressionBracket(config) => Some((
                config.event_timeframe_secs(),
                config.event_type(),
                config.event_subtype(),
                config.event_source(),
            )),
        }
    }

    /// Applies the configured engine to one closed bar and position.
    #[must_use]
    pub fn decide(&self, input: &EventStrategyInput, position: StrategyPosition) -> Decision {
        match &self.engine {
            StrategyEngine::EventComposite(config) => {
                EventCompositeStrategy::new(**config, self.risk, self.require_contiguous)
                    .decide(input, position)
            }
            StrategyEngine::ClaimComposite(config) => {
                ClaimCompositeStrategy::new(**config, self.risk, self.require_contiguous)
                    .decide(input, position)
            }
            StrategyEngine::CompressionBracket(config) => {
                let Some(execution) = input.timeframe(input.execution_timeframe_secs) else {
                    return Decision::Hold;
                };
                let bracket = CompressionBracketInput {
                    execution_timeframe_secs: input.execution_timeframe_secs,
                    execution_bar_index: input.execution_bar_index,
                    execution_open_time: input.execution_open_time,
                    execution_contiguous: input.execution_contiguous,
                    events: &execution.events,
                };
                CompressionBracketStrategy::new(*config, self.risk, self.require_contiguous)
                    .decide(&bracket, position)
            }
        }
    }

    /// The side a decision intends, when the engine selected one.
    #[must_use]
    pub fn decision_side(decision: Decision) -> Option<Side> {
        match decision {
            Decision::Enter(entry) => Some(entry.side()),
            Decision::Exit(exit) => Some(exit.side),
            Decision::EnterBracket(_) | Decision::Hold => None,
        }
    }
}

/// Loads and validates a strategy file and returns its content identity.
///
/// The identity is a stable FNV-1a fingerprint of the file bytes. It is an
/// identity aid, not a security primitive.
///
/// # Errors
///
/// Returns [`ConfigError`] when the file is missing, unreadable, not JSON, or
/// disagrees with the schema.
pub fn load(path: &Path) -> Result<(StrategyConfig, String), ConfigError> {
    let file = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("strategy.json");
    let text = std::fs::read_to_string(path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => ConfigError::missing_file(file),
        _ => ConfigError::unreadable_file(file),
    })?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|error| ConfigError::invalid_json(file, &error.to_string()))?;
    let config = parse(&value, file)?;
    Ok((config, crate::fingerprint::fnv1a(text.as_bytes())))
}

/// Parses and validates one strategy document.
///
/// # Errors
///
/// Returns [`ConfigError`] naming the file and JSON path when a field is
/// missing, unknown, of the wrong type, or outside its allowed range.
pub fn parse(value: &Value, file: &str) -> Result<StrategyConfig, ConfigError> {
    parse_with_lookup(value, file, &|claim_id| {
        quantrule_backtest::strategy::registry::claim(claim_id)
    })
}

fn parse_model_selection(
    file: &str,
    object: &Map<String, Value>,
) -> Result<Vec<String>, ConfigError> {
    let values = read::array(file, "$.models", read::field(file, ROOT, object, "models")?)?;
    if values.is_empty() {
        return Err(ConfigError::range(
            file,
            "$.models",
            "a non-empty selection of executable domain models",
            "[]",
        ));
    }
    let mut selected = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let path = read::index("$.models", index);
        let text = read::non_empty_string(file, &path, value)?;
        let identity = Identity::parse(text).map_err(|error| {
            ConfigError::range(
                file,
                &path,
                &format!("model:<line>@<YYYY-MM-DD> ({})", error.reason()),
                text,
            )
        })?;
        if identity.kind() != IdentityKind::Model {
            return Err(ConfigError::range(
                file,
                &path,
                "model:<line>@<YYYY-MM-DD>",
                text,
            ));
        }
        if quantrule_model::portfolio::candidate_model(identity.line()).is_none() {
            return Err(ConfigError::range(
                file,
                &path,
                "a candidate domain-model line",
                identity.line(),
            ));
        }
        if !quantrule_model::portfolio::is_executable_model(identity.line()) {
            return Err(ConfigError::range(
                file,
                &path,
                "an executable domain model",
                identity.line(),
            ));
        }
        if selected.iter().any(|existing| existing == text) {
            return Err(ConfigError::range(
                file,
                &path,
                "a unique selected model identity",
                text,
            ));
        }
        selected.push(text.to_owned());
    }
    Ok(selected)
}

fn parse_with_lookup(
    value: &Value,
    file: &str,
    lookup: &dyn Fn(&str) -> Option<&'static ClaimMeta>,
) -> Result<StrategyConfig, ConfigError> {
    let object = read::object(file, ROOT, value)?;
    let schema = read::string(file, "$.schema", read::field(file, ROOT, object, "schema")?)?;
    if schema == SCHEMA_TYPED || schema == SCHEMA_TYPED_MODELS {
        let selection = if schema == SCHEMA_TYPED_MODELS {
            Some(parse_model_selection(file, object)?)
        } else {
            None
        };
        return parse_v2(file, object, lookup, selection.as_deref());
    }
    read::schema(file, object, SCHEMA)?;
    let engine = read::string(file, "$.engine", read::field(file, ROOT, object, "engine")?)?;
    let allowed: &[&str] = match engine {
        "event_composite" => &[
            "schema",
            "id",
            "engine",
            "execution_timeframe",
            "context_timeframes",
            "event_window_bars",
            "time_stop_bars",
            "giveback_atr",
            "giveback_arm_atr",
            "require_contiguous",
            "risk",
            "entry",
            "exit",
        ],
        "compression_bracket" => &[
            "schema",
            "id",
            "engine",
            "execution_timeframe",
            "context_timeframes",
            "time_stop_bars",
            "require_contiguous",
            "risk",
            "event",
            "entry_valid_bars",
        ],
        other => {
            return Err(ConfigError::range(
                file,
                "$.engine",
                "event_composite or compression_bracket",
                other,
            ));
        }
    };
    read::check_fields(file, ROOT, object, allowed)?;

    let id = object
        .get("id")
        .map(|value| read::non_empty_string(file, "$.id", value).map(str::to_owned))
        .transpose()?;
    if let Some(id) = &id {
        let parsed = Identity::parse(id).map_err(|error| {
            ConfigError::range(file, "$.id", &format!("strategy:{}", error.reason()), id)
        })?;
        if parsed.kind() != IdentityKind::Strategy {
            return Err(ConfigError::range(
                file,
                "$.id",
                "strategy:<line>@<YYYY-MM-DD>",
                id,
            ));
        }
    }
    let execution_timeframe = parse_timeframe(
        file,
        "$.execution_timeframe",
        read::field(file, ROOT, object, "execution_timeframe")?,
    )?;
    let context_timeframes =
        parse_context_timeframes(file, "$.context_timeframes", object, execution_timeframe)?;
    let risk = parse_risk(file, "$.risk", read::field(file, ROOT, object, "risk")?)?;
    let require_contiguous = object
        .get("require_contiguous")
        .map(|value| read::boolean(file, "$.require_contiguous", value))
        .transpose()?
        .unwrap_or(true);

    let engine = StrategyEngine::parse(file, ROOT, object, execution_timeframe)?;

    Ok(StrategyConfig::from_parts(
        id,
        execution_timeframe,
        context_timeframes,
        engine,
        risk,
        require_contiguous,
    ))
}

pub(crate) fn parse_timeframe(
    file: &str,
    path: &str,
    value: &Value,
) -> Result<Timeframe, ConfigError> {
    let code = read::string(file, path, value)?;
    let timeframe = Timeframe::from_code(code)
        .ok_or_else(|| ConfigError::range(file, path, "1m, 5m, 15m, or 1h", code))?;
    if timeframe.seconds() > Timeframe::H1.seconds() {
        return Err(ConfigError::range(
            file,
            path,
            "a timeframe at or below the model ceiling 1h",
            code,
        ));
    }
    Ok(timeframe)
}

fn parse_context_timeframes(
    file: &str,
    path: &str,
    object: &Map<String, Value>,
    execution: Timeframe,
) -> Result<Vec<Timeframe>, ConfigError> {
    let Some(value) = object.get("context_timeframes") else {
        return Ok(Vec::new());
    };
    let values = read::array(file, path, value)?;
    let mut timeframes = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let path = read::index(path, index);
        let timeframe = parse_timeframe(file, &path, value)?;
        if timeframe == execution {
            return Err(ConfigError::range(
                file,
                &path,
                "a context timeframe different from the execution timeframe",
                timeframe.code(),
            ));
        }
        if timeframes.contains(&timeframe) {
            return Err(ConfigError::range(
                file,
                &path,
                "a unique context timeframe",
                timeframe.code(),
            ));
        }
        timeframes.push(timeframe);
    }
    timeframes.sort_by_key(|timeframe| timeframe.seconds());
    Ok(timeframes)
}

pub(crate) fn parse_risk(file: &str, path: &str, value: &Value) -> Result<RiskPolicy, ConfigError> {
    let object = read::object(file, path, value)?;
    read::check_fields(file, path, object, &["stop_atr_multiple", "reward_to_risk"])?;
    let stop = read::number(
        file,
        &read::child(path, "stop_atr_multiple"),
        read::field(file, path, object, "stop_atr_multiple")?,
    )?;
    let reward = read::number(
        file,
        &read::child(path, "reward_to_risk"),
        read::field(file, path, object, "reward_to_risk")?,
    )?;
    RiskPolicy::new(stop, reward).map_err(|error| risk_error(file, path, error))
}

fn risk_error(file: &str, path: &str, error: RiskPolicyError) -> ConfigError {
    ConfigError::range(
        file,
        path,
        "a positive finite ATR stop and reward-to-risk",
        &error.to_string(),
    )
}

fn parse_conditions(file: &str, path: &str, value: &Value) -> Result<Vec<Condition>, ConfigError> {
    let values = read::array(file, path, value)?;
    let mut conditions = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        conditions.push(parse_condition(file, &read::index(path, index), value)?);
    }
    Ok(conditions)
}

fn parse_condition(file: &str, path: &str, value: &Value) -> Result<Condition, ConfigError> {
    let object = read::object(file, path, value)?;
    let kind = read::string(
        file,
        &format!("{path}.kind"),
        read::field(file, path, object, "kind")?,
    )?;
    match kind {
        "event" => {
            read::check_fields(
                file,
                path,
                object,
                &[
                    "kind",
                    "timeframe",
                    "event_type",
                    "subtype",
                    "source",
                    "event_code",
                    "direction",
                    "contrarian",
                ],
            )?;
            let timeframe = parse_timeframe(
                file,
                &format!("{path}.timeframe"),
                read::field(file, path, object, "timeframe")?,
            )?;
            let event_type = integer_u8(
                file,
                &format!("{path}.event_type"),
                read::field(file, path, object, "event_type")?,
            )?;
            let subtype = integer_u8(
                file,
                &format!("{path}.subtype"),
                read::field(file, path, object, "subtype")?,
            )?;
            let source = integer_u8(
                file,
                &format!("{path}.source"),
                read::field(file, path, object, "source")?,
            )?;
            let event_code = object
                .get("event_code")
                .map(|value| integer_u16(file, &format!("{path}.event_code"), value))
                .transpose()?;
            let direction = integer_i8(
                file,
                &format!("{path}.direction"),
                read::field(file, path, object, "direction")?,
            )?;
            let contrarian = match object.get("contrarian") {
                Some(value) => read::boolean(file, &format!("{path}.contrarian"), value)?,
                None => false,
            };
            Ok(Condition::Event {
                timeframe_secs: timeframe.seconds(),
                event_type,
                subtype,
                source,
                event_code,
                direction,
                contrarian,
            })
        }
        "state" => {
            read::check_fields(file, path, object, &["kind", "timeframe", "field", "value"])?;
            let timeframe = parse_timeframe(
                file,
                &format!("{path}.timeframe"),
                read::field(file, path, object, "timeframe")?,
            )?;
            let field = read::string(
                file,
                &format!("{path}.field"),
                read::field(file, path, object, "field")?,
            )?;
            let field = StateField::from_code(field).ok_or_else(|| {
                ConfigError::range(
                    file,
                    &format!("{path}.field"),
                    "a registered state field",
                    field,
                )
            })?;
            let value = integer_i8(
                file,
                &format!("{path}.value"),
                read::field(file, path, object, "value")?,
            )?;
            Ok(Condition::State {
                timeframe_secs: timeframe.seconds(),
                field,
                value,
            })
        }
        other => Err(ConfigError::range(
            file,
            &format!("{path}.kind"),
            "event or state",
            other,
        )),
    }
}

fn optional_u64(
    file: &str,
    path: &str,
    object: &Map<String, Value>,
    name: &str,
    default: u64,
) -> Result<u64, ConfigError> {
    match object.get(name) {
        Some(value) => read::u64(file, &read::child(path, name), value),
        None => Ok(default),
    }
}

fn integer_u8(file: &str, path: &str, value: &Value) -> Result<u8, ConfigError> {
    let number = integer(file, path, value)?;
    u8::try_from(number)
        .map_err(|_| ConfigError::range(file, path, "an integer in 0..=255", &number.to_string()))
}

fn integer_u16(file: &str, path: &str, value: &Value) -> Result<u16, ConfigError> {
    let number = integer(file, path, value)?;
    u16::try_from(number)
        .map_err(|_| ConfigError::range(file, path, "an integer in 0..=65535", &number.to_string()))
}

fn integer_u32(file: &str, path: &str, value: &Value) -> Result<u32, ConfigError> {
    let number = integer(file, path, value)?;
    u32::try_from(number).map_err(|_| {
        ConfigError::range(
            file,
            path,
            "an integer in 0..=4294967295",
            &number.to_string(),
        )
    })
}

fn integer_i8(file: &str, path: &str, value: &Value) -> Result<i8, ConfigError> {
    let number = integer(file, path, value)?;
    i8::try_from(number).map_err(|_| {
        ConfigError::range(file, path, "an integer in -128..=127", &number.to_string())
    })
}

fn integer(file: &str, path: &str, value: &Value) -> Result<i64, ConfigError> {
    value
        .as_i64()
        .ok_or_else(|| ConfigError::wrong_type(file, path, "an integer", &read::observed(value)))
}

#[cfg(test)]
mod tests;
