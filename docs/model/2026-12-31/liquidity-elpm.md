# Liquidity Domain and Estimated Liquidation Pressure — 2026-12-31 Edition

- Date: 2026-12-31 (UTC)
- Status: Current; `liquidity` owns the ELPM measurement and its derived pressure surface
- Model ID: `model:liquidity@2026-12-31`
- Registry: `2027-01-05.1`
- Claim type: model contract; no edge claim, no accepted claim, no baseline
- Supersedes the separate `liquidation-pressure` line and `model:liquidation-pressure@2026-12-20`
- Historical contracts: [`2026-12-20/elpm.md`](../2026-12-20/elpm.md), [`2026-12-20/anchor-activity-and-mass.md`](../2026-12-20/anchor-activity-and-mass.md)

## 1. Ownership and boundary

`liquidity` is one executable domain-model line. It owns the OHLCV liquidity
proxies (`close_location_volume_pressure`, `price_impact_proxy`,
`volume_per_range`, `confirmed_pivot_rejection`) and the estimated
liquidation-pressure measurement (`anchored_price_activity`). ELPM does not
observe positions, open interest, leverage, margin, or actual liquidations. It
estimates hypothetical liquidation pressure from OHLCV activity and remains an
estimate, not order-book liquidity.

The raw sparse distribution and its 80 fixed mass outputs are unchanged from
the 2026-12-20 ELPM contract. The new scalar readings and threshold event are
published on the same line; predictive claims remain pending until evidence
acceptance and no baseline is accepted by this contract.

## 2. Scalar pressure readings

Let `L(t,l,s,b)` and `R(t,l,s,b)` be the ELPM distance-band mass readings for
long and short side, leverage scenario `s`, and band `b` in `{A..G}`. The fixed
derived-reading parameters are `s = 1` (10x), near bands `A+B` (two bands), and
`threshold = 0.10`. Define exact `u128` totals:

```text
M(side,t) = sum_{b=A..G} reading(side, s=1, b)
long_near(t)  = reading(long,  s=1, A) + reading(long,  s=1, B)
short_near(t) = reading(short, s=1, A) + reading(short, s=1, B)
long_share(t)  = long_near(t)  / M(long, t)
short_share(t) = short_near(t) / M(short, t)
imbalance(t)   = short_share(t) - long_share(t)
abs_imbalance(t) = abs(imbalance(t))
```

All four outputs are null when the ELPM bar is unavailable or when total source
mass is zero. A valid zero share/imbalance is a value; an unavailable bar is
never zero. Sums use exact integer arithmetic before conversion to `f64`; the
formula uses only addition, subtraction, multiplication, division, comparison,
absolute value, and the existing registered ELPM grid transformation.

## 3. Signal event

`signal.liquidation_pressure_imbalance` (code 192, event type 3, subtype 1
threshold crossing, source 95) is a `signal` event owned by
`anchored_price_activity`:

```text
I(t) > +0.10 and I(t-1) <= +0.10  -> direction +1, reference +0.10
I(t) < -0.10 and I(t-1) >= -0.10  -> direction -1, reference -0.10
```

`primary_value` is `I(t)`. Equality with the threshold is not a cross; a missing
previous or current imbalance suppresses the event. Occurrence and availability
are the bar close of `t`; the event is causal and appended once per crossing.

## 4. Artifact

The `liquidity` artifact publishes the existing liquidity columns plus the four
derived readings, the ELPM availability/coverage metadata, the 70 fixed
pressure band columns, the 10 out-of-range accounting fields, and the separate
`distribution.ndjson` stream. When the v5 model config has no `elpm` block, the
ELPM mass columns are null, derived readings are null, and `distribution.ndjson`
is empty; existing liquidity proxies still compute normally. When an `elpm`
block is present, the 2026-12-20 conservation, coverage, ordering, and exact
`u128` serialization invariants apply unchanged.

## 5. Claims and eligibility

- `CLM-0465` (indicator `magnitude` on `liquidation_pressure_abs_imbalance`,
  forward `range_atr` at 20 bars, `model_dev`) is pending and not accepted.
- `CLM-0466` (event `direction` on `signal.liquidation_pressure_imbalance`,
  forward `barrier_net` at 20 bars, `model_dev`) is pending and not accepted.
- Historical diagnostic `CLM-0448` remains immutable and is not strategy-eligible.
- No claim or model baseline is accepted; strategy v12 still requires accepted
  A/B claims and accepted baselines. `PROGRAM-2026-12-31-01` records the
  development-only screen closure.
