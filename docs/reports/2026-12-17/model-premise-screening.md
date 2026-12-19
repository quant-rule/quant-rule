# Model Premise Campaign — Screening Record

- Date: 2026-12-17 (UTC)
- Program: `PROGRAM-2026-12-17-01`
- Status: Screening complete for the 150-premise inventory; 3 retired overlaps replaced; execution still blocked on implementation and charter prerequisites
- Owner: Quant Researcher (same-agent pass; not independent review)
- Inventory: [`model-premise-campaign.md`](../../governance/2026-12-17/model-premise-campaign.md)
- Workflow: [Model Research](../../workflows/model-research.md)
- Claim type: Behaviour Claim; research screening, no edge claim

## 1. Purpose and boundary

Screen every premise in `PROGRAM-2026-12-17-01` against the retired and
underpowered evidence, accepted baseline, and invalidations before any wave
charter or outcome run. This record reads no outcome, does not accept a claim,
does not open `model_validation` or `model_confirmation`, and does not change
the accepted `MODEL-2026-12-15-01` baseline.

A premise is **overlap** only when the same source, claim type, target metric,
horizon, and conditioning state reproduce a previously retired/underpowered
cell. A premise on the same source event with a different typed claim (for
example direction versus magnitude versus context) or a new state condition is
a distinct pre-registered hypothesis, consistent with the typed-claim contract
and the prior campaign's separation of direction, event-magnitude, reading-
magnitude, and context cells; it is recorded as `new-typed`, not as a retry.
Any exact overlap is dropped and replaced with a new premise; no retired cell
is re-registered as a variant.

## 2. Prior records reviewed

| Record | Reviewed scope | Disposition relevant to this screen |
|---|---|---|
| `PROGRAM-2026-12-15-01` | `CELL-01`..`CELL-10` (10 premises) | `CELL-10` development-only/underpowered validation; `CELL-09` retired; all reading/event cells retired by the cumulative 100-premise screen |
| `PROGRAM-2026-12-15-02` | `CELL-11`..`CELL-100` (90 additional premises; cumulative 100) | `CELL-15`, `CELL-52`, `CELL-57` development candidates; `CELL-52` failed one-shot validation and retired; 97 retired by the cumulative screen |
| `PROGRAM-2026-12-16-01` | 26 RVOL characterization claims (`CLM-0209`..`CLM-0234`) | 12 failed cells retired; 14 underpowered pending/unevaluated; advisory says not confirmatory negatives and not to be re-registered as variants |
| `docs/registry/validation.json` | Immutable claim history | Accepted `CLM-0038` (`rvol_fast` magnitude) and `CLM-0172` (`signal.rvol_expansion` magnitude); retired/superseded records; legacy `no_edge` records for `level.break`, `signal.macd_line_signal_cross`, `signal.rsi_threshold`, `signal.trend_continuation` |
| `docs/improvement/baselines.md`, `INVALIDATIONS.md` | Accepted baseline and advisories | `MODEL-2026-12-15-01` accepted; no current baseline invalidation; pre-reset tombstones are historical |
| `docs/reports/2026-12-14/model-amplification-campaign.md`, `cell-03-validation.md` | `PROGRAM-2026-12-14-01` cells | `CELL-03` retired after validation failure; not re-registered here |

The accepted claims are not retested: no inventory premise uses `rvol_fast` →
`abs_return_atr` or `signal.rvol_expansion` → `range_atr` as its primary claim.
`CL-06` uses `signal.rvol_expansion` as a context target under a new calendar
condition, not the retired RVOL event-follow or RVOL reading interaction.

Exact comparisons use the frozen prior claim files:
`config/research/PROGRAM-2026-12-15-01/claims.json`,
`config/research/PROGRAM-2026-12-15-02/claims.json`, and
`config/research/PROGRAM-2026-12-16-01/claims.json`. The prior campaign
results are in `docs/reports/2026-12-15/model-hundred-premise-campaign.md`,
`docs/reports/2026-12-15/model-hundred-premise-validation.md`, and
`docs/reports/2026-12-16/rvol-characterization-closeout.md`.

## 3. Overlaps and replacements

Three inventory premises reproduce retired evidence exactly and are replaced
in the inventory amendment. All three replacements use existing registry
inputs, avoid every prior claim cell, and preserve the ten-premise-per-model
count.

| Premise | Original hypothesis | Overlap record | Disposition | Replacement premise |
|---|---|---|---|---|
| `TR-08` | High `adx` half ranks higher forward `abs_return_atr` than low half. | `CELL-02` (`adx` magnitude `abs_return_atr`, retired) | Drop; replacement is new | `adx_regime=1` increases `signal.ema_stack_change` directional continuation lift relative to `adx_regime=0` (context `lift_delta`, state `adx_regime=[1]`). |
| `SE-02` | `signal.opening_range_fade` predicts reversal `barrier_net`. | `CELL-09` (`signal.opening_range_fade` direction, retired) | Drop; replacement is new | `signal.opening_range_breakout` raises forward `range_atr` versus matched non-event bars (event magnitude `range_atr`). |
| `ST-03` | `level.break` produces continuation path reaction in the break direction. | Legacy `CLM-0084` (`level.break` structure `no_edge`) | Drop; replacement is new | `level.donchian_test` is followed by stronger path reaction than a matched non-test baseline (structure `path_reaction`). |

No other inventory premise matches a retired or underpowered previous cell by
source, claim type, target, and conditioned state. The legacy `no_edge` records
for `signal.macd_line_signal_cross`, `signal.rsi_threshold`, and
`signal.trend_continuation` are originally directional path claims; the
inventory uses those event IDs only in new typed cells:
`TR-03` is event magnitude `range_atr`; `CL-09` is calendar-bucket context;
`TR-06`, `ST-09`, `PT-06`, `PT-07`, `CA-04`, and `PG-03` are new state-conditioned
context claims. Those are distinct hypotheses added to the family and are
retired if they fail, not retried.

## 4. Complete premise screen

Statuses: `new` = no prior matching cell; `new-typed` = same source/target as a
retired or legacy cell but a distinct typed claim or new state condition;
`replaced` = exact retired overlap replaced above. `NEW` sources are also
unimplemented and `new` by construction; they still require Model Change before
their wave charter can be approved.

| Model | Premises | Screen result |
|---|---|---|
| `trend` | TR-01..TR-07, TR-09..TR-10 `new`; TR-04..TR-06 `new-typed` targets `macd_zero_cross`, `di_cross`, `trend_continuation` with new state conditions; TR-03 `new-typed` (prior `CELL-72` was direction, not magnitude); TR-08 `replaced` | 10/10 clear after replacement; NEW `supertrend`, `ichimoku` |
| `momentum` | MO-01..MO-10 `new`; MO-07, MO-08 `new-typed` context conditions on prior direction targets `momentum_threshold`, `momentum_zero_cross`; MO-10 `NEW` interaction | 10/10 clear; NEW `stochastic`, `tsi`, `cci` |
| `volatility` | VO-01..VO-10 `new`; VO-07 `new-typed` context interaction on `momentum_threshold`; VO-09, VO-10 `NEW` | 10/10 clear; NEW `bollinger_bands` (ADR required), `chaikin_volatility` |
| `risk` | RI-01..RI-10 `new`; prior `atr` risk claim used `realized_range_atr`, while RI-09 tests `downside_atr`; RI-10 `NEW` | 10/10 clear; NEW `historical_extreme_range_ratio` |
| `volume` | VL-01..VL-04, VL-07..VL-09 `new-typed` (prior magnitude/direction cells differ in claim type or state); VL-05, VL-06 `new` structure claims; VL-10 `NEW` | 10/10 clear; NEW `anchored_vwap` |
| `participation` | PA-01..PA-05, PA-09 `new`/`new-typed`; PA-06 event magnitude `range_atr` not previously tested (prior `CELL-18` was reading magnitude); PA-07, PA-08 `new` context; PA-10 `NEW` | 10/10 clear; NEW `rvol_time_of_day` |
| `flow` | FL-01..FL-08 `new-typed` event directions on events whose prior cells were magnitude only; FL-09 `new`; FL-10 `NEW` | 10/10 clear; NEW `force_index`, `chaikin_oscillator` |
| `liquidity` | LQ-01..LQ-10 all `new` and `NEW`; no prior order-book/liquidity proxy claims | 10/10 clear pending implementation; NEW `close_location_volume_pressure`, `price_impact_proxy`, `volume_per_range`, `confirmed_pivot_rejection` |
| `price-action` | PR-01..PR-09 `new` event directions/magnitude not previously tested; PR-10 `NEW` | 10/10 clear; NEW `chart_pattern` |
| `structure` | ST-01, ST-02, ST-04..ST-06 `new` structure claims; ST-07, ST-08 `new`; ST-09 `new-typed` context on `trend_continuation`; ST-10 `NEW`; ST-03 `replaced` | 10/10 clear after replacement; NEW `equal_highs_lows` |
| `progression` | PG-01..PG-04, PG-08 `new`; PG-03, PG-04 `new-typed` context on prior direction targets; PG-05 `new`; PG-06, PG-07, PG-09, PG-10 include NEW `measured_move_targets`; PG-08 is new row-change magnitude | 10/10 clear pending implementation; NEW `measured_move_targets` |
| `path` | PT-01..PT-04, PT-10 `new-typed` context conditions on `momentum_zero_cross`; PT-05..PT-09 `NEW` `run_length`, `pullback_depth`, `bar_overlap_ratio`, `range_compression_ratio`; PT-10 `NEW` `choppiness_index` (ADR required for log) | 10/10 clear pending implementation |
| `cross-asset` | CA-01..CA-10 `new`; panel/claim promotion required before outcome claims; CA-06..CA-08 `NEW`; no prior panel claim matches | 10/10 clear pending panel/claim promotion; the panel artifact path and NEW `relative_strength_slope`, `leadership_rotation`, `cross_asset_spread` are implemented |
| `session` | SE-01, SE-03..SE-06 `new`; SE-02 `replaced`; SE-07..SE-10 `NEW` | 10/10 clear after replacement; NEW `time_of_day_baseline`, `session_opening_gap`, `session_overlap`, `opening_range_extension` |
| `calendar` | CL-01..CL-10 all `new`; calendar-bucket role promotion required; CL-03..CL-07, CL-09, CL-10 `NEW` | 10/10 clear pending context-role promotion and implementation; NEW `calendar_seasonality_baseline` |

## 5. Protocol findings carried to charter

- **Correction.** The family has 150 primary cells arranged in 15 equal
  ten-cell model families. Applying equal two-level Bonferroni gives
  per-model alpha `0.05/15 = 0.003333...` and per-premise alpha
  `0.05/150 = 0.000333...`; this is the declared hierarchical rule for the
  campaign. Exploratory cells receive no confirmatory credit. Reading/event
  magnitude cells additionally require the pre-registered positive lower
  bound; direction/context cells use the evaluator controls.
- **Data budget.** The available `model_dev` cohort is BTCUSDT 2018–2020 and
  EURUSD 2018–2019 at 1h (five archived instrument-years); validation and
  confirmation remain closed. No new data source is opened by this screen.
- **Iteration and stop rule.** One pass per cell; no retune or variant after a
  result. Stop before outcomes if a required indicator, event, domain artifact,
  evaluator metric, or claim/config field is missing; a stopped cell is
  recorded as a blocker or underpowered/pending, not as a pass.
- **Evaluator prerequisites exposed by the inventory.** The typed claim evaluator now
  supports reading/event magnitude, risk reading claims, direction/context target
  prediction, indicator-state directional prediction, structure `path_reaction`
  (forward range outcome comparison), and `interaction_delta` over reading/event
  targets and direction/barrier targets with same-bar ambiguity excluded. All
  named NEW indicator/event constructs are registered and implemented (wave
  two, 15 executable domain artifacts including the `cross-asset` panel path).
  Those are implementation prerequisites before wave execution; this screen
  does not claim outcomes.

## 6. Decision and handoff

The 150-premise inventory is retained with the three replacements recorded in
`docs/governance/2026-12-17/model-premise-campaign.md` and the canonical
observation/resolution naming in
`config/research/PROGRAM-2026-12-17-01/claims.json`. No qualifying prior claim
is re-registered. The remaining work item is a wave-scoped execution protocol
and approval (confirmation allocation D6, frozen protocol, and human gate),
while keeping `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` frozen.
No confirmation data has been opened.

## Addendum — 2026-12-19 full-search correction reconciliation

The pre-outcome screening paragraph above records the campaign correction as
the original 150-cell two-level Bonferroni alpha (`0.05/150`). Programme version
3 (migration `0041_programme_search_space_v3`) recorded the 884-opportunity
envelope at `0.05/884 = 0.00005656108597285068`; programme version 4
(migration `0042_programme_search_space_v4`) supersedes that accounting because
`PROGRAM-2026-12-14-01` has three cells (`CELL-01`..`CELL-03`). The final
envelope is 887 opportunities (150 primary + 147 registered + 14 trend + 129
prior + 447 legacy), alpha `0.05/887 = 0.000056369785794813985`; the 150
hypotheses, outcome evidence, and retired dispositions are unchanged, and no
development pass existed under any historical alpha. See
`docs/governance/2026-12-19/multi-model-final-closure-decisions.md`.
