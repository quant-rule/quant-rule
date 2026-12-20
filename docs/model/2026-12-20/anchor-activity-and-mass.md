# Anchored Price Activity and Mass Conversion Contracts

- Date: 2026-12-20 (UTC)
- Status: Approved development contracts
- Claim type: indicator and numerical contracts
- Parent model: [`elpm.md`](elpm.md)

## 1. `anchored_price_activity`

The shared indicator owns typical-price allocation on the immutable anchored
price grid. It publishes a typed sparse distribution over `(bar_index,
price_bin_index)` with positive integer mass. Mass fields are
`bar_index`, `window_start_bar_index`, `window_end_bar_index`, `grid_id`,
`price_bin_index`, `mass_units`, `availability`, and `unavailable_reason`.

For each completed candle, `TP = (H + L + C) / 3`; its complete converted volume
belongs to the single lower-inclusive, upper-exclusive bin containing `TP`. The
lookback window is registered independently and includes the current bar. A
window is available only when all required bars are complete, all volumes are
available and convertible, and all source typical prices lie in the finite grid.
Output is causal, deterministic, sparse, ordered by bar and signed bin index,
and never contains zero-mass or duplicate records.

The output is a new typed indicator output (Option A). Existing scalar indicator
contracts and `volume_profile` are unchanged. ELPM consumes this registered
output and does not independently recalculate allocation or accumulation.

## 2. Mass conversion

Canonical volume is `Option<f64>` interpreted as its exact stored IEEE-754
binary64 value. A registered positive integer scale `S` defines integer mass:

```text
mass_units = RoundToNearestTiesToEven(exact_binary64(volume) * S)
```

Conversion uses exact integer arithmetic, not formatted decimal text or a
floating-point rounding operation. Zero maps to zero. A positive value that
rounds to zero is rejected (`BelowQuantum`). Negative, non-finite, and
overflowing values are rejected with explicit failures. A missing value is
`Unavailable`. Conversion happens once per source candle before allocation.

The per-candle quantization error is at most `1 / (2S)`; over `N` candles the
accumulated error is at most `N / (2S)`. Conservation is exact in the resulting
integer units. Scale, quantum, integer width, and error tolerance are registered
in development configuration; the first-edition width is `u128`.

## 3. Verification

The implementation tests cover exact binary64 ties-to-even conversion, signed
zero, sub-quantum rejection, overflow, missing/unavailable input, fixed-window
causality, signed grid indexing, representative validation, sparse ordering,
duplicate exclusion, exact distribution/reading conservation, partial coverage,
and canonical CSV/NDJSON serialization.
