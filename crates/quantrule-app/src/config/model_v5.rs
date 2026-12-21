//! The `quantrule.model/v5` parser.
//!
//! The v5 schema adds an optional, explicitly validated ELPM block on top of
//! the v4 model configuration. When the block is absent ELPM remains disabled;
//! v4 remains readable and never computes ELPM.

use quantrule_data::Timeframe;
use quantrule_model::input::ElpmSettings;
use serde_json::Value;

use super::error::ConfigError;
use super::model_v4::parse_v4_inner;
use super::read;

pub(super) fn parse_v5(
    file: &str,
    object: &serde_json::Map<String, Value>,
) -> Result<quantrule_model::input::MarketStateConfig, ConfigError> {
    let mut config = parse_v4_inner(file, object, &["elpm"])?;
    if let Some(value) = object.get("elpm") {
        config.set_elpm(Some(parse_elpm(file, value)?));
    }
    Ok(config)
}

fn parse_elpm(file: &str, value: &Value) -> Result<ElpmSettings, ConfigError> {
    let path = "$.elpm";
    let elpm = read::object(file, path, value)?;
    read::check_fields(
        file,
        path,
        elpm,
        &["grid", "price_scale", "mass_scale", "lookback"],
    )?;
    let grid_path = format!("{path}.grid");
    let grid = read::object(file, &grid_path, read::field(file, path, elpm, "grid")?)?;
    read::check_fields(
        file,
        &grid_path,
        grid,
        &["k_min", "k_max", "anchor", "multiplier"],
    )?;
    let k_min = signed_i32(
        file,
        &format!("{grid_path}.k_min"),
        read::field(file, &grid_path, grid, "k_min")?,
    )?;
    let k_max = signed_i32(
        file,
        &format!("{grid_path}.k_max"),
        read::field(file, &grid_path, grid, "k_max")?,
    )?;
    let anchor = read::number(
        file,
        &format!("{grid_path}.anchor"),
        read::field(file, &grid_path, grid, "anchor")?,
    )?;
    let multiplier = read::number(
        file,
        &format!("{grid_path}.multiplier"),
        read::field(file, &grid_path, grid, "multiplier")?,
    )?;
    let price_scale = positive_u64(
        file,
        &format!("{path}.price_scale"),
        read::field(file, path, elpm, "price_scale")?,
    )?;
    let mass_scale = positive_u64(
        file,
        &format!("{path}.mass_scale"),
        read::field(file, path, elpm, "mass_scale")?,
    )?;
    let lookback_path = format!("{path}.lookback");
    let lookback = read::object(
        file,
        &lookback_path,
        read::field(file, path, elpm, "lookback")?,
    )?;
    let codes = ["1m", "5m", "15m", "1h", "4h"];
    read::check_fields(file, &lookback_path, lookback, &codes)?;
    let mut lookbacks = [0_usize; Timeframe::ALL.len()];
    for (index, timeframe) in Timeframe::ALL.iter().enumerate() {
        let code = timeframe.code();
        let value = read::field(file, &lookback_path, lookback, code)?;
        let count = positive_u64(file, &format!("{lookback_path}.{code}"), value)?;
        lookbacks[index] = usize::try_from(count).map_err(|_| {
            ConfigError::range(
                file,
                &format!("{lookback_path}.{code}"),
                "a representable bar count",
                &count.to_string(),
            )
        })?;
    }
    ElpmSettings::new(
        k_min,
        k_max,
        anchor,
        multiplier,
        price_scale,
        mass_scale,
        lookbacks,
    )
    .map_err(|error| {
        ConfigError::range(
            file,
            path,
            "a valid ELPM grid, scale pair, and positive lookbacks",
            &error.to_string(),
        )
    })
}

fn signed_i32(file: &str, path: &str, value: &Value) -> Result<i32, ConfigError> {
    let integer = value
        .as_i64()
        .ok_or_else(|| ConfigError::wrong_type(file, path, "an integer", &read::observed(value)))?;
    i32::try_from(integer).map_err(|_| {
        ConfigError::range(file, path, "a signed 32-bit integer", &integer.to_string())
    })
}

fn positive_u64(file: &str, path: &str, value: &Value) -> Result<u64, ConfigError> {
    let number = read::u64(file, path, value)?;
    if number == 0 {
        return Err(ConfigError::range(file, path, "> 0", "0"));
    }
    Ok(number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn v5_value() -> Value {
        json!({
            "schema": "quantrule.model/v5",
            "defaults": {
                "ema": {"periods": [20, 50, 200], "active": true},
                "rsi": {"period": 14, "active": true},
                "atr": {"period": 14, "active": true},
                "rvol": {"period": 20, "active": true},
                "macd": {"fast": 12, "slow": 26, "signal": 9, "active": true},
                "adx": {"period": 14, "threshold": 25.0, "slope_bars": 3, "active": true},
                "events": {
                    "level": {"references": ["ema", "pivots"], "test_atr": 0.2, "break_atr": 0.2},
                    "divergence": {"indicator": "rsi", "pivot_scale": "major", "window": 2},
                    "signal": {
                        "rsi_levels": [30.0, 50.0, 70.0],
                        "ema_pairs": [[20, 50], [50, 200], [20, 200]],
                        "macd": ["line_signal_cross", "histogram_slope_flip", "zero_cross"],
                        "di_cross": true,
                        "trend_continuation": {"enabled": true, "adx_threshold": 25.0, "adx_slope_bars": 3},
                        "compression_breakout": {"enabled": false, "coiling_bars": 5, "break_atr": 0.2, "rvol_min": 1.2},
                        "compression_range": {"enabled": false, "coiling_bars": 5},
                        "compression_range_onset": {"enabled": false, "coiling_bars": 5}
                    }
                },
                "progression": {"target_atr": 2.0, "stability_bars": 3, "invalidation_atr": 0.2, "min_target_atr": 0.2}
            },
            "structure": {"scale": "major"},
            "timeframes": {},
            "elpm": {
                "grid": {"k_min": -10, "k_max": 10, "anchor": 1.0, "multiplier": 1.0025},
                "price_scale": 10000,
                "mass_scale": 100,
                "lookback": {"1m": 60, "5m": 60, "15m": 60, "1h": 60, "4h": 60}
            }
        })
    }

    #[test]
    fn v5_parses_and_serializes_elpm_round_trip() {
        let value = v5_value();
        let config = super::super::model::parse(&value, "model.json").expect("v5 config");
        let elpm = config.elpm().expect("elpm settings");
        assert_eq!(elpm.k_min(), -10);
        assert_eq!(elpm.k_max(), 10);
        assert_eq!(elpm.price_scale(), 10_000);
        assert_eq!(elpm.mass_scale(), 100);
        assert_eq!(elpm.lookback(60), Some(60));
        let effective = super::super::model_v4::effective_json(&config);
        assert_eq!(effective["schema"], "quantrule.model/v5");
        let reparsed: Value = effective;
        let again = super::super::model::parse(&reparsed, "effective.json").expect("round trip");
        assert_eq!(again.elpm(), config.elpm());
    }

    #[test]
    fn v5_without_elpm_leaves_it_disabled() {
        let mut value = v5_value();
        value.as_object_mut().expect("object").remove("elpm");
        let config = super::super::model::parse(&value, "model.json").expect("v5 config");
        assert_eq!(config.elpm(), None);
    }

    #[test]
    fn v5_rejects_far_anchor_spans() {
        let mut value = v5_value();
        value["elpm"]["grid"]["k_min"] = json!(2_000_000_000);
        value["elpm"]["grid"]["k_max"] = json!(2_000_000_010);
        value["elpm"]["grid"]["anchor"] = json!(100.0);
        value["elpm"]["grid"]["multiplier"] = json!(1.0000000000000002);
        let error = super::super::model::parse(&value, "model.json")
            .expect_err("a far-anchor span must be rejected");
        assert!(
            error.to_string().contains("maximum boundary count"),
            "{error}"
        );
    }

    #[test]
    fn v5_rejects_invalid_elpm_parameters() {
        for mutation in [
            |value: &mut Value| value["elpm"]["price_scale"] = json!(0),
            |value: &mut Value| value["elpm"]["mass_scale"] = json!(0),
            |value: &mut Value| value["elpm"]["grid"]["k_min"] = json!(10),
            |value: &mut Value| {
                value["elpm"]["grid"]["k_min"] = json!(i32::MIN);
                value["elpm"]["grid"]["k_max"] = json!(i32::MAX);
            },
            |value: &mut Value| value["elpm"]["grid"]["anchor"] = json!(0.0),
            |value: &mut Value| value["elpm"]["grid"]["multiplier"] = json!(1.0),
            |value: &mut Value| value["elpm"]["lookback"]["5m"] = json!(0),
            |value: &mut Value| {
                value["elpm"]["lookback"]
                    .as_object_mut()
                    .expect("lookback")
                    .remove("1h");
            },
        ] {
            let mut value = v5_value();
            mutation(&mut value);
            assert!(super::super::model::parse(&value, "model.json").is_err());
        }
    }
}
