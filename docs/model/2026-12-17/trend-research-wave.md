# Trend Research Wave Contract

- Date: 2026-12-17 (UTC)
- Status: Closed for `PROGRAM-2026-12-17-01` trend wave; evaluated once on `model_dev` 2026-12-18, all primary cells retired
- Model: `model:trend@2026-12-17`
- Registry: `docs/registry/indicators.json` version `2026-12-17.2`
- Claims: [`validation.json`](../../registry/validation.json) `CLM-0237`, `CLM-0238`, `CLM-0289`..`CLM-0300`
- Preregistration: [`claims.json`](../../../config/research/PROGRAM-2026-12-17-01/claims.json), [`trend-protocol.json`](../../../config/research/PROGRAM-2026-12-17-01/trend-protocol.json)
- Claim type: Behaviour Claim / model research contract

## 1. Scope

Ten primary trend cells (`TR-01`..`TR-10`) and four supporting target direction
claims for context premises. The frozen wave was evaluated once on `model_dev`
with closed `trend` and `volatility` artifacts composed into evaluation bundles;
all ten primary cells and the four support claims failed the screen and are
retired. Evidence is in `docs/reports/2026-12-18/model-premise-trend-wave.md`.
No claim is accepted, no strategy may select them, and no validation outcome
has been read.

## 2. Evaluator semantics

| Claim | Rule |
|---|---|
| Event direction/context | Predictions use `direction_code` aggregated at `available_bar_index` from the published `events.csv`; opposing rows on a bar cancel to `0`. |
| Indicator-state direction | Predictions use the sign of the registered `source_column` at the prediction bar: positive `+1`, negative `-1`, zero/null `0`. |
| Context target | `target_claim` must be a registered direction claim; the evaluator resolves its subject to the event or reading prediction source. |
| Composite state | `state_all` is a conjunction of value/bound clauses and/or `match_prediction` clauses; `match_prediction` requires the reading sign to equal the prediction direction. |
| Magnitude direction | `expected_direction` is `increase` (default) or `decrease`; a decrease needs the effect at or below `-min_effect` and an upper confidence bound below zero. |

State clauses accept `min_exclusive`/`max_exclusive` with the matching bound.
A missing reading or null fails the clause.

## 3. Preregistered trend cells

| Premise | Claim | Type | Target | Support target |
|---|---|---|---|---|
| TR-01 | `CLM-0289` | direction | `ema_stack` sign → `barrier_net` | — |
| TR-02 | `CLM-0290` | magnitude | `signal.ema_pair_cross` → `abs_return_atr` | — |
| TR-03 | `CLM-0291` | magnitude | `signal.macd_line_signal_cross` → `range_atr` | — |
| TR-04 | `CLM-0293` | context | `macd_state` aligned with `signal.macd_zero_cross` | `CLM-0292` |
| TR-05 | `CLM-0295` | context | `adx_regime=1`, `adx_slope>0` on `signal.di_cross` | `CLM-0294` |
| TR-06 | `CLM-0297` | context | `ema_stack` and `di_state` aligned on `signal.trend_continuation` | `CLM-0296` |
| TR-07 | `CLM-0298` | magnitude | `signal.di_cross` → `range_atr` | — |
| TR-08 | `CLM-0300` | context | `adx_regime=1` on `signal.ema_stack_change` | `CLM-0299` |
| TR-09 | `CLM-0237` | direction | `signal.supertrend_flip` → `barrier_net` | — |
| TR-10 | `CLM-0238` | direction | `signal.ichimoku_cloud_break` → `barrier_net` | — |

Horizon is 20 bars; direction barriers are 1 ATR target and 1 ATR stop; the
campaign correction is reconciled in programme version 4 to the full-search
ledger alpha (`0.05/887 = 0.000056369785794813985`); the historical raw trend
outputs were produced under the original 150-cell alpha (`0.05/150`) and all
failed, so the stricter correction preserves the dispositions.
Minimum effects are inherited from the approved campaign: `abs_return_atr`
0.05, `range_atr` 0.1, and context `lift_delta` 0.01. All fifteen waves are
closed for development with no accepted claim or baseline; the shared evaluator
includes `interaction_delta`, structure `path_reaction`, and indicator-state
direction paths. Programme version 4 (migration
`0042_programme_search_space_v4`) reconciles the full-search alpha to
`0.05/887 = 0.000056369785794813985` across all 15 protocols and claims; the
historical raw outputs remain preserved under the original 150-cell alpha.
