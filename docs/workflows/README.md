# QuantRule Workflows

## Purpose

This folder defines the operating contracts for QuantRule's engineering and
quantitative research work. The workflows are complementary: some decide what to
change, some decide whether a change is correct, some decide whether a change is
an improvement, and some preserve the evidence.

The human remains the sole decision owner. An AI recommendation is not an
approval, and a completed agent task is not accepted until the required human
decisions and evidence are recorded.

## Repository integration

The root [`AGENTS.md`](../../AGENTS.md) is the normative contract and the entry
point. This index routes procedural detail to the workflow documents. Do not
create a second root agent-instructions file.

The current status of the pipeline, model, strategy, portfolio, and tooling is
in [`docs/architecture/README.md`](../architecture/README.md). This index
records workflow status only.

The shell's `help workflows` topic is the in-shell selection guide. It maps an
intention to a workflow and its first command; the full contracts are here.

Historical records are indexed by
[`docs/architecture/README.md`](../architecture/README.md#history). The change
history is in [`CHANGELOG.md`](../../CHANGELOG.md).

## Distributed target

The distributed platform (released as v0.9.0, prepared as v1.0.0) is recorded in
`docs/architecture/` and executed by the `DIST-*` issue tree. Four workflows
change at v0.9.0:

| Workflow | Change |
|---|---|
| [Run Contract](run-contract.md) | A pipeline run is identified by `run_id`, image digest, and canonical digest |
| [Release & Operations](release-operations.md) | The release unit is a container image digest |
| [Data Lifecycle](data-lifecycle.md) | Candles enter by upload and are identified by content |
| [Deprecation & Retirement](deprecation-retirement.md) | The local-first surface has a dated retirement record |

The remaining workflows keep their stages and gates.

## Workflow index

| Workflow | Question | Type | Status | Use now? |
|---|---|---|---|---|
| [`audit-workflow.md`](audit-workflow.md) | Is the program correct and consistent with its contracts? | Engineering assessment | Current | Yes |
| [`refactor-workflow.md`](refactor-workflow.md) | Is the structure cheap to change and provable? | Engineering improvement | Current | Yes |
| [`expert-assessment.md`](expert-assessment.md) | What does an external expert need to assess the next fundamental decision? | Assessment packaging | Current | Yes |
| [`engine-execution.md`](engine-execution.md) | How is one engine run alone, and what does its output prove? | Execution diagnostic | Current | Yes; shipped in v1.3.0 |
| [`backtest.md`](backtest.md) | What did the frozen full configuration do, and can it be reproduced? | Execution evidence | Current | Yes |
| [`end-to-end-verification.md`](end-to-end-verification.md) | Does a clean deployment reproduce a verified digest? | Operations verification | Current | Yes |
| [`full-run.md`](full-run.md) | Does one release exercise every current surface, and does every value match? | Operations verification | Current | Yes |
| [`improvement-workflow.md`](improvement-workflow.md) | Does a change improve the trading system? | Quant spine | Current | Yes; v3 strategy_dev records exist |
| [`run-contract.md`](run-contract.md) | What makes a run valid evidence? | Quant record | Current | Yes; v3 current |
| [`research-swarm.md`](research-swarm.md) | How do pre-registered cells run concurrently? | Quant execution | Current | Yes; no active campaign |
| [`model-research.md`](model-research.md) | Which model measurement deserves promotion? | Quant tier | Current | Yes |
| [`model-change.md`](model-change.md) | How is an indicator or event implemented and registered? | Quant implementation | Current | Yes |
| [`simulation-research.md`](simulation-research.md) | What pattern does a chart-first, hindsight-marked sample imply? | Quant exploration | Current | Yes; development partition only |
| [`strategy-research.md`](strategy-research.md) | Does a rule produce a cost-inclusive edge? | Quant tier | Current | Gated by a model baseline |
| [`portfolio-research.md`](portfolio-research.md) | Do execution and accounting improve the account outcome? | Quant tier | Current | Gated by a strategy baseline |
| [`policy-change.md`](policy-change.md) | Does the human-owned envelope change? | Governance | Historical | No; superseded by run v3 |
| [`data-lifecycle.md`](data-lifecycle.md) | Is the input valid, versioned, and admissible? | Data | Current | Yes |
| [`requirements-design.md`](requirements-design.md) | What should the new capability be? | Engineering upstream | Current | Yes |
| [`execution-plan.md`](execution-plan.md) | How is a substantial change ordered, delivered, reviewed, and cleaned up? | Engineering delivery | Current | Yes |
| [`change-scope.md`](change-scope.md) | How does a change select the gate work it needs, and when is the full gate mandatory? | Engineering delivery | Current | Yes |
| [`release-operations.md`](release-operations.md) | Is this safe to release and recover? | Engineering downstream | Current | Yes |
| [`deprecation-retirement.md`](deprecation-retirement.md) | How is a surface removed without losing history? | Engineering lifecycle | Current | Yes |
| [`recordkeeping.md`](recordkeeping.md) | Where is the evidence and what is its status? | Cross-cutting | Current | Yes |

## How to choose a workflow

| If the change is… | Use |
|---|---|
| A defect, contract drift, test gap, or documentation defect | [Audit Workflow](audit-workflow.md) |
| A structural problem, coupling, file size, or duplication | [Refactor Workflow](refactor-workflow.md) |
| An external expert assessment or frozen self-contained dossier | [Expert Assessment](expert-assessment.md) |
| Running one engine alone for diagnosis | [Engine Execution](engine-execution.md) |
| Producing a coupled backtest or an evidence run | [Backtest Workflow](backtest.md) |
| Verifying a clean deployment or a release candidate | [End-to-End Verification](end-to-end-verification.md) |
| Verifying every current surface of one release in one ordered run | [Full-Run Workflow](full-run.md) |
| A model measurement, event, or family hypothesis | [Model Research](model-research.md) |
| An indicator, event, or model implementation change | [Model Change](model-change.md) |
| A chart-first, hindsight-labeled hypothesis | [Simulation Research](simulation-research.md) |
| A strategy hypothesis | [Strategy Research](strategy-research.md) |
| An execution or portfolio mechanics hypothesis | [Portfolio Research](portfolio-research.md) |
| A data source, version, or partition change | [Data Lifecycle](data-lifecycle.md) |
| A new command, report, or capability | [Requirements & Design](requirements-design.md) |
| A substantial multi-step change, delivery sequence, or reviewer checklist | [Execution Plan](execution-plan.md) |
| A docs, governance, or web-only change that should not compile the workspace | [Change-Scope Gate](change-scope.md) |
| A release, tag, rollback, or incident | [Release & Operations](release-operations.md) |
| Retiring a model, event, command, or data source | [Deprecation & Retirement](deprecation-retirement.md) |
| A record, ID, status, or changelog issue | [Recordkeeping](recordkeeping.md) |
| An improvement run, baseline, or invalidation | [Improvement Workflow](improvement-workflow.md) + [Run Contract](run-contract.md) |
| Parallel pre-registered cells | [Research Swarm](research-swarm.md) |

## How they fit together

```text
DATA (versioned, validated) --> MODEL RESEARCH --> MODEL CHANGE (if needed) --> MODEL BASELINE (human)
                                                                                    |
                                                                                    v
ENGINE EXECUTION (diagnostic, never evidence) -----------------------------> STRATEGY RESEARCH --> STRATEGY BASELINE (human)
                                                                                    |
                                                                                    v
                                                                          PORTFOLIO RESEARCH (execution + portfolio) --> PORTFOLIO BASELINE (human)
                                                                                    |
                                                                                    v
                                                                          DERIVED READ MODELS (analytics; no verdict or acceptance)

SIMULATION RESEARCH (chart-first exploration, no claim) --> a hypothesis for Model or Strategy Research

Cross-cutting:
  Audit (defects) | Refactor (structure) | Requirements & Design (new capability)
  Execution Plan (order, delivery, review checklist)
  Release & Operations (release/incident) | Deprecation & Retirement (remove surface)
  Recordkeeping (records, IDs, changelog, AI log)
```

The Improvement Workflow is the tier spine. The Research Swarm is the parallel
execution mechanism. The Run Contract is the unit of evidence. The tier runbooks
add the questions, commands, and gates specific to model, strategy, and
portfolio work. Data is outside the tiers but can invalidate a baseline.

## Shared rules

- **Human authority.** The human approves requirements, scope, priorities,
  architecture, strategy, validation access, baselines, releases, and
  residual risk. Agents investigate, recommend, and execute only within an
  approved scope.
- **No self-verification.** The agent that implements a change does not verify or
  close its own record. If separate agents are unavailable, sequential role
  passes are disclosed and are not called independent review.
- **Evidence over assertion.** A finding, run, or verification names the command,
  the observed result, and the limitation. An unrun check is not a pass.
- **Permanent records.** Records are append-only. Corrections are dated addenda.
  A superseded record keeps its original content and links forward.
- **One source of truth.** `docs/architecture/README.md` is the current status
  index; this file is the workflow index; `CHANGELOG.md` is the grouped release
  history. Do not duplicate those tables elsewhere. The GitHub Project is the
  execution tracker;
  the changelog is the release history; the AI log is the work-item record.
- **One workflow per decision boundary.** Do not add a workflow for every noun.
  Add one where the wrong route would contaminate evidence or violate a gate.
- **Every issue has one claim type.** The options are `Problem Claim`,
  `Behaviour Claim`, `Outcome Claim`, and `ADR (Architecture Decision)`. A missing
  claim type keeps the issue in `Todo`.
- **The board has four stages.** `Todo -> In Progress -> In Review -> Done`.
  `Start date` is set on `In Progress`; `Closed date` is set on `Done`. The review
  gate is `In Review`; `Done` follows human acceptance, merge, and cleanup.
- **Every execution plan ends with a verification table.** The table has a row
  for every work-breakdown phase, acceptance criterion, and closure step; it is
  the reviewer's checklist, and a plan is not `Verified` until every row is
  `Pass` or the human records an accepted exception.
- **The board is append-only history.** No board item is deleted, archived,
  removed, or bulk-cleaned. `Done` items stay after issue closure, merge, and
  worktree cleanup; `Done` is terminal, and follow-up work is a new linked issue.
- **Cleanup means worktrees and branches only.** It never touches the board or a
  `Done` item.
- **No behavior change by accident.** A workflow change that alters model or
  strategy behavior stops and routes to the Quant roles.
- **No hidden legacy.** A current document does not describe a retired command,
  path, or schema as current. Historical records stay historical.

## Status vocabulary

| Status | Meaning |
|---|---|
| `Current` | Approved contract; may be used now |
| `Target` | Approved direction; not yet usable |
| `Historical` | Retained for reproducibility; not used for new work |
| `Deprecated` | Still present; no new work; removal scheduled |
| `Proposed` | Draft awaiting human approval |
| `Superseded` | Replaced by another document; link forward |

## Record map

The detailed record contract is in [`recordkeeping.md`](recordkeeping.md). The
short map is:

| Record | Path | ID | Statuses |
|---|---|---|---|
| Workflow | `docs/workflows/<name>.md` | — | Current, Target, Historical, Deprecated, Proposed, Superseded |
| Audit | `docs/audits/<date>/<scope>-audit.md` | `AUD-<date>-NN` | Open, Triaged, Planned, In progress, Fixed, Verified, Won't fix, Duplicate, Stale |
| Refactor | `docs/refactors/<date>/<scope>-refactor.md` | `REF-<date>-NN` | Open, Triaged, Planned, In progress, Refactored, Verified, Deferred, Won't refactor, Duplicate, Stale |
| Assessment | `docs/assessments/<YYYY-MM-DD>/dossier/` and `docs/assessments/<YYYY-MM-DD>/diagnosis/` | `ASSESS-<date>-NN` | draft, sent, answered, closed, superseded |
| Improvement run | `research.improvement_runs` (v3); historical v2 `data/improvement/<date>/<run-id>/` | `MODEL-/STRATEGY-/PORTFOLIO-<date>-NN` | created, submitted, decided; accepted, rejected, no-edge, invalidated, new-hypothesis |
| Programme | `docs/governance/<date>/<PROGRAM-ID>.md` | `PROGRAM-<date>-NN` | Proposed, Approved, Stopped, Closed; verdict `no_edge`, `development_only`, `candidate`, `accepted` |
| Policy change (historical) | `docs/workflows/policy-change.md` record | `POL-<date>-NN` | Proposed, Approved, Applied, Superseded, Rejected |
| Data change | `docs/config/` + `data/partitions.json` | `DATA-<date>-NN` | Proposed, Validated, Active, Superseded, Invalidated |
| Release | `docs/releases/<date>/<tag>.md` | tag | Prepared, Tagged, Released, Withdrawn, Rolled back, Superseded |
| Deprecation | `docs/registry/history.md` + workflow record | `DEP-<date>-NN` | Proposed, Approved, Deprecated, Removed, Superseded |
| Changelog | `CHANGELOG.md` | release version | release history, grouped by version |
| AI transparency | `docs/ai-transparency-log/<date>/<issue>-<slug>.md` | work item | append-only |

## Templates

| Template | Use |
|---|---|
| [`templates/workflow-template.md`](templates/workflow-template.md) | Write a new workflow document |
| [`templates/execution-plan.md`](templates/execution-plan.md) | Write an execution plan |
| [`templates/expert-assessment.md`](templates/expert-assessment.md) | Write an expert assessment dossier |
| [`templates/expert-assessment-manifest.json`](templates/expert-assessment-manifest.json) | Machine-readable expert assessment manifest |
| [`templates/simulation-run.md`](templates/simulation-run.md) | Record a simulation run |
| [`templates/policy-change-record.md`](templates/policy-change-record.md) | Record a policy change |
| [`templates/data-change-record.md`](templates/data-change-record.md) | Record a data source/version/partition change |
| [`templates/release-record.md`](templates/release-record.md) | Record a release |
| [`templates/deprecation-record.md`](templates/deprecation-record.md) | Record a retirement |
| [`templates/requirements-record.md`](templates/requirements-record.md) | Record a requirements/design decision |
| [`templates/methodology-decision.md`](templates/methodology-decision.md) | Record methodology, lifecycle and feedback choice |
| [`templates/adr.md`](templates/adr.md) | Record a new architecture decision with context, alternatives, reason, evidence, limit, revisit and owner |
| [`templates/ai-transparency-log.md`](templates/ai-transparency-log.md) | Record an AI/agent work item with task contract, approach, permissions, oracle, review evidence, rejected output and limits |
| [`templates/research-decision-record.md`](templates/research-decision-record.md) | Record a research decision with claim, evidence, limit, risk control matrix and revisit trigger |
| [`templates/testable-claim.md`](templates/testable-claim.md) | Write a testable claim with oracle/scope and select tests by risk |

The audit, refactor, and improvement templates live in their own kind READMEs:
[`docs/audits/README.md`](../audits/README.md),
[`docs/refactors/README.md`](../refactors/README.md), and
[`docs/improvement/README.md`](../improvement/README.md).

## Operating notes

1. Read `AGENTS.md` and the relevant architecture/domain documentation before
   acting.
2. Choose the workflow appropriate to the request; not every task needs every
   role or document.
3. Prepare a formal execution plan for substantial or high-risk work and wait for
   human approval.
4. Keep one work item in progress at a time unless the human authorizes parallel
   work.
5. Record only observed evidence. Mark unavailable checks as unverified, not
   passed.
6. Add or update the changelog release entry when the change is meaningful, and add the AI transparency entry in the same pull request
   as the change.
7. Update the workflow status and the record map when a workflow changes.
8. Stop when a new decision, a new dependency, or a behavior change is required.

## Related documents

- [`AGENTS.md`](../../AGENTS.md)
- [`docs/README.md`](../README.md)
- [`CHANGELOG.md`](../../CHANGELOG.md)
- [`docs/architecture/README.md`](../architecture/README.md)
- [`docs/improvement/README.md`](../improvement/README.md)
- [`docs/audits/README.md`](../audits/README.md)
- [`docs/refactors/README.md`](../refactors/README.md)
