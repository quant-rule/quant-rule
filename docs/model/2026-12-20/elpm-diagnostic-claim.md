# ELPM Diagnostic Claim Definition

- Date: 2026-12-20 (UTC)
- Status: Registered historical diagnostic claim (CLM-0448); not accepted; current ownership moved to `liquidity`
- Claim type: diagnostic construct claim
- Owner model: `liquidation-pressure`
- Subject indicator: `anchored_price_activity`
- Registry claim ID: `CLM-0448`
- Model contract: [`elpm.md`](elpm.md)

## 1. Claim

`anchored_price_activity` publishes a deterministic, typical-price-allocated
histogram of converted canonical volume mass on the immutable anchored price
grid over a registered causal lookback.

The claim is descriptive. It is not a predictive claim, not an event claim, and
not eligible for strategy selection.

## 2. Definition

| Field | Value |
|---|---|
| Claim type | `diagnostic` |
| Model owner | `liquidation-pressure` |
| Target variable | `anchored_price_activity_distribution` |
| Horizon | `not_applicable` |
| Units | integer mass units |
| Evaluation population | development-only research artifacts |
| Expected direction | none |
| Minimum meaningful effect | none |
| Evaluation metric | deterministic construct and invariant verification |
| Baseline | none |
| Correction family | none; no predictive hypothesis |
| Null hypothesis | none; the construct is descriptive |
| Acceptance status | not accepted |
| Predictive status | not applicable |
| Trust grade | none |

## 3. Construct requirements

- Typical price is `(high + low + close) / 3`.
- Each eligible candle's complete converted volume mass belongs to exactly one
  lower-inclusive, upper-exclusive grid bin.
- The grid is finite, immutable, anchored at mathematical index zero, and uses
  comparison-only runtime lookup.
- The lookback is registered and complete; missing or out-of-range inputs make
  the output unavailable rather than producing a shortened window.
- Output is sparse, ordered by canonical bar and signed bin index, with unique
  keys and no zero-mass records.
- Mass conversion is deterministic, exact at the registered scale, and fails
  closed on invalid, sub-quantum, or overflowing values.

## 4. Evidence and promotion boundary

No validation result, predictive grade, accepted claim, or model baseline is
asserted by this definition. The claim may become active as a diagnostic
indicator when the registry records its construct checks. Any later predictive
claim requires a separate pre-registered claim under `ELPM-RD-001`; this
diagnostic claim cannot enter strategy selection.

## 5. Relationships

The construct shares the typical-price allocation principle with
`volume_profile`, but uses a different immutable grid, lookback, sparse output,
and no moving min-max bins. It does not reuse or modify the `volume_profile`
claim. Exact relationship records must be added during registry registration.
