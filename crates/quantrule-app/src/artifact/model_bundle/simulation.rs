//! The research-plane bundle derived from a completed model run.
//!
//! This is a projection, not a second model. It carries the bars, events,
//! confirmed levels, and event catalog the simulation service reads. A
//! timeframe with a missing candle volume is omitted: the simulation bar has a
//! numeric volume, and a zero-fill would fabricate a missing input.

use std::collections::BTreeMap;
use std::io::Write;

use quantrule_api::simulation::BUNDLE_SCHEMA;
use quantrule_model::readings::{PivotKind, PivotScale};
use quantrule_model::run::ModelRun;
use serde_json::json;

use super::artifacts::event_completeness;
use crate::artifact::labels::event_name;

/// Whether one ladder timeframe can produce a simulation bundle.
///
/// A missing candle or volume omits the timeframe: the simulation bar has a
/// numeric volume, and a zero-fill would fabricate a missing input.
#[must_use]
pub(super) fn has_simulation(run: &ModelRun, timeframe_secs: u64) -> bool {
    let Some(timeframe) = run.timeframe(timeframe_secs) else {
        return false;
    };
    (0..timeframe.len()).all(|bar| {
        timeframe
            .candle(bar)
            .and_then(|candle| candle.volume())
            .is_some()
    })
}

/// Stream one simulation bundle to a writer.
///
/// The full-year 1m bundle is measured in gigabytes. Writing it through a
/// `Vec<Value>` would hold every bar, event, and level twice; this writer keeps
/// one bar object at a time. The field order matches `serde_json::Value`'s
/// alphabetical map order, so the streamed bytes equal the previous string
/// writer's bytes.
///
/// Returns `Ok(None)` when the timeframe is absent or a bar has no volume.
///
/// # Errors
///
/// Returns the first write or serialization message.
pub(super) fn write_simulation_json<W: Write>(
    writer: &mut W,
    run: &ModelRun,
    timeframe_secs: u64,
    data_version: &str,
    config_hash: &str,
    model_id: Option<&str>,
) -> Result<Option<()>, String> {
    let Some(timeframe) = run.timeframe(timeframe_secs) else {
        return Ok(None);
    };
    if !has_simulation(run, timeframe_secs) {
        return Ok(None);
    }
    let readings = timeframe.readings();
    let extended = timeframe.extended();
    let adx = timeframe.adx();
    let mut catalog = BTreeMap::new();
    for event in timeframe.all_events() {
        catalog.insert(event.event_code, event_name(event.event_code));
    }
    let provenance = BTreeMap::from([
        ("data_version".to_owned(), data_version.to_owned()),
        ("config_hash".to_owned(), config_hash.to_owned()),
        (
            "model_version".to_owned(),
            model_id.unwrap_or("unknown").to_owned(),
        ),
        (
            "object_version".to_owned(),
            env!("CARGO_PKG_VERSION").to_owned(),
        ),
        (
            "registry_version".to_owned(),
            quantrule_model::REGISTRY_VERSION.to_owned(),
        ),
        ("timeframe".to_owned(), timeframe_secs.to_string()),
    ]);

    write!(writer, "{{\"bars\":[").map_err(|error| error.to_string())?;
    for bar in 0..timeframe.len() {
        let candle = timeframe
            .candle(bar)
            .ok_or_else(|| format!("bar {bar} is missing"))?;
        if bar > 0 {
            writer.write_all(b",").map_err(|error| error.to_string())?;
        }
        let ema_fast = readings.ema20.get(bar);
        let ema_mid = readings.ema50.get(bar);
        let ema_slow = readings.ema200.get(bar);
        let rsi = readings.rsi14.get(bar);
        let context = timeframe.context().get(bar);
        let states = timeframe.states_at(bar);
        serde_json::to_writer(
            &mut *writer,
            &json!({
                "bar": bar,
                "timestamp": candle.timestamp(),
                "open": candle.open(),
                "high": candle.high(),
                "low": candle.low(),
                "close": candle.close(),
                "volume": candle.volume(),
                "atr": readings.atr14.get(bar),
                "ema_fast": ema_fast,
                "ema_mid": ema_mid,
                "ema_slow": ema_slow,
                "rsi": rsi,
                "rvol": readings.rvol20.get(bar),
                "adx": adx.adx.get(bar),
                "ema_stack": states.and_then(|states| states.ema_stack).map(i32::from),
                "rsi_zone": states.and_then(|states| states.rsi_zone).map(i32::from),
                "atr_ratio": context.and_then(|context| context.atr_ratio),
                "close_position": extended.close_position.get(bar),
                "upper_wick": extended.upper_wick_ratio.get(bar),
                "lower_wick": extended.lower_wick_ratio.get(bar),
                "body_ratio": extended.body_ratio.get(bar),
                "last_pivot_low": extended.last_pivot_low.get(bar),
                "last_pivot_high": extended.last_pivot_high.get(bar),
            }),
        )
        .map_err(|error| error.to_string())?;
    }
    writer
        .write_all(b"],\"catalog\":")
        .map_err(|error| error.to_string())?;
    serde_json::to_writer(&mut *writer, &catalog).map_err(|error| error.to_string())?;
    writer
        .write_all(b",\"events\":[")
        .map_err(|error| error.to_string())?;
    for (index, event) in timeframe.all_events().iter().enumerate() {
        if index > 0 {
            writer.write_all(b",").map_err(|error| error.to_string())?;
        }
        serde_json::to_writer(
            &mut *writer,
            &json!({
                "event_index": index,
                "code": event.event_code,
                "type_code": event.event_type.code(),
                "subtype_code": event.event_subtype_code,
                "source_code": event.source_code,
                "occurred_bar": event.occurred_bar_index,
                "available_bar": event.available_bar_index,
                "direction": event.direction_code,
                "reference_code": event.reference_code,
                "primary": event.primary_value,
                "reference": event.reference_value,
                "completeness": event_completeness(event),
            }),
        )
        .map_err(|error| error.to_string())?;
    }
    writer
        .write_all(b"],\"levels\":[")
        .map_err(|error| error.to_string())?;
    for (index, level) in timeframe.levels().iter().enumerate() {
        if index > 0 {
            writer.write_all(b",").map_err(|error| error.to_string())?;
        }
        let distance = timeframe.candle(level.available_at).and_then(|candle| {
            readings
                .atr14
                .get(level.available_at)
                .filter(|atr| *atr > 0.0)
                .map(|atr| (candle.close() - level.price) / atr)
        });
        let kind = match level.kind {
            PivotKind::High => 1,
            PivotKind::Low => -1,
        };
        let scale = match level.scale {
            PivotScale::Minor => 1,
            PivotScale::Major => 2,
        };
        serde_json::to_writer(
            &mut *writer,
            &json!({
                "reference_code": level.reference_code,
                "scale_code": scale,
                "kind_code": kind,
                "price": level.price,
                "occurred_bar": level.occurred_at,
                "available_bar": level.available_at,
                "distance_atr": distance,
            }),
        )
        .map_err(|error| error.to_string())?;
    }
    writer
        .write_all(b"],\"provenance\":")
        .map_err(|error| error.to_string())?;
    serde_json::to_writer(&mut *writer, &provenance).map_err(|error| error.to_string())?;
    writer
        .write_all(b",\"schema\":")
        .map_err(|error| error.to_string())?;
    serde_json::to_writer(&mut *writer, BUNDLE_SCHEMA).map_err(|error| error.to_string())?;
    write!(writer, ",\"timeframe_secs\":{timeframe_secs}}}").map_err(|error| error.to_string())?;
    Ok(Some(()))
}

/// Build one simulation bundle for a ladder timeframe, or `None` when the
/// timeframe is absent or a bar carries no volume.
///
/// This is the test oracle for the streamed writer; production code always
/// writes to a file.
#[cfg(test)]
pub(super) fn simulation_json(
    run: &ModelRun,
    timeframe_secs: u64,
    data_version: &str,
    config_hash: &str,
    model_id: Option<&str>,
) -> Option<String> {
    let mut bytes = Vec::new();
    match write_simulation_json(
        &mut bytes,
        run,
        timeframe_secs,
        data_version,
        config_hash,
        model_id,
    ) {
        Ok(Some(())) => String::from_utf8(bytes).ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use quantrule_data::Candle;
    use quantrule_model::input::{MarketStateConfig, TimeframeInput};
    use serde_json::Value;

    use super::*;

    fn candles() -> Vec<Candle> {
        (0..90)
            .map(|index| {
                let close = 100.0 + (index as f64 * 0.37).sin() * 3.0;
                Candle::new(
                    index as u64,
                    index as i64 * 300,
                    close,
                    close + 1.0,
                    close - 1.0,
                    close,
                    Some(1.0 + index as f64),
                )
                .expect("the test candle is valid")
            })
            .collect()
    }

    #[test]
    fn the_bundle_carries_bars_events_and_the_catalog() {
        let candles = candles();
        let run = ModelRun::compute(
            &[TimeframeInput::new(300, &candles)],
            &MarketStateConfig::default(),
        );
        let text = simulation_json(
            &run,
            300,
            "sha256:data",
            "sha256:config",
            Some("model:price-core@2026-12-12"),
        )
        .expect("the bundle is produced");
        let value: Value = serde_json::from_str(&text).expect("the bundle is JSON");
        assert_eq!(value["schema"], BUNDLE_SCHEMA);
        assert_eq!(value["timeframe_secs"], 300);
        assert_eq!(value["bars"].as_array().expect("bars").len(), 90);
        assert!(value["bars"][0].get("atr").is_some());
        assert!(value["catalog"].is_object());
        assert_eq!(
            value["provenance"]["model_version"],
            "model:price-core@2026-12-12"
        );
        assert_eq!(
            value["provenance"]["registry_version"],
            quantrule_model::REGISTRY_VERSION
        );
    }

    #[test]
    fn the_streamed_bundle_matches_the_string_bundle() {
        let candles = candles();
        let run = ModelRun::compute(
            &[TimeframeInput::new(300, &candles)],
            &MarketStateConfig::default(),
        );
        let mut bytes = Vec::new();
        let written = write_simulation_json(
            &mut bytes,
            &run,
            300,
            "sha256:data",
            "sha256:config",
            Some("model:price-core@2026-12-12"),
        )
        .expect("the streamed bundle");
        assert_eq!(written, Some(()));
        let streamed = String::from_utf8(bytes).expect("UTF-8");
        let string = simulation_json(
            &run,
            300,
            "sha256:data",
            "sha256:config",
            Some("model:price-core@2026-12-12"),
        )
        .expect("the string bundle");
        assert_eq!(streamed, string);
    }

    #[test]
    fn a_missing_volume_omits_the_timeframe() {
        let mut candles = candles();
        for candle in &mut candles {
            *candle = Candle::new(
                candle.series_index(),
                candle.timestamp(),
                candle.open(),
                candle.high(),
                candle.low(),
                candle.close(),
                None,
            )
            .expect("the test candle is valid");
        }
        let run = ModelRun::compute(
            &[TimeframeInput::new(300, &candles)],
            &MarketStateConfig::default(),
        );
        assert!(
            simulation_json(&run, 300, "sha256:data", "sha256:config", None).is_none(),
            "a missing volume must not become zero"
        );
    }
}
