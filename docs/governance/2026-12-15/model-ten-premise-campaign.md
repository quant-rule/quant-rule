# Model Ten-Premise Exploratory Campaign

- Date: 2026-12-15 (UTC)
- Program ID: `PROGRAM-2026-12-15-01`
- Status: Closed; `CELL-10` development_only; validation preflight underpowered; no baseline
- Owner: human
- Approved by: human instruction, 2026-12-15 (UTC); exact cell set selected by the Quant Researcher before the first run
- Coordinator: agent operator (sequential Quant Researcher / Quant Validator passes)
- Contract: [research-mandate.md](../2026-11-04/research-mandate.md), [program-charter-template.md](../2026-11-04/program-charter-template.md)
- Boundary: [decision-layers.md](../../architecture/decision-layers.md)
- Claim type: Behaviour Claim; model-tier exploratory campaign, no edge claim

## 1. Premise

The current `model:price-core@2026-12-13` model has no accepted baseline. The
previous diagnostic found no passing directional event family and the corrected
evaluator invalidated the old exploratory magnitude observations. Before an
external assessment is refreshed, ten distinct, pre-registered model-tier
premises test whether untested measurements carry forward magnitude,
direction, or context information on `model_dev`. Each cell tests one
measurement mechanism; no cell is retuned after a result.

## 2. Economic rationale

| Cell | Measurement | Mechanism |
|---|---|---|
| `CELL-01` | `rvol` | Participation and attention expansion precede wider realized range |
| `CELL-02` | `adx` | Trend strength reflects persistent directional flow and larger displacement |
| `CELL-03` | `rsi` | Oscillator extremity marks overreaction that resolves in larger absolute moves |
| `CELL-04` | `vwap_distance_atr` | Price stretched from VWAP seeks fair value over a wider range |
| `CELL-05` | `poc_distance_atr` | Distance from volume-profile POC signals positioning imbalance and wider range |
| `CELL-06` | `body_ratio` | Candle body dominance proxies order-flow conviction and larger movement |
| `CELL-07` | `cmf` | Money-flow imbalance precedes range expansion |
| `CELL-08` | `gap_atr` | Gap imbalance from the prior close precedes larger absolute movement |
| `CELL-09` | `signal.opening_range_fade` | Failed opening-range breakouts revert after liquidity absorption |
| `CELL-10` | `rvol_regime=1` on `signal.momentum_zero_cross` | High relative volume confirms momentum regime transitions |

## 3. Tier and frozen inputs

| Field | Value |
|---|---|
| Tier | `model` |
| Changed | model claim set under evaluation |
| Frozen | data, strategy, execution, portfolio, analytics |
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` |
| Partition | `model_dev` 2018-01-01..2020-12-31, 1h |
| Instruments | BTCUSDT 2018–2020; EURUSD 2018–2019 |
| Bundles | Archived `campaign:<instrument>:<year>` model bundles; five bundles |
| Outcome | 20-bar forward window; direction barrier 1 ATR target / 1 ATR stop; magnitude reading outcomes per typed claim |
| Costs | 0 bps; model-tier information test only |
| Seed | 0; 1,000 random and 1,000 shuffle draws for direction/context |
| Validation | `model_validation` not opened; no confirmation cell declared |

### 3.1 Diagnosis

| Field | Value |
|---|---|
| Phase 0 outcome | `information_missing` at the current event timing |
| Diagnosis record | [`model-information-diagnosis-v2.md`](../../reports/2026-12-14/model-information-diagnosis-v2.md) |
| Route | Model amplification / Model Change; ten exploratory model claims |
| Prior records | `PROGRAM-2026-12-14-01` closed `no_edge`; typed pilot advisory applied; evaluator remediation verified |

### 3.2 Autonomous campaign

| Field | Value |
|---|---|
| Campaign allowed | `yes`, bounded exploratory |
| Cell budget | 10 cells; one claim each |
| Compute budget | One evaluator pass per cell over the five read-only bundles |
| Iteration cap | 1; no variant after a result |
| Selection rule | Green criteria in §7, declared before the first run |
| Promotion | human only; no validation access; no baseline acceptance |

## 4. Cells

The exact claims are committed at
`config/research/PROGRAM-2026-12-15-01/claims.json`; the program manifest is
`config/research/PROGRAM-2026-12-15-01/program.json`.

| Cell | Hypothesis | Claim | Config |
|---|---|---|---|
| `CELL-01` | Higher `rvol` ranks wider forward `range_atr` | `rvol` magnitude | `claims.json` |
| `CELL-02` | Higher `adx` ranks larger forward `abs_return_atr` | `adx` magnitude | `claims.json` |
| `CELL-03` | Higher `rsi` extremity ranks larger forward `abs_return_atr` | `rsi` magnitude | `claims.json` |
| `CELL-04` | Higher `vwap_distance_atr` ranks wider forward `range_atr` | `vwap` magnitude | `claims.json` |
| `CELL-05` | Higher `poc_distance_atr` ranks wider forward `range_atr` | `volume_profile` magnitude | `claims.json` |
| `CELL-06` | Higher `body_ratio` ranks larger forward `abs_return_atr` | `candle_anatomy` magnitude | `claims.json` |
| `CELL-07` | Higher `cmf` ranks wider forward `range_atr` | `cmf` magnitude | `claims.json` |
| `CELL-08` | Higher `gap_atr` ranks larger forward `abs_return_atr` | `gap` magnitude | `claims.json` |
| `CELL-09` | `signal.opening_range_fade` continues in its fade direction | direction event | `claims.json` |
| `CELL-10` | `rvol_regime=1` increases the momentum zero-cross directional effect | context | `claims.json` |

All cells are exploratory. A failed cell is retired and is not retried with a
changed measurement, timeframe, target, stop, horizon, filter, or cost.

## 5. Partitions and data budget

| Partition | Window | Use |
|---|---|---|
| `model_dev` | 2018-01-01..2020-12-31 | Exploration and screening |
| `model_validation` | 2021-01-01..2022-12-31 | Not opened |

Five instrument-year bundles are used: BTCUSDT 2018–2020 and EURUSD 2018–2019.
No confirmatory cell is declared. The archived bundles were produced from the
admissible data change `DATA-2026-12-14-BTCUSDT-MODEL-DEV-01`.

## 6. Correction

| Field | Value |
|---|---|
| Method | `bonferroni` |
| Primary cells | 10 |
| Family-wise alpha | 0.05 |
| Corrected alpha | 0.005 |
| Notes | Direction/context use corrected alpha 0.005 and z from the evaluator. Reading magnitude cells require the evaluator LCB > 0 at 95% and a campaign-corrected LCB recalculated at two-sided 99.5% (z = 2.807) from the reported contrast SE > 0; both are required. |

The correction covers all ten cells, including every exploratory cell.

## 7. Green criteria

A cell passes the exploratory screen only when:

| Criterion | Magnitude reading | Direction/context |
|---|---|---|
| Sample | n ≥ 200 and clusters ≥ 20 | n ≥ 200 and clusters ≥ 20 |
| Effect | effect ≥ declared `min_effect` | evaluator grade A; lift/state increment meets declared threshold |
| Uncertainty | evaluator 95% LCB > 0 and corrected 99.5% LCB > 0 | evaluator corrected LCB > 0 |
| Controls | not applicable for dense reading contrasts | random p ≤ 0.005 and shuffle p ≤ 0.005 |
| Timing | not applicable | back-lag passes the evaluator rule |
| Replication | reported by instrument-year; any pass must be positive across both instruments and all folds | replication ≥ 2 distinct instruments, both positive |
| Verdict | evaluator verdict pass | evaluator verdict pass |

A passing cell is a Candidate for a primary validation cell, not a baseline. It
does not open `model_validation`, a strategy run, or a baseline. No Quant
Validator record is claimed for an exploratory cell.

## 8. Concurrency and ownership

| Field | Value |
|---|---|
| Max parallel cells | 3 evaluator processes |
| Worktree root | `/home/zantgo/Proyectos/quant-rule--model-ten-premise-assessment` |
| Cell ownership | one output directory per cell under local `data/research/tmp` |
| Shared read-only files | archived model bundles, registry, claims file |
| Shared write policy | none; every cell writes only its own output directory |

## 9. Stop rule

The campaign stops when:

- no cell passes the screen; the campaign closes with no candidate;
- the cell budget or iteration cap is reached;
- a cell would require a model code/config change or a changed criterion;
- a data, bundle, or evaluator prerequisite is missing;
- the human stops it.

A stopped campaign does not open the strategy tier. A new hypothesis needs a
new premise and a new approved charter.

## 10. Validation access

| Field | Value |
|---|---|
| Access | `one_shot`; approved by human instruction on 2026-12-15 (`continue with your recommendation`) |
| Promoted cells | `CELL-10` |
| Prior partition use | `PROGRAM-2026-12-14-01` `CELL-03` used `model_validation` 2021–2022; disclosed reuse for a different hypothesis |
| Result | not evaluated; count-only preflight underpowered (162 eligible entries < 200 minimum; 148 clusters) |
| Further access | none; `CELL-10` remains `development_only`; no variant retry |

## 11. Human approval

- Approved by: human instruction on 2026-12-15 (UTC) to run ten different model
  premises and gather the evidence; the Quant Researcher selected the exact
  finite cell set and pre-registered it before the first run
- Scope: ten exploratory model-tier cells on `model_dev`, the declared
  correction, budget, selection rule, and stop rule
- Not authorized: validation access, strategy or portfolio run, baseline
  acceptance, model code/config change, or a different cell after a result

## 12. Closeout

| Field | Value |
|---|---|
| Verdict | `development_only`; `CELL-10` passed the exploratory screen then stopped at the validation power preflight |
| Accepted baseline | none |
| Candidate | `CELL-10` (`rvol_regime=1` on `signal.momentum_zero_cross`): 322 entries, state lift +9.86%, LCB +2.14%, increment +8.25%, grade A at corrected alpha 0.005 |
| Retired | `CELL-01`..`CELL-09`; `CELL-04` and `CELL-05` pass the nominal 95% bound but fail the pre-registered campaign correction |
| Validation | count-only preflight underpowered: 162 eligible entries < 200 minimum; outcomes not evaluated; no baseline |
| Evidence | [`model-ten-premise-campaign.md`](../../reports/2026-12-15/model-ten-premise-campaign.md), [`cell-10-validation.md`](../../reports/2026-12-15/cell-10-validation.md) |
| Strategy tier | Closed; no baseline |
| Next route | Expert Assessment; no validated prediction exists |

`CELL-10` is not retried with a variant. No assessment dossier existed when the
candidate first passed because the assessment condition had not been met; after
the underpowered validation preflight there is no validated prediction, so the
assessment workflow is opened.
