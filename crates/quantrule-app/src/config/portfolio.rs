//! `portfolio.json`: capital, sizing, costs, and risk limits.
//!
//! The application service validates every field before it builds the engine's
//! [`PortfolioConfig`], so an error names the exact JSON path. The engine
//! repeats the checks that protect the ledger; the two must agree, and the
//! table-driven tests keep them in step.

use quantrule_backtest::portfolio::{
    Currency, DrawdownAction, MarkToMarket, MaxDrawdownConfig, PortfolioConfig, SizingMode,
};
use serde_json::Value;

use super::costs;
use super::error::ConfigError;
use super::read::{self, ROOT};

/// The only leverage accepted in v1.
const LEVERAGE: f64 = 1.0;

/// The only open-position limit accepted in v1.
const MAX_OPEN_POSITIONS: u64 = 1;

/// Parses `portfolio.json`.
pub fn parse(value: &Value, file: &str) -> Result<PortfolioConfig, ConfigError> {
    let object = read::object(file, ROOT, value)?;
    read::check_fields(
        file,
        ROOT,
        object,
        &[
            "schema",
            "id",
            "initial_cash",
            "currency",
            "sizing",
            "leverage",
            "max_open_positions",
            "commission",
            "funding",
            "max_drawdown",
            "mark_to_market",
            "max_exposure",
            "per_trade_risk",
            "min_holding_bars",
        ],
    )?;
    read::schema(file, object, "quantrule.portfolio/v2")?;

    let initial_cash = read::number(
        file,
        "$.initial_cash",
        read::field(file, ROOT, object, "initial_cash")?,
    )?;
    if initial_cash <= 0.0 {
        return Err(ConfigError::range(
            file,
            "$.initial_cash",
            "> 0",
            &initial_cash.to_string(),
        ));
    }

    let currency = read::string(
        file,
        "$.currency",
        read::field(file, ROOT, object, "currency")?,
    )?;
    if currency != Currency::Usd.code() {
        return Err(ConfigError::unsupported(
            file,
            "$.currency",
            Currency::Usd.code(),
            currency,
        ));
    }

    let sizing = sizing(file, read::field(file, ROOT, object, "sizing")?)?;

    let leverage = read::number(
        file,
        "$.leverage",
        read::field(file, ROOT, object, "leverage")?,
    )?;
    if leverage != LEVERAGE {
        return Err(ConfigError::unsupported(
            file,
            "$.leverage",
            "1.0",
            &leverage.to_string(),
        ));
    }

    let max_open_positions = read::u64(
        file,
        "$.max_open_positions",
        read::field(file, ROOT, object, "max_open_positions")?,
    )?;
    if max_open_positions != MAX_OPEN_POSITIONS {
        return Err(ConfigError::unsupported(
            file,
            "$.max_open_positions",
            "1",
            &max_open_positions.to_string(),
        ));
    }
    let max_open_positions = u32::try_from(max_open_positions).map_err(|_| {
        ConfigError::unsupported(
            file,
            "$.max_open_positions",
            "1",
            &max_open_positions.to_string(),
        )
    })?;

    let commission = costs::commission(
        file,
        "$.commission",
        read::field(file, ROOT, object, "commission")?,
    )?;
    let funding = costs::funding(
        file,
        "$.funding",
        read::field(file, ROOT, object, "funding")?,
    )?;
    let max_drawdown = max_drawdown(file, read::field(file, ROOT, object, "max_drawdown")?)?;

    let mark_to_market = read::string(
        file,
        "$.mark_to_market",
        read::field(file, ROOT, object, "mark_to_market")?,
    )?;
    if mark_to_market != MarkToMarket::BarClose.code() {
        return Err(ConfigError::unsupported(
            file,
            "$.mark_to_market",
            MarkToMarket::BarClose.code(),
            mark_to_market,
        ));
    }

    let max_exposure = optional_number(file, "$.max_exposure", object, 1.0)?;
    let per_trade_risk = optional_number(file, "$.per_trade_risk", object, 1.0)?;
    let min_holding_bars = optional_u32(file, "$.min_holding_bars", object, 0)?;
    let config = PortfolioConfig {
        initial_cash,
        currency: Currency::Usd,
        sizing,
        leverage,
        max_open_positions,
        max_exposure,
        per_trade_risk,
        min_holding_bars,
        commission,
        funding,
        max_drawdown,
        mark_to_market: MarkToMarket::BarClose,
    };
    config.validate().map_err(|error| {
        ConfigError::range(
            file,
            "$",
            "a valid portfolio configuration",
            &error.to_string(),
        )
    })?;

    Ok(config)
}

fn sizing(file: &str, value: &Value) -> Result<SizingMode, ConfigError> {
    let object = read::object(file, "$.sizing", value)?;
    let mode = read::string(
        file,
        "$.sizing.mode",
        read::field(file, "$.sizing", object, "mode")?,
    )?;

    match mode {
        "fixed_notional" => {
            read::check_fields(
                file,
                "$.sizing",
                object,
                &["mode", "notional", "quantity_step"],
            )?;
            let notional = read::number(
                file,
                "$.sizing.notional",
                read::field(file, "$.sizing", object, "notional")?,
            )?;
            let quantity_step = read::number(
                file,
                "$.sizing.quantity_step",
                read::field(file, "$.sizing", object, "quantity_step")?,
            )?;
            if notional <= 0.0 {
                return Err(ConfigError::range(
                    file,
                    "$.sizing.notional",
                    "> 0",
                    &notional.to_string(),
                ));
            }
            if quantity_step <= 0.0 {
                return Err(ConfigError::range(
                    file,
                    "$.sizing.quantity_step",
                    "> 0",
                    &quantity_step.to_string(),
                ));
            }
            Ok(SizingMode::FixedNotional {
                notional,
                quantity_step,
            })
        }
        "equity_fraction" => {
            read::check_fields(
                file,
                "$.sizing",
                object,
                &["mode", "fraction", "quantity_step"],
            )?;
            let fraction = read::number(
                file,
                "$.sizing.fraction",
                read::field(file, "$.sizing", object, "fraction")?,
            )?;
            let quantity_step = read::number(
                file,
                "$.sizing.quantity_step",
                read::field(file, "$.sizing", object, "quantity_step")?,
            )?;
            if fraction <= 0.0 || fraction > 1.0 {
                return Err(ConfigError::range(
                    file,
                    "$.sizing.fraction",
                    "(0, 1]",
                    &fraction.to_string(),
                ));
            }
            if quantity_step <= 0.0 {
                return Err(ConfigError::range(
                    file,
                    "$.sizing.quantity_step",
                    "> 0",
                    &quantity_step.to_string(),
                ));
            }
            Ok(SizingMode::EquityFraction {
                fraction,
                quantity_step,
            })
        }
        other => Err(ConfigError::unsupported(
            file,
            "$.sizing.mode",
            "fixed_notional or equity_fraction",
            other,
        )),
    }
}

fn max_drawdown(file: &str, value: &Value) -> Result<MaxDrawdownConfig, ConfigError> {
    let object = read::object(file, "$.max_drawdown", value)?;
    read::check_fields(file, "$.max_drawdown", object, &["limit", "action"])?;

    let limit_value = read::field(file, "$.max_drawdown", object, "limit")?;
    let limit = if limit_value.is_null() {
        None
    } else {
        let limit = read::number(file, "$.max_drawdown.limit", limit_value)?;
        if limit <= 0.0 || limit > 1.0 {
            return Err(ConfigError::range(
                file,
                "$.max_drawdown.limit",
                "(0, 1]",
                &limit.to_string(),
            ));
        }
        Some(limit)
    };

    let action = read::string(
        file,
        "$.max_drawdown.action",
        read::field(file, "$.max_drawdown", object, "action")?,
    )?;
    let action = match action {
        "halt" => DrawdownAction::Halt,
        "none" => DrawdownAction::None,
        other => {
            return Err(ConfigError::unsupported(
                file,
                "$.max_drawdown.action",
                "halt or none",
                other,
            ));
        }
    };
    if limit.is_none() && action == DrawdownAction::Halt {
        return Err(ConfigError::inconsistent(
            file,
            "$.max_drawdown.action",
            "none when the limit is null",
            action.code(),
        ));
    }

    MaxDrawdownConfig::new(limit, action).map_err(|error| {
        ConfigError::range(
            file,
            "$.max_drawdown",
            "a valid drawdown configuration",
            &error.to_string(),
        )
    })
}

/// An optional numeric policy field, defaulting when it is absent.
fn optional_number(
    file: &str,
    path: &str,
    object: &serde_json::Map<String, Value>,
    default: f64,
) -> Result<f64, ConfigError> {
    match object.get(path.trim_start_matches("$.")) {
        Some(value) => read::number(file, path, value),
        None => Ok(default),
    }
}

/// An optional bar count, defaulting when it is absent.
fn optional_u32(
    file: &str,
    path: &str,
    object: &serde_json::Map<String, Value>,
    default: u32,
) -> Result<u32, ConfigError> {
    match object.get(path.trim_start_matches("$.")) {
        Some(value) => {
            let count = read::u64(file, path, value)?;
            u32::try_from(count).map_err(|_| {
                ConfigError::range(
                    file,
                    path,
                    "a non-negative 32-bit bar count",
                    &count.to_string(),
                )
            })
        }
        None => Ok(default),
    }
}
