# Multi-Model Domain Contracts

- Date: 2026-12-17 (UTC)
- Status: Current for Phase 0/1 contracts and the `trend`/`volatility` vertical slice
- Model portfolio contract: [`docs/architecture/model-portfolio.md`](../../architecture/model-portfolio.md)
- Registry: [`docs/registry/indicators.json`](../../registry/indicators.json), version `2026-12-13.1`
- Current legacy model: `model:price-core@2026-12-13` (frozen; accepted baseline `MODEL-2026-12-15-01` unchanged)
- Claim type: Behaviour Claim / architecture contract

## 1. Contract boundaries

Four contracts are distinct, sharing only identity and provenance metadata:

| Contract | Owns | Does not own |
|---|---|---|
| Indicator | Formula, inputs, parameters, units, warm-up, numerical behaviour, dependencies, causal availability, reconstruction methodology | Hypothesis, minimum effect, correction, grade, acceptance |
| Event | Trigger condition, occurrence anchor, confirmation requirement, lifecycle, `available_at` | Research/evidence fields, future outcome data |
| Claim | Owner model, type, target, horizon, expected effect, evaluation population, hypothesis, minimum meaningful effect, source binding, primitive family, composition policy, preregistration reference | Model runtime values, grades, measured results, acceptance |
| Evidence | Claim reference, sample/cohort counts, measured results, uncertainty, controls, correction family/method, corrected thresholds, grade, validator record, partition keys, append-only history | Formula or parameter authority, runtime model output |

Validator decisions and human baseline acceptance are separate immutable
governance records. Changing acceptance never edits an evidence record.

A model runtime artifact publishes readings, states, events, levels, and
provenance only. It never embeds evidence, grades, or acceptance status.

## 2. Canonical OHLCV input contract

Permitted numerical inputs are OHLCV observations only. Permitted deterministic
metadata: instrument identity, price and volume denomination, exact bar interval
(`bar_start`, `bar_end`), timestamp convention, explicit `available_at`,
adjustment policy (raw/split/back/continuous), source version, and session
calendar/timezone. News, fundamentals, order books, individual trades, macro
releases, sentiment, and unregistered external data are forbidden predictive
inputs.

A completed candle is not usable before its explicit `available_at`; that value
is never inferred from an undocumented timestamp convention. Multi-timeframe
and panel consumers use the same canonical bar identity and no forward fill.
Cross-asset alignment requires a point-in-time policy for timestamp convention,
availability, exchange calendars, missing observations, staleness, universe
membership, and corporate-action/futures-roll treatment.

The vertical slice reads existing canonical candle data and preserves its
timestamp/availability fields; it adds no data source and no ingestion change.

## 3. Causal availability and construct semantics

- Every event/reading carries `occurred_bar_index`/`event_time` and
  `available_bar_index`/`available_at` separately; future bars never alter an
  earlier value.
- Confirmed pivots, swing structure, BOS/CHOCH, trendlines, equal highs/lows,
  supply/demand zones, Fibonacci levels, chart patterns, and rejection/sweep
  events become available only at confirmation.
- Ichimoku spans (Senkou forward, Chikou backward) use calculation availability,
  never displayed chart coordinates.
- Intrabar target/invalidation ambiguity returns unknown/ambiguous unless a
  pre-registered conservative rule resolves it.
- Historical/extreme risk indicators are named as historical constructs; they
  are never forward tail forecasts.
- Time-of-day and calendar baselines specify reference window, eligible count,
  minimum sample, rolling/expanding mode, holiday/missing-session treatment, and
  earliest availability. Deterministic calculation does not imply statistical
  independence from historical sample selection.
- `close_location_volume_pressure` measures signed close-location × volume /
  total volume, not order-flow imbalance. `high_activity_limited_progress` is an
  observation pattern with a separate later resolution event; “absorption” is a
  labelled hypothesis. `confirmed_pivot_rejection` is an observed pivot
  rejection; “liquidity sweep” is a hypothesis. No claim asserts order-book
  liquidity, stop-triggered orders, or actual executed absorption.
- Reconstructed VWAP/volume-profile claims name the reconstructed OHLCV measure
  and its allocation methodology, not trade-level volume distribution.

## 4. Vertical slice model bindings

The build-generated catalog maps active registry entries to candidate lines by
taxonomy. The executable `trend` and `volatility` models publish closed slices:

| Model | Bound indicator definitions | Reading columns | Owned events |
|---|---|---|---|
| `trend` | `ema`, `macd`, `adx`, `dmi` | base bar identity + `ema_fast`, `ema_mid`, `ema_slow`, `ema_stack`, `macd_line`, `macd_signal`, `macd_histogram`, `macd_state`, `macd_histogram_state`, `adx`, `adx_regime`, `adx_slope`, `di_plus`, `di_minus`, `di_state` | 7 active events owned by those indicators |
| `volatility` | `atr`, `context`, `atr_term`, `range_expansion`, `mar`, `keltner`, `volatility_asymmetry` | base bar identity + `atr`, `atr_ratio`, `rvol_ratio`, `context_code`, `extended_atr_ratio`, `atr_slope`, `vol_regime`, `range_expansion`, `mar_fast`, `mar_slow`, `mar_ratio`, `keltner_upper`, `keltner_lower`, `keltner_position`, `upside_share`, `volatility_asymmetry` | 17 active events owned by those indicators |

Base bar identity columns are `timeframe_secs`, `bar`, `timestamp`, `open`,
`high`, `low`, `close`, `volume`. A domain artifact includes `active_events`
for its owned events and provenance `model_portfolio` metadata (line, area,
indicator bindings, owned event codes, computation dependencies). Prior
`price-core` artifacts remain the full bundle.

## 5. Evidence grading and future research

The central evidence rubric is common across model families: construct
definition/causality/availability, sample/coverage/power, practical effect size,
uncertainty/lower bound, controls/dependence, multiplicity correction,
replication/stability, reproducibility, validator record, and human acceptance.
Numerical thresholds are metric- and construct-specific and frozen before
outcomes. Grade A/B never implies statistical independence between models.

Plan phases beyond this slice remain gated: no new indicator is added, no
claim or baseline is accepted, no confirmation data is opened, and no production
migration from `price-core` occurs.

## 6. Verification

- `crates/quantrule-model/build.rs` generates model ownership/dependency tables
  from `docs/registry/indicators.json`.
- `crates/quantrule-model/src/portfolio.rs` tests 15 candidate lines, ownership
  completeness (52 indicators, 154 active events), dependency propagation, and
  closed artifact slices.
- `crates/quantrule-app/src/artifact/model_bundle/domain_tests.rs` tests
  trend/volatility isolation, provenance separation, determinism, and unchanged
  `price-core` bundle shape.
- `crates/quantrule-backtest/build.rs` emits `owner_model` with every compiled
  claim; `quantrule.strategy/v12` tests enforce selected owner/model identity.
