# Balance-Price Ten-Premise Campaign — Charter

- Date: 2026-12-28 (UTC)
- Program ID: `PROGRAM-2026-12-28-01`
- Status: Approved pre-registration; blocked on prerequisite Model Change; no cell run; no claim or baseline accepted
- Owner: human
- Approved by: human instruction, 2026-12-28 (UTC), `aproved proceed`
- Coordinator: agent operator (sequential Quant Researcher / Quant Developer passes; not independent review)
- Contract: [research-mandate.md](../2026-11-04/research-mandate.md), [program-charter-template.md](../2026-11-04/program-charter-template.md)
- Boundary: [decision-layers.md](../../architecture/decision-layers.md)
- Pre-registration: [`program.json`](../../../config/research/PROGRAM-2026-12-28-01/program.json), [`claims.json`](../../../config/research/PROGRAM-2026-12-28-01/claims.json)
- Claim type: Behaviour Claim; model-tier exploratory campaign, no edge claim

## 1. Premise

Ten model-tier premises test whether the causal `balance_price` volume-profile
median reading and the derived state/event transforms frozen in §4.1 carry
forward directional, magnitude, risk, structural, or context information on
`model_dev`. `balance_price` is the volume-weighted median bin center of the
existing 96-bar/24-bin rolling profile. It is currently a diagnostic reading;
this charter authorizes pre-registration only and does not modify the model,
open a validation partition, accept a claim, or accept a baseline.

## 2. Economic rationale

| Cell | Measurement / condition | Mechanism |
|---|---|---|
| `CELL-01` | `balance_price_displacement_atr` sign | Trading above/below the volume-weighted median marks acceptance in the upper/lower half of traded value |
| `CELL-02` | `balance_price_reclaim_signal` (+1/-1 close cross) | Reclaim or loss of the volume-weighted median marks a transition in accepted value |
| `CELL-03` | `balance_price_migration_atr` sign | A rising/falling volume-weighted median marks value migration |
| `CELL-04` | `balance_price_compression_atr` | Stable median acceptance concentrates positioning before a wider range resolution |
| `CELL-05` | `abs_balance_price_displacement_atr` | Price far from the volume-weighted median marks an unstable acceptance point and wider range |
| `CELL-06` | `balance_price_upper_stretch_atr` | Extension above the volume-weighted median marks late long positioning and downside risk |
| `CELL-07` | `level.balance_price_test` | A defended test of the volume-weighted median marks a path reaction stronger than non-event bars |
| `CELL-08` | `balance_price_poc_relation` context on reclaim | POC above the median puts the most-traded price in the upper half and supports reclaim continuation |
| `CELL-09` | `rvol_fast` context on the balance-price test | High relative volume at the median is real transfer/defence rather than a low-volume probe |
| `CELL-10` | balance-price side context on `signal.profile_va_breakout` | A value-area breakout aligned with the median side indicates accepted value migration |

## 3. Tier and frozen inputs

| Field | Value |
|---|---|
| Tier | `model` |
| Changed | model claim set under evaluation |
| Frozen | strategy, portfolio |
| Frozen other | execution, analytics |
| Current model | `model:price-core@2026-12-28`; no baseline accepted for this edition |
| Registry | `2026-12-28.1`; prerequisite Model Change must freeze the derived construct edition |
| Data | `model_dev` 2018-01-01..2020-12-31, 1h |
| Cohort | BTCUSDT 2018–2020 and EURUSD 2018–2019 (five evaluation bundles) |
| Outcome | 20-bar forward horizon; direction barrier 1 ATR target / 1 ATR stop; typed reading outcomes |
| Costs / seed | 0 bps / 0 |
| Validation | `model_validation`, `model_confirmation`, strategy, and portfolio partitions not opened |

### 3.1 Diagnosis and prior records

| Field | Value |
|---|---|
| Phase 0 outcome | prior model programmes closed `no_edge` / `no_eligible_baseline`; no accepted baseline for the current edition |
| Prior programmes | `PROGRAM-2026-12-20-01` closed `no_edge`; earlier programmes closed; no outstanding active run |
| Screening | all ten premises use the new `balance_price` construct or a derived transform not present in prior claim inventories |
| Baseline | `MODEL-2026-12-25-01` is historical for `model:price-core@2026-12-25`; no baseline for `2026-12-28` |

### 3.2 Prerequisite Model Change and evaluator gates

No cell may run until all of the following are satisfied:

1. A Model Change registers the derived readings and event in §4.1 with exact
   formulas, availability, null rules, role, parameters, claims, contracts, and
   causality/determinism/golden/edge tests. Model `price-core` already froze on
   2026-12-28; the new edition date must be assigned by the human on a later UTC
   day under the one-freeze-per-day rule, or through another explicitly
   approved model identity path.
2. The `level.balance_price_test` event definition freezes its tolerance,
   direction/neutral semantics, and `available_at` semantics without intrabar
   ordering assumptions.
3. The evaluator supports `interaction_delta` for `CELL-09` where the target is
   the `BP-07-test` structure claim, or the human approves a new pre-registered
   target before any run. `CELL-10` uses the support direction claim
   `BP-SUPPORT-va-direction`; `CELL-08` targets `BP-02-reclaim`.
4. Fresh deterministic `model_dev` evaluation bundles are composed from the
   new model edition with the derived columns and event; the archived
   2026-12-20 bundles do not contain them.
5. The pre-registered claims and cell configs remain unchanged after the first
   result. A failed prerequisite stops the programme before outcomes.

### 3.3 Autonomous campaign

| Field | Value |
|---|---|
| Campaign allowed | bounded exploratory; one evaluator pass per cell after prerequisites |
| Cell budget | 10 cells; one claim each (plus one support claim for CELL-10) |
| Compute budget | 10 evaluator runs over five read-only evaluation bundles |
| Iteration cap | 1; no retune or variant after a result |
| Selection rule | green criteria in §7, declared before the first run |
| Promotion | human only; no validation access; no baseline acceptance |

## 4. Cells

Exact claims are frozen in `config/research/PROGRAM-2026-12-28-01/claims.json`;
the manifest is `config/research/PROGRAM-2026-12-28-01/program.json`. Each cell's
claim snapshot is in its `cells/CELL-xx/claim.json`.

| Cell | Hypothesis | Claim | Config |
|---|---|---|---|
| `CELL-01` | `balance_price` displacement sign predicts forward barrier direction | `BP-01-side` direction | `cells/CELL-01` |
| `CELL-02` | `balance_price` close reclaim/loss predicts forward barrier direction | `BP-02-reclaim` direction | `cells/CELL-02` |
| `CELL-03` | `balance_price` migration sign predicts forward barrier direction | `BP-03-migration` direction | `cells/CELL-03` |
| `CELL-04` | Higher `balance_price` stability precedes wider forward range | `BP-04-compression` magnitude | `cells/CELL-04` |
| `CELL-05` | Larger absolute displacement ranks wider forward range higher | `BP-05-stretch` magnitude | `cells/CELL-05` |
| `CELL-06` | Larger upper stretch ranks larger forward downside excursion higher | `BP-06-downside-risk` risk | `cells/CELL-06` |
| `CELL-07` | A `balance_price` test produces stronger path reaction than non-event bars | `BP-07-test` structure | `cells/CELL-07` |
| `CELL-08` | POC above `balance_price` increases reclaim directional effect | `BP-08-poc-skew` context | `cells/CELL-08` |
| `CELL-09` | Elevated RVOL increases the test path reaction | `BP-09-test-volume` context | `cells/CELL-09` |
| `CELL-10` | Breakout aligned with `balance_price` side has larger directional effect | `BP-10-va-side` context | `cells/CELL-10` |

All cells are exploratory. A failed cell is retired and is not retried with a
changed measurement, timeframe, target, stop, horizon, filter, or cost.

### 4.1 Required derived constructs (not yet registered)

These names and formulas are frozen for the prerequisite Model Change; they are
not current model outputs.

| Construct | Kind | Definition |
|---|---|---|
| `balance_price_displacement_atr` | reading | `(close - balance_price) / atr`; null if `balance_price` or positive ATR is unavailable |
| `balance_price_reclaim_signal` | reading | `+1` when close crosses from `<= balance_price` to `> balance_price`; `-1` on the opposite cross; null otherwise |
| `balance_price_migration_atr` | reading | `(balance_price[t] - balance_price[t-20]) / atr[t]`; null if either endpoint or ATR is unavailable |
| `balance_price_compression_atr` | reading | `-abs(balance_price[t] - balance_price[t-20]) / atr[t]`; higher means more stable |
| `abs_balance_price_displacement_atr` | reading | `abs(close - balance_price) / atr` |
| `balance_price_upper_stretch_atr` | reading | `max(0, (close - balance_price) / atr)` |
| `balance_price_poc_relation` | reading | `sign(POC - balance_price)`: `+1`, `-1`, or `0`; null when either reading is unavailable |
| `level.balance_price_test` | event | close tests `balance_price` within a frozen ATR tolerance and closes back on the approached side; exact tolerance, direction, and `available_at` frozen by Model Change |

## 5. Partitions and data budget

| Partition | Window | Use |
|---|---|---|
| `model_dev` | 2018-01-01..2020-12-31 | Exploration and screening |
| `model_validation` | 2021-01-01..2022-12-31 | Not opened |
| `model_confirmation` | 2023-01-01..2023-12-31 | Not opened |

Five archived-style `model_dev` evaluation bundles are required after the
prerequisite Model Change: BTCUSDT 2018–2020 and EURUSD 2018–2019 at 1h. No
confirmatory cell is declared; the bundles must be regenerated with the
derived columns/event and recorded by manifest.

## 6. Correction

| Field | Value |
|---|---|
| Method | Bonferroni over the cumulative recorded search ledger |
| Prior recorded opportunities | 897 |
| New primary cells | 10 |
| Cumulative opportunities | 907 |
| Family-wise alpha | 0.05 |
| Corrected alpha | `0.05 / 907 = 0.000055126791620727676` |
| Notes | The evaluator receives `--primary-cells 907`; the campaign's own ten cells remain the programme's primary cells. |

The correction is declared before the first run and covers every exploratory
cell and the CELL-10 support claim evaluation.

## 7. Green criteria

A cell passes the exploratory screen only when:

| Criterion | Requirement |
|---|---|
| Sample | n >= 200 and clusters >= 20 |
| Effect | evaluator `effect` meets declared `min_effect` in `expected_direction` |
| Uncertainty | evaluator `campaign_verdict` passes at corrected alpha 0.05/907 |
| Controls | random/permutation p <= corrected alpha; direction uses registered controls |
| Replication | at least two distinct instruments positive; reported for each cell |
| Verdict | evaluator verdict and campaign verdict both pass |
| Risk cells | declared calibration coverage, rank-IC, and ratio criteria pass |

A passing cell is a development candidate, not a baseline; it cannot open
validation, strategy, or portfolio work without separate human approval and
claim registration. No Quant Validator record is claimed for an exploratory
cell.

## 8. Concurrency and ownership

| Field | Value |
|---|---|
| Max parallel cells | 1 (sequential) |
| Worktree root | separate worktree per execution after prerequisite approval |
| Cell ownership | one output directory per cell; no shared writes |
| Shared read-only files | evaluation bundles, registry, claims file |
| Shared write policy | none; every cell writes only its own output directory |

## 9. Stop rule

The programme stops when:

- a prerequisite in §3.2 is missing, including the prerequisite Model Change or
  evaluator support for `CELL-09`;
- no cell passes the screen; the programme closes with no candidate;
- the cell budget or iteration cap is reached;
- a cell would require a model code/config change or a changed criterion;
- a data, bundle, or evaluator prerequisite is missing;
- the human stops it.

A stopped programme does not open the strategy tier. A new hypothesis needs a
new premise and a new approved charter. No failed cell is re-registered as a
variant.

## 10. Validation access

| Field | Value |
|---|---|
| Access | `none` |
| Approved by | human (no validation access requested) |
| Promoted cells | none |
| Conditions | not applicable |

## 11. Human approval

- Approved by: human
- Approved on: 2026-12-28 (UTC)
- Instruction: `aproved proceed`
- Scope: the ten premises, cells, correction, green criteria, and stop rule in
  this charter; prerequisite Model Change is required before any cell run.
- Not authorized: accepting any claim or baseline, opening validation or
  confirmation, strategy or portfolio research, changing the approved model
  without a separate Model Change decision, or inventing a new freeze date.

## 12. Closeout

| Field | Value |
|---|---|
| Status | Approved pre-registration; blocked on prerequisite Model Change; 0/10 cells run |
| Verdict | not run; no claim or baseline accepted |
| Accepted baseline | none |
| Registry | [`docs/improvement/programmes.md`](../../improvement/programmes.md) |
| Evidence | no evaluation evidence yet; pre-registration only |
| Cleanup | worktree and branch removed after charter merge |
