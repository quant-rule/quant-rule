# AI transparency log — Whole-project audit, 2026-11-29

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), stage 1
  (Audit). Claim type: program audit; no model, strategy, edge, or profitability
  claim.
- Intent: run a read-only, whole-project audit of the v1.6.3 tree on a fixed
  baseline, publish findings with reproducible evidence, and stop at the human
  approval gate before any remediation plan or implementation.
- Boundary: the audit did not modify code, tests, configuration, registry,
  issues, or pull requests. The only files added are the audit document and this
  log. The worktree is
  `/home/zantgo/Proyectos/quant-rule--whole-project-audit-2026-11-29`, branch
  `docs/whole-project-audit-2026-11-29`, based on `main` at `220f10b7`. No
  commit, push, pull request, merge, board change, release, or deployment was
  made.

## What was read

- `AGENTS.md` sections 1–14; `docs/workflows/README.md`,
  `docs/workflows/audit-workflow.md`, `docs/workflows/execution-plan.md`,
  `docs/audits/README.md`, and the release and record contracts.
- The current status index, architecture documents, command surface, model
  contracts and registry, run contract, release notes, manual, and improvement
  records.
- The code paths for the data engine and data service, model readings, events,
  levels, progression, registry, and bundles, backtest strategy/execution/
  portfolio and the run worker, the shared application service, the API and
  service-API contracts, runtime adapters, gateway, services, shell, browser
  client, simulation and research planes, the gate, CI, release automation, and
  the current records.
- The open findings and closure state of `AUDIT-2026-11-17-whole-project` and the
  v1.6.0–v1.6.3 release notes.

## Method and evidence

1. Confirmed the baseline with `git status --short --branch`,
   `git worktree list`, `git rev-parse HEAD`, and
   `git diff --stat v1.6.3..220f10b7`; the tree is clean on the task branch and
   the four post-tag commits are documentation only.
2. Ran `tools/gate.sh` on the baseline in the primary worktree. It printed
   `gate passed: full`; 185 `test result:` lines reported 3,478 passed, 0
   failed, and 37 ignored; `qr-governance check --all` printed
   `governance check ok`.
3. Launched seven read-only area passes in separate agent sessions: data,
   model, backtest/run worker, evidence/research/simulation, app/API/runtime/
   gateway, clients, and gate/docs/records. All seven returned; the orchestrator
   re-read every included finding against `220f10b7` and did not include
   unverified candidates.
4. Ran `qr-governance check --checker links` against the audit worktree after
   writing the audit; it printed `governance check ok`.
5. Did not run the browser suite: `apps/web/node_modules` is absent and no
   install was attempted. Did not start the composed stack, a Postgres/RabbitMQ
   live test, the HA tier, or a Windows runtime. Those remain unverified.

## Verification

- The audit document is
  [`docs/audits/2026-11-29/whole-project-audit.md`](../../audits/2026-11-29/whole-project-audit.md).
- The audit table has 75 findings: 2 Critical, 31 Major, 39 Minor, and 3 Info,
  all `Open`. The counts are from the table after the final edit.
- The two Critical findings were reproduced by code reading: the CSV arity/
  volume path and the research-reference release path. Their fix verifications
  are named in the audit; no fix was implemented.
- The Major findings were re-read at the cited lines; the review status, the
  missing test evidence, and the unverified runtime claims are stated in the
  audit's limitations.

## Learning, rejected and corrected suggestions

- The delegated area passes proposed overlapping retention findings (stage
  references, signal/model references, run references). They were merged into
  the staged cluster `AUD-2026-11-29-08`–`-10` with the distinct evidence kept,
  rather than counted three times.
- A data-pass suggestion that the v5 config reference-hash gap is a Major was
  downgraded to Minor: the run fails closed at load, so no wrong result is
  recorded; the user-facing `valid` flag is still misleading.
- A model-pass suggestion about `structure.scale: minor` is treated as a
  contract decision, not a confirmed implementation defect, because the
  documented model contract is explicitly major-only while the config accepts
  minor. The audit records both options and leaves the choice to the human/
  Quant roles.
- The gate/docs pass's release-index and stale-marker findings were kept
  separate from the audit-status finding because they have different owners and
  fixes.
- The docs pass found that the release index still describes a signed-image
  path; the orchestrator re-read the ADR and the workflow to distinguish it
  from the historical release notes that carry the programme-closure banner.
- The audit did not treat the 53 `Fixed` findings of the 2026-11-17 audit as
  `Verified`; the release notes' contrary wording is recorded as a finding, not
  copied as evidence.

## What was not done

- No remediation plan, fix issue, implementation, test change, commit, push,
  pull request, merge, release, tag, deployment, or board change.
- No claim that the audit is exhaustive or an independent human review. The
  delegated sessions are not independent human reviewers.
- No claim that the browser, composed, HA, Windows, or full-size performance
  paths were exercised; the audit says so in its limitations.
