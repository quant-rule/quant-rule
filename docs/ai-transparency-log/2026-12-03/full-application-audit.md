# AI transparency log — Full-application audit, 2026-12-03

- Date: 2026-12-03 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), stage 1
  (Audit). Claim type: program audit; no model, strategy, edge, or
  profitability claim.
- Intent: run a read-only, full-application audit of the tree at `2a43a789`,
  covering docs, code, and tests, and publish reproducible findings with
  explicit limitations. Stop at the human review gate before any remediation
  plan or implementation.
- Boundary: no code, test, configuration, registry, issue, or pull request was
  modified. The only files added are the audit document and this log. No commit,
  push, pull request, merge, board change, release, or deployment was made. The
  working directory stayed clean apart from these two new files.

## What was read

- `AGENTS.md` sections 1–14; the audit, execution-plan, refactor, release,
  run-contract, data-lifecycle, backtest, change-scope, and recordkeeping
  workflows; `docs/audits/README.md`; the 2026-11-29 and 2026-11-30 audits and
  their remediation plans; the 2026-11-29 refactor assessment; the v1.8.0
  release and readiness records; the v1.8.1 DinD plan and report.
- The data engine and data-service ingest, ladder, catalog, erase, retention,
  and config-reference paths; the model engine readings, sessions, context,
  events, panel, progression, and model-config serialization; the backtest
  execution, portfolio, strategy, worker, stage, and bundle paths; the app
  service qualify/analytics paths; the evidence run/stage/research/retention,
  reconcile, object-deletion, and release paths; the runtime HTTP client; the
  gateway proxy/auth/static paths; the shell parser/output/help paths; the
  browser panels, stores, generated contract, and e2e suite; the governance
  checkers and CI/release/deploy scripts.
- The full gate output, the browser suite output, and the live e2e output.

## Method and evidence

1. Confirmed the baseline: `git status --short --branch` → clean on `main`;
   `git rev-parse HEAD` → `2a43a789ff0d5a3892338d1cf31b041b1d15ee93`;
   `git describe --tags` → `v1.8.0-7-g2a43a789`.
2. Ran `tools/gate.sh` on the baseline. It printed
   `gate passed: full with CARGO_TARGET_DIR=target/gate`. The output had 200
   `test result:` lines: 3,787 passed, 0 failed, 39 ignored. The gate includes
   `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace --no-fail-fast`, `cargo doc --workspace --no-deps`
   with `RUSTDOCFLAGS=-D warnings`, and `qr-governance check --all`.
3. Ran the browser suite: `bun run check` → 0 errors/0 warnings;
   `bun test` → 273 pass, 0 fail, 5,175 expectations; `bun run build` →
   success (Vite reports one chunk over 500 kB); `bun run e2e` → 115 Chromium
   pass; `bunx playwright test --project=firefox` → 115 Firefox pass.
4. Launched read-only area passes in separate agent sessions: data, model,
   backtest/app, evidence/services/runtime/gateway, shell/browser, and
   docs/governance/release/deploy. The docs pass returned first; the data,
   model, backtest, services, and client passes returned after a follow-up
   requesting their current confirmed findings. The orchestrator re-read every
   included finding against `2a43a789`; unverified or speculative candidates
   were excluded or downgraded.
5. Confirmed the Critical object-deletion finding by reading the stage erase
   event, the immediate shared-object skip, and the deferred sweep: the sweep
   reads `object_keys` and deletes every key without a live-reference query.
   The current test suite does not run the two-stage shared-blob sweep; the
   proposed regression test needs a disposable Postgres.
6. Confirmed the reference-graph, stage-fencing, strategy/risk, gateway/runtime,
   data/ladder, model/event, browser, and docs findings by code reading and
   focused test reading. The exact file:line evidence is in the audit table and
   detail blocks.
7. Reproduced the audit status conflict with two temporary fixtures outside the
   repository:
   - `qr-governance check --checker audit-backlog` passed a `Triaged` Critical
     and failed an `Open` Major; a Stage 1 document with `Open` findings
     therefore cannot pass the checker.
   - `qr-governance check --checker release-audit` passed a `Fixed` Critical in
     a `Status: Released` note and failed a `Triaged` Critical.
   The fixtures were created under `/tmp`; no repository file was changed.
8. Did not run the composed, HA, live Postgres/RabbitMQ, TLS/host, or Windows
   tiers. The 39 ignored Rust tests include those suites. The Critical
   retention test and the live profile-switch e2e cases are proposed, not
   observed.

## Verification

- Audit document:
  [`docs/audits/2026-12-03/full-application-audit.md`](../../audits/2026-12-03/full-application-audit.md).
- Findings: 1 Critical, 16 Major, 14 Minor, all `Open` at Stage 1 publication.
  The Planner re-read all 31 at `2a43a789`, found none stale or duplicate, and
  moved them to `Triaged` under the approved remediation plan. The counts are
  from the table after the final edit.
- The Critical is `AUD-2026-12-03-01`. The Major findings are `-02` through
  `-17`; the Minor findings are `-18` through `-31`.
- The baseline gate and browser results are recorded in the audit. The audit
  document and this log are not code changes; the baseline gate was not rerun
  after they were written. A post-publication `qr-governance check --all` before
  Planner triage reported exactly the 17 `Open` Critical/Major diagnostics and
  failed; that is the expected Stage 1 result and is recorded as
  `AUD-2026-12-03-10`. After triage it passes.
- No test result, browser result, composed result, or runtime observation is
  claimed that was not actually run.

## Learning, rejected and corrected suggestions

- The docs pass proposed a release-CI reuse finding: the release workflow
  selects any successful CI run for the commit, not necessarily a full-mode
  main run. It was not included as a finding because a scoped run lacks the
  release binaries, so the downstream artifact step fails rather than
  publishing a wrong release. It remains a robustness observation for the
  release workflow.
- The client pass rated the shell `run trades` limit as P1. It is included as
  Minor: the range is a bounded contract/parity gap, not a data-loss or
  wrong-result path.
- The backtest pass's qualification/analytics model-identity mismatch was not
  included as a live finding: `qualify` and `analytics evaluate` are retired
  from the command surface, so the path is currently unreachable. The coupled
  strategy provenance mismatch is included as Minor because it is published in
  every coupled run.
- The model pass's default-MACD observation is not included as a defect: the
  programmatic default and the product `model.json` disagree, but the config
  docs support the disabled constructor and the intended default needs a human
  decision. The model findings included are the ones with a confirmed
  code/contract mismatch.
- The data pass's partition-coverage and ladder-version observations were not
  included: the API defines range overlap, and a derivation-version key is a
  latent design risk rather than a current contract violation.
- The services pass's simulation-mirror erase finding overlaps the object
  deletion lifecycle and the prior erase-durability residual; it is not filed
  as a separate finding in this audit. It remains a residual for the Planner.
- The prior 2026-11-30 audit's 43 `Fixed` findings were not re-reported as a
  block. This audit re-read the paths relevant to the retention, session,
  registry, and closure findings and records only the incomplete closures it
  reproduced: `AUD-2026-11-30-02`, `-04`, `-36`, and `-38`.
- The Stage 1 gate conflict was not treated as a reason to mark findings
  `Triaged` before the Planner reviewed them. The audit was published with
  `Open` statuses, and the Planner moved them to `Triaged` only after the
  approval and the code re-read; the gate conflict remains a finding.

## Decisions left to the human

- Approve or reject the proposed remediation plan, especially the Critical
  object-deletion work item and the model/strategy items that need the Quant
  roles.
- Decide whether the audit status model should be one state machine across
  Stage 1, remediation, and release, or whether the workflow should accept
  `Fixed` with a dated human residual-risk record.
- Decide whether the model/strategy findings (`-05`, `-06`, `-12` through `-16`)
  proceed under the Quant Researcher, Quant Developer, and Quant Validator
  before any fix.
- Approve or reject a remediation plan; no implementation starts before that
  approval.
