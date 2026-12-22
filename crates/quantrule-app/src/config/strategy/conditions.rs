//! Event and state condition parsing for strategy configurations.
//!
//! The parser validates condition fields and numeric ranges before a model
//! bundle is read; it performs no model or strategy computation.

use quantrule_backtest::strategy::{Condition, StateField};
use serde_json::{Map, Value};

use super::super::error::ConfigError;
use super::super::read;
use super::parse_timeframe;

pub(super) fn parse_conditions(
    file: &str,
    path: &str,
    value: &Value,
) -> Result<Vec<Condition>, ConfigError> {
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

pub(super) fn optional_u64(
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

pub(super) fn integer_u8(file: &str, path: &str, value: &Value) -> Result<u8, ConfigError> {
    let number = integer(file, path, value)?;
    u8::try_from(number)
        .map_err(|_| ConfigError::range(file, path, "an integer in 0..=255", &number.to_string()))
}

pub(super) fn integer_u16(file: &str, path: &str, value: &Value) -> Result<u16, ConfigError> {
    let number = integer(file, path, value)?;
    u16::try_from(number)
        .map_err(|_| ConfigError::range(file, path, "an integer in 0..=65535", &number.to_string()))
}

pub(super) fn integer_u32(file: &str, path: &str, value: &Value) -> Result<u32, ConfigError> {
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

pub(super) fn integer_i8(file: &str, path: &str, value: &Value) -> Result<i8, ConfigError> {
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
