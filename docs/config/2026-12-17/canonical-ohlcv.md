# Canonical OHLCV Input Contract (D5)

- Date: 2026-12-17 (UTC)
- Status: Current Phase 0/1 contract
- Approval: Human, 2026-12-19 (UTC), gap-closure decision record [`multi-model-gap-closure-decisions.md`](../../governance/2026-12-19/multi-model-gap-closure-decisions.md) (D5)
- Claim type: ADR (Architecture Decision) / input contract
- Related: [`multi-model-contracts.md`](../../model/2026-12-17/multi-model-contracts.md), [`data-lifecycle.md`](../../workflows/data-lifecycle.md)

## 1. Permitted inputs

- Permitted numerical market inputs: OHLCV observations only.
- Permitted deterministic metadata: stable instrument identity, price
  denomination, volume denomination, bar interval, `bar_start`, `bar_end`,
  timestamp convention, explicit `available_at`, adjustment policy, source
  version, frozen instrument-universe membership and version, exchange/session
  calendar, and timezone definition.
- Forbidden predictive inputs: news, fundamentals, order books, individual
  trades, macro releases, sentiment, and other unregistered external market
  information.

## 2. Required candle metadata

| Field | Rule |
|---|---|
| `instrument_id` | Stable identity and instrument specification; never an alias |
| `price_denomination` | Currency or quotation convention |
| `volume_denomination` | Base units, quote units, contracts, shares, or venue measure; never interchangeable |
| `bar_interval` | Exact seconds; every bar has explicit `bar_start` and `bar_end` |
| `timestamp_convention` | Opening timestamp, closing timestamp, or explicit documented convention |
| `available_at` | Earliest timestamp at which the completed candle is usable; never inferred from an undocumented convention |
| `adjustment_policy` | `raw`, `split`, `back`, or continuous-contract treatment |
| `source_version` | Immutable snapshot and revision provenance (catalog digest when available) |
| `session_calendar` | Applicable trading calendar and timezone; canonical tokens are `utc-24x7` and `utc-weekly:open=<weekday>-<HH:MM>;close=<weekday>-<HH:MM>;holidays=<dates\|none>` |

A completed candle is never readable before `available_at`. If the source
timestamp is an opening time, high/low/close/final volume are not available at
that timestamp; `available_at = bar_end` under the documented close convention.
Multi-timeframe aggregation and panel alignment use the same canonical fields
and never infer availability from a display coordinate.

## 3. Cross-asset point-in-time alignment

The panel contract pins observation timestamps, actual availability time,
exchange-calendar differences, missing observations, maximum permissible
staleness, universe membership changes, and corporate-action/futures-roll
treatment. Identical timestamps do not prove simultaneous availability. No
forward fill is permitted: a missing instrument observation remains missing.
The admitted default panel policy is exact common closed-timestamp alignment with
`max_staleness_secs = 0`; the model `PanelConfig` now supports a non-zero
as-of staleness bound (observations older than the bound are unavailable, and
no observation is forward-filled beyond the bound): a source observation is usable only on the declared
common timestamp and must use the run's declared timestamp convention and
session calendar; a source with a different calendar or missing observation is
rejected at Data Lifecycle admission rather than aligned by forward fill.
A v2 model spec may declare `panel.max_staleness_secs` (default `0`, exact
intersection); `SpecRun` passes that bound to `PanelConfig`. Every `panel.csv`
row records its `available_at` and the resolved observation `staleness_secs`
(zero for the exact common timestamp), and provenance records each source's
content hash, data version, canonical metadata, and staleness/forward-fill
policy (`exact-common-closed-timestamp` or `as-of-bounded-staleness`). Per-instrument canonical metadata may be declared in the v2 spec under
`panel.metadata`; omitted fields inherit the run configuration and provenance
records whether each source's metadata came from `panel.metadata` or the
`run-config`.

## 4. Engine and artifact mapping

A loaded `TimeframeSet` carries the validated `CanonicalMetadata` attached at
the data boundary and propagates it to every timeframe series; each series
exposes explicit `candle_available_at` timestamps using its timeframe interval
and the declared timestamp convention. `run_model_with_ladder` refuses invalid
metadata before a model run begins.

`quantrule_data::CanonicalMetadata` is the typed canonical metadata record
(instrument, price/volume denomination, bar interval, timestamp convention,
adjustment policy, source version, session calendar, universe version) with
explicit `bar_bounds`, `available_at`, and `is_available` arithmetic. Data
configuration constructs and validates it before model artifacts are built; panel
sources declaring timestamp convention, adjustment policy, or session calendar
incompatible with the evaluated run are rejected before alignment.

The legacy CSV source (`Date,Open,High,Low,Close,Volume`) uses the documented
open timestamp convention and closes at `timestamp + timeframe_secs` for each
row's declared timeframe; the application service writes this convention and
the metadata from `data.json` into run provenance. Domain model provenance
records `bar_interval` as the per-row `timeframe_secs` column. Under the close
convention, `bar_start = timestamp - timeframe_secs`, `bar_end = timestamp`, and
`available_at = timestamp`; under the open convention,
`bar_start = timestamp`, `bar_end = timestamp + timeframe_secs`, and
`available_at = timestamp + timeframe_secs`. Domain model artifacts publish the
row `available_at` column and provenance metadata while maintaining the existing
frozen `price-core` bytes. New data versions may supply
explicit metadata fields; missing fields on legacy inputs are recorded as the
documented legacy convention, never silently treated as known exchange
metadata.

M1 rows are grouped into higher-timeframe buckets by `bar_start`, and a derived
bar is published with the convention's canonical timestamp (`bar_start` under
open, `bar_end` under close) and `available_at` from the same convention, so a
derived bar is never available before its last M1 input closes. Strategy context
alignment selects only bars whose `bar_end` is at or before the execution bar's
`bar_end`. Flat report `first_open_time`, `last_open_time`, and
`latest.open_time`, provenance actual-period times, and session coverage use
`bar_start`. Model bundle provenance records `timestamp_convention`; merging
bundles with different conventions fails closed.

## 5. Data splitting and allocation policy (D6 preparation)

- Chronological splits use common boundaries across the entire panel, never
  separate per-instrument boundaries.
- Every forward outcome interval crossing a validation boundary is purged;
  embargo follows the declared split design and dependence risk, not an
  arbitrary fixed percentage. The concrete default is the larger of the
  forward horizon and the declared cross-instrument lead-lag horizon plus one
  common panel bar (for 1h / 20 bars and a one-bar lag, 21 bars), recorded per
  charter before access.
- Corporate actions and futures rolls are explicit metadata decisions: each
  dataset records its adjustment policy (`raw`, `split`, `back`, or continuous
  contract) and any roll rule/calendar; a panel rejects mixed policies without
  a recorded Data Steward alignment decision.
- Model-confirmation and strategy-confirmation are separate untouched
  partitions. A strategy-confirmation partition has not influenced model
  selection, strategy construction, parameter selection, or exploratory work.
- A shared model-confirmation partition may evaluate multiple pre-registered
  model hypotheses only when the frozen family and multiplicity policy were
  declared before access.
- `docs/workflows/data-lifecycle.md` and the Data Steward record the final
  allocation before any confirmation evidence is consumed; no existing 2023
  partition is assumed sufficient for cross-asset or all 16 executable models.
