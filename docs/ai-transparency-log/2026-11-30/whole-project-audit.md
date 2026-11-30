# AI transparency log — Whole-project audit, 2026-11-30

- Date: 2026-11-30 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), stage 1
  (Audit). Claim type: program audit; no model, strategy, edge, or
  profitability claim.
- Intent: run a read-only, whole-project audit of the tree at `81c9d366`,
  publish findings with reproducible evidence, and stop at the human
  approval gate before any remediation plan or implementation.
- Boundary: the audit did not modify code, tests, configuration, registry,
  issues, or pull requests. The only files added are the audit document and
  this log. The worktree is
  `/home/zantgo/Proyectos/quant-rule--whole-project-audit-2026-11-30`, branch
  `docs/whole-project-audit-2026-11-30`, based on `main` at `81c9d366`. No
  commit, push, pull request, merge, board change, release, or deployment was
  made.

## What was read

- `AGENTS.md` sections 1–14; `docs/workflows/README.md`,
  `docs/workflows/audit-workflow.md`, `docs/workflows/execution-plan.md`,
  `docs/audits/README.md`, the refactor workflow, the run contract, and the
  release/record contracts.
- The prior whole-project audit at `docs/audits/2026-11-29/whole-project-audit.md`
  and its remediation plan, including the 12 `Fixed` and 63 `Triaged`
  findings and the retention execution notes.
- The data ingest/CSV shape and route split, the model/progression/registry
  paths, the backtest worker/execution/portfolio/stage paths, the evidence
  run/stage/research/reconcile/retention paths, the API/service-API/runtime/
  gateway contracts, the browser stores/panels, the shell command surface,
  the simulation criteria/check/verdict paths, the gate and release tooling,
  the deploy renderer/PKI, and the current docs and records.

## Method and evidence

1. Confirmed the baseline with `git status --short --branch`,
   `git worktree list`, and `git rev-parse HEAD`; the tree is clean on the
   task branch at `81c9d366`.
2. Ran `tools/gate.sh` on the baseline. It printed `gate passed: full`;
   189 `test result:` lines reported 3,506 passed, 0 failed, and 38 ignored;
   `qr-governance check --all` printed `governance check ok`.
3. Launched seven read-only area passes in separate agent sessions: data,
   model, backtest, evidence/simulation/shell, contracts/runtime/gateway,
   browser, and docs/governance/release/deploy. The backtest, evidence,
   contracts, browser, docs, data, and model passes returned findings. The
   orchestrator re-read every included finding against `81c9d366` and did
   not include unverified candidates.
4. Confirmed the Critical submission-reference finding by reading the route
   and both stores: a commit followed by a failed load returns `Err` while
   the row exists, and the route releases the live record's references. The
   fault-injection test is proposed, not observed.
5. Confirmed the renderer, gate-classifier, retention-gate, backfill,
   shared-run, erase-durability, worker-image, strategy-stage, v5-stage,
   manifest-fence, unknown-`QR_*`, body-deadline, browser-selection,
   static-asset, simulation-show, one-shot, criteria, verdict, check-view,
   and research-coverage findings by code reading at the cited lines.
6. Ran `qr-governance check --checker links` and
   `--checker doc-length` against the audit worktree; both printed
   `governance check ok`.
7. Ran `--checker audit-backlog`; it failed on the 29 `Open` Critical/Major
   findings. This is expected for a Stage 1 audit: the checker rejects an
   `Open` Critical/Major until the Planner triages it. The audit document
   records the conflict in its limitations.
8. Did not run the browser suite: `apps/web/node_modules` is absent and no
   install was attempted. Did not start the composed stack, a Postgres/
   RabbitMQ live test, the HA tier, or a Windows runtime. Those remain
   unverified.

## Verification

- The audit document is
  [`docs/audits/2026-11-30/whole-project-audit.md`](../../audits/2026-11-30/whole-project-audit.md).
- The audit table has 43 findings: 1 Critical, 28 Major, and 14 Minor, all
  `Open`. The counts are from the table after the final edit.
- The Critical finding is `AUD-2026-11-30-01`; the Major findings are
  `-02`–`-22` and `-32`–`-38`; the Minor findings are `-23`–`-31` and
  `-39`–`-43`.
- The gate evidence is the baseline run above. The audit document and this
  log are not code changes; the baseline gate was not rerun after they were
  written, and the `audit-backlog` failure is the expected Stage 1 result.
- No test result, browser result, composed result, or runtime observation is
  claimed that was not actually run.

## Learning, rejected and corrected suggestions

- The prior audit's 63 open findings were not re-reported. Several area
  passes re-found them; they were excluded and the prior audit remains the
  authority for those records.
- The backtest and retention passes independently found the
  commit-then-release problem. They were merged into the single Critical
  finding `AUD-2026-11-30-01` rather than counted twice.
- The renderer deletion was proposed as Critical. It is recorded as Major:
  the destructive path requires a non-dedicated `--out`, while the supported
  runbook uses a dedicated directory. The contract mismatch and the
  destructive edge remain.
- The collected-signal over-retention is a known residual recorded by the
  `AUD-2026-11-29-10` execution note. It is not re-filed as a new finding.
- The browser/profile, API, and path-guard minors that overlap
  `AUD-2026-11-29-46`, `-47`, `-54`, `-55`, and `-67` were not filed as
  separate findings; the audit's limitations name them for the Planner to
  fold into those work items.
- The `https://`-accepted-plaintext client, the profile-store `500` mapping,
  the documented-but-absent `GET /hypotheses`, the `RunId` rustdoc formula,
  the Operations verify binding, and the history stage-archive path were
  left as lower-impact observations because they do not change a measurement
  or a record and overlap open API/client work.
- The data and model area passes returned after the first consolidation.
  Their new Major/minor findings are included as `-32`–`-38` and `-39`–`-43`;
  the prior audit remains the authority for their older open findings. The
  model findings `-35` and `-36` depend on the intended direction/session
  semantics and need the Quant roles.

## Decisions left to the human

- Approve the audit scope and the 43 findings, and decide the remediation
  split; the model findings need the Quant roles before implementation.
- Approve the remediation plan and the fix-issue split; approve any new
  command (`simulation show`) and any change to the one-shot validation/
  holdout policy.
- Decide whether the renderer output contract changes to an owned manifest
  and whether the release runbook keeps a historical signing section.
- Decide whether the collected-signal over-retention is accepted as a
  documented residual or returned to the retention work item.
- Authorize commits, pushes, pull requests, and any release only under the
  separate Git approval gates.

**Review the audit**
