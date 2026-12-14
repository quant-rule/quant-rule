# Model Amplification — Candidate Charter

- Date: 2026-12-14 (UTC)
- Program ID: `PROGRAM-2026-12-14-01`
- Status: Closed; validation failed; `CELL-03` retired; no baseline
- Owner: human
- Approved by: human on 2026-12-14 (UTC)
- Coordinator: agent operator
- Contract: [research-mandate.md](../2026-11-04/research-mandate.md), [program-charter-template.md](../2026-11-04/program-charter-template.md)
- Boundary: [decision-layers.md](../../architecture/decision-layers.md)
- Claim type: Behaviour Claim; model-tier proposal, no edge claim

## 1. Premise

The current `price-core` model has no accepted model baseline. Before adding a
new measurement, Phase 0 diagnosis must establish whether the current families
already contain forward information. If information is missing, the candidate
premises below are the finite model-amplification set. If information is present
but the strategy failed, this charter is not used; the route is Strategy
Research.

## 2. Economic rationale

Each candidate names a mechanism, not a parameter range:

| Candidate | Mechanism |
|---|---|
| Session/opening range | Session liquidity and opening-auction structure create a reference break or fade |
| Volatility term structure | Short-versus-long ATR expansion changes continuation and mean-reversion odds |
| Volume-profile shape | POC migration and value-area acceptance describe positioning and acceptance |
| Multi-timeframe alignment | A higher-timeframe structure gates a lower-timeframe decision |
| Candle order-flow imbalance / illiquidity | Candle anatomy and volume proxy absorption and adverse selection |
| Cross-asset relative strength | A benchmark lead-lag or relative-strength shift precedes the instrument move |

## 3. Tier and frozen inputs

| Field | Value |
|---|---|
| Tier | `model` |
| Changed | model measurement family |
| Frozen | data, strategy, execution, portfolio, analytics |
| Data versions | `model_dev` 2018-01-01..2020-12-31; `model_validation` 2021-01-01..2022-12-31 |
| Costs | model-tier comparison uses the frozen strategy and portfolio costs; no strategy claim |
| Policy | not applicable |

## 3.1 Diagnosis

| Field | Value |
|---|---|
| Phase 0 outcome | `information_missing` at the current event timing |
| Diagnosis record | [`docs/reports/2026-12-14/model-information-diagnosis-v2.md`](../../reports/2026-12-14/model-information-diagnosis-v2.md) |
| Data gate | Passed by `DATA-2026-12-14-BTCUSDT-MODEL-DEV-01` |
| Route | Model amplification / Model Change |

Phase 0 v2 used the admissible BTCUSDT 2018–2020 and EURUSD 2018–2019 series.
No event family passes. The volume-profile state is persistent, not event-timed;
`signal.profile_poc_cross` is the closest timing candidate but its LCB is
-0.12% and its shuffle p is 0.2438. The approved campaign tests the three
timing hypotheses as conditioned cells on the existing readings. It adds no
model event and no code; a passing cell is a Candidate for a primary validation
cell, not a baseline.

## 3.2 Autonomous campaign

| Field | Value |
|---|---|
| Campaign allowed | `yes`, bounded exploratory |
| Cell budget | 3 cells: POC retest, VA acceptance, POC in context 1 |
| Compute budget | 5 model bundles × 3 cell outputs; one model_dev pass per cell |
| Iteration cap | 1; no variant after a result |
| Selection rule | the screen in §7, declared before the first run |
| Promotion | human only; never automatic; no validation access |

The campaign is complete. `CELL-01` and `CELL-02` were retired at development;
`CELL-03` passed the exploratory screen and was promoted to one-shot validation.
The validation failed: +1.89% lift, -1.49% LCB, random p 0.1658, shuffle p
0.1229. `CELL-03` is retired and no baseline is accepted. The records are
[`model-amplification-campaign.md`](../../reports/2026-12-14/model-amplification-campaign.md)
and [`cell-03-validation.md`](../../reports/2026-12-14/cell-03-validation.md).

## 4. Cells

The three cells are pre-registered exploratory cells. They share one model
bundle spec and the same five instrument-years. Each cell is one hypothesis and
one exact config; no cell is changed after a result.

| Cell | Hypothesis | Config | Primary? |
|---|---|---|---|
| `CELL-01` | A POC cross followed within 5 bars by a same-level POC test carries the cross direction at the test bar | `config/research/PROGRAM-2026-12-14-01/cells/CELL-01/condition.json` | exploratory; no validation |
| `CELL-02` | A value-area breakout that is still outside the area two bars later carries the breakout direction | `config/research/PROGRAM-2026-12-14-01/cells/CELL-02/cell.json` | exploratory; no validation |
| `CELL-03` | A POC cross in `context_code=1` carries more information than the unconditional POC cross | `config/research/PROGRAM-2026-12-14-01/cells/CELL-03/state.json` | retired; one-shot validation failed |

The committed spec is
`config/research/PROGRAM-2026-12-14-01/cells/spec-btcusdt.json`: all 69
signal-role events plus the volume-profile context events (`level.profile_poc_test`,
`level.profile_vah_test`, `level.profile_val_test`, `level.profile_va_break`,
`level.profile_va_reentry`), with `signal.profile_poc_cross` as the prediction.
The EURUSD run substitutes `instrument: EURUSD` in its local copy.

Rules:

- every cell is pre-registered before the first run;
- a cell is not changed after its result is seen;
- a failed cell is retired, not retried with a variant;
- exploratory cells are labelled and are not counted as confirmatory evidence;
- the selection rule in §7 is declared before the first run.

## 5. Partitions and data budget

| Partition | Window | Use |
|---|---|---|
| `model_dev` | 2018-01-01..2020-12-31 | Exploration and screening |
| `model_validation` | 2021-01-01..2022-12-31 | Not opened |

The campaign uses BTCUSDT 2018–2020 and EURUSD 2018–2019: 38,394 hourly bars.
`model_validation` is not opened. No confirmatory cell is declared.

## 6. Correction

| Field | Value |
|---|---|
| Method | `bonferroni` |
| Primary cells | 3 exploratory cells |
| Family-wise alpha | `0.05` |
| Corrected alpha | `0.0167` |
| Notes | the correction covers the whole campaign |

The correction is declared before the first run. It covers all three cells.

## 7. Green criteria

An exploratory cell passes the screen only when:

| Criterion | Threshold |
|---|---|
| Sample | n ≥ 200 and clusters ≥ 20 |
| Lift | lift > 0 and LCB > 0 |
| Controls | random p ≤ 0.0167 and shuffle p ≤ 0.0167 |
| Timing | back-lag lift ≤ 1% or lift − back-lag ≥ 1% |
| Replication | at least 3 positive instrument-years of 5 |

A passing cell is a Candidate for a primary validation cell, not a baseline. It
does not open `model_validation`, a strategy run, or a baseline. No Quant
Validator record is claimed for an exploratory cell.

## 8. Concurrency and ownership

Config-only cells write one output directory per cell under
`data/research/model-amplification/`. The three cells share the read-only model
bundles and source data. No worktree or branch is created per cell. The
coordinator may rank results, but it does not promote, accept, or edit a cell
after a result.

## 9. Stop rule

The campaign stops when:

- no cell passes the screen; the campaign then closes with no candidate;
- the cell budget or iteration cap is reached;
- a data or model prerequisite is missing;
- a validation cell fails; the candidate is retired;
- a cell would require a model code change without a Model Change plan;
- the human stops it.

A campaign that stops does not open the strategy tier. A new hypothesis needs a
new approved charter.

## 10. Validation access

| Field | Value |
|---|---|
| Access | `one_shot`; used 2026-12-14 |
| Approved by | human |
| Approved on | 2026-12-14 (UTC) |
| Promoted cells | `CELL-03` |
| Result | failed; `CELL-03` retired |
| Further access | none; a new hypothesis needs a new charter |

## 11. Human approval

- Approved by: human
- Approved on: 2026-12-14 (UTC)
- Scope: the diagnosis, premise, cells, campaign budget, selection rule,
  correction, and stop rule above
- Not authorized: a different cell, event, timeframe, target, stop, horizon,
  filter, cost, validation access, or a baseline

## 12. Closeout

| Field | Value |
|---|---|
| Verdict | `no_edge`; CELL-03 validation failed and is retired |
| Accepted baseline | none |
| Registry | `docs/improvement/` |
| Evidence | [`model-amplification-campaign.md`](../../reports/2026-12-14/model-amplification-campaign.md), [`cell-03-validation.md`](../../reports/2026-12-14/cell-03-validation.md), and cell outputs |
| Cleanup | local outputs archived after preservation |
