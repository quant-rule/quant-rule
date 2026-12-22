//! Recorded simulation bundle fixtures for the route tests.

use quantrule_api::Digest;
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_simulation_service::bundle::SIMULATION_BUNDLE_SCHEMA;
use serde_json::json;

/// One recorded fixture bundle with its digest and key.
pub struct Fixture {
    /// The wire digest.
    pub digest: Digest,
}

/// Store a deterministic fixture bundle with `events` event bars.
///
/// Every bar has a 1.0 ATR and a 3.5-point range, so the oracle has a good long
/// path and a bad short path to label.
pub async fn store_bundle(objects: &MemoryObjects, events: usize) -> Fixture {
    store_bundle_variant(objects, events, |_| {}).await
}

/// Store the fixture bundle after applying `mutate` to its JSON body.
///
/// The tests use this to replace a provenance field or move a bar outside the
/// declared partition without duplicating the fixture.
pub async fn store_bundle_variant(
    objects: &MemoryObjects,
    events: usize,
    mutate: impl FnOnce(&mut serde_json::Value),
) -> Fixture {
    let bars: Vec<serde_json::Value> = (0..600)
        .map(|index| {
            let close = 100.0 + ((index % 7) as f64) * 0.1;
            // The first half is the 2018–2019 label segment; the second half is
            // the 2020–2022 check segment. The bar identities remain ordered.
            let timestamp = if index < 300 {
                1_514_764_800_i64 + i64::from(index) * 900
            } else {
                1_577_836_800_i64 + i64::from(index - 300) * 900
            };
            json!({
                "bar": index,
                "timestamp": timestamp,
                "open": close,
                "high": close + 3.0,
                "low": close - 0.5,
                "close": close,
                "volume": if index % 11 == 0 { 0.0 } else { 10.0 + index as f64 },
                "atr": 1.0,
                "ema_fast": close - 0.2,
                "ema_mid": close,
                "ema_slow": close + 0.2,
                "rsi": 50.0 + ((index % 5) as f64),
                "rvol": 1.0 + ((index % 3) as f64) * 0.1,
                "adx": 20.0 + ((index % 4) as f64),
                "ema_stack": 1,
                "rsi_zone": 0,
                "atr_ratio": 1.0,
                "close_position": 0.7,
                "upper_wick": 0.2,
                "lower_wick": 0.1,
                "body_ratio": 0.7
            })
        })
        .collect();
    let mut event_rows: Vec<serde_json::Value> = (0..events)
        .map(|event| {
            let bar = 100 + event * 5;
            json!({
                "event_index": event,
                "code": 149,
                "type_code": 1,
                "subtype_code": 1,
                "source_code": 1,
                "occurred_bar": bar,
                "available_bar": bar,
                "direction": 1,
                "reference_code": 149,
                "primary": 100.0,
                "reference": 99.0,
                "completeness": 0.99
            })
        })
        .collect();
    event_rows.extend((0..events).map(|event| {
        let bar = 300 + event * 7;
        json!({
            "event_index": events + event,
            "code": 149,
            "type_code": 1,
            "subtype_code": 1,
            "source_code": 1,
            "occurred_bar": bar,
            "available_bar": bar,
            "direction": 1,
            "reference_code": 149,
            "primary": 100.0,
            "reference": 99.0,
            "completeness": 0.99
        })
    }));
    let levels: Vec<serde_json::Value> = (0..6)
        .map(|level| {
            let bar = 60 + level * 40;
            json!({
                "reference_code": 1000 + level,
                "scale_code": 1,
                "kind_code": if level % 2 == 0 { -1 } else { 1 },
                "price": 99.0 + level as f64,
                "occurred_bar": bar,
                "available_bar": bar,
                "distance_atr": 0.5
            })
        })
        .collect();
    let mut value = json!({
        "schema": SIMULATION_BUNDLE_SCHEMA,
        "timeframe_secs": 900,
        "bars": bars,
        "events": event_rows,
        "levels": levels,
        "catalog": {"149": "level.fib_test"},
        "provenance": {
            "data_version": "fixture-btcusdt-15m",
            "model_version": "model:price-core@2026-12-13",
            "registry_version": "2026-12-20.1"
        }
    });
    mutate(&mut value);
    let body = serde_json::to_vec(&value).expect("bundle json");
    let digest = Digest::sha256(&body);
    let key = quantrule_simulation_service::bundle::bundle_key(&digest);
    objects.store(&key, body).await.expect("store the bundle");
    Fixture { digest }
}
