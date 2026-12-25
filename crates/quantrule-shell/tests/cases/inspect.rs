//! Inspect command output tests.

use crate::cases::assertions::{assert_success, body};
use crate::support::{Fixture, data_version};

#[test]
fn inspect_candles_and_timeframes_print_coverage() {
    let fixture = Fixture::start();
    let candles = fixture.run(&["inspect", "candles", &data_version()]);
    assert_success(&candles);
    assert_eq!(
        body(&candles),
        format!(
            "data_version: {}\nname: candles.csv\ncandles: 3\nfirst_bar: 1704067200\n\
             last_bar: 1704067320\nbytes: 96\n",
            data_version()
        )
    );

    let timeframes = fixture.run(&["inspect", "timeframes", &data_version()]);
    assert_success(&timeframes);
    assert_eq!(
        body(&timeframes),
        format!(
            "data_version: {}\ntimeframes: 3\n\
             1m: bars=3 partial_buckets=0 gaps=0 missing=0 first_bar=1704067200 last_bar=1704067320\n\
             5m: bars=1 partial_buckets=1 gaps=0 missing=0 first_bar=1704067200 last_bar=1704067200\n\
             15m: bars=0 partial_buckets=1 gaps=0 missing=0 first_bar=- last_bar=-\n",
            data_version()
        )
    );
}

#[test]
fn inspect_events_prints_one_json_record_per_line() {
    let fixture = Fixture::start();
    let output = fixture.run(&["inspect", "events", &data_version(), "--timeframe", "5m"]);
    assert_success(&output);
    assert_eq!(
        body(&output),
        "{\"bar\":10,\"source\":2,\"type\":1}\n{\"bar\":11,\"source\":3,\"type\":2}\n"
    );
    let request = fixture.last_request();
    assert_eq!(
        request.query.get("timeframe").map(String::as_str),
        Some("5m")
    );
    assert_eq!(
        request.query.get("data_version").map(String::as_str),
        Some(data_version().as_str())
    );
}

#[test]
fn inspect_coverage_prints_the_timeframes_and_partitions() {
    let fixture = Fixture::start();
    let output = fixture.run(&["inspect", "coverage", &crate::support::data_version()]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("coverage 1m: bars=3"), "{text}");
    assert!(text.contains("partition strategy_validation:"), "{text}");
    assert!(
        text.contains(
            "overlap=2024-01-01T00:00:00Z..2024-01-02T00:00:00Z days=1 covered=true instruments=BTCUSD,ETHUSD,XAUUSD"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "partition portfolio_holdout: 2025-01-01..2025-12-31 overlap=none..none days=0 covered=false instruments=BTCUSD,EURUSD"
        ),
        "{text}"
    );
}
