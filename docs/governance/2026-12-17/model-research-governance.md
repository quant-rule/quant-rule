# Multi-Model Research Governance Record (D1, D6, D9)

- Date: 2026-12-17 (UTC)
- Status: Current Phase 0/1 governance contract
- Approval: Human, 2026-12-19 (UTC), gap-closure decision record [`multi-model-gap-closure-decisions.md`](../../governance/2026-12-19/multi-model-gap-closure-decisions.md) (D1/D6/D9 and programme version 2), [`multi-model-gap-closure-2-decisions.md`](../../governance/2026-12-19/multi-model-gap-closure-2-decisions.md) (programme version 3 full-search correction), and [`multi-model-final-closure-decisions.md`](../../governance/2026-12-19/multi-model-final-closure-decisions.md) (programme version 4 reconciliation)
- Claim type: ADR (Architecture Decision)
- Related: [`claim-contract.md`](../../model/2026-12-17/claim-contract.md), [`model-premise-campaign.md`](model-premise-campaign.md), [`model-research.md`](../../workflows/model-research.md)

## 1. D1 — multiplicity, programme version, and error budget

The error-control objective is hierarchical family-wise error control (FWER)
implemented as equal two-level Bonferroni unless a wave charter records a
different pre-registered method approved by the Quant Validator before any
confirmatory outcome. For `PROGRAM-2026-12-17-01` the family is the 15 ten-cell
model families (150 primary cells) **and the full recorded search ledger of
887 opportunities**: per-model family alpha is `0.05 / 15` and the applied
per-premise/full-search alpha is `0.05 / 887 = 0.000056369785794813985`
(version 4); exploratory cells receive no confirmatory credit. Within each model, the ten-cell within-model correction is the second
level; promotion requires the model primary family and the programme-wide
correction to pass; one passing claim never overrides the family correction.

A research programme version is immutable once a confirmatory result is
accessed. It records the error-control objective, programme family definition,
model-family acceptance rule, allocated alpha/error budget per wave, consumed
budget, and a parent version. Adding a model or claim family creates a new
programme version with its own explicitly allocated budget; it cannot inherit
the original 15-model budget. Current programme: `PROGRAM-2026-12-17-01`
version 4 (migration `0042_programme_search_space_v4`; versions 1–3 remain
immutable history), budget 0.05, model families 15, primary cells 150, full
recorded search opportunities 887 (150 primary cells, 147 remaining-wave
registered claims including 28 support claims, 14 trend registered claims, 129
prior campaign cells — 3 + 10 + 90 + 26, including all three
`PROGRAM-2026-12-14-01` cells — and 447 legacy validation records), consumed 0,
applied full-search alpha `0.05 / 887 = 0.000056369785794813985`. The
opportunity total is a conservative envelope over overlapping scopes and must
never understate the recorded search. Version 2 recorded the search ledger but
used the historical 150-cell alpha; version 3 recorded 884 opportunities and
applied `0.05/884`; version 4 corrects the omitted prior programme cells. No
development pass existed under any alpha, so the stricter alpha cannot convert
a disposition to pass. The complete committed ledger is
`config/research/PROGRAM-2026-12-17-01/experiment-ledger-v2.json` (279
individual experiment entries; the superseded ledger remains frozen as version
3 history), with the 447 legacy validation records bound by SHA-256 reference
to `docs/registry/validation.json`. Version 1 remains immutable history.

## 2. Three stages and append-only experiment ledger

| Stage | Partition | Evidence status |
|---|---|---|
| Model development | `model_dev` only | Exploratory only; never confirmation |
| Claim promotion | Frozen specification | Confirmatory preparation |
| One-shot validation | Untouched model-confirmation / validation partition | Final model-level evidence |

The experiment ledger is append-only and chronological. Each experiment has an
immutable experiment ID, pre-registration timestamp, config/code hash, parent
hypothesis, data partition, result reference, and optional auditable amendment
chain. It records every indicator, parameter, threshold, horizon, timeframe,
cohort, abandoned programme, rejected variant, and strategy combination tested;
the programme multiplicity correction covers that recorded search space and
never understates it.

## 3. Two-level confirmation

1. **Model confirmation** evaluates frozen model hypotheses and claim families
   on the untouched model-confirmation partition.
2. **Strategy selection** uses accepted model claims and development evidence;
   the subset, combination rules, parameters, and complexity budget are frozen.
3. **Strategy confirmation** evaluates the complete frozen strategy on a
   separate untouched strategy-confirmation partition that never influenced
   model selection, strategy construction, parameter selection, or exploratory
   work.

Accepting individual models does not establish that their combination works.
If no suitable untouched strategy-confirmation partition exists, the strategy
remains a development candidate and receives no independently confirmed
baseline. A shared confirmation partition is valid only when the full family
and multiplicity policy were frozen before access; repeated result-driven
hypothesis changes destroy that status.

## 4. Frozen model research probe

Candidate domain models can produce diagnostic-only/unaccepted claims and
evaluate them in a frozen research probe: fixed evaluation rules, fixed control
strategy, fixed execution config, fixed portfolio config, and a probe
identity/manifest hash frozen before the run. The probe is research-only, cannot
be selected by a production strategy, cannot tune the model from strategy P&L,
and a changed probe is a new pre-registration. Probe execution requires the submitted config's strategy, execution, and
portfolio file hashes to match the frozen manifest, submits the fixed config
through the coupled model-tier pipeline path, accepts only the `model_dev`
partition window (never validation/confirmation), and appends a diagnostic
`coupled_probe_execution` experiment-ledger entry; it creates no
evidence record, validator decision, acceptance, or baseline. Probe evaluation
feeds model-tier claim evaluation and the Quant Validator; after human baseline
acceptance only accepted A/B claims become eligible for production strategy
selection. Production strategy parsing rejects pending/unaccepted/diagnostic/
foreign/probe claims.

## 5. D6 / D9 and scope gates

- **D6** (partition allocation, chronology, purge/embargo, panel alignment):
  Data Steward + Quant Validator + human; required before any confirmation-data
  allocation or access. The allocation contract is
  [`partition-allocation.md`](../../config/2026-12-17/partition-allocation.md);
  synthetic architecture fixtures may proceed without historical confirmation
  evidence.
- **D3** (`price_impact_proxy` formula/units/edge cases) and **D4** (VWAP and
  volume-profile allocation bins/ties/conservation): recorded in
  [model constructs](../../model/2026-12-17/model-constructs.md) and gate only the
  relevant liquidity/volume constructs; they never block trend/volatility work.
- **Pre-outcome validator gate.** Any future confirmatory access requires a
  Quant Validator record approving the procedure, correction family, and
  acceptance thresholds before the first outcome is read; the historical WP5
  review remains a post-outcome closure review.
- **D9** (synthetic/designated fixtures for the trend/volatility probe and
  generic dependency-graph scenarios): Test Engineer + Quant Validator; frozen
  fixtures are `config/research/PROGRAM-2026-12-17-01/probe-trend-volatility.json`
  and `config/research/PROGRAM-2026-12-17-01/probe-volatility.json`,
  `crates/quantrule-model/tests/fixtures/extended_domain_readings_golden.csv`,
  `crates/quantrule-model/tests/fixtures/panel_domain_readings_golden.csv`, and
  `crates/quantrule-app/src/model_orchestration.rs` tests. Phase 2 uses only
  synthetic fixtures and consumes no historical confirmation data.
