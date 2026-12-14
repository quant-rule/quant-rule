# Model Amplification — Candidate Charter

- Date: 2026-12-14 (UTC)
- Program ID: `PROGRAM-2026-12-14-01`
- Status: Proposed; data gate passed; awaiting human approval; no run authorized
- Owner: human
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
-0.12% and its shuffle p is 0.2438. The first model hypotheses are a POC cross
with confirmation/retest, a value-area breakout with acceptance, and a
volatility-term-structure filter. They require a Model Change plan and exact
cell configs; no cell below runs before that approval.

## 3.2 Autonomous campaign

| Field | Value |
|---|---|
| Campaign allowed | `no` until the human approves this charter |
| Cell budget | one primary cell per candidate family; exact count fixed at approval |
| Compute budget | declared at approval |
| Iteration cap | declared at approval |
| Selection rule | declared before the first run; ranking is recorded |
| Promotion | human only; never automatic |

## 4. Cells

The cell list is finite but the exact configs are fixed only in the approved
revision. No cell runs before that approval.

| Cell | Hypothesis | Candidate family | Config | Primary? |
|---|---|---|---|---|
| `CELL-01` | Opening-range information test | Session/opening range | to be fixed | candidate; exact config pending Model Change |
| `CELL-02` | Volatility term structure filter | ATR term / range expansion / asymmetry | to be fixed | candidate; exact config pending Model Change |
| `CELL-03` | POC cross with confirmation/retest | Volume-profile timing | to be fixed | first candidate; exact config pending Model Change |
| `CELL-04` | Multi-timeframe alignment | Strategy context, not a model event | not a model cell | no; route to Strategy Research |
| `CELL-05` | Candle order-flow imbalance / illiquidity | New measurement | to be fixed | candidate; after Model Change |
| `CELL-06` | Cross-asset relative strength | Panel measurement | to be fixed | candidate; after Model Change + Data Lifecycle |

Rules:

- every cell is pre-registered before the first run;
- a cell is not changed after its result is seen;
- a failed cell is retired, not retried with a variant;
- exploratory cells are labelled and are not counted as confirmatory evidence;
- an approved campaign may generate exploratory cells, but every cell is
  recorded and the selection rule is declared before the first run.

## 5. Partitions and data budget

| Partition | Window | Use |
|---|---|---|
| `model_dev` | 2018-01-01..2020-12-31 | Exploration and gate |
| `model_validation` | 2021-01-01..2022-12-31 | One-shot confirmation |

The validation partition has not been used by this program. The exact
confirmatory cell count and validation access are fixed at approval.

## 6. Correction

| Field | Value |
|---|---|
| Method | `bonferroni` or a pre-registered alternative |
| Primary cells | fixed at approval |
| Family-wise alpha | `0.05` |
| Notes | the correction covers the whole campaign |

The correction is declared before the first run. It covers the whole campaign,
including exploratory cells, not only the declared primary cells.

## 7. Green criteria

A model cell is green only when:

- the construct, causality, determinism, golden, edge-case, availability, and
  coverage checks pass;
- the declared conditional lift, lower confidence bound, control, and
  replication criteria pass on `model_dev`;
- the one-shot `model_validation` result passes the same pre-registered rule;
- no family grades D;
- the Quant Validator record is present;
- the human accepts the model baseline.

No strategy run starts until that baseline is accepted.

## 8. Concurrency and ownership

One worktree or output directory per cell, one branch per cell. Parallel cells
are allowed only when their paths do not overlap. The coordinator may rank
results, but it does not promote, accept, or edit a cell after a result.

## 9. Stop rule

The program stops when:

- Phase 0 finds a data or program defect and routes to Data Lifecycle;
- Phase 0 finds information present and routes to Strategy Research instead;
- no primary cell passes the development gate;
- a validation cell fails;
- the campaign budget or iteration cap is reached;
- the human stops it;
- a shared-file conflict or missing prerequisite blocks the run.

A program that stops does not open the strategy tier. A new program requires a
new premise and a new approved charter.

## 10. Validation access

| Field | Value |
|---|---|
| Access | `none` until approved |
| Approved by | human |
| Approved on | pending |
| Promoted cells | pending |
| Conditions | the development gate passed and the config is frozen |

## 11. Human approval

- Approved by: pending
- Approved on: pending
- Scope: the diagnosis, premise, cells, campaign budget, selection rule,
  correction, and stop rule above
- Not authorized: a different event, timeframe, target, stop, horizon, filter,
  cost, or a second validation access

## 12. Closeout

| Field | Value |
|---|---|
| Verdict | pending |
| Accepted baseline | none |
| Registry | `docs/improvement/` |
| Evidence | run records and candidate docs |
| Cleanup | worktrees and branches removed after preservation |
