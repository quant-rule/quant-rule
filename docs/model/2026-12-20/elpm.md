# Estimated Liquidation Pressure Model — Production Contract

- Date: 2026-12-20 (UTC)
- Status: Historical; superseded by the unified `liquidity` contract in [`2026-12-31/liquidity-elpm.md`](../2026-12-31/liquidity-elpm.md); original diagnostic integration record preserved
- Model: `ELPM` (16th candidate line; no production baseline)
- Claim type: model contract
- Research design: [`elpm-research-design.md`](elpm-research-design.md)
- Plan: [`elpm-production-integration.md`](../../execution-plans/2026-12-20/elpm-production-integration.md)
- Development plan: [`elpm-development.md`](../../execution-plans/2026-12-20/elpm-development.md)

## 1. Boundary

ELPM estimates directional hypothetical liquidation pressure from OHLCV
activity. It does not observe positions, open interest, leverage, margin, or
actual liquidations. All outputs are estimates and the initial line is
diagnostic. No output is strategy-eligible without an accepted claim and
baseline.

The existing 15 candidate lines and `volume_profile` are unchanged. ELPM uses
the shared `anchored_price_activity` construct with typical-price allocation.
The new line owns its configuration, artifact, claims, evidence, and baseline.

## 2. Anchored activity

For each completed candle, the entire converted volume mass belongs to the bin
containing `TP = (H + L + C) / 3`. No volume is spread across the high-low range.
A registered lookback accumulates mass on an immutable grid:

```text
A(t,k) = sum ActivityMass(i,k), i = t-N+1..t
```

A complete window is required. Missing/incomplete bars, unavailable or
unconvertible volume, or a source typical price outside the grid make the bar
unavailable; the window is never shortened. Output is sparse, ordered by signed
bin index, with zero-mass records omitted.

## 3. Mass conversion

Canonical volume is `Option<f64>`. Its exact IEEE-754 binary64 value is
multiplied by a registered positive integer scale and rounded to the nearest
integer, ties to even. Zero maps to zero. Negative, non-finite, overflowing, and
positive sub-quantum values fail explicitly; they never become zero. Conversion
happens once per candle. All downstream conservation uses `u128` mass units.

## 4. Grid

The grid is finite and anchored multiplicative with nominal multiplier `1.0025`.
Mathematical indices are signed; the anchor `1.0` has index zero and need not be
the first boundary. Registered boundaries are `B(k) = Q(A * r^k)` for the signed
range `k_min..=k_max`, generated with deterministic quantization `Q` and frozen
before evaluation. Each boundary is computed directly from the anchor with
deterministic binary64 multiplication for positive indices and one division for
negative indices, followed by one quantization; it is never quantized from a
neighbouring boundary. Bins are `[B(k), B(k+1))`; the supported domain is
`[P_min, P_max)`. Storage positions are zero-based (`j = k - k_min`) and are not
mathematical indices. The signed span is limited to at most 1,000,000
boundaries, and the anchor generation distance `max(|k_min|, |k_max|)` is
limited to 1,000,000 before allocation or iteration; a larger range is rejected.

Runtime lookup compares a quantized price with frozen boundaries. No runtime
logarithm is permitted. The representative of bin `k` is `Q((B(k)+B(k+1))/2)`
and must lie inside its own bin.

## 5. Hypothetical leverage and pressure

The five independent scenarios are 5x, 10x, 20x, 50x, and 100x. For source-bin
representative `R(k)`:

```text
P_long_raw  = R(k) * (1 - 1/L)
P_short_raw = R(k) * (1 + 1/L)
P_dest      = Q(P_raw)
```

`P_dest` determines destination bin, in/out-of-grid status, and distance band.
It is never replaced by the destination-bin representative for classification.
A destination outside the finite grid is accounted for separately and is not
clamped to an edge bin.

Each source mass maps wholly to one destination bin per side and scenario.
Scenarios are never summed. Long and short are separate.

## 6. Readings and distribution

The main artifact contains exactly 70 fixed distance-band readings:

```text
2 sides * 5 scenarios * 7 bands = 70
```

plus 10 out-of-range accounting fields, for 80 fixed mass-output fields. Other
artifact fields (identity, timestamp, availability, coverage, reference close,
window) are excluded from that count.

Distance uses the completed close `C` and quantized `P_dest`:

```text
d_long  = (C - P_dest) / C
d_short = (P_dest - C) / C
```

| Band | Definition |
|---|---|
| A | `0 < d < 1%` |
| B | `1% <= d < 2%` |
| C | `2% <= d < 5%` |
| D | `5% <= d < 10%` |
| E | `10% <= d < 20%` |
| F | `d >= 20%` |
| G | `d <= 0` |

The full in-grid distribution is a separate typed sparse output, ordered by
bar, side, scenario, then signed bin index. Its key is
`(bar_index, side, leverage, price_bin_index)` and records are unique, positive,
and duplicate-free. `pressure_mass_units` is serialized as a decimal string so
exact `u128` mass units survive JSON transport.

## 7. Availability, coverage, and conservation

Availability answers whether the complete source window can be evaluated.
Coverage answers whether every transformed destination is inside the finite
grid. They are separate.

- `available` + `complete`: all source and destination mass is in-grid.
- `available` + `partial`: readings are complete; distribution holds in-grid
  mass and out-of-range accounting holds the remainder.
- `unavailable`: readings and accounting are null, no distribution exists, and a
  reason code is published.

For every available bar, side, and scenario, in exact `u128` units:

```text
sum(in-grid distribution mass) + out-of-range mass = M(t)
sum(seven distance-band readings) = M(t)
```

Out-of-range mass is a subset of the readings and is never added again. It is
not a distance band.

## 8. Reporting and strategy boundary

The heatmap is a reporting view over the typed distribution. Browser and shell
must consume the same reporting output and must not recompute grid lookup,
leverage transforms, aggregation, or band classification. Cross-timeframe
combination is reporting-only and names its timeframe and grid sources. The
shared read API uses schema `quantrule.elpm-report/v1`; the model service flat
report embeds the summary variant under schema `quantrule.elpm-flat-report/v1`
with a `distribution.ndjson` reference and no inline distribution.

ELPM publishes three distinct code spaces registered in
`docs/registry/indicators.json`: `elpm_unavailable_reasons` (1–7),
`elpm_distribution_coverage` (1 complete, 2 partial), and `elpm_sides` (1 long,
2 short). Both clients map these codes through generated label tables; the
shell human output and browser panel never hand-code ELPM labels.

All initial outputs are diagnostic. Only accepted claims belonging to selected
model lines may enter strategy validation. No threshold-crossing event exists in
the first development version.

## 9. Invariants

| ID | Requirement |
|---|---|
| ELPM-001 | Independent 16th candidate line; existing 15 lines unchanged |
| ELPM-003 | Existing `volume_profile` remains unchanged |
| ELPM-005 | Typical-price allocation uses `(H+L+C)/3` |
| ELPM-007 | Finite anchored multiplicative grid with signed indices |
| ELPM-008 | Runtime lookup by comparison, never logarithm |
| ELPM-010 | Canonical `u128` mass units after registered conversion |
| ELPM-011 | Long/short and scenarios conserve mass independently |
| ELPM-013 | Seven mutually exclusive, exhaustive bands |
| ELPM-014 | Exactly 70 pressure readings and 80 mass-output fields |
| ELPM-015 | Distribution is a separate typed output |
| ELPM-025 | Availability and destination coverage are separate |
| ELPM-029 | Out-of-range mass is a subset of readings, never double-counted |
| ELPM-033 | Band membership uses quantized destination price |
| ELPM-035 | Anchor index, signed indices, and storage positions are distinct |

## 10. Development status

The implementation is production-registered as the 16th executable candidate
line with diagnostic-only role. Strategy selection does not expose ELPM until a
claim and baseline are accepted in separate records. Record B (`ELPM-CPR-001`)
remains incomplete, and confirmatory data is not authorized.
