# Trend and Volatility NEW Indicator Contracts

- Date: 2026-12-17 (UTC)
- Status: Current
- Registry: `2027-01-04.1` (entries introduced in the 2026-12-17 registry revision)
- Claim type: Behaviour Claim / model contract
- Portfolio contracts: [`multi-model-contracts.md`](multi-model-contracts.md), [`model-portfolio.md`](../../architecture/model-portfolio.md)
- ADR: [`bollinger-mad.md`](../../adr/2026-12-17/bollinger-mad.md)
- Program: `PROGRAM-2026-12-17-01` (`trend` TR-09/TR-10, `volatility` VO-09/VO-10)

## 1. Shared rules

Inputs are completed canonical OHLCV candles only. All calculations run in
ascending bar order with fixed accumulation order; no value at or before bar
`t` depends on a bar later than `t`. A missing measurement is null, never zero.
Availability is bar `t` only when all required historical inputs are known;
events occur and become available on the closed bar that satisfies the rule.
Fixed constants are registered as non-configurable parameters.

## 2. `supertrend`

- Taxonomy/role: `trend` / `signal`; owner model `trend`.
- Fixed parameters: ATR uses the configured `atr` reading (default 14);
  multiplier `3.0`.
- Inputs: published `atr14`, candle high, low, close.
- Formula when ATR is available:
  - `hl2 = (high + low) / 2`
  - `basic_upper = hl2 + 3 * atr`, `basic_lower = hl2 - 3 * atr`
  - `final_upper_t = basic_upper_t` if no prior final upper, or
    `basic_upper_t < final_upper_(t-1)`, or `close_(t-1) > final_upper_(t-1)`;
    otherwise `final_upper_(t-1)`
  - `final_lower_t = basic_lower_t` if no prior final lower, or
    `basic_lower_t > final_lower_(t-1)`, or `close_(t-1) < final_lower_(t-1)`;
    otherwise `final_lower_(t-1)`
  - initial direction is `+1` when `close >= hl2` else `-1`; thereafter `+1`
    remains until `close < final_lower` flips it to `-1`, and `-1` remains until
    `close > final_upper` flips it to `+1`
  - `supertrend = final_lower` when direction `+1`, else `final_upper`.
- Outputs: `supertrend`, `supertrend_direction` (`+1`/`-1`).
- Availability: first bar with a published ATR; no output before it.
- Event `signal.supertrend_flip` (code 159, signal subtype 3, source 61):
  emitted once on the bar where direction changes from a prior available
  direction; direction is the new direction, primary value is `supertrend`.

## 3. `ichimoku`

- Taxonomy/role: `trend` / `signal`; owner model `trend`.
- Fixed parameters: conversion 9, base 26, span B 52, displacement 26.
- Inputs: high, low, close.
- Formula:
  - `tenkan = (highest(high, 9) + lowest(low, 9)) / 2`
  - `kijun = (highest(high, 26) + lowest(low, 26)) / 2`
  - `span_a_raw = (tenkan + kijun) / 2`
  - `span_b_raw = (highest(high, 52) + lowest(low, 52)) / 2`
  - causal cloud at bar `t` uses the raw spans computed at `t - 26`:
    `cloud_upper = max(span_a_raw_(t-26), span_b_raw_(t-26))`,
    `cloud_lower = min(...)`; no future span is read before calculation.
- Outputs: `ichimoku_tenkan`, `ichimoku_kijun`, `ichimoku_cloud_upper`,
  `ichimoku_cloud_lower`.
- Availability: tenkan at bar 8, kijun at bar 25, cloud from bar 77 (52-bar
  span history plus 26-bar displacement).
- Event `signal.ichimoku_cloud_break` (code 160, signal subtype 18, source 62):
  first close above `cloud_upper` after a close at or below `cloud_upper`
  (`+1`) or first close below `cloud_lower` after a close at or above
  `cloud_lower` (`-1`); primary value is the crossed cloud boundary, reference
  value is close.

## 4. `bollinger_bands` (MAD envelope)

- Taxonomy/role: `volatility` / `signal`; owner model `volatility`.
- Fixed parameters: window 20, deviations 2.0.
- Inputs: close.
- Formula (rule-purity ADR):
  - `middle = SMA(close, 20)`
  - `mad = mean(abs(close_i - middle), i in trailing 20 bars)`
  - `upper = middle + 2 * mad`, `lower = middle - 2 * mad`
  - `bandwidth = (upper - lower) / middle`, null when `middle == 0`.
  - No square root or standard deviation is used; see the MAD ADR.
- Outputs: `bollinger_middle`, `bollinger_upper`, `bollinger_lower`,
  `bollinger_bandwidth`.
- Availability: bar 19 onward; bandwidth additionally requires non-zero middle.
- Event `signal.bollinger_breakout` (code 159, signal subtype 18, source 63):
  close above `upper` after prior close at or below `upper` (`+1`) or close
  below `lower` after prior close at or above `lower` (`-1`); primary value is
  the crossed band, reference value is close.

## 5. `chaikin_volatility`

- Taxonomy/role: `volatility` / `context`; owner model `volatility`.
- Fixed parameters: EMA period 10, ROC period 10.
- Inputs: high, low.
- Formula:
  - `range_t = high_t - low_t`
  - `ema_range` = EMA of `range` with SMA seed over 10 bars and
    `alpha = 2 / (10 + 1)`
  - `chaikin_volatility = 100 * (ema_range_t - ema_range_(t-10)) /
    ema_range_(t-10)`, null when the denominator is zero.
- Outputs: `chaikin_volatility`.
- Availability: bar 19 onward (10-bar EMA seed at bar 9 plus 10-bar ROC).
- Events: none.

## 6. Model bindings

`trend` artifact columns add `supertrend`, `supertrend_direction`, and the four
`ichimoku_*` readings; `volatility` adds the four `bollinger_*` readings and
`chaikin_volatility`. New event rows are owned by `trend` and `volatility`.
The legacy `readings.csv` header remains unchanged; domain-only header
extensions publish the new measurements. The `model:price-core@...` legacy
run path disables this additive wave gate so its published readings and events
stay on the frozen price-core surface (2026-12-13; current edition `model:price-core@2027-01-05`); candidate domain model identities enable
it.
