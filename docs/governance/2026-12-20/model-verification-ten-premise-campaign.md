# Model Verification Ten-Premise Campaign — Charter

- Date: 2026-12-20 (UTC)
- Program ID: `PROGRAM-2026-12-20-01`
- Status: Closed `no_edge`; all ten cells retired; no claim or baseline accepted
- Owner: human
- Approved by: human instruction, 2026-12-20 (UTC), `aproved proceed fix everything now`
- Coordinator: agent operator (sequential Quant Researcher / Quant Validator passes; not independent review)
- Contract: [research-mandate.md](../../workflows/README.md), [program-charter-template.md](../2026-11-04/program-charter-template.md)
- Boundary: [decision-layers.md](../../architecture/decision-layers.md)
- Pre-registration: [`program.json`](../../../config/research/PROGRAM-2026-12-20-01/program.json), [`claims.json`](../../../config/research/PROGRAM-2026-12-20-01/claims.json)
- Evidence: [`model-verification-premise-campaign.md`](../../reports/2026-12-20/model-verification-premise-campaign.md)
- Claim type: Behaviour Claim; model-tier exploratory campaign, no edge claim

## 1. Premise

Ten previously untested typed model premises test whether unhypothesized event
families already published by the frozen 15-line model portfolio carry forward
range, absolute-movement, path-reaction, or directional information on
`model_dev`. This is a bounded exploratory screen on the existing archived
evaluation bundles; it does not change the model, open a confirmation
partition, accept a claim or baseline, or make ELPM strategy-eligible.

## 2. Economic rationale

| Cell | Measurement | Mechanism |
|---|---|---|
| `CELL-01` | `signal.keltner_breakout` | A close outside a Keltner band marks a volatility break and wider range |
| `CELL-02` | `signal.keltner_position` | A move to a Keltner band edge marks range expansion |
| `CELL-03` | `level.keltner_test` | A test of a Keltner band precedes a path reaction stronger than a non-event baseline |
| `CELL-04` | `signal.volatility_asymmetry_high` | One-sided upward movement precedes larger absolute movement |
| `CELL-05` | `signal.volatility_asymmetry_low` | One-sided downward movement precedes larger absolute movement |
| `CELL-06` | `divergence.atr_bearish` | Fading volatility at a higher high precedes a downward barrier path |
| `CELL-07` | `signal.tsi_cross` | A TSI zero cross precedes wider realized range |
| `CELL-08` | `signal.structure_change` | A market-structure change precedes wider realized range |
| `CELL-09` | `signal.extreme_new` | A fresh confirmed extreme precedes wider realized range |
| `CELL-10` | `signal.vwap_slope` | A VWAP slope-change event precedes wider realized range |

None of these exact source/claim-type/target combinations was evaluated in
`PROGRAM-2026-12-15-01`, `PROGRAM-2026-12-15-02`, `PROGRAM-2026-12-16-01`, or
`PROGRAM-2026-12-17-01`. Prior registry records for these subjects are legacy
construct records except pending direction construct `CLM-0274` for
`signal.tsi_cross`, which is a different typed claim (`direction` vs this
campaign's `magnitude`). No retired claim is re-registered as a variant.

## 3. Tier and frozen inputs

| Field | Value |
|---|---|
| Tier | `model` |
| Changed | model claim set under evaluation |
| Frozen | strategy, portfolio, execution, analytics; registry `2026-12-20.1`; existing 15-line model outputs |
| Model | existing 15-line portfolio; archived evaluation bundles; no model/config change |
| Data | `model_dev` 2018-01-01..2020-12-31, 1h |
| Cohort | BTCUSDT 2018–2020; EURUSD 2018–2019 (five evaluation bundles) |
| Outcome | 20-bar forward horizon; direction barrier 1 ATR target / 1 ATR stop; typed reading outcomes |
| Costs / seed | 0 bps / 0 |
| Validation | `model_validation`, `model_confirmation`, strategy, and portfolio partitions not opened; no validation cell |

### 3.1 Diagnosis and prior records

| Field | Value |
|---|---|
| Phase 0 outcome | prior programmes closed `no_edge` / `no_eligible_baseline`; no accepted multi-model claim or baseline |
| Prior programmes | `PROGRAM-2026-12-15-01`, `PROGRAM-2026-12-15-02`, `PROGRAM-2026-12-16-01`, `PROGRAM-2026-12-17-01` (all closed) |
| Screening | this charter's ten exact sources are new-typed or unused; no exact overlap |
| ELPM boundary | ELPM predictive research remains under `ELPM-RD-001` and Record B; this campaign tests existing 15-line outputs only |

### 3.2 Autonomous campaign

| Field | Value |
|---|---|
| Campaign allowed | bounded exploratory; one evaluator pass per cell |
| Cell budget | 10 cells; one claim each |
| Compute budget | 10 evaluator runs over five read-only evaluation bundles |
| Iteration cap | 1; no retune or variant after a result |
| Selection rule | green criteria in §7, declared before the first run |
| Promotion | human only; no validation access; no baseline acceptance |

## 4. Cells

Exact claims are frozen in `config/research/PROGRAM-2026-12-20-01/claims.json`;
the manifest is `config/research/PROGRAM-2026-12-20-01/program.json`.

| Cell | Hypothesis | Claim | Config |
|---|---|---|---|
| `CELL-01` | `signal.keltner_breakout` raises forward `range_atr` vs non-event bars | event magnitude | `cells/CELL-01` |
| `CELL-02` | `signal.keltner_position` raises forward `range_atr` vs non-event bars | event magnitude | `cells/CELL-02` |
| `CELL-03` | `level.keltner_test` produces stronger path reaction than non-event baseline | event structure | `cells/CELL-03` |
| `CELL-04` | `signal.volatility_asymmetry_high` raises forward `abs_return_atr` vs non-event bars | event magnitude | `cells/CELL-04` |
| `CELL-05` | `signal.volatility_asymmetry_low` raises forward `abs_return_atr` vs non-event bars | event magnitude | `cells/CELL-05` |
| `CELL-06` | `divergence.atr_bearish` predicts a barrier path in its event direction | event direction | `cells/CELL-06` |
| `CELL-07` | `signal.tsi_cross` raises forward `range_atr` vs non-event bars | event magnitude | `cells/CELL-07` |
| `CELL-08` | `signal.structure_change` raises forward `range_atr` vs non-event bars | event magnitude | `cells/CELL-08` |
| `CELL-09` | `signal.extreme_new` raises forward `range_atr` vs non-event bars | event magnitude | `cells/CELL-09` |
| `CELL-10` | `signal.vwap_slope` raises forward `range_atr` vs non-event bars | event magnitude | `cells/CELL-10` |

All cells are exploratory. A failed cell is retired and is not retried with a
changed measurement, timeframe, target, stop, horizon, filter, or cost.

## 5. Partitions and data budget

| Partition | Window | Use |
|---|---|---|
| `model_dev` | 2018-01-01..2020-12-31 | Exploration and screening |
| `model_validation` | 2021-01-01..2022-12-31 | Not opened |
| `model_confirmation` | 2023-01-01..2023-12-31 | Not opened |

Five archived full evaluation bundles are used: BTCUSDT 2018–2020 and EURUSD
2018–2019 at 1h. Evaluation manifests are committed under
`docs/reports/2026-12-20/model-verification-results/evaluation-manifests/`.
No confirmatory cell is declared.

## 6. Correction

| Field | Value |
|---|---|
| Method | hierarchical FWER Bonferroni over the cumulative recorded search ledger |
| Prior recorded opportunities | 887 |
| New primary cells | 10 |
| Cumulative opportunities | 897 |
| Family-wise alpha | 0.05 |
| Corrected alpha | `0.05 / 897 = 0.00005574136008918618` |
| Notes | The evaluator receives `--primary-cells 897` so its corrected bounds and campaign verdict apply the cumulative family; each programme cell is one of ten. |

The correction is declared before the first run and covers the whole campaign,
including every exploratory cell.

## 7. Green criteria

A cell passes the exploratory screen only when:

| Criterion | Requirement |
|---|---|
| Sample | n >= 200 and clusters >= 20 |
| Effect | evaluator `effect` meets declared `min_effect` in `expected_direction` |
| Uncertainty | evaluator `campaign_verdict` is `pass` at corrected alpha 0.05/897 |
| Controls | random/permutation p <= corrected alpha; direction uses registered controls |
| Replication | at least two distinct instruments are positive; reported for each cell |
| Verdict | evaluator verdict and campaign verdict both `pass` |

A passing cell is a development candidate, not a baseline; it cannot open
validation, strategy, or portfolio work without a separate human approval and
claim registration. No Quant Validator record is claimed for an exploratory
cell.

## 8. Concurrency and ownership

| Field | Value |
|---|---|
| Max parallel cells | 3 evaluator processes |
| Worktree root | `/home/zantgo/Proyectos/quant-rule--elpm-production-verification` |
| Cell ownership | one output directory per cell under local `quant-rule-data/tmp/elpm-premise-2026-12-20` |
| Shared read-only files | archived evaluation bundles, registry, claims file |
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
| Access | `none` |
| Approved by | human (no validation access requested) |
| Promoted cells | none |
| Conditions | not applicable |

## 11. Human approval

- Approved by: human
- Approved on: 2026-12-20 (UTC)
- Instruction: `aproved proceed fix everything now`
- Scope: verification of the approved ELPM production integration and this
  bounded ten-cell exploratory charter on `model_dev`
- Not authorized: accepting any claim or baseline, opening validation or
  confirmation, strategy or portfolio research, changing the model, or
  modifying approved ELPM mathematics

## 12. Closeout

| Field | Value |
|---|---|
| Verdict | `no_edge`; all ten exploratory cells retired |
| Accepted baseline | none; `MODEL-2026-12-15-01` unchanged |
| Registry | `docs/improvement/programmes.md` |
| Evidence | [`model-verification-premise-campaign.md`](../../reports/2026-12-20/model-verification-premise-campaign.md) and `docs/reports/2026-12-20/model-verification-results/` |
| Cleanup | worktree and branch removed only after human acceptance and merge |
