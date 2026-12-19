//! The `quantrule.model-spec/v2` JSON parser.
//!
//! The application service resolves event identifiers, reading overrides, the
//! panel sources, and the session calendar; the model receives a validated [`ModelSpecV2`] and
//! performs no I/O. The parser shares the embedded registry with the v1 parser
//! so both schemas resolve an event ID to the same numeric code and role.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use quantrule_model::input::{EventSettings, MarketStateConfig};
use quantrule_model::readings::{PivotScale, ReadingsConfig};
use quantrule_model::sessions::{SessionConfig, SessionZone};
use quantrule_model::spec::v2::{
    ModelSpecV2, PredictionKind, SPEC_V2_SCHEMA, SpecEventCode, SpecPrediction,
};
use quantrule_model::spec::{ModelSpec, SPEC_SCHEMA, SpecCondition};
use serde_json::{Map, Value};

use super::{
    Registry, SpecParseError, allow_only, as_array, as_object, as_str, as_u64, field,
    parse_condition,
};

/// A parsed v2 document and the panel source paths the shell must load.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedModelSpecV2 {
    /// The resolved model spec.
    pub spec: ModelSpecV2,
    /// Panel instrument -> source path as written, excluding the evaluated
    /// instrument. The shell resolves each path against the spec file.
    pub panel_sources: BTreeMap<String, String>,
    /// Optional per-instrument canonical metadata declared under
    /// `panel.metadata`; omitted fields inherit the run configuration and are
    /// recorded as inherited in provenance.
    pub panel_metadata: BTreeMap<String, PanelSourceMetadata>,
}

/// Optional canonical metadata declared for one panel instrument.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PanelSourceMetadata {
    /// Price quotation/denomination override.
    pub price_denomination: Option<String>,
    /// Volume denomination override.
    pub volume_denomination: Option<String>,
    /// Timestamp convention override (`open` or `close`).
    pub timestamp_convention: Option<String>,
    /// Adjustment policy override.
    pub adjustment_policy: Option<String>,
    /// Frozen universe membership version override.
    pub universe_version: Option<String>,
    /// Session calendar/timezone description override.
    pub session_calendar: Option<String>,
}

/// Parses and validates a `quantrule.model-spec/v2` document.
///
/// # Errors
///
/// Returns a [`SpecParseError`] when the JSON is malformed, a field is missing
/// or mistyped, a reading override is invalid, an event identifier is unknown,
/// the prediction is inconsistent, or the resolved spec fails validation.
pub fn parse_model_spec_v2(text: &str) -> Result<ParsedModelSpecV2, SpecParseError> {
    let value: Value = serde_json::from_str(text)
        .map_err(|error| SpecParseError::new(format!("invalid JSON: {error}")))?;
    let registry = Registry::load()?;
    let object = as_object(&value, "the spec")?;
    allow_only(
        object,
        &[
            "schema",
            "id",
            "family",
            "instrument",
            "timeframes",
            "evaluation_timeframe",
            "readings",
            "active_events",
            "prediction",
            "conditions",
            "panel",
            "session",
        ],
        "the spec",
    )?;
    let schema = as_str(field(object, "schema", "the spec")?, "schema")?;
    if schema != SPEC_V2_SCHEMA {
        return Err(SpecParseError::new(format!(
            "the schema {schema} is not {SPEC_V2_SCHEMA}"
        )));
    }
    let id = non_empty(object, "id", "the spec")?;
    let family = non_empty(object, "family", "the spec")?;
    let instrument = non_empty(object, "instrument", "the spec")?;
    let timeframes = parse_timeframes(object)?;
    let evaluation_timeframe_secs = match object.get("evaluation_timeframe") {
        Some(value) => as_u64(value, "evaluation_timeframe")?,
        None => timeframes[0],
    };
    let mut readings = parse_readings(object.get("readings"))?;
    let active_events = parse_active_events(object, &registry)?;
    enable_active_compression(&mut readings, &active_events);
    let prediction = parse_prediction(object, &registry)?;
    let conditions = match object.get("conditions") {
        Some(value) => as_array(value, "conditions")?
            .iter()
            .map(|value| parse_condition(value, &registry))
            .collect::<Result<Vec<SpecCondition>, _>>()?,
        None => Vec::new(),
    };
    if !conditions.is_empty() {
        let base = ModelSpec {
            schema: SPEC_SCHEMA.to_owned(),
            id: id.clone(),
            ladder: timeframes.clone(),
            evaluation_timeframe_secs,
            conditions: conditions.clone(),
        };
        base.validate()
            .map_err(|error| SpecParseError::new(format!("a v2 condition is invalid: {error}")))?;
    }
    let (panel_instruments, panel_sources, panel_metadata, panel_max_staleness_secs) =
        parse_panel(object, &instrument)?;
    let session = parse_session(object.get("session"))?;
    let spec = ModelSpecV2 {
        schema: schema.to_string(),
        id,
        family,
        instrument,
        timeframes,
        evaluation_timeframe_secs,
        readings,
        active_events,
        prediction,
        conditions,
        session,
        panel_instruments,
        panel_max_staleness_secs,
    };
    spec.validate()
        .map_err(|error| SpecParseError::new(format!("the spec is invalid: {error}")))?;
    Ok(ParsedModelSpecV2 {
        spec,
        panel_sources,
        panel_metadata,
    })
}

fn non_empty(
    object: &Map<String, Value>,
    name: &str,
    context: &str,
) -> Result<String, SpecParseError> {
    let value = as_str(field(object, name, context)?, name)?;
    if value.trim().is_empty() {
        return Err(SpecParseError::new(format!(
            "{context} has an empty {name}"
        )));
    }
    Ok(value.to_string())
}

fn parse_timeframes(object: &Map<String, Value>) -> Result<Vec<u64>, SpecParseError> {
    let values = as_array(field(object, "timeframes", "the spec")?, "timeframes")?;
    if values.len() != 1 {
        return Err(SpecParseError::new(
            "the v2 spec must declare exactly one timeframe",
        ));
    }
    let timeframe = as_u64(&values[0], "a timeframe")?;
    if timeframe == 0 {
        return Err(SpecParseError::new("the timeframe is zero"));
    }
    Ok(vec![timeframe])
}

fn enable_active_compression(config: &mut MarketStateConfig, active: &[SpecEventCode]) {
    // Compression is disabled by default because it was a legacy v4 family.
    // A v2 spec that explicitly lists a compression event has activated it, so
    // the run must enable the detector rather than silently publish no event.
    let mut events = EventSettings::DEFAULT;
    events.signal.compression_breakout = active
        .iter()
        .any(|event| event.code == quantrule_model::events::codes::SIGNAL_COMPRESSION_BREAKOUT);
    events.signal.compression_range = active
        .iter()
        .any(|event| event.code == quantrule_model::events::codes::SIGNAL_COMPRESSION_RANGE);
    events.signal.compression_range_onset = active
        .iter()
        .any(|event| event.code == quantrule_model::events::codes::SIGNAL_COMPRESSION_RANGE_ONSET);
    config.set_events_default(events);
}

fn parse_readings(value: Option<&Value>) -> Result<MarketStateConfig, SpecParseError> {
    let mut readings = ReadingsConfig::DEFAULT;
    let mut macd_active = true;
    let mut scale = PivotScale::Major;
    if let Some(value) = value {
        let object = as_object(value, "readings")?;
        allow_only(
            object,
            &[
                "structure_scale",
                "ema",
                "rsi",
                "atr",
                "rvol",
                "macd",
                "adx",
            ],
            "readings",
        )?;
        if let Some(value) = object.get("structure_scale") {
            scale = match as_str(value, "structure_scale")? {
                "major" => PivotScale::Major,
                "minor" => PivotScale::Minor,
                other => {
                    return Err(SpecParseError::new(format!(
                        "structure_scale {other} is not major or minor"
                    )));
                }
            };
        }
        if let Some(value) = object.get("ema") {
            let ema = as_object(value, "readings.ema")?;
            allow_only(ema, &["fast", "mid", "slow", "active"], "readings.ema")?;
            readings.ema_fast = optional_usize(ema, "fast", readings.ema_fast)?;
            readings.ema_mid = optional_usize(ema, "mid", readings.ema_mid)?;
            readings.ema_slow = optional_usize(ema, "slow", readings.ema_slow)?;
            readings.ema_active = optional_bool(ema, "active", readings.ema_active)?;
        }
        if let Some(value) = object.get("rsi") {
            let rsi = as_object(value, "readings.rsi")?;
            allow_only(rsi, &["period", "active"], "readings.rsi")?;
            readings.rsi = optional_usize(rsi, "period", readings.rsi)?;
            readings.rsi_active = optional_bool(rsi, "active", readings.rsi_active)?;
        }
        if let Some(value) = object.get("atr") {
            let atr = as_object(value, "readings.atr")?;
            allow_only(atr, &["period", "active"], "readings.atr")?;
            readings.atr = optional_usize(atr, "period", readings.atr)?;
            readings.atr_active = optional_bool(atr, "active", readings.atr_active)?;
        }
        if let Some(value) = object.get("rvol") {
            let rvol = as_object(value, "readings.rvol")?;
            allow_only(rvol, &["period", "active"], "readings.rvol")?;
            readings.rvol = optional_usize(rvol, "period", readings.rvol)?;
            readings.rvol_active = optional_bool(rvol, "active", readings.rvol_active)?;
        }
        if let Some(value) = object.get("macd") {
            let macd = as_object(value, "readings.macd")?;
            allow_only(macd, &["fast", "slow", "signal", "active"], "readings.macd")?;
            readings.macd_fast = optional_usize(macd, "fast", readings.macd_fast)?;
            readings.macd_slow = optional_usize(macd, "slow", readings.macd_slow)?;
            readings.macd_signal = optional_usize(macd, "signal", readings.macd_signal)?;
            macd_active = optional_bool(macd, "active", macd_active)?;
        }
        if let Some(value) = object.get("adx") {
            let adx = as_object(value, "readings.adx")?;
            allow_only(
                adx,
                &["period", "threshold", "slope_bars", "active"],
                "readings.adx",
            )?;
            readings.adx = optional_usize(adx, "period", readings.adx)?;
            readings.adx_threshold = optional_f64(adx, "threshold", readings.adx_threshold)?;
            readings.adx_slope_bars = optional_usize(adx, "slope_bars", readings.adx_slope_bars)?;
            readings.adx_active = optional_bool(adx, "active", readings.adx_active)?;
        }
    }
    let mut config = MarketStateConfig::new(scale);
    config.set_max_timeframe_secs(3_600);
    config.set_readings_default(readings);
    config.set_macd_default(macd_active);
    Ok(config)
}

fn parse_active_events(
    object: &Map<String, Value>,
    registry: &Registry,
) -> Result<Vec<SpecEventCode>, SpecParseError> {
    let values = as_array(field(object, "active_events", "the spec")?, "active_events")?;
    let mut events = Vec::with_capacity(values.len());
    let mut seen = BTreeSet::new();
    for value in values {
        let id = as_str(value, "an active event")?;
        if !seen.insert(id.to_string()) {
            return Err(SpecParseError::new(format!(
                "the active event {id} is duplicated"
            )));
        }
        events.push(resolve_event(id, registry)?);
    }
    Ok(events)
}

fn parse_prediction(
    object: &Map<String, Value>,
    registry: &Registry,
) -> Result<SpecPrediction, SpecParseError> {
    let prediction = as_object(field(object, "prediction", "the spec")?, "prediction")?;
    allow_only(
        prediction,
        &["kind", "long", "short", "events", "min_votes"],
        "prediction",
    )?;
    let kind = match prediction.get("kind") {
        Some(value) => match as_str(value, "prediction.kind")? {
            "vote" => PredictionKind::Vote,
            "direction" => PredictionKind::Direction,
            other => {
                return Err(SpecParseError::new(format!(
                    "prediction.kind {other} is not vote or direction"
                )));
            }
        },
        None => PredictionKind::Vote,
    };
    let has_sides = prediction.get("long").is_some() || prediction.get("short").is_some();
    let has_events = prediction.get("events").is_some();
    if kind == PredictionKind::Vote && has_events {
        return Err(SpecParseError::new(
            "a vote prediction must not carry an events list",
        ));
    }
    if kind == PredictionKind::Direction && has_sides {
        return Err(SpecParseError::new(
            "a direction prediction must not carry long or short lists",
        ));
    }
    let long = if kind == PredictionKind::Vote {
        parse_event_list(prediction.get("long"), "prediction.long", registry)?
    } else {
        Vec::new()
    };
    let short = if kind == PredictionKind::Vote {
        parse_event_list(prediction.get("short"), "prediction.short", registry)?
    } else {
        Vec::new()
    };
    let events = if kind == PredictionKind::Direction {
        parse_event_list(prediction.get("events"), "prediction.events", registry)?
    } else {
        Vec::new()
    };
    let min_votes = match prediction.get("min_votes") {
        Some(value) => {
            let value = as_u64(value, "prediction.min_votes")?;
            usize::try_from(value)
                .map_err(|_| SpecParseError::new("prediction.min_votes is too large"))?
        }
        None => 1,
    };
    Ok(SpecPrediction {
        kind,
        long,
        short,
        events,
        min_votes,
    })
}

fn parse_event_list(
    value: Option<&Value>,
    context: &str,
    registry: &Registry,
) -> Result<Vec<SpecEventCode>, SpecParseError> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    as_array(value, context)?
        .iter()
        .map(|value| {
            let id = as_str(value, "a prediction event")?;
            resolve_event(id, registry)
        })
        .collect()
}

fn resolve_event(id: &str, registry: &Registry) -> Result<SpecEventCode, SpecParseError> {
    let code = registry
        .events
        .get(id)
        .ok_or_else(|| SpecParseError::new(format!("the event id {id} is not in the registry")))?;
    Ok(SpecEventCode {
        id: id.to_string(),
        code: code.code,
        role: code.role,
        event_type: code.event_type,
        subtype: code.subtype,
        source: code.source,
    })
}

type ParsedPanel = (
    Vec<String>,
    BTreeMap<String, String>,
    BTreeMap<String, PanelSourceMetadata>,
    u64,
);

fn parse_panel(
    object: &Map<String, Value>,
    instrument: &str,
) -> Result<ParsedPanel, SpecParseError> {
    let Some(value) = object.get("panel") else {
        return Ok((Vec::new(), BTreeMap::new(), BTreeMap::new(), 0));
    };
    let panel = as_object(value, "panel")?;
    allow_only(
        panel,
        &["leader", "sources", "metadata", "max_staleness_secs"],
        "panel",
    )?;
    let max_staleness_secs = match panel.get("max_staleness_secs") {
        Some(value) => as_u64(value, "panel.max_staleness_secs")?,
        None => 0,
    };
    let leader = non_empty(panel, "leader", "panel")?;
    let sources = as_object(field(panel, "sources", "panel")?, "panel.sources")?;
    if sources.is_empty() {
        return Err(SpecParseError::new("panel.sources is empty"));
    }
    let mut paths = BTreeMap::new();
    for (name, value) in sources {
        if name.trim().is_empty() {
            return Err(SpecParseError::new("panel.sources has an empty name"));
        }
        if name == instrument {
            return Err(SpecParseError::new(format!(
                "panel.sources must not repeat the evaluated instrument {instrument}; it comes from the run config"
            )));
        }
        let path = as_str(value, "a panel source path")?;
        if path.trim().is_empty() {
            return Err(SpecParseError::new("a panel source path is empty"));
        }
        if Path::new(path).is_absolute()
            || !Path::new(path)
                .components()
                .all(|component| matches!(component, Component::Normal(_)))
        {
            return Err(SpecParseError::new(
                "a panel source path must stay inside the spec directory",
            ));
        }
        paths.insert(name.clone(), path.to_string());
    }
    if leader != instrument && !paths.contains_key(&leader) {
        return Err(SpecParseError::new(format!(
            "panel.leader {leader} is neither the evaluated instrument nor a panel source"
        )));
    }
    let mut names = Vec::with_capacity(paths.len() + 1);
    names.push(leader.clone());
    if instrument != leader {
        names.push(instrument.to_string());
    }
    for name in paths.keys() {
        if name != &leader {
            names.push(name.clone());
        }
    }
    let mut metadata = BTreeMap::new();
    if let Some(value) = panel.get("metadata") {
        let entries = as_object(value, "panel.metadata")?;
        for (name, value) in entries {
            if !paths.contains_key(name) && name != instrument {
                return Err(SpecParseError::new(format!(
                    "panel.metadata names unknown panel instrument {name}"
                )));
            }
            let entry = as_object(value, "panel.metadata entry")?;
            allow_only(
                entry,
                &[
                    "price_denomination",
                    "volume_denomination",
                    "timestamp_convention",
                    "adjustment_policy",
                    "universe_version",
                    "session_calendar",
                ],
                "panel.metadata entry",
            )?;
            let text = |key: &str| -> Result<Option<String>, SpecParseError> {
                entry
                    .get(key)
                    .map(|value| {
                        let value = as_str(value, key)?;
                        if value.trim().is_empty() {
                            return Err(SpecParseError::new(format!(
                                "panel.metadata {name}.{key} is empty"
                            )));
                        }
                        Ok(value.to_string())
                    })
                    .transpose()
            };
            let metadata_entry = PanelSourceMetadata {
                price_denomination: text("price_denomination")?,
                volume_denomination: text("volume_denomination")?,
                timestamp_convention: text("timestamp_convention")?,
                adjustment_policy: text("adjustment_policy")?,
                universe_version: text("universe_version")?,
                session_calendar: text("session_calendar")?,
            };
            if let Some(convention) = &metadata_entry.timestamp_convention
                && !matches!(convention.as_str(), "open" | "close")
            {
                return Err(SpecParseError::new(
                    "panel.metadata timestamp_convention must be open or close",
                ));
            }
            metadata.insert(name.clone(), metadata_entry);
        }
    }
    Ok((names, paths, metadata, max_staleness_secs))
}

fn parse_session(value: Option<&Value>) -> Result<Option<SessionConfig>, SpecParseError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let object = as_object(value, "session")?;
    allow_only(
        object,
        &[
            "zone",
            "start_hour",
            "end_hour",
            "opening_range_bars",
            "sweep_atr",
        ],
        "session",
    )?;
    let mut config = SessionConfig::london();
    if let Some(value) = object.get("zone") {
        config.zone = match as_str(value, "session.zone")? {
            "utc" => SessionZone::Utc,
            "london" => SessionZone::London,
            "new_york" => SessionZone::NewYork,
            other => {
                return Err(SpecParseError::new(format!(
                    "session.zone {other} is not utc, london, or new_york"
                )));
            }
        };
    }
    if let Some(value) = object.get("start_hour") {
        config.start_hour = u32::try_from(as_u64(value, "session.start_hour")?)
            .map_err(|_| SpecParseError::new("session.start_hour is too large"))?;
    }
    if let Some(value) = object.get("end_hour") {
        config.end_hour = u32::try_from(as_u64(value, "session.end_hour")?)
            .map_err(|_| SpecParseError::new("session.end_hour is too large"))?;
    }
    if let Some(value) = object.get("opening_range_bars") {
        config.opening_range_bars =
            usize::try_from(as_u64(value, "session.opening_range_bars")?)
                .map_err(|_| SpecParseError::new("session.opening_range_bars is too large"))?;
    }
    config.sweep_atr = optional_f64(object, "sweep_atr", config.sweep_atr)?;
    if !config.sweep_atr.is_finite() || config.sweep_atr < 0.0 {
        return Err(SpecParseError::new(
            "session.sweep_atr must be finite and non-negative",
        ));
    }
    Ok(Some(config))
}

fn optional_usize(
    object: &Map<String, Value>,
    name: &str,
    default: usize,
) -> Result<usize, SpecParseError> {
    match object.get(name) {
        Some(value) => usize::try_from(as_u64(value, name)?)
            .map_err(|_| SpecParseError::new(format!("{name} is too large"))),
        None => Ok(default),
    }
}

fn optional_bool(
    object: &Map<String, Value>,
    name: &str,
    default: bool,
) -> Result<bool, SpecParseError> {
    match object.get(name) {
        Some(value) => value
            .as_bool()
            .ok_or_else(|| SpecParseError::new(format!("{name} must be a boolean"))),
        None => Ok(default),
    }
}

fn optional_f64(
    object: &Map<String, Value>,
    name: &str,
    default: f64,
) -> Result<f64, SpecParseError> {
    match object.get(name) {
        Some(value) => value
            .as_f64()
            .ok_or_else(|| SpecParseError::new(format!("{name} must be a number"))),
        None => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_model_spec_v2;

    const FIXTURE: &str = r#"
    {
      "schema": "quantrule.model-spec/v2",
      "id": "model:price-core@2026-12-12",
      "family": "M2",
      "instrument": "XAU",
      "timeframes": [3600],
      "readings": {
        "ema": {"fast": 10, "mid": 30, "slow": 90},
        "rsi": {"period": 10}
      },
      "active_events": [
        "signal.rsi_threshold",
        "signal.session_open",
        "signal.relative_strength_cross"
      ],
      "prediction": {
        "kind": "vote",
        "long": ["signal.rsi_threshold"],
        "short": [],
        "min_votes": 1
      },
      "conditions": [
        {
          "id": "session_open",
          "when": {
            "event": {"id": "signal.session_open", "timeframe": 3600}
          }
        }
      ],
      "panel": {
        "leader": "BTC",
        "sources": {
          "BTC": "btc.csv",
          "SP500": "sp500.csv",
          "EURUSD": "eurusd.csv"
        },
        "metadata": {
          "BTC": {
            "price_denomination": "USDT",
            "volume_denomination": "BTC",
            "timestamp_convention": "open",
            "adjustment_policy": "raw",
            "universe_version": "panel-2026-12-17",
            "session_calendar": "utc-24x7"
          }
        }
      },
      "session": {
        "zone": "london",
        "start_hour": 8,
        "end_hour": 16,
        "opening_range_bars": 2
      }
    }
    "#;

    #[test]
    fn a_v2_fixture_parses_and_resolves() {
        let parsed = parse_model_spec_v2(FIXTURE).expect("the fixture parses");
        assert_eq!(parsed.spec.id, "model:price-core@2026-12-12");
        assert_eq!(parsed.spec.family, "M2");
        assert_eq!(parsed.spec.instrument, "XAU");
        assert_eq!(parsed.spec.timeframes, [3600]);
        assert_eq!(parsed.spec.readings.readings_for(3600).ema_fast, 10);
        assert_eq!(parsed.spec.active_events.len(), 3);
        assert_eq!(parsed.spec.prediction.long.len(), 1);
        assert_eq!(parsed.spec.conditions.len(), 1);
        assert_eq!(
            parsed.spec.panel_instruments,
            ["BTC", "XAU", "EURUSD", "SP500"]
        );
        assert_eq!(parsed.panel_sources.len(), 3);
        assert!(!parsed.panel_sources.contains_key("XAU"));
        let btc = parsed.panel_metadata.get("BTC").expect("BTC metadata");
        assert_eq!(btc.price_denomination.as_deref(), Some("USDT"));
        assert_eq!(btc.timestamp_convention.as_deref(), Some("open"));
        assert!(parsed.spec.session.is_some());
    }

    #[test]
    fn an_active_compression_event_enables_the_detector() {
        let document = FIXTURE.replace(
            "\"signal.relative_strength_cross\"",
            "\"signal.relative_strength_cross\", \"signal.compression_breakout\"",
        );
        let parsed = parse_model_spec_v2(&document).expect("the compression spec parses");
        assert!(
            parsed
                .spec
                .readings
                .events_for(3600)
                .signal
                .compression_breakout
        );
    }

    #[test]
    fn a_v2_fixture_rejects_extended_overrides() {
        for field in ["vwap_window", "cmf_threshold", "candle_body", "candle_wick"] {
            let document = FIXTURE.replace(
                "\"rsi\": {\"period\": 10}",
                &format!("\"rsi\": {{\"period\": 10}}, \"extended\": {{\"{field}\": 0.2}}"),
            );
            let error = parse_model_spec_v2(&document).expect_err("the fixed extended field");
            assert!(error.to_string().contains("extended"), "{field}: {error}");
        }
    }

    #[test]
    fn a_v2_fixture_rejects_two_timeframes() {
        let document = FIXTURE.replace("\"timeframes\": [3600]", "\"timeframes\": [3600, 900]");
        let error = parse_model_spec_v2(&document).expect_err("two timeframes");
        assert!(error.to_string().contains("exactly one timeframe"));
    }

    #[test]
    fn a_v2_fixture_rejects_a_context_vote() {
        let document = FIXTURE.replace(
            "\"long\": [\"signal.rsi_threshold\"]",
            "\"long\": [\"signal.session_open\"]",
        );
        let error = parse_model_spec_v2(&document).expect_err("a context vote");
        assert!(error.to_string().contains("not a signal-role event"));
    }

    #[test]
    fn a_v2_fixture_rejects_an_inactive_prediction_event() {
        let document = FIXTURE.replace(
            "\"long\": [\"signal.rsi_threshold\"]",
            "\"long\": [\"signal.ema_pair_cross\"]",
        );
        let error = parse_model_spec_v2(&document).expect_err("an inactive event");
        assert!(error.to_string().contains("not active"));
    }

    #[test]
    fn a_v2_fixture_parses_the_panel_staleness_bound() {
        let document = FIXTURE.replace(
            "\"metadata\": {",
            "\"max_staleness_secs\": 3600,\n        \"metadata\": {",
        );
        let parsed = parse_model_spec_v2(&document).expect("the bounded panel spec parses");
        assert_eq!(parsed.spec.panel_max_staleness_secs, 3600);
    }

    #[test]
    fn a_v2_fixture_rejects_the_evaluated_instrument_in_panel_sources() {
        let document = FIXTURE.replace(
            "\"BTC\": \"btc.csv\"",
            "\"BTC\": \"btc.csv\",\n          \"XAU\": \"xau.csv\"",
        );
        let error = parse_model_spec_v2(&document).expect_err("the evaluated source");
        assert!(
            error
                .to_string()
                .contains("must not repeat the evaluated instrument")
        );
    }

    #[test]
    fn a_v2_fixture_rejects_parent_or_absolute_panel_source_paths() {
        for path in ["../btc.csv", "/etc/passwd", "sub/../btc.csv", "./btc.csv"] {
            let document = FIXTURE.replace("\"BTC\": \"btc.csv\"", &format!("\"BTC\": \"{path}\""));
            let error = parse_model_spec_v2(&document).expect_err("unsafe panel source path");
            assert!(
                error
                    .to_string()
                    .contains("must stay inside the spec directory"),
                "{path}: {error}"
            );
        }
    }
}

#[cfg(test)]
mod direction_tests {
    use super::parse_model_spec_v2;
    use quantrule_model::spec::v2::PredictionKind;

    const DOCUMENT: &str = r#"
    {
      "schema": "quantrule.model-spec/v2",
      "id": "model:price-core-direction@2026-12-12",
      "family": "M2",
      "instrument": "XAU",
      "timeframes": [3600],
      "active_events": ["signal.rsi_threshold", "signal.ema_pair_cross"],
      "prediction": {
        "kind": "direction",
        "events": ["signal.rsi_threshold", "signal.ema_pair_cross"],
        "min_votes": 1
      }
    }
    "#;

    #[test]
    fn a_direction_prediction_parses() {
        let parsed = parse_model_spec_v2(DOCUMENT).expect("the direction spec parses");
        assert_eq!(parsed.spec.prediction.kind, PredictionKind::Direction);
        assert_eq!(parsed.spec.prediction.events.len(), 2);
        assert!(parsed.spec.prediction.long.is_empty());
        assert!(parsed.spec.prediction.short.is_empty());
    }

    #[test]
    fn a_direction_prediction_rejects_sides() {
        let document = DOCUMENT.replace(
            "\"events\": [\"signal.rsi_threshold\", \"signal.ema_pair_cross\"],",
            "\"long\": [\"signal.rsi_threshold\"],",
        );
        let error = parse_model_spec_v2(&document).expect_err("a side list");
        assert!(
            error
                .to_string()
                .contains("must not carry long or short lists")
        );
    }
}
