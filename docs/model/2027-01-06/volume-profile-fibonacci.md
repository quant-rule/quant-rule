# Volume Profile and Fibonacci Contract (2027-01-06 Edition)

- Date: 2027-01-06 (UTC)
- Model: `model:price-core@2027-01-06`
- Registry: `2027-01-06.1`
- Indicators: `volume_profile` (12), `fibonacci` (48)
- Parent contract: [`price-core.md`](price-core.md)
- Claim type: Behaviour Claim; no edge or baseline claim.

## 1. Common Rules

All computations are pure, causal, deterministic functions of closed OHLCV
candles and published readings at or before the current bar. No future value,
wall clock, randomness, I/O, fitted coefficient, or statistical parameter enters
a reading or event. A missing measurement is `null`, never `0`; a measured zero
is a value. An ATR-dependent test is unavailable when ATR is missing or not
positive. Ordinal lifecycle codes are published, not averaged.

## 2. Volume Profile (`volume_profile`, code 12, role context)

### 2.1 Allocation

The profile range `[low, high]` is the minimum low and maximum high over the
included bars, split into `profile_bins` equal price bands of width
`w = (high - low) / bins`.

```text
if high_i == low_i:
    bin = floor((TP_i - low) / w), clamped to [0, bins - 1]
    bucket[bin] += V_i
else:
    for each bin b with overlap > 0:
        overlap = min(high_i, low + (b + 1)w) - max(low_i, low + b*w)
        bucket[b] += V_i * overlap / (high_i - low_i)
```

`TP_i = (high_i + low_i + close_i) / 3`. The allocation conserves total volume
within floating-point tolerance (`1e-9` in tests). It is a reconstructed
OHLCV volume allocation, not trade-level or order-book volume. A profile with
no range, no positive total volume, or missing volume publishes `null`.

### 2.2 Scopes and Structure

| Scope | Bars | Availability |
|---|---|---|
| Rolling | Last `profile_window = 96` bars | 96 bars and positive volume |
| Session / developing | Bars from the current London session start through the current bar | First bar of the session with a valid profile |
| Composite | Last `profile_composite_sessions = 3` observed sessions including the current as-of bar, merged into one range | Third observed session |

- `POC`: bucket with the highest volume; exact ties choose the lowest bin index.
- `VAH` / `VAL`: expand from POC to include `profile_value_area = 0.7` of total
  volume, taking the larger adjacent bucket; exact ties choose the lower side.
  The bounds are bin outer edges.
- `HVN`: positive or zero bucket `>= profile_hvn_ratio * total / bins` and
  `>=` every adjacent bucket. A qualifying POC is included.
- `LVN`: positive bucket `<= profile_lvn_ratio * total / bins` and `<=` every
  adjacent bucket. A zero bucket is not an LVN.
- `profile_skew = (volume above POC - volume below POC) / total`.
- `profile_concentration = POC bucket / total`.
- `va_position = (close - VAL) / (VAH - VAL)` when `VAH > VAL`, else `null`.
- `poc_distance_atr = (close - POC) / ATR`, requiring positive ATR.
- `poc_migration = POC[t] - POC[t - window]` for rolling; for the developing
  session it is `session_poc[t] - session_poc[t - 1]` inside the same session.

### 2.3 Naked Prior-Session POC

When a session completes, its finalized POC enters a bounded pending list of
the last `profile_naked_poc_retention = 10` completed sessions. On each later
bar with positive ATR, a pending POC is touched when
`high >= POC - profile_naked_poc_tolerance_atr * ATR` and
`low <= POC + profile_naked_poc_tolerance_atr * ATR`. The first touch emits
`level.profile_naked_poc_test` once and removes that POC. Without positive ATR
the touch cannot be evaluated and the POC stays pending. Naked-POC values are
`null` when no pending POC exists on that side; `naked_poc_count` is the pending
count (`0` when empty).

### 2.4 Parameters

Existing: `model.profile.window = 96`, `model.profile.bins = 24`,
`model.profile.value_area = 0.7`. Added fixed defaults:
`model.profile.composite_sessions = 3`,
`model.profile.naked_poc_retention = 10`,
`model.profile.naked_poc_tolerance_atr = 0.2`,
`model.profile.test_atr = 0.2`, `model.profile.hvn_ratio = 1.5`,
`model.profile.lvn_ratio = 0.5`, `model.profile.acceptance_bars = 2`.

### 2.5 Outputs

- Rolling: `poc`, `vah`, `val`, `poc_distance_atr`, `va_position`,
  `profile_skew`, `profile_concentration`, `poc_migration`,
  `profile_hvn_nearest`, `profile_lvn_nearest`, `profile_hvn_count`,
  `profile_lvn_count`.
- Session/developing: `session_profile_poc`, `session_profile_vah`,
  `session_profile_val`, `session_profile_va_position`,
  `session_profile_poc_distance_atr`, `session_profile_poc_migration`,
  `session_profile_ready` (`1` when available, else `null`).
- Composite: `composite_poc`, `composite_vah`, `composite_val`,
  `composite_va_position`, `composite_poc_distance_atr`.
- Naked POC: `naked_poc_above`, `naked_poc_below`,
  `naked_poc_above_distance_atr`, `naked_poc_below_distance_atr`,
  `naked_poc_count`.

`nearest` means closest to the current close; an exact distance tie chooses the
lower price. `naked_poc_above` is the lowest pending prior-session POC at or
above the close and `naked_poc_below` is the highest pending POC at or below
the close; an exact match appears on both sides, and each distance divides by
positive ATR.

### 2.6 Events

Band-entry test events emit only when the current bar satisfies the band
condition and the previous bar did not; they re-arm after a bar leaves. The
previous bar's band condition uses the previous bar's ATR; a missing or
non-positive previous ATR does not count as inside the band. ATR tests require
positive ATR. Occurrence and availability are the same bar unless noted.

Session-scoped events (`183`, `184`, `185`) use only the current developing
session: previous-bar band occupancy, inside-close state, and consecutive-close
windows never cross a session boundary. `level.profile_session_va_break`
requires a prior inside close in the same session. `signal.profile_session_va_acceptance`
requires `acceptance_bars` consecutive closes beyond the same side (above VAH
or below VAL) of each bar's developing session value area within one session and
does not require a prior inside close. It emits once when that streak reaches
`acceptance_bars` and re-arms only after a close leaves that side or a new
session begins; rolling `signal.profile_va_acceptance` retains the inside-close
rule.

Within the profile event family, an identical same-bar observation from the
same source with the same direction, primary value, and reference value is
published once; when the rolling and developing-session POC tests collapse to
the same observation on one bar, the rolling `level.profile_poc_test` (code 30)
is the emitted code. `signal.profile_skew` emits on a sign change with
`direction = sign(profile_skew)`: a transition to exact zero is neutral (`0`),
not bearish; the event condition `sign(SK[t]) != sign(SK[t-1])` is unchanged.

| Event | Code | Rule and role |
|---|---:|---|
| `level.profile_poc_test` | 30 | Close within `POC ± test_atr * ATR` on band entry; context |
| `level.profile_vah_test` | 31 | High within `VAH ± test_atr * ATR` on band entry; context |
| `level.profile_val_test` | 32 | Low within `VAL ± test_atr * ATR` on band entry; context |
| `level.profile_va_break` | 33 | Close above VAH or below VAL after a previous inside close; context |
| `level.profile_va_reentry` | 34 | Close moves from outside into closed interval `[VAL, VAH]`: previous close above previous VAH and current close in `[VAL, VAH]` -> direction `-1` (reference VAH); previous close below previous VAL and current close in `[VAL, VAH]` -> direction `+1` (reference VAL); a jump from above VAH to below VAL or the mirror emits no event; context |
| `divergence.profile_poc_bullish/bearish` | 35/36 | Existing POC divergence definition; signal |
| `signal.profile_va_breakout` | 37 | Close beyond VA and `rvol20 >= 1.5`; signal |
| `signal.profile_poc_cross` | 38 | Close crosses POC; signal |
| `signal.profile_skew` | 39 | Sign of skew changes; a transition from non-zero to exact zero emits with neutral direction `0`; context |
| `signal.profile_concentration` | 40 | Concentration crosses `0.5` strictly; context |
| `signal.profile_va_acceptance` | 180 | Two consecutive closes beyond the same VAH/VAL side, preceded by a close inside `[VAL, VAH]`; available on the second close; signal |
| `level.profile_hvn_test` | 181 | Bar range intersects nearest HVN ± `test_atr * ATR` on band entry; context |
| `level.profile_lvn_test` | 182 | Same for nearest LVN; context |
| `level.profile_session_poc_test` | 183 | Close enters developing session POC ± `test_atr * ATR` band within the current session; context |
| `level.profile_session_va_break` | 184 | Close beyond developing session VAH/VAL after an inside session-VA close in the same session; context |
| `signal.profile_session_va_acceptance` | 185 | `acceptance_bars` consecutive closes beyond the same side (above VAH or below VAL) of each bar's developing session value area within one session; emits once when the streak reaches `acceptance_bars` (second close by default), re-arming after leaving that side or starting a new session; no prior inside-close requirement; signal |
| `level.profile_naked_poc_test` | 186 | First touch of a pending prior-session POC; once per POC; context |

## 3. Fibonacci (`fibonacci`, code 48, role signal)

### 3.1 Legs and Confirmation

- Primary leg: latest confirmed major pivot and the latest prior confirmed major
  pivot of the opposite kind.
- Secondary leg: the same rule over confirmed minor pivots, tracked independently
  and never replacing the primary leg.
- Only confirmed pivots affect levels; candidates never change a level. A leg
  can change only on a pivot confirmation bar. Zero-span legs publish `null`.

### 3.2 Levels and Lifecycle

For a leg with `span = high - low`:

```text
up:   retracement(r) = high - r * span;  extension(r) = low + r * span
down: retracement(r) = low + r * span;   extension(r) = high - r * span
```

Retracement ratios are `0.236, 0.382, 0.5, 0.618, 0.786`; extensions are
`1.272, 1.618, 2.618`. `origin` is `low` for an up leg and `high` for a down
leg. `fib_position` is `(close - low) / span` up or `(high - close) / span`
down. Nearest level/extension uses absolute distance to
close; exact ties choose the lower ratio.

Lifecycle `fib_leg_state`: `0` no leg, `1` active, `2` invalidated. An up leg is
invalidated by the first close below `leg_low`; a down leg by the first close
above `leg_high`. On invalidation, every primary level, direction, low, high,
origin, nearest and confluence output is `null`; the state is `2` until a new
confirmed leg replaces it. Replacing a leg is supersession, not an invalidation
event. Invalidation emits once per leg at that close. `fib_leg_age_bars` counts
closed bars since the confirming pivot bar of the current primary leg, and
remains published while the leg is invalidated until a new leg replaces it.

### 3.3 Confluence

When the primary leg is active and ATR is positive, collect the five primary
retracements, three primary extensions, and five active secondary retracements,
once each. Sort ascending and group adjacent levels whose gap is
`<= fib_confluence_atr * ATR` (single linkage). Each group of at least two
levels is a cluster whose price is the arithmetic mean of its members. The
published confluence is the nearest cluster to close; exact distance ties choose
the lower price. Count is the member count. Cluster distance is
`abs(close - cluster) / ATR`. No cluster meeting the minimum size publishes
`null`.

### 3.4 Parameters

Existing: `model.fibonacci.ratios = [0.236, 0.382, 0.5, 0.618, 0.786]`,
`model.fibonacci.test_atr = 0.2`. Added fixed defaults:
`model.fibonacci.extensions = [1.272, 1.618, 2.618]`,
`model.fibonacci.confluence_atr = 0.25`,
`model.fibonacci.reaction_bars = 3`, `model.fibonacci.reaction_atr = 0.1`,
`model.fibonacci.break_atr = 0.1`.

### 3.5 Outputs

Primary: existing `fib_direction`, `fib_low`, `fib_high`, `fib_236`,
`fib_382`, `fib_500`, `fib_618`, `fib_786`, `fib_position`,
`fib_nearest_ratio`, `fib_nearest_atr`; added `fib_leg_state`,
`fib_leg_age_bars`, `fib_origin`, `fib_1272`, `fib_1618`, `fib_2618`,
`fib_nearest_extension_ratio`, `fib_nearest_extension_atr`.
Secondary: `fib_secondary_direction`, `fib_secondary_low`,
`fib_secondary_high`, five `fib_secondary_*` retracements,
`fib_secondary_position`, `fib_secondary_nearest_ratio`.
Confluence: `fib_confluence_price`, `fib_confluence_count`,
`fib_confluence_distance_atr`.

### 3.6 Events

Band-entry tests and reaction/break episodes are scoped to the confirmed
primary leg identity. A new leg resets band occupancy and open episodes even
when its low, high, and direction equal the superseded leg; episodes never
survive invalidation or supersession.

| Event | Code | Rule and role |
|---|---:|---|
| `level.fib_test` | 149 | Band entry into any active primary retracement ± `test_atr * ATR` within one confirmed leg; signal |
| `level.fib_extension_test` | 187 | Band entry into an active extension ± `test_atr * ATR` within one confirmed leg; context |
| `signal.fib_reaction` | 188 | After a retracement test, close beyond that tested level in the leg direction by `reaction_atr * ATR` within `reaction_bars` bars after the test; emitted on confirmation with `occurred_bar_index = test bar`, `available_bar_index = confirmation bar`; one per retracement test episode; cancelled by invalidation or supersession |
| `level.fib_break` | 189 | First close beyond a tested retracement by `break_atr * ATR` against the leg direction; one per test episode within a confirmed leg; cancelled by invalidation or supersession; context |
| `level.fib_invalidation` | 190 | First close beyond the leg origin; one event per confirmed leg identity; available at that close; context |
| `level.fib_confluence_test` | 191 | Band entry into the nearest confluence cluster ± `test_atr * ATR` within one confirmed leg; re-arms after leaving or on a new leg identity; neutral direction `0`; context |

Reaction and break episodes expire after `reaction_bars` bars on the bar clock.
A missing or non-positive ATR bar emits no test, reaction, or break, and does not
pause episode expiry.

## 4. Edge Cases and Validation Boundary

Empty, single-bar, short-history, zero-range, zero-volume, missing-volume,
session-boundary, partial-session, insufficient-session, equal-tie, exact
tolerance-boundary, missing/non-positive ATR, zero-span, missing-pivot,
supersession, invalidation, and repeated-band occupancy inputs must publish
`null`/deterministic state or no event without panic. The golden fixtures are
regression locks, not independent oracles; new claims remain `pending` and no
baseline or edge is accepted by this contract.
