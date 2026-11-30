# AI transparency log — 2026-11-30 audit remediation plan

- Date: 2026-11-30 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 2
  (Remediation Plan) + [Execution Plan](../../workflows/execution-plan.md).
  Claim type: Behaviour Claim.
- Intent: turn the 43 findings of `AUDIT-2026-11-30-whole-project` into one
  reviewable plan, order the Critical and Major fixes first, keep the model
  findings under the Quant roles, and stop at the human plan-approval gate.
  No implementation starts here.
- Boundary: the Planner pass is read-only against the code. The only file
  added is the plan and this log. No code, test, configuration, registry,
  issue, pull request, commit, push, merge, release, tag, deployment, or board
  item was changed.
- Plan:
  [`docs/execution-plans/2026-11-30/whole-project-audit-remediation.md`](../../execution-plans/2026-11-30/whole-project-audit-remediation.md)
- Audit:
  [`docs/audits/2026-11-30/whole-project-audit.md`](../../audits/2026-11-30/whole-project-audit.md)

## What was read

- The full audit and its 43 findings, including the Critical submission-reference
  path, the retention/erase graph, the renderer/gate/release tooling, the
  backtest/stage/worker paths, the runtime/auth/transport paths, the
  research/simulation controls, the data evidence/config paths, the model
  event/progression/registry contracts, and the client findings.
- The 2026-11-29 remediation plan, its P0–P9 work items, its verification
  table, and its 12 `Fixed`/63 `Triaged` state, so the new plan does not
  re-map the older backlog or duplicate a work item.
- `AGENTS.md` sections 3, 4, 5, 6, 8, 9, 11, 13, and 14; the Audit Workflow,
  Execution Plan workflow, refactor workflow, run contract, and the audit
  format.
- The cited code paths for every included finding; the plan's acceptance
  criteria and verification rows were written against those paths.

## Method and evidence

1. Mapped all 43 findings to one work item each: P1.1, P2.1–P2.3,
   P3.1–P3.3, P4.1–P4.2, P5.1, P6.1–P6.3, P7.1, P8.1–P8.2, P9.1–P9.3,
   P10.1, and P11.1. The mapping covers `01`–`43` exactly once; P0.1 is the
   triage gate.
2. Grouped the fixes by one coherent deliverable per work item and kept the
   Critical first. P2.1/P2.2/P2.3 split the reference graph, erase durability,
   and signal ordering; P9.1/P9.2/P9.3 split the model events, progression,
   and registry.
3. Wrote 22 verification rows, all `Pending`. No row is pre-filled as `Pass`.
   A row names the test or command, the expected result, and the reviewer
   slot; the observed result stays blank until execution.
4. Wrote the traceability table with one row per work item and the finding
   IDs; issue and PR numbers remain `TBD` because the Planner assigns them
   only after human approval.
5. Ran `qr-governance check --checker execution-plans` against the plan; it
   printed `governance check ok`. Ran the link checker; it failed only because
   this log did not yet exist, then passed after the log was added.
6. Did not create issues, commits, branches, pull requests, or board changes;
   those need the human approval gates in `AGENTS.md` sections 9 and 14.

## Verification

- The plan is
  [`docs/execution-plans/2026-11-30/whole-project-audit-remediation.md`](../../execution-plans/2026-11-30/whole-project-audit-remediation.md).
- The plan is `Proposed`; `Approved` and `In Progress` are blank until the
  human approves it.
- The traceability table maps every finding `01`–`43` to exactly one work
  item; the P0.1 row is the triage gate.
- The verification table has 22 rows, all `Pending`. The execution-plan
  checker passes; the link checker passes after this log is added.
- No code, test, configuration, issue, PR, or release was changed.

## Learning, rejected and corrected suggestions

- The Critical finding came from the backtest and retention passes
  independently. It is one work item, P1.1, not two.
- The 63 prior `Triaged` findings were not re-mapped. The new plan references
  the 2026-11-29 plan and routes only shared-root-cause findings to it with a
  dated link.
- The model findings are not bundled into one catch-all fix. P9.1 handles the
  event duplicates/direction/session/Donchian rows, P9.2 the progression
  target stability, and P9.3 the registry/availability rows; each needs the
  Quant roles and a deliberate golden/baseline decision.
- The one-shot policy, the new `simulation show` command, the renderer
  ownership contract, and the release runbook are human decisions D3, D4,
  D5, and D7. The plan does not silently choose a policy or a new command.
- The audit-backlog checker fails on the `Open` Critical/Major findings; the
  plan's P0.1 moves them to `Triaged`/`Planned` only after approval. This is
  the Stage 1/Stage 2 boundary, not a claim that the findings are stale.
- No issue numbers were invented. The plan uses `TBD` for every issue and PR;
  the Planner assigns them after approval.

## Decisions left to the human

- Approve or reject the plan as a whole, and the execution order D1.
- Approve the Quant role sequence D2 for the model findings, with a separate
  decision for any detector semantics change.
- Approve the one-shot access/reset policy D3 and the new `simulation show`
  command D4.
- Approve the renderer ownership contract D5, the collected-signal residual
  D6, the unsigned release runbook D7, and the issue-creation rule D8.
- Authorize any commit, push, pull request, merge, release, or deployment
  under the separate Git approval gates.

**Approve the remediation plan**

## Execution and merge (2026-11-30)

The human authorized commits, pushes, pull requests, and merges. The batch was
implemented in one worktree per work item and merged through PRs #1309–#1322
after CI passed on each.

- Verification: `plan_and_check`, `rust`, `web`, `web-e2e`,
  `web-cross-browser`, and `Gate` passed on every PR. The full workspace gate
  therefore ran in CI; it was not re-run locally for each branch.
- Merge reconciliation: the research access migration was renumbered to 0027
  after the object-deletion migration took 0026. The research-controls PR
  carried a merge commit for that reconciliation.
- Cleanup: every task worktree and local/remote branch was removed after the
  merge; `qr-governance worktree check` reported clean for each.
- Status: 31 findings are `Fixed`. `AUD-2026-11-30-03` remains `Triaged`
  because signal citations await D9; the other open findings are `-17`, `-19`,
  `-20`, `-21`, `-31`, `-34`, `-35`, `-36`, `-38`, `-42`, and `-43`.
- Role disclosure: the Quant Researcher, Quant Developer, and Quant Validator
  passes for P6.1 and P9.2 were sequential, not independent agents or model
  judgments. The P6.1 reset trigger is a human `NewHypothesis` decision on the
  run that consumed the access; the human should confirm that policy.

## Second batch (2026-11-30)

The remaining findings were implemented and merged after the first batch:

- P6.2/P6.3 (#1324): strict criteria, all-sides pass, check identity and null
  measurements, and the `simulation show` command.
- P9.1 (#1325): duplicate config rejection, trend direction flip, session
  boundary reset, and lower Donchian values.
- P9.3 (#1326): registry formulas and ADX availability, with the generated
  event verification matrix.
- P2.1 signal half (#1327): one-shot `qr-strategy --backfill-signal-refs`.

All 43 findings are now `Fixed`; the plan is `In Review` pending P11.1 closure.
The Quant Researcher/Developer/Validator passes for P9.1/P9.3 and P6.2 were
sequential, not independent. The composed and HA tiers remain to be run in
closure.
