//! Development-only ELPM artifact generator.
//!
//! This example runs the pure ELPM development pipeline over a local canonical
//! OHLCV CSV and writes `readings.csv` and `distribution.ndjson`. It is not a
//! product command, does not register a model, and cannot access strategy or
//! confirmatory surfaces. Input rows have no header and use:
//! `timestamp,open,high,low,close,volume`; an empty volume is unavailable.

use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;

use quantrule_app::artifact::elpm::render_development_series;
use quantrule_model::activity::{ActivityConfig, ActivityInput};
use quantrule_model::elpm::{ElpmConfig, ElpmError, ElpmSeriesConfig};
use quantrule_model::grid::PriceGrid;
use quantrule_model::mass::MassScale;
use quantrule_model::price::PriceQuantizer;

struct Args {
    input: PathBuf,
    out: PathBuf,
    lookback: usize,
    mass_scale: u64,
    price_scale: u64,
    k_min: i32,
    k_max: i32,
    anchor: f64,
    multiplier: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = parse_args()?;
    let text = fs::read_to_string(&args.input)?;
    let mut bars = Vec::new();
    let mut timestamps = Vec::new();
    for (line_index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 6 {
            return Err(Box::new(invalid(format!(
                "line {} must have six fields",
                line_index + 1
            ))));
        }
        let timestamp = fields[0]
            .parse::<i64>()
            .map_err(|error| invalid(format!("line {} timestamp: {error}", line_index + 1)))?;
        let _open = fields[1]
            .parse::<f64>()
            .map_err(|error| invalid(format!("line {} open: {error}", line_index + 1)))?;
        let high = fields[2]
            .parse::<f64>()
            .map_err(|error| invalid(format!("line {} high: {error}", line_index + 1)))?;
        let low = fields[3]
            .parse::<f64>()
            .map_err(|error| invalid(format!("line {} low: {error}", line_index + 1)))?;
        let close = fields[4]
            .parse::<f64>()
            .map_err(|error| invalid(format!("line {} close: {error}", line_index + 1)))?;
        let volume = if fields[5].is_empty() {
            None
        } else {
            Some(
                fields[5]
                    .parse::<f64>()
                    .map_err(|error| invalid(format!("line {} volume: {error}", line_index + 1)))?,
            )
        };
        bars.push(ActivityInput {
            high,
            low,
            close,
            volume,
            complete: true,
        });
        timestamps.push(timestamp);
    }

    let quantizer = PriceQuantizer::new(args.price_scale)?;
    let grid = PriceGrid::build_anchored(
        args.k_min,
        args.k_max,
        args.anchor,
        args.multiplier,
        quantizer,
    )?;
    let activity = ActivityConfig::new(
        args.lookback,
        grid.clone(),
        MassScale::new(args.mass_scale)?,
    )?;
    let pressure = ElpmConfig::build(grid, |price| {
        quantizer
            .quantize(price)
            .map_err(|_| ElpmError::InvalidDestinationPrice)
    })?;
    let series = ElpmSeriesConfig::new(activity, pressure)?;
    let rendered = render_development_series(&series, &bars, &timestamps)?;
    rendered.write(&args.out)?;
    println!("ok {} bars -> {}", bars.len(), args.out.display());
    Ok(())
}

fn parse_args() -> Result<Args, Box<dyn Error>> {
    let mut input = None;
    let mut out = None;
    let mut lookback = None;
    let mut mass_scale = None;
    let mut price_scale = None;
    let mut k_min = None;
    let mut k_max = None;
    let mut anchor = None;
    let mut multiplier = None;
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| invalid(format!("missing value for {flag}")))?;
        match flag.as_str() {
            "--input" => input = Some(PathBuf::from(value)),
            "--out" => out = Some(PathBuf::from(value)),
            "--lookback" => lookback = Some(value.parse()?),
            "--mass-scale" => mass_scale = Some(value.parse()?),
            "--price-scale" => price_scale = Some(value.parse()?),
            "--k-min" => k_min = Some(value.parse()?),
            "--k-max" => k_max = Some(value.parse()?),
            "--anchor" => anchor = Some(value.parse()?),
            "--multiplier" => multiplier = Some(value.parse()?),
            other => return Err(Box::new(invalid(format!("unknown argument {other}")))),
        }
    }
    Ok(Args {
        input: input.ok_or_else(|| invalid("--input is required"))?,
        out: out.ok_or_else(|| invalid("--out is required"))?,
        lookback: lookback.ok_or_else(|| invalid("--lookback is required"))?,
        mass_scale: mass_scale.ok_or_else(|| invalid("--mass-scale is required"))?,
        price_scale: price_scale.ok_or_else(|| invalid("--price-scale is required"))?,
        k_min: k_min.ok_or_else(|| invalid("--k-min is required"))?,
        k_max: k_max.ok_or_else(|| invalid("--k-max is required"))?,
        anchor: anchor.ok_or_else(|| invalid("--anchor is required"))?,
        multiplier: multiplier.ok_or_else(|| invalid("--multiplier is required"))?,
    })
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}
