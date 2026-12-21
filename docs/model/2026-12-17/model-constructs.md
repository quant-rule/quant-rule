# New OHLCV Construct Contracts and §ADR (D3, D4)

- Date: 2026-12-17 (UTC)
- Status: Current construct contract (D3/D4 decisions recorded and implemented)
- Claim type: model contract
- Related: [`claim-contract.md`](claim-contract.md), [`canonical-ohlcv.md`](../../config/2026-12-17/canonical-ohlcv.md)

## 1. D3 — `price_impact_proxy`

Selected construct: `P_t = (abs(close_t - close_(t-1)) / ATR_t) / RVOL_t`, where
`RVOL_t = volume_t / mean(volume, fast_window)` with the existing `rvol_fast`
configuration (window 5). Output is unbounded non-negative in dimensionless ATR
per relative-volume unit. Null when `ATR_t`, `volume_t`, or the fast mean is
missing or non-positive; a zero-volume bar yields null (never division by zero);
a zero range with positive volume yields `0.0`. It measures relative price
displacement per unit of relative activity from OHLCV only. It is not actual
market impact, order-book liquidity, or a fitted coefficient.

## 2. D4 — reconstructed VWAP and volume profile

- Existing `vwap` is a rolling 24-bar typical-price `(H+L+C)/3` volume-weighted
  average; its MAD bands use mean absolute deviation. No trade-level VWAP is
  claimed.
- Existing `volume_profile` uses a rolling 96-bar window and 24 equal-width
  price bins over `[low_min, high_max]`; a candle's entire volume is allocated
  to the bin containing its typical price (no spreading across the candle
  range). Bin width is `(high - low) / bins`; `high == low` yields no profile.
  POC is the lowest-index bin on a tie. Value area starts at POC and expands to
  the adjacent bin with larger volume, breaking ties downward, until reaching
  `profile_value_area` of total volume; VAH/VAL are the upper/lower bin edges.
  Volume is conserved by assigning all volume to one bin; a zero-volume bar
  contributes nothing; missing volume makes the window unavailable. These
  rules are frozen and a change requires a new allocation contract.
- `signal.profile_poc_cross` uses strict `cross_up(C, POC)` and
  `cross_down(C, POC)` predicates; a close equal to POC emits nothing, and the
  direction is the side crossed into.
- `anchored_vwap` starts at the latest confirmed major pivot anchor and uses
  the same typical-price allocation from the anchor bar through the current
  bar; null until a confirmed anchor is available and the window has positive
  complete volume.

## 3. Shared construct semantics

- `stochastic`, `tsi`, and `force_index` use the shared recursive EMA with an
  SMA seed over the first `period` consecutive available values after leading
  warm-up nulls; earlier bars are null. The seed and propagation are causal and
  deterministic, and a later null ends that series instead of inventing values
  across a missing region.
- The scoped `session` artifact publishes the registered
  `signal.opening_range_extension` event alongside the opening-range breakout
  and fade events; other spec-only session diagnostics remain outside the
  coupled event batch.
- `close_location_volume_pressure`: signed
  `(2 * (close - low) / (high - low) - 1) * volume / mean(volume, 5)`,
  zero-range -> null, missing volume -> null. The denominator is the causal
  five-bar relative-volume baseline (not a trade-level total-volume share);
  this is the frozen normalization for the OHLCV proxy. It is candle
  directional volume pressure, not order-flow imbalance, bid/ask
  supply-demand, limit orders, cancellations, or queue changes.
- `high_activity_limited_progress`: observation event when relative volume is
  high and bar range / ATR is compressed with documented close position; the
  resolution event is published only after the declared response window has
  elapsed and sufficient observations exist. "Absorption" is a labelled market
  hypothesis only. Observation and resolution have separate `available_at`
  bars and never publish a future-dependent observation back in time.
- `confirmed_pivot_rejection`: wick beyond a confirmed pivot extreme followed
  by a close back inside within ATR. "Liquidity sweep" is a labelled hypothesis;
  no claim asserts stop orders or liquidity consumption.
- `historical_extreme_range_ratio`: current range divided by its historical
  extreme range over the trailing window; a historical description, never a
  forward tail forecast. Risk claims target forward adverse movement separately.
- `adverse_close_streak`: consecutive adverse close changes; never losing
  trades.
- `time_of_day_baseline`, `calendar_seasonality_baseline`, `rvol_time_of_day`:
  reference window 20 eligible historical same-slot observations, minimum 10,
  rolling (not expanding), prior completed bars only, missing/holiday sessions
  skipped without substitution, earliest availability after 10 eligible prior
  observations. `rvol_time_of_day` uses UTC time-of-day slots
  (`timestamp mod 86400` over completed bars); `time_of_day_baseline` and
  `calendar_seasonality_baseline` use the configured session timezone clock.
  Deterministic calculation does not imply statistical independence from the
  historical sample selection.
- `equal_highs_lows`, `measured_move_targets`, `chart_pattern`: structural
  confirmations use confirmed pivots only; `available_at` is the confirmation
  bar, never a displayed or retrospective chart coordinate. A
  `measured_move_target_state` of `2` is ambiguous: the bar touched both the
  target and the invalidation origin, including equality at the origin, so
  OHLCV cannot order them and no hit event is emitted.

## 4. Narrow numerical ADRs

- `bollinger_bands` uses MAD, not standard deviation: accepted 2026-12-17 ADR.
- `choppiness_index` uses `log10`; the narrow ADR
  [`choppiness-log.md`](../../adr/2026-12-17/choppiness-log.md) authorizes only
  this reading's log operation through a fixed rational approximation with a
  golden fixture; no other signal-path use of log is permitted.
