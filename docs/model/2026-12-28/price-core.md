# price-core — Flat Measurement Model (2026-12-28 Edition)

- Date: 2026-12-28 (UTC)
- Model ID: `model:price-core@2026-12-28`
- Registry at model freeze: `2026-12-28.1`
- Supersedes: `model:price-core@2026-12-25` (historical contract: [`2026-12-25/price-core.md`](../2026-12-25/price-core.md))
- Contract: [`identity-and-naming.md`](../../architecture/identity-and-naming.md)
- Claim type: model contract; no edge claim.

## 1. Scope

`model:price-core@2026-12-28` is the flat per-timeframe measurement model. It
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
133) and fade (`signal.opening_range_fade`, 134) are coupled `signal` events. All
other cross-asset and session events remain spec-only diagnostics: they are
computed by a staged spec run and are not part of the coupled batch, so a
strategy cannot name them. The model
publishes numbers; the shell maps numbers to words.

## 2. Families

| Family | Indicators | Role boundary |
|---|---|---|
| Momentum | `momentum`, `rsi` | Momentum readings and signal events |
| Volatility | `atr`, `context`, `atr_term`, `range_expansion`, `mar`, `keltner`, `volatility_asymmetry` | Volatility context; `mar` is diagnostic |
| Risk | `downside_risk`, `drawdown_atr` | Market-path risk; context, not account risk |
| Existing | trend, structure, progression, volume, participation, flow, price action, path, cross-asset, session, calendar | Unchanged from the prior model contract except the new diagnostic `balance_price` volume reading; the London opening-range breakout/fade are coupled signals, other session events are spec-only diagnostics |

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

## 6. Balance price (diagnostic)

```text
TP_i = (H_i + L_i + C_i) / 3 over the last n = 96 closed bars
low = min(low_i), high = max(high_i), width = (high - low) / bins, bins = 24
V_j = sum(V_i where TP_i lies in bin j), total = sum(V_j)
b = min j with sum_{k<=j} V_k >= total / 2
balance_price[t] = low + (b + 0.5) * width
```

`balance_price` is the volume-weighted median bin center of the rolling
profile. It reuses the frozen profile allocation: a candle's complete volume is
assigned to the bin containing its typical price, a zero-volume bar contributes
nothing, and volume is conserved. It is `None` when the window is shorter than
96 bars, any required volume is missing, total volume is not positive, or the
window range is flat (`high <= low`). Missing is never zero. The lowest bin
index wins an exact-half tie. The reading is available at the close of the 96th
complete bar and is causal thereafter.

The role is `diagnostic`: the reading publishes a descriptive equilibrium
reference distinct from `poc` and is never readable by a strategy. It has no
events, adds no parameter (it reuses `model.profile.window` and
`model.profile.bins`), and does not claim realized price or order-flow balance.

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

## 10. Registry at model freeze (2026-12-28)

The counts below are the registry snapshot that accompanied the frozen
`model:price-core@2026-12-28` identity at registry version `2026-12-28.1`.
Current counts and code ranges are in
[`docs/registry/README.md`](../../registry/README.md) and
[`docs/registry/indicators.json`](../../registry/indicators.json).

| Item | Count |
|---|---:|
| Indicators | 88 |
| Active events | 174 |
| Validation claims | 449 |
| Parameters | 152 |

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
