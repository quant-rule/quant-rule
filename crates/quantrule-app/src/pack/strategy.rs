//! The strategy pack payload and its content-addressed identity.
//!
//! A strategy pack is the human-owned alpha definition. The envelope and the
//! payload are immutable; the only mutable field is lifecycle state, which is
//! outside the canonical bytes. Validation reuses the run strategy parser's
//! engine construction, so the registered event identities, diagnostic roles,
//! state ranges, and risk bounds have one definition.
//!
//! Signal mode excludes the fold-only giveback fields. The closed schema
//! rejects every field it does not define, which is the rule-purity control:
//! a statistical, fitted, or machine-learning parameter has no field to travel
//! in.

use quantrule_api::Digest;
use serde_json::{Map, Value};

use crate::config::read;
use crate::config::{ConfigError, STRATEGY_SCHEMA, StrategyConfig};

use super::core::PackCore;
use super::envelope::{PackEnvelope, PackKind, PackMetadata};
use super::error::PackError;
use super::lifecycle::{PackState, PackStateError};

/// The reusable or fold-only execution mode of a strategy pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StrategyMode {
    /// A reusable signal artifact is computed from the pack; giveback is
    /// excluded because candles are not a signal-service input.
    Signal,
    /// The strategy runs inside the backtest fold with the actual position.
    Fold,
}

impl StrategyMode {
    /// The stable wire code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Signal => "signal",
            Self::Fold => "fold",
        }
    }

    /// Parses the stable wire code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "signal" => Some(Self::Signal),
            "fold" => Some(Self::Fold),
            _ => None,
        }
    }
}

/// The validated payload of a strategy pack.
#[derive(Debug, Clone)]
pub struct StrategyPackPayload {
    mode: StrategyMode,
    universe: Vec<String>,
    strategy: StrategyConfig,
}

impl StrategyPackPayload {
    fn parse_with_lookup(
        value: &Value,
        file: &str,
        path: &str,
        lookup: &dyn Fn(&str) -> Option<&'static quantrule_backtest::strategy::ClaimMeta>,
    ) -> Result<Self, PackError> {
        let object = read::object(file, path, value)?;
        let mode_code = read::string(
            file,
            &read::child(path, "mode"),
            read::field(file, path, object, "mode")?,
        )?;
        let mode = StrategyMode::from_code(mode_code).ok_or_else(|| {
            ConfigError::range(
                file,
                &read::child(path, "mode"),
                "signal or fold",
                mode_code,
            )
        })?;
        let engine_name = read::string(
            file,
            &read::child(path, "engine"),
            read::field(file, path, object, "engine")?,
        )?;
        let universe = parse_universe(file, &read::child(path, "universe"), object)?;
        validate_mode_fields(file, path, object, mode, engine_name)?;

        let mut strategy_object = object.clone();
        let _ = strategy_object.remove("mode");
        let _ = strategy_object.remove("universe");
        match mode {
            StrategyMode::Signal => {
                let _ = strategy_object.remove("giveback_atr");
                let _ = strategy_object.remove("giveback_arm_atr");
            }
            StrategyMode::Fold => normalize_fold_giveback(object, &mut strategy_object),
        }
        if !strategy_object.contains_key("schema") {
            strategy_object.insert(
                "schema".to_owned(),
                Value::String(STRATEGY_SCHEMA.to_owned()),
            );
        }
        let strategy = crate::config::parse_strategy_with_lookup(
            &Value::Object(strategy_object),
            file,
            lookup,
        )
        .map_err(|error| error.prefix_path(path))?;
        Ok(Self {
            mode,
            universe,
            strategy,
        })
    }

    /// The execution mode.
    #[must_use]
    pub const fn mode(&self) -> StrategyMode {
        self.mode
    }

    /// The optional universe constraint, empty when unconstrained.
    #[must_use]
    pub fn universe(&self) -> &[String] {
        &self.universe
    }

    /// The validated pipeline strategy.
    ///
    /// `id` is the optional strategy identity carried by the payload; the
    /// envelope `name` remains a human label.
    #[must_use]
    pub fn strategy(&self) -> &StrategyConfig {
        &self.strategy
    }
}

/// A strategy pack with its canonical identity and lifecycle state.
#[derive(Debug, Clone)]
pub struct StrategyPack {
    core: PackCore,
    payload: StrategyPackPayload,
}

impl StrategyPack {
    /// Parses and validates a strategy pack document.
    ///
    /// The content hash is taken over the canonical bytes of the whole
    /// envelope, including the name, version, owner, and payload. The pack
    /// starts in [`PackState::Draft`].
    ///
    /// # Errors
    ///
    /// Returns [`PackError`] when the envelope is invalid, the kind is not
    /// `strategy`, or the payload disagrees with the strategy schema.
    pub fn parse(value: &Value, file: &str) -> Result<Self, PackError> {
        let (envelope, payload) = Self::parse_parts(value, file)?;
        Ok(Self {
            core: PackCore::new(value, envelope.metadata()),
            payload,
        })
    }

    fn parse_parts(
        value: &Value,
        file: &str,
    ) -> Result<(PackEnvelope, StrategyPackPayload), PackError> {
        Self::parse_parts_with_lookup(value, file, &|claim_id| {
            quantrule_backtest::strategy::registry::claim(claim_id)
        })
    }

    fn parse_parts_with_lookup(
        value: &Value,
        file: &str,
        lookup: &dyn Fn(&str) -> Option<&'static quantrule_backtest::strategy::ClaimMeta>,
    ) -> Result<(PackEnvelope, StrategyPackPayload), PackError> {
        let envelope = PackEnvelope::parse(value, file)?;
        if envelope.metadata().kind() != PackKind::Strategy {
            return Err(PackError::WrongKind {
                expected: PackKind::Strategy,
                found: envelope.metadata().kind(),
            });
        }
        let payload =
            StrategyPackPayload::parse_with_lookup(envelope.payload(), file, "$.payload", lookup)?;
        Ok((envelope, payload))
    }

    #[cfg(test)]
    pub(crate) fn parse_with_lookup(
        value: &Value,
        file: &str,
        lookup: &dyn Fn(&str) -> Option<&'static quantrule_backtest::strategy::ClaimMeta>,
    ) -> Result<Self, PackError> {
        let (envelope, payload) = Self::parse_parts_with_lookup(value, file, lookup)?;
        Ok(Self {
            core: PackCore::new(value, envelope.metadata()),
            payload,
        })
    }

    /// Parses a JSON text document.
    ///
    /// # Errors
    ///
    /// Returns [`PackError`] when the text is not JSON or the document is not a
    /// valid strategy pack.
    pub fn parse_json(text: &str, file: &str) -> Result<Self, PackError> {
        let value: Value = serde_json::from_str(text)
            .map_err(|error| ConfigError::invalid_json(file, &error.to_string()))?;
        Self::parse(&value, file)
    }

    /// Reloads a pack from stored canonical bytes.
    ///
    /// The bytes are hashed as stored; they are never re-serialised. Bytes that
    /// parse but differ from the canonical form are refused, so a stored pack
    /// cannot acquire a second identity through whitespace or key order.
    ///
    /// # Errors
    ///
    /// Returns [`PackError`] when the bytes are not UTF-8, are not JSON, are not
    /// a valid strategy pack, or are not canonical.
    pub fn from_stored_bytes(bytes: &[u8], file: &str) -> Result<Self, PackError> {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| ConfigError::invalid_json(file, "the stored pack is not UTF-8"))?;
        let mut pack = Self::parse_json(text, file)?;
        // The stored bytes are the identity, not a fresh serialisation of them.
        pack.core.reidentify(bytes, file)?;
        Ok(pack)
    }

    /// The immutable envelope metadata.
    #[must_use]
    pub fn metadata(&self) -> &PackMetadata {
        self.core.metadata()
    }

    /// The validated payload.
    #[must_use]
    pub fn payload(&self) -> &StrategyPackPayload {
        &self.payload
    }

    /// The content hash of the canonical bytes.
    #[must_use]
    pub fn id(&self) -> &Digest {
        self.core.id()
    }

    /// The canonical bytes the identity covers.
    #[must_use]
    pub fn canonical_bytes(&self) -> &[u8] {
        self.core.canonical_bytes()
    }

    /// The canonical JSON text, including its trailing newline.
    #[must_use]
    pub fn canonical_text(&self) -> &str {
        self.core.canonical_text()
    }

    /// The lifecycle state.
    #[must_use]
    pub const fn state(&self) -> PackState {
        self.core.state()
    }

    /// Marks the pack validated after the schema check.
    ///
    /// # Errors
    ///
    /// Returns [`PackStateError`] unless the pack is a draft.
    pub fn validate(&mut self) -> Result<(), PackStateError> {
        self.core.validate()
    }

    /// Rejects a validated pack and returns it to draft for editing.
    ///
    /// # Errors
    ///
    /// Returns [`PackStateError`] unless the pack is validated.
    pub fn reject(&mut self) -> Result<(), PackStateError> {
        self.core.reject()
    }

    /// Freezes a validated pack.
    ///
    /// The caller owns the human freeze decision and its Quant Validator
    /// record; this method enforces the lifecycle precondition only.
    ///
    /// # Errors
    ///
    /// Returns [`PackStateError`] unless the pack is validated.
    pub fn freeze(&mut self) -> Result<(), PackStateError> {
        self.core.freeze()
    }

    /// Retires a frozen pack from new runs.
    ///
    /// # Errors
    ///
    /// Returns [`PackStateError`] unless the pack is frozen.
    pub fn retire(&mut self) -> Result<(), PackStateError> {
        self.core.retire()
    }
}

fn parse_universe(
    file: &str,
    path: &str,
    object: &Map<String, Value>,
) -> Result<Vec<String>, ConfigError> {
    let Some(value) = object.get("universe") else {
        return Ok(Vec::new());
    };
    let values = read::array(file, path, value)?;
    let mut universe = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let item_path = read::index(path, index);
        let instrument = read::non_empty_string(file, &item_path, value)?;
        if universe
            .iter()
            .any(|existing: &String| existing == instrument)
        {
            return Err(ConfigError::range(
                file,
                &item_path,
                "a unique instrument",
                instrument,
            ));
        }
        universe.push(instrument.to_owned());
    }
    Ok(universe)
}

fn validate_mode_fields(
    file: &str,
    path: &str,
    object: &Map<String, Value>,
    mode: StrategyMode,
    engine_name: &str,
) -> Result<(), ConfigError> {
    match mode {
        StrategyMode::Signal => {
            if let Some(value) = object.get("giveback_atr")
                && !value.is_null()
            {
                return Err(ConfigError::unsupported(
                    file,
                    &read::child(path, "giveback_atr"),
                    "null in signal mode",
                    &read::observed(value),
                ));
            }
            if let Some(value) = object.get("giveback_arm_atr") {
                let arm = read::number(file, &read::child(path, "giveback_arm_atr"), value)?;
                if arm != 0.0 {
                    return Err(ConfigError::unsupported(
                        file,
                        &read::child(path, "giveback_arm_atr"),
                        "0.0 in signal mode",
                        &read::observed(value),
                    ));
                }
            }
        }
        StrategyMode::Fold if engine_name == "event_composite" => {
            let threshold = object.get("giveback_atr");
            if let Some(value) = object.get("giveback_arm_atr") {
                let arm = read::number(file, &read::child(path, "giveback_arm_atr"), value)?;
                if arm < 0.0 {
                    return Err(ConfigError::range(
                        file,
                        &read::child(path, "giveback_arm_atr"),
                        "a non-negative arm",
                        &read::observed(value),
                    ));
                }
                let disabled = threshold.is_none_or(Value::is_null);
                if arm > 0.0 && disabled {
                    return Err(ConfigError::inconsistent(
                        file,
                        &read::child(path, "giveback_arm_atr"),
                        "a non-null giveback_atr threshold",
                        &read::observed(value),
                    ));
                }
            }
        }
        StrategyMode::Fold => {}
    }
    Ok(())
}

fn normalize_fold_giveback(object: &Map<String, Value>, engine_object: &mut Map<String, Value>) {
    if object.get("giveback_atr").is_none_or(Value::is_null) {
        // A null or absent threshold disables the exit. Removing the arm keeps
        // the engine parser from accepting a value it would silently ignore.
        let _ = engine_object.remove("giveback_atr");
        let _ = engine_object.remove("giveback_arm_atr");
    }
}

#[cfg(test)]
mod tests;
