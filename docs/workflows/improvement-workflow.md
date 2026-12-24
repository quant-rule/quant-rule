# Improvement Workflow

- Date: 2026-11-01 (UTC)
- Updated: 2026-11-17 for the v3 research ledger and manifest
- Status: Current; the gateway command surface, the v3 research-ledger store, the
  research commands and Research screen are implemented; v3 strategy_dev
  submissions exist and remain undecided; no strategy or portfolio baseline is
  accepted
- Scope: model, strategy, and portfolio improvement runs
- Boundary: [`docs/architecture/decision-layers.md`](../architecture/decision-layers.md)

## Purpose

The Improvement Workflow decides whether a change improves the trading system.
It changes one tier at a time, freezes everything else, and compares the result
against an accepted baseline on data the change was not tuned on. The unit of
work is a recorded run, not a recollection of a backtest.

It does **not** fix program defects. A crash, a wrong value, a contract
violation, or a broken test is routed to the [Audit Workflow](audit-workflow.md).
It also does not accept its own result: a baseline is accepted by the human.

## The cycle

```text
Run -> Results -> Review -> New Hypothesis
```

| Stage | Question | Owner | Output |
|---|---|---|---|
| Run | What is the one hypothesis, and which tier and partition test it? | Loop Governor | A v3 pre-registration in the evidence ledger, then a linked pipeline run |
| Results | What did the run produce? | Result Analyst | Artifacts, a results table, and the `research compare` published-number table |
| Review | Is the result better than the baseline after costs, on the validation data, and without post-hoc changes? | Result Analyst | A review record with a recommendation |
| New Hypothesis | Do we accept a baseline, route a program defect, change one tier, or stop? | Triage Officer | One explicit `research decide` note and the next run, or `no edge` |

A run is not a result until its artifacts are reproducible. A result is not a
baseline until the human accepts it with `research decide`. The product command
path is explicit: nothing submits, compares, or accepts automatically. An agent
operator may drive an approved autonomous campaign; the product still does not.
A model-tier improvement run is still a coupled full run with a strategy file;
it is not a model-only run.

## Diagnosis before a program

Phase 0 is read-only and uses `model_dev`. It measures whether the current model
families contain forward information: conditional lift, stability across
regimes, coverage, and cluster counts. It does not read strategy P&L.

| Outcome | Route | Not allowed |
|---|---|---|
| Information missing | Model amplification or Model Change | Strategy runs |
| Information present but rule failed | Strategy Research | Model change to rescue the rule |
| Strategy EV present but account outcome poor | Execution or Portfolio Research | Re-tuning the strategy |
| Data or program defect | Audit or Data Lifecycle | Any tier run |

A model claim is not automatically directional. The claim types are `direction`,
`magnitude`, `risk`, `context`, `structure`, and `diagnostic`; each has its own
target and success criterion. A risk or context claim can support sizing or
filtering without choosing a side. The contract is
[`typed-claims.md`](../model/2026-12-14/typed-claims.md).

The diagnosis record is a dated
`docs/reports/<YYYY-MM-DD>/<scope>-diagnosis.md`. The layer definitions are in
[`decision-layers.md`](../architecture/decision-layers.md).

## Tiers

The three tiers run in order. A tier may not skip its gate, and a later tier may
not start while an earlier tier has no accepted baseline.

| Tier | Question | Changed | Frozen | Development data | Validation data | Promotion gate |
|---|---|---|---|---|---|---|
| Model Run | Does the measurement or claim improve without breaking causality or determinism? | Model implementation and model configuration | Data, strategy, execution, portfolio, analytics | `model_dev` | `model_validation` | Contract, causality, determinism, availability, coverage, and descriptive review pass; no D; grades recorded; every claim is typed and evaluated against its own target. A/B may be standalone signals; C must be an explicit strategy hypothesis. Human accepts the model baseline |
| Strategy Run | Does the rule produce a cost-inclusive edge from the accepted model? | Strategy rule, strategy configuration, and strategy thesis | Data, accepted model baseline, execution, portfolio, analytics | `strategy_dev` | `strategy_validation` | Pre-registered green criteria met on the one-shot validation; Quant Validator record; human accepts the strategy baseline |
| Portfolio Run | Do execution and portfolio mechanics improve the account outcome from the accepted strategy? | Execution and portfolio configuration | Data, accepted model baseline, accepted strategy baseline, analytics | `portfolio_dev` | `portfolio_holdout` | Pre-registered green criteria met on the one-shot holdout; Quant Validator record; human accepts the portfolio baseline |

### Tier runbooks

The tier table is the spine. The tier-specific questions, commands, and gates are
in these runbooks:

| Tier | Runbook |
|---|---|
| Model | [`model-research.md`](model-research.md) and [`model-change.md`](model-change.md) |
| Strategy | [`strategy-research.md`](strategy-research.md) |
| Portfolio | [`portfolio-research.md`](portfolio-research.md) |
| Parallel cells | [`research-swarm.md`](research-swarm.md) |

### Model trust grades

Model evidence records one grade per published event/state family:

| Grade | Meaning | Allowed use |
|---|---|---|
| A | Passes the model checks and the pre-registered validation criteria | Usable in a strategy |
| B | Passes with a documented limitation | Usable in a strategy; the limitation is recorded in the baseline |
| C | Diagnostic only; not trusted enough to gate a trade | Research and diagnosis only; cannot feed a strategy decision |
| D | Fails a model check or the validation criteria | Blocks promotion; no strategy run until a new model hypothesis is accepted |

A model run with any D family stops the sequence. The next action is a model
hypothesis, not a strategy run.

The central rubric is in [`claim-contract.md`](../model/2026-12-17/claim-contract.md);
thresholds are metric-specific and frozen before outcomes. The programme error
budget is hierarchical FWER two-level Bonferroni for `PROGRAM-2026-12-17-01`;
each future wave creates a new immutable programme version with its own budget.
Model development, claim promotion, and one-shot validation are distinct
stages; the append-only experiment ledger records every alternative tested.
Model confirmation and strategy confirmation use separate untouched partitions.

A frozen research probe (`quantrule.research-probe/v1`) is the only place
diagnostic/unaccepted candidate claims are evaluated: evaluation rules, control strategy, execution, portfolio content hashes, and
manifest hash are frozen before the run;
the probe never accepts a claim and is never selectable by a production
strategy.

## Changed and frozen components

One tier changes; everything else is frozen by run identity and configuration
hash.

| Component | Model Run | Strategy Run | Portfolio Run |
|---|---|---|---|
| Data | Frozen | Frozen | Frozen |
| Model | **Changed** | Frozen at the accepted baseline | Frozen at the accepted baseline |
| Strategy | Frozen at the accepted baseline or a fixed control | **Changed** | Frozen at the accepted baseline |
| Execution | Frozen | Frozen | **Changed** |
| Portfolio | Frozen | Frozen | **Changed** |
| Analytics | Frozen | Frozen | Frozen |

- **Data is never a tier.** A data defect is fixed through the Audit Workflow and
  gets a new data version; every affected baseline is then re-established. The
  data process is [`data-lifecycle.md`](data-lifecycle.md).
- **Portfolio constraints are part of the portfolio config.** A change to
  sizing, costs, leverage, or drawdown is a Portfolio Run; it is not a separate
  workflow.
- **Analytics is measurement, never a performance lever.** If the measurement is
  wrong, fix it under the Audit Workflow before the run or invalidate the run.
- **A change that spans tiers is split.** If a hypothesis needs a model and a
  strategy change, it is two runs with two gates, not one confounded run.

## Data partitions

The partitions are fixed. A run reads only its own development or validation
partition, and the manifest names it.

| Partition | Window | Use |
|---|---|---|
| `model_dev` | 2018-01-01..2020-12-31 | Model development |
| `model_validation` | 2021-01-01..2022-12-31 | Historical model confidence validation |
| `model_confirmation` | 2023-01-01..2023-12-31 | One-shot multi-model claim confirmation (8 approved instruments) |
| `strategy_dev` | 2018-01-01..2022-12-31 | Strategy candidates |
| `strategy_validation` | 2024-01-01..2024-12-31 | One-shot strategy out-of-sample |
| `portfolio_dev` | 2024-01-01..2024-12-31 | Portfolio variants |
| `portfolio_holdout` | 2025-01-01..2025-12-31 | Final portfolio holdout |

- **2023 belongs only to `model_confirmation`.** No other partition covers it;
  the approved model-confirmation universe and quality gates are recorded in
  `docs/config/2026-12-16/data-change-MODEL-CONFIRMATION-01.md`.
- **2024 answers two different questions.** `strategy_validation` judges a frozen
  strategy; `portfolio_dev` tests execution and portfolio variants after the
  strategy baseline is accepted. A portfolio variant may not re-tune the strategy
  on 2024.
- **A development run may not read a validation partition or the holdout.** The
  manifest must declare the matching partition; the run config must match the
  declaration. A breach invalidates the run; see the [run contract](run-contract.md).
- **Validation is one-shot per hypothesis.** A candidate is frozen by
  configuration hash before its validation run. A change after that point is a
  new hypothesis.

## Autonomy boundary

The workflow is autonomous in execution and reporting, and human-owned at
acceptance.

| Action | Agent | Human |
|---|---|---|
| Define a run under an approved tier and protocol | May | Approves the protocol |
| Create the v3 pre-registration, execute the matrix, produce artifacts | May | — |
| Review the linked run and propose a decision | May | — |
| Update the generated v2 index | May, for historical reproduction only | — |
| Accept or replace a baseline | May propose only | **Accepts** |
| Change strategy or portfolio constraints | No | **Owns** |
| Change a partition, cost assumption, threshold, or green criterion after seeing a result | No | **New pre-registration** |
| Open the portfolio holdout | May execute the approved one-shot access | **Approves the protocol**; a second access needs a new decision |
| Declare an edge from one run | No | **Decides acceptance** |
| Delete a run or baseline | No | **Authorizes cleanup** |

Autonomy here concerns the improvement run. Commits, pushes, pull requests,
merges, releases, and destructive Git operations remain gated by `AGENTS.md`
section 9.

## Green criteria

A run declares its green criteria in the manifest **before** it executes. The
criteria are part of the run identity; a post-hoc change makes the run invalid.

A new manifest uses the structured scorecard object:

```json
{"criteria": [
  {"metric": "profit_factor", "operator": "gte", "target": 1.2, "unit": "ratio"},
  {"metric": "max_drawdown", "operator": "lte", "target": 0.2, "unit": "fraction"}
]}
```

`metric` is a published portfolio metric, or a model metric such as
`1m.coverage_share`; `operator` is `gte`, `lte`, `gt`, `lt`, or `eq`; `target`
is a finite number; `unit` is a label. A historical free-form object is still
accepted for reproduction, but it is not scored.


Every tier requires:

- a pre-registered hypothesis, tier, partition, costs, and pass/fail rule;
- realistic fees, slippage, funding, and commission;
- an out-of-sample or validation result that was not used for tuning;
- the minimum trade count and exposure recorded before the run;
- drawdown within the portfolio drawdown limit;
- stability across the pre-registered cells;
- deterministic, byte-identical artifacts on a rerun;
- no open Critical or Major audit finding on the changed path;
- a Quant Validator record for a model or strategy behavior change;
- no unrecorded variation.

Tier-specific gates are in the [tiers](#tiers) table. A portfolio result is not
green because `portfolio_dev` looks good; it is green only when the one-shot
holdout meets the pre-registered criteria.

## Programs, hypotheses, and research budget

The workflow runs **programs**, not isolated strategy attempts. A program is a
premise plus a finite set of pre-registered hypotheses; a hypothesis is one test
of that premise. A program must not become a search for a passing configuration.

Before the first run, the human approves a program charter with: the premise and
economic rationale; the tier and frozen inputs; the exact cell list and configs;
the development and validation partitions; costs and green criteria; the
multiple-testing correction and primary-cell count; the iteration cap; and the
stop rule. The template is
[`docs/governance/<date>/program-charter-template.md`](../governance/2026-11-04/program-charter-template.md).

| Rule | Meaning |
|---|---|
| Exploration | Read-only; development partition only; never supports a claim |
| Confirmation | Frozen, pre-registered; validation one-shot per hypothesis |
| Batch | A finite pre-registered list, not a parameter sweep |
| Correction | Declared before the first run; covers the whole campaign |
| Reporting | Every variation tried is recorded, including failures |
| Selection | An approved campaign may rank exploratory cells; the human promotes to validation |
| Stop | Stop when the premise is falsified, the budget is exhausted, or the human stops it |
| Restart | A new program needs a new premise and a new approved charter; it reuses the platform |

An approved, bounded **autonomous campaign** may generate, run, rank, and
propose exploratory cells. It must record every cell and failure, declare the
selection rule before the first run, and apply the campaign correction. It may
not promote to validation, accept a baseline, reuse a validation partition, hide
a failure, or change the event, timeframe, target, stop, horizon, filter, or cost
after seeing a result. The full boundary is
[`decision-layers.md`](../architecture/decision-layers.md) section 7.

The validation partitions are a scarce data budget. A partition used to choose
among hypotheses is no longer fresh for those hypotheses; the program registry
records every use. Reusing a partition is a new program with a disclosed
limitation, not a silent second confirmation.

The full mandate is
[`docs/governance/<date>/research-mandate.md`](../governance/2026-11-04/research-mandate.md).
The campaign runbook is `docs/workflows/research-swarm.md`; the program-platform
PR adds it.

## Stop conditions

Stop and record the reason when:

- a model family grades D — do not start a strategy run; open a model hypothesis;
- no strategy candidate is green on `strategy_validation` — record `no edge` and
  do not optimize a portfolio;
- the portfolio holdout fails — do not accept a portfolio baseline; stop or
  pre-register a new hypothesis;
- a data partition is missing or fails validation — stop; the only approved
  fallback in the reset plan is 2024 H2 for the 2025 holdout, recorded as a
  limitation;
- a Critical or Major audit finding is open on the affected path;
- the iteration cap or compute budget is reached;
- a threshold, cost, split, or criterion changed after a result was seen;
- a program defect invalidated the run — record it in
  [`INVALIDATIONS.md`](../improvement/INVALIDATIONS.md), fix it under the Audit
  Workflow, and re-run;
- the evidence conflicts, the manifest is invalid, or an approval is missing.

A stop is a valid outcome. The workflow is not required to turn a red result
into a green one.

## Artifacts

| Artifact | Current path |
|---|---|
| V3 pre-registration | `research.improvement_runs` in the evidence service, scoped to the active profile |
| Pipeline link and canonical digest | `research.improvement_runs`, recorded once after submission |
| Human decision and note | `research.improvement_runs`, recorded once |
| Baseline registry | `docs/improvement/baselines.md`; mirrored in append-only `research.baselines` |
| Invalidation tombstones | `docs/improvement/INVALIDATIONS.md`; mirrored in append-only `research.invalidations` |
| Run record guide | [`docs/improvement/README.md`](../improvement/README.md) |

The v3 record is a gateway-reference pre-registration. It does not create a local
run folder, copy a config, or write a generated index. The local
`data/improvement/<YYYY-MM-DD>/<run-id>/` folders, the `index.json`/`index.md`
files, and the Python `tools/improvement/` run-store tooling are historical v2
records. They are recoverable from Git history only, to reproduce a pre-v3 run. The current store is
Rust in the evidence service; it never computes a signal. Baseline acceptance and
invalidation remain human decisions, and the committed `docs/improvement/`
registry remains the human-owned source of truth.

## Related documents

- [Run contract](run-contract.md)
- [Model research](model-research.md)
- [Model change](model-change.md)
- [Strategy research](strategy-research.md)
- [Portfolio research](portfolio-research.md)
- [Research swarm](research-swarm.md)
- [Data lifecycle](data-lifecycle.md)
- [Audit Workflow](audit-workflow.md)
- [Refactor Workflow](refactor-workflow.md)
- [Improvement Workflow roles](../roles/2026-10-30/improvement-workflow-roles.md)
- [Improvement registry](../improvement/README.md)
- [Workflow reset execution plan](../execution-plans/2026-11-01/workflow-reset.md)
- [`AGENTS.md` section 11](../../AGENTS.md)
