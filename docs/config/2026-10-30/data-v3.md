# Data Configuration v3 — Available Timeframes

- Date: 2026-10-30 (UTC)
- Updated: 2026-11-09 for the optional session calendar and session-aware coverage
- Status: Implemented (#230, PR #239)
- Issues: [#228](https://github.com/quant-rule/quant-rule/issues/228), [#230](https://github.com/quant-rule/quant-rule/issues/230)
- Plan: [`docs/execution-plans/2026-10-30/228-unified-timeframe-ladder.md`](../../execution-plans/2026-10-30/228-unified-timeframe-ladder.md)
- Previous contract: the retired policy contract (Git history)

## 1. Purpose

`data.json` owns the source, the **available** timeframes the data engine can
build, and the ladder the model runs. Current runs (v4/v5) bind a strategy and
execution and portfolio configuration alongside the model ladder; the data
engine itself still runs every available timeframe subject to the model ceiling.

## 2. Shape

```json
{
  "schema": "quantrule.data/v3",
  "source": {
    "kind": "csv",
    "path": "../../../data/EURUSD_M1_2025-01-01_2025-12-31.csv"
  },
  "instrument": "EURUSD",
  "data_version": "dukascopy-bid-eurusd-m1-2025",
  "source_timeframe": "1m",
  "available_timeframes": ["1m", "5m", "15m", "1h", "4h"],
  "session": "24x7",
  "from": "2025-01-01",
  "to": "2025-12-31",
  "max_candles": 600000
}
```

## 3. Fields

| Field | Rule |
|---|---|
| `schema` | Exactly `quantrule.data/v3` |
| `source.kind` | Exactly `csv` |
| `source.path` | Non-empty; resolves against the file's directory |
| `instrument` | Non-empty source label; the retired policy universe is not an admission check |
| `data_version` | Non-empty; caller-supplied source/coverage label, not the catalog digest |
| `source_timeframe` | Exactly `1m` |
| `available_timeframes` | Ascending, unique, includes `1m`; members of `1m`, `5m`, `15m`, `1h`, `4h` |
| `from` | Inclusive UTC date or `null` |
| `to` | Inclusive UTC date or `null` |
| `max_candles` | `1..=600000` |
| `session` | Optional; `"24x7"` or a weekly object. Absent means 24×7. |
| `price_denomination` | Optional canonical metadata; default legacy `quote_currency` |
| `volume_denomination` | Optional canonical metadata; default legacy `source_volume_units`, never interchangeable |
| `timestamp_convention` | Optional `open` (legacy default) or `close` |
| `adjustment_policy` | Optional `raw` (legacy default), `split`, `back`, or `continuous` |
| `universe_version` | Optional frozen instrument-universe membership version; default single-series-v1 |

## 3.1 Canonical OHLCV metadata

The canonical contract is
[`canonical-ohlcv.md`](../2026-12-17/canonical-ohlcv.md). Legacy configs without
the optional fields use the documented open-timestamp convention: bar start is
the row timestamp, bar end/`available_at` is timestamp + bar interval, and the
run provenance records these defaults explicitly. New datasets should declare
price/volume denominations, adjustment policy, and universe version; the data
engine never infers availability from an undocumented convention and never
forward-fills a panel gap.

## 4. Validation

The loader requires a non-empty instrument and does not consult the retired
policy universe.

- The list is ascending by duration.
- The list has no duplicates.
- `1m` is present because the source is M1.
- Every model override names an available timeframe.
- The execution fill timeframe is in the available list.
- The source cadence must be one minute. Native M5/M15/H1/H4 files are rejected.
- A sparse M1 file is accepted while at least one adjacent pair is one minute
  apart. A single row is accepted because its cadence cannot be measured.
- A candle timestamp is a UTC Unix second in 1970-01-01T00:00:00Z through
  9999-12-31T23:59:59Z. The data engine rejects a value outside that range, so
  downstream bucket and context arithmetic is bounded.

## 5. 4h construction

- 4h means 14,400 seconds.
- Buckets align to UTC 00:00, 04:00, 08:00, 12:00, 16:00, 20:00.
- The first and last buckets may be partial when the date range cuts them.
- 4h is derived from M1; the source is never re-read per timeframe.

## 6. Session-aware coverage

The model report keeps the span coverage and adds a session-aware coverage:

| Field | Meaning |
|---|---|
| `session_expected_bars` | Bars expected inside the declared session |
| `session_missing_bars` | `session_expected_bars - bars`, never negative |
| `session_coverage_share` | `bars / session_expected_bars`, clamped to 0..=1 |

A weekly session is half-open: the open minute is expected and the close minute
is not. Weekdays are `Sunday`..`Saturday`; times are UTC `HH:MM`; holidays are
UTC dates that close the whole day.

```json
{
  "session": {
    "kind": "weekly",
    "open_weekday": "Sunday",
    "open_time": "22:00",
    "close_weekday": "Friday",
    "close_time": "21:00",
    "holidays": ["2025-01-01"]
  }
}
```

For BTCUSD the session is `"24x7"`. For XAUUSD and EURUSD the weekly session is
the default market window; a data version that uses a different provider
calendar must declare it. Holidays are part of the data version identity.

## 7. Ownership

- `data.json` says what can be built and which ladder the model runs.
- `model.json` says how each available timeframe is measured.
- Run v4/v5 configurations bind strategy, execution, and portfolio files beside the data and model configs; the retired local shell pipeline is historical.
