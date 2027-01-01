# New OHLCV Construct Contracts and §ADR (D3, D4)

- Date: 2026-12-17 (UTC)
- Updated: 2027-01-01 for the 2027-01-07 current model edition; 2026-12-30 for the 2027-01-03 event-boundary contract; 2027-01-01 for the 2027-01-06 edition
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
- Current `volume_profile` (`model:price-core@2027-01-07`) uses a rolling 96-bar
  window and 24 equal-width price bins over `[low_min, high_max]`; a candle's
  volume is spread uniformly across every bin its high-low range overlaps, and
  a zero-range candle puts its complete volume in its typical-price bin. The
  exact current allocation, scopes, node, naked-POC, and event rules are in
  [`docs/model/2027-01-07/volume-profile-fibonacci.md`](../../model/2027-01-07/volume-profile-fibonacci.md).
  The earlier typical-price-only allocation (a candle's entire volume assigned
  to the bin containing its typical price, with no spreading) is retained for
  historical editions and for the diagnostic `balance_price` reading; it is not
  the current `volume_profile` allocation. Bin width is `(high - low) / bins`;
  `high == low` yields no profile. POC is the lowest-index bin on a tie. Value
  area starts at POC and expands to the larger adjacent bin, ties downward,
  until reaching `profile_value_area` of total volume; VAH/VAL are the
  upper/lower bin edges. Both allocations conserve volume; a zero-volume bar
  contributes nothing; missing volume makes the window unavailable. A change to
  the current allocation requires a new model-edition allocation contract.
- `signal.profile_poc_cross` uses strict `cross_up(C, POC)` and
  `cross_down(C, POC)` predicates; a close equal to POC emits nothing, and the
  direction is the side crossed into. `level.vwap_cross` uses the same strict
  crossing convention against VWAP: equality emits no cross. The sign-change
  context events `signal.vwap_slope`, `signal.obv_slope`, and
  `signal.profile_skew` publish `sign(current value)` as direction; an exact-zero
  current value is neutral direction `0`, not bearish.
- VWAP event precedence on one bar is explicit and preserved: a
  `signal.vwap_reclaim` suppresses `level.vwap_cross`; a `level.vwap_cross`
  suppresses `signal.vwap_rejection`; a `signal.vwap_rejection` suppresses
  `level.vwap_break`. `level.vwap_test` is independent and may co-occur with
  any of them. Overlap tests cover cross+reclaim, cross+rejection, and
  break+rejection.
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
- `chaikin_oscillator` is `EMA(AD, 3) - EMA(AD, 10)` using the shared
  accumulation/distribution line. `AD` seeds at `0` on the first bar only when
  that bar has a usable money-flow observation, accumulates close-location
  volume flow thereafter, and becomes `null` at and after the first zero-range
  (`high == low`) or missing-volume bar; the EMA seed and propagation never use
  a carried value across that null.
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
  elapsed and sufficient observations exist, and requires a positive finite
  resolution ATR. The near-level test uses the registered
  `model.absorption.level_atr` tolerance (0.25 ATR); a missing or zero ATR
  produces no resolution event. "Absorption" is a labelled market hypothesis
  only. Observation and resolution have separate `available_at` bars and
  never publish a future-dependent observation back in time. The response
  window, equal-highs/lows cluster tolerance, and measured-move test tolerance
  are threaded from `ExtendedConfig` into the event detectors.
- `volume_per_range` is per-bar `volume / (high - low)`; it is null only on
  missing volume or zero range and does not depend on the mean-volume window.
  `obv_slope` is `OBV - OBV[flow_window]` and first becomes available at bar
  `flow_window`.
- Model timestamp convention: `MarketStateConfig::timestamp_convention` carries
  the data boundary's `Open` or `Close` declaration into session readings,
  session events, and spec as-of selection. Under `Close`, a candle timestamp is
  the bar end, so local session clocks use `bar_start = timestamp -
  timeframe_secs`, spec as-of compares bar ends with the declared interval, and
  open/close copies of the same logical bars select the same sessions and as-of
  bars. Invalid session configurations (hours, zero opening-range/baseline/
  minimum values, or non-finite thresholds) are rejected by
  `SessionConfig::validate`, and direct computation returns safe nulls/no events
  without panicking or publishing NaN.
- Event-level registry `inputs` name active indicators a detector reads beyond
  the owning indicator's inputs (for example `signal.profile_va_breakout` reads
  `rvol`, and `level.high_activity_limited_progress_test` reads `volume_profile`
  for POC). They enter the model indicator closure and dependency fingerprint.
  Scoped domain artifacts publish only their owned event codes and never emit
  legacy absorption events 50–52.
- `confirmed_pivot_rejection`: evaluate the latest confirmed major pivot high
  and the latest confirmed major pivot low independently. A high wick above the
  high pivot that closes back below it within ATR is `-1` (event 171); a low
  wick below the low pivot that closes back above it within ATR is `+1` (event
  172). When both predicates hold on one bar, the bearish high rejection takes
  precedence and only event 171 is published. "Liquidity sweep" is a labelled
  hypothesis; no claim asserts stop orders or liquidity consumption.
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
