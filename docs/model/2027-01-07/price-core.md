# price-core — Flat Measurement Model (2027-01-07 Edition)

- Date: 2027-01-07 (UTC)
- Model ID: `model:price-core@2027-01-07`
- Registry at model freeze: `2027-01-07.1`
- Supersedes: `model:price-core@2027-01-06` (historical contract:
  [`2027-01-06/price-core.md`](../2027-01-06/price-core.md))
- Contract: [`identity-and-naming.md`](../../architecture/identity-and-naming.md)
- Claim type: model contract; no edge claim.

## 1. Scope

`model:price-core@2027-01-07` is the flat per-timeframe measurement model. It
publishes readings, states, confirmed levels, event records, progression legs,
and context for every configured timeframe. The model is one bundle; momentum,
volatility, and risk are measurement families inside it, not separate model
artifacts.

Every published indicator and event carries one typed claim. The claim types are
`direction`, `magnitude`, `risk`, `context`, `structure`, and `diagnostic`;
direction is one type, not the model's definition. The contract is
[`typed-claims.md`](../2026-12-14/typed-claims.md).

A family is a taxonomy group. The strategy may read any subset of the coupled
model's published `signal` and `context` events and states. A diagnostic never
enters a decision. The London opening-range breakout (`signal.opening_range_breakout`,
133), fade (`signal.opening_range_fade`, 134), and extension
(`signal.opening_range_extension`, 178) are coupled `signal` events. All other
cross-asset and session events remain spec-only diagnostics: they are computed
by a staged spec run and are not part of the coupled batch, so a strategy cannot
name them. The model publishes numbers; the shell maps numbers to words.

## 2. Families

| Family | Indicators | Role boundary |
|---|---|---|
| Momentum | `momentum`, `rsi` | Momentum readings and signal events |
| Volatility | `atr`, `context`, `atr_term`, `range_expansion`, `mar`, `keltner`, `volatility_asymmetry` | Volatility context; `mar` is diagnostic |
| Risk | `downside_risk`, `drawdown_atr` | Market-path risk; context, not account risk |
| Existing | trend, structure, progression, volume, participation, flow, price action, path, cross-asset, session, calendar | Volume profile and Fibonacci were revised in 2026-12-30 and corrected through 2027-01-02; the 2027-01-03 edition corrected VWAP, OBV, and profile-sign event boundaries; the 2027-01-04 edition corrects CMF cross direction and numeric-target measured-move identity; the 2027-01-05 edition requires value-area re-entry close inside `[VAL, VAH]` and publishes crossed boundary/band primary with close reference for Ichimoku and Bollinger events; the 2027-01-06 edition checks retest invalidation before the missing/zero-ATR guard, uses side-specific ELPM denominators, and preserves distinct primary values/availability in event deduplication; the 2027-01-07 edition makes `chaikin_oscillator` null at and after the first zero-range or missing-volume bar through the shared AD line and evaluates `confirmed_pivot_rejection` against the latest confirmed major high and low independently with high rejection precedence on a same-bar tie; the diagnostic `balance_price` family remains; the London opening-range breakout/fade/extension are coupled signals, other session events are spec-only diagnostics |

Account risk — position size, exposure, per-trade risk, and the drawdown limit —
stays in execution and portfolio. It is not a model reading.

## 3. Momentum

### 3.1 Reading

```text
roc[t]              = close[t] / close[t-n] - 1
momentum_atr[t]     = (close[t] - close[t-n]) / atr[t]
momentum_atr_slope[t] = (momentum_atr[t] - momentum_atr[t-k]) / k
```

`n = 20`, `k = 3`. `roc` is available after `n + 1` closed bars. `momentum_atr`
also needs an available, positive ATR. A missing denominator publishes `None`.
`momentum_atr_slope` needs both values at `t` and `t-k`, so its first available
bar is `n + k + 1` closed bars.

### 3.2 Events

| Event | Code | Condition | Direction | Primary / reference |
|---|---:|---|---|---|
| `signal.momentum_zero_cross` | 151 | `sign(roc[t]) != sign(roc[t-1])`, both signs non-zero and both values available | sign of `roc[t]` | `roc[t]` / `0.0` |
| `signal.momentum_threshold` | 152 | `abs(momentum_atr[t]) >= 1.0` and `abs(momentum_atr[t-1]) < 1.0` | sign of `momentum_atr[t]` | `momentum_atr[t]` / `±1.0` |
| `signal.momentum_slope_flip` | 153 | `sign(slope[t]) != sign(slope[t-1])`, both available | sign of `slope[t]` | `slope[t]` / `0.0` |

The events are `signal`. They are appended at the bar on which they become
knowable; no later bar changes them. A zero `roc` side is not a cross: the
zero-cross event requires both signs to be non-zero, so a transition to or from
exactly zero does not emit. The parameter defaults are fixed:
`model.momentum.window = 20`, `model.momentum.threshold_atr = 1.0`,
`model.momentum.slope_bars = 3`.

## 4. Volatility asymmetry

### 4.1 Reading

```text
upside_share[t] = sum(max(0, close[i] - close[i-1])) / sum(abs(close[i] - close[i-1]))
                  over the last n close-to-close changes
volatility_asymmetry[t] = upside_share[t] - 0.5
```

`n = 20`. A flat window has a zero denominator and publishes `None`; it is not a
fabricated 0.5. The reading is available after `n + 1` closed bars.

### 4.2 Events

| Event | Code | Condition | Direction | Primary / reference |
|---|---:|---|---|---|
| `signal.volatility_asymmetry_high` | 154 | `cross_up(upside_share, 0.65)` | `0` | `upside_share` / `0.65` |
| `signal.volatility_asymmetry_low` | 155 | `cross_down(upside_share, 0.35)` | `0` | `upside_share` / `0.35` |

The events are `context`, not `signal`. They condition a momentum decision but
never predict direction alone. The parameters are fixed:
`model.volatility_asymmetry.window = 20`, `upper = 0.65`, `lower = 0.35`.

## 5. Downside risk

### 5.1 Reading

```text
downside_risk[t] = mean(max(0, close[i-1] - close[i])) / atr[t]
                   over the last n close-to-close changes
risk_regime[t]   = 1 low    when downside_risk <= 0.5
                   2 normal when 0.5 < downside_risk < 1.0
                   3 high   when downside_risk >= 1.0
```

`n = 20`. The reading needs an available, positive ATR. A flat window with a
positive ATR measures `0.0`; a missing ATR publishes `None`.

### 5.2 Events

| Event | Code | Condition | Direction | Primary / reference |
|---|---:|---|---|---|
| `signal.risk_expansion` | 156 | `cross_up(downside_risk, 1.0)` | `0` | `downside_risk` / `1.0` |
| `signal.risk_contraction` | 157 | `cross_down(downside_risk, 0.5)` | `0` | `downside_risk` / `0.5` |
| `signal.risk_regime_change` | 158 | `risk_regime[t] != risk_regime[t-1]`, both available | `0` | current regime / previous regime |

The events are `context`. `drawdown_atr` remains a context reading and moves to
the `risk` taxonomy; its code, source, events, and behavior are unchanged. Its
parameter keeps the historical name `model.path.window`; the name records the
path-window definition, not its taxonomy. The risk parameters are fixed:
`model.risk.window = 20`, `model.risk.expansion_atr = 1.0`,
`model.risk.contraction_atr = 0.5`.

## 6. Balance price and derived constructs (diagnostic)

### 6.1 Base reading

```text
TP_i = (H_i + L_i + C_i) / 3 over the last n = 96 closed bars
low = min(low_i), high = max(high_i), width = (high - low) / bins, bins = 24
V_j = sum(V_i where TP_i lies in bin j), total = sum(V_j)
b = min j with sum_{k<=j} V_k >= total / 2
balance_price[t] = low + (b + 0.5) * width
```

`balance_price` is the volume-weighted median bin center of the rolling profile.
It reuses the frozen profile allocation: a candle's complete volume is assigned
to the bin containing its typical price, a zero-volume bar contributes nothing,
and volume is conserved. It is `None` when the window is shorter than 96 bars,
any required volume is missing, total volume is not positive, or the window
range is flat (`high <= low`). Missing is never zero. The lowest bin index wins
an exact-half tie. It is available at the close of the 96th complete bar and is
causal thereafter.

### 6.2 Derived readings

All seven derived readings are outputs of the diagnostic `balance_price`
indicator. Let `atr` be the positive ATR14 value at `t`; where a formula needs
`atr`, a missing or non-positive ATR publishes `None`.

| Reading | Formula | Availability / null rule |
|---|---|---|
| `balance_price_displacement_atr` | `(close[t] - balance_price[t]) / atr[t]` | `None` when `balance_price` or positive ATR is missing |
| `balance_price_reclaim_signal` | `+1` when `close[t-1] <= balance_price[t-1]` and `close[t] > balance_price[t]`; `-1` when `close[t-1] >= balance_price[t-1]` and `close[t] < balance_price[t]`; null otherwise | needs both consecutive `balance_price` values; no ties or non-cross bars emit |
| `balance_price_migration_atr` | `(balance_price[t] - balance_price[t-n]) / atr[t]`, `n = 20` | `None` when either endpoint or positive ATR is missing; needs 20 further closed bars |
| `balance_price_compression_atr` | `-abs(balance_price[t] - balance_price[t-n]) / atr[t]` | same as migration; higher means more stable |
| `abs_balance_price_displacement_atr` | `abs(close[t] - balance_price[t]) / atr[t]` | `None` when `balance_price` or positive ATR is missing |
| `balance_price_upper_stretch_atr` | `max(0, (close[t] - balance_price[t]) / atr[t])` | `None` when `balance_price` or positive ATR is missing |
| `balance_price_poc_relation` | `sign(POC[t] - balance_price[t])`: `+1`, `-1`, or `0` | `None` when either `POC` or `balance_price` is missing |

The migration lookback is fixed at `model.balance_price.migration_bars = 20`.
The readings inherit `model.profile.window = 96` and `model.profile.bins = 24`.
They are `None` before the base profile is available and are causal at bar close.

### 6.3 Event

| Event | Code | Condition | Direction | Primary / reference |
|---|---:|---|---|---|
| `level.balance_price_test` | 179 | previous close `> balance_price`, close `> balance_price`, and `abs(low - balance_price) <= 0.25 * ATR`; or previous close `< balance_price`, close `< balance_price`, and `abs(high - balance_price) <= 0.25 * ATR` | `+1` for the upper (approached-from-above) test; `-1` for the lower mirror | close / `balance_price` |

The event requires an available `balance_price` and an available positive ATR.
It uses closed-bar OHLC and the published readings only and makes no intrabar
ordering assumption. `occurred_bar_index` and `available_bar_index` are both the
test bar; the record is appended once at that bar's close. The tolerance is
fixed at `model.balance_price.test_atr = 0.25` and is inclusive. Equality with the
level is not an approach side and emits no event.

### 6.4 Role and boundary

The `balance_price` indicator and `level.balance_price_test` event are both
`diagnostic`: their claims are diagnostic, not accepted, and not strategy-readable.
The constructs publish descriptive equilibrium and test records; they do not
claim realized price, order-flow balance, an edge, or a baseline. Existing
published readings and events are unchanged by this edition.

## 7. No double counting

`momentum_atr` uses ATR, `downside_risk` uses ATR, and `volatility_asymmetry`
uses returns. They are correlated. A strategy names each event it uses once and
does not count a correlated event as a second independent vote. Risk and
volatility events are filters, never the sole entry signal.

## 8. Availability and causality

Every reading is a pure function of the closed candles up to the current bar.
A confirmed pivot, a divergence, and every event record use the occurrence and
availability bars separately. No future value reaches an earlier bar. The event
history is bounded at 1,024 records per timeframe; the published windows are
smaller than the bound.

## 9. Numeric contract

The signal path uses addition, subtraction, multiplication, division,
comparison, `abs`, `sign`, and rounding only. It uses no square root, logarithm,
percentile, fitted coefficient, regression, or machine-learning model. A missing
measurement is `None` with an unavailable reason; it is never zero. A measured
zero is a value.

## 10. Registry at model freeze (2027-01-07.1)

The counts below are the registry snapshot that accompanied the frozen
`model:price-core@2027-01-07` identity at registry version `2027-01-07.1`.
Current counts and code ranges are in
[`docs/registry/README.md`](../../registry/README.md) and
[`docs/registry/indicators.json`](../../registry/indicators.json).

| Item | Count |
|---|---:|
| Indicators | 88 |
| Active events | 188 |
| Validation claims | 466 |
| Parameters | 169 |

The registry is [`docs/registry/indicators.json`](../../registry/indicators.json).

## 11. Validation boundary

The families are measurement claims, not accepted edge. The momentum and opening-range
signal events are registered with `predictive_status: pending`; the volatility
and risk events are context claims, not directional claims. The model change has
causality, determinism, golden, property, and edge tests. The Quant Validator
record covers the implementation and the absence of an edge claim; model
baseline acceptance is a separate human decision.

The validation boundary is claim-type-aware. A signal event is not
automatically a directional claim; a `participation`, `volatility`, or
`structure` claim is evaluated against its own target. The full contract is
[`typed-claims.md`](../2026-12-14/typed-claims.md) and the registry claims are in
[`validation.json`](../../registry/validation.json).

## 12. Edition changes since 2026-12-13

`model:price-core@2026-12-24` froze the corrected implementation and kept the
same premise and families. It carried these audited contract corrections:

- DI readings become available at the configured DI period while ADX still
  requires twice the period; `volume_per_range` is independent of the
  close-location/impact gate; `obv_slope` starts at its first causal window.
- MACD zero-cross detection does not require the signal EMA to be available;
  high-activity resolution and level tests reject missing/non-positive ATR and
  use the configured absorption/equal-highs tolerances.
- VWAP overlap precedence is explicit and deterministic; scoped domain models
  publish only events they own, with event-level dependency inputs in the
  closure and dependency fingerprint.
- The Close timestamp convention, session validation, session/calendar
  baselines, opening-range extension flat guard, configured wick threshold,
  and the `close_location_volume_pressure`/`volume_per_range` separation were
  part of that edition. Registry version `2026-12-24.1` bumped the
  implementation revisions of the changed indicators and events.

`model:price-core@2026-12-25` freezes the 2026-12-25 audit correction set under
the same premise and families:

- `opening_range_extension` is `None` until the configured opening-range window
  is complete, so a partial opening range cannot publish an extension.
- `measured_move_target_state` is sticky per confirmed target identity across
  bars and `signal.measured_move_target_hit` is emitted once for that target.
- `signal.tsi_cross` and `signal.force_index_cross` require strict opposite
  signs; an exact-zero new value emits no directional event.
- `equal_highs_lows` and `level.equal_highs_lows_test` use registered
  `model.band.atr`; the unregistered tolerance field is removed.
- `signal.profile_va_breakout` is suppressed when `rvol20` is unavailable
  instead of substituting `0.0`.

Registry version `2026-12-25.1` bumps the implementation revisions of the
changed indicators and events. The accepted model baseline
`MODEL-2026-12-25-01` revalidates the magnitude claim set on this edition and
supersedes `MODEL-2026-12-24-01`; the strategy and portfolio tiers remain
without accepted baselines.

`model:price-core@2026-12-28` freezes one diagnostic addition under the same
premise and families:

- `balance_price` (indicator code 88, taxonomy `volume`, role `diagnostic`)
  publishes the volume-weighted median bin center of the 96-bar/24-bin rolling
  profile using the frozen typical-price allocation. It has no events and no
  new parameter and is not strategy-readable.
- Registry version `2026-12-28.1` adds the indicator and diagnostic claim
  `CLM-0449`; existing indicators, events, and published values are unchanged.
- No realized-price proxy or metrics layer is added. The accepted baseline
  `MODEL-2026-12-25-01` remains historical for `model:price-core@2026-12-25`;
  no baseline is accepted for this edition.

`model:price-core@2026-12-29` froze the diagnostic `balance_price` derived
constructs: the indicator gained seven derived readings and diagnostic
`level.balance_price_test` (code 179); registry `2026-12-29.1` added two fixed
parameters and claim `CLM-0450`, all diagnostic and not strategy-readable.

`model:price-core@2026-12-30` froze the range-aware volume-profile and multi-leg
Fibonacci Model Change:
- `volume_profile` (12): range-aware allocation (typical-price bin for a
  zero-range bar), rolling/London-session/composite scopes, HVN/LVN including a
  qualifying POC, bounded naked POCs, and seven new events.
- `fibonacci` (48): confirmed primary/secondary legs, 1.272/1.618/2.618
  extensions, lifecycle invalidation with null levels, confluence, and five new
  events.
- Registry `2026-12-29.2` added claims `CLM-0451`..`CLM-0462`; all remained
  `pending` and no baseline was accepted. Prior editions and accepted baselines
  remain frozen history.

## 13. Volume profile, Fibonacci, and event-boundary remediation

Exact formulas, parameters, availability, outputs, events, lifecycle, session rules, and edge cases are in [`volume-profile-fibonacci.md`](volume-profile-fibonacci.md).
- `2026-12-31` fixed Fibonacci leg-identity event state and added pending claims `CLM-0463`..`CLM-0464`; `2027-01-01` evaluates previous-bar band occupancy with the previous bar's ATR and expires reaction/break episodes through missing or non-positive ATR; `2027-01-02` makes `signal.profile_session_va_acceptance` emit once per streak and clarifies `signal.fib_reaction` is one per retracement test.
- Measured-move target identity is the numeric target price; `level.measured_move_target_test` emits on a new target or prior state != 1.
- `2027-01-03` makes `level.vwap_cross` strict (equality is not a cross; direction is the side crossed into) and publishes neutral direction `0` on the exact-zero transitions of `signal.vwap_slope`, `signal.obv_slope`, and `signal.profile_skew`, matching `signal.macd_histogram_slope_flip`.
- Registry `2027-01-02.1` bumps `vwap`, `obv`, `volume_profile`, and affected event revisions; prior editions/claims stay frozen; no edge or baseline is accepted.
- `2027-01-04` fixes `signal.cmf_cross` direction to follow the CMF cross (+1 up, -1 down) instead of the candle-body sign, and keys sticky measured-move target state and once-per-target `signal.measured_move_target_hit` emission by numeric target price. Registry `2027-01-03.1` bumps `cmf`, `measured_move_targets`, `signal.cmf_cross`, `signal.measured_move_target_hit`, and `level.measured_move_target_test` revisions; prior editions/claims stay frozen; no edge or baseline is accepted.
- `2027-01-05` fixes `level.profile_va_reentry` to require the current close inside `[VAL, VAH]` (a jump from above VAH to below VAL, or the mirror, emits no re-entry) and fixes `signal.ichimoku_cloud_break` and `signal.bollinger_breakout` to publish the crossed boundary/band as primary and close as reference. Registry `2027-01-04.1` bumps `volume_profile`, `ichimoku`, `bollinger_bands`, `level.profile_va_reentry`, `signal.ichimoku_cloud_break`, and `signal.bollinger_breakout` revisions; prior editions/claims stay frozen; no edge or baseline is accepted.
- `2027-01-06` fixes `signal.breakout_retest_hold` so a close through the boundary invalidates the break even when ATR is missing or non-positive, computes ELPM `long_share` and `short_share` with their own side totals (null when either side total is zero), and preserves distinct primary values and availability in extended-event deduplication. Registry `2027-01-06.1` bumps the affected event and indicator implementation revisions; prior editions/claims stay frozen; no edge or baseline is accepted.
- `2027-01-07` fixes `chaikin_oscillator` to use the shared accumulation/distribution line (`AD`): the cumulative line seeds at `0` on the first bar only when that bar has a usable money-flow observation, becomes `None` at and after the first zero-range (`high == low`) or missing-volume bar, and the EMAs never seed from or bridge a null. It also evaluates `confirmed_pivot_rejection` against the latest confirmed major pivot high and latest confirmed major pivot low independently: a bearish high rejection is `-1`, a bullish low rejection is `+1`, and when both hold on one bar the bearish high rejection takes precedence and only event 171 is published. Registry `2027-01-07.1` bumps the affected indicator and event implementation revisions; prior editions/claims stay frozen; no edge or baseline is accepted.
