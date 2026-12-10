# AI Transparency Log — Full Project Audit Remediation — 2026-12-10

- Date: 2026-12-10 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1017)
- Work item: full-project audit and its remediation
- Plan: [`docs/execution-plans/2026-12-10/full-project-audit-remediation.md`](../../execution-plans/2026-12-10/full-project-audit-remediation.md)
- Audit: [`docs/audits/2026-12-10/full-project-audit.md`](../../audits/2026-12-10/full-project-audit.md)
- Baseline: `79a51121da23a075801d3674e5be49cfc2abb8ac`

## Intent and boundary

The human asked for an independent full-project audit and then approved the
remediation plan. This log covers both passes: the audit and plan, and the
implementation in the task worktree. No commit, push, pull request, merge,
release, tag, or deployment was made. The human remains the approval authority.

## Work performed

### Audit and plan

- Re-read the repository independently; no earlier audit was used.
- Wrote the audit findings (0 Critical, 17 Major, 8 Minor, 1 Info) with
  reproducible evidence and options.
- Wrote the remediation plan with five work packages and a verification row for
  each finding and closure step.

### Implementation

- Model: strict engulfing, nonzero gap test, VWAP close-distance claim; goldens
  and registry verification regenerated deliberately.
- Strategy and execution: exact `lookup_key` filtering, active-set event
  availability with a typed refusal, local data-label identity check, and a
  next-bar stop-entry bracket.
- Evaluation and provenance: fixed-notional benchmark, `states_at` CSV columns,
  SHA-256 panel identity.
- Security: `.dockerignore` secret/PKI exclusions and a build-context guard;
  atomic sign-in request check; hourly auth retention; streamed dataset ingest
  with one parse permit; symlink-refusing config scan; private `0700`/`0600`
  staging and `O_EXCL` atomic writes.
- Client parity: server `simulation review` route, `simulation review` command,
  browser fetch, reference-aware config diff, table-driven route parity, and the
  residual absence/dry-run/note/field/origin alignments.
- Records and docs: v1.9.4 addendum, release index, Full-Run inventory and help,
  record map, `research validate`, canonical-digest wording, and the manual cap
  and checker.

## Verification and evidence

- `./tools/gate.sh`: `gate passed: full` with the worktree target; 4,069 Rust
  tests, doctests, clippy, rustfmt, governance, and port parity passed.
- `cargo test -p quantrule-app`: 393 passed; `quantrule-backtest-service`
  worker: 63 passed; `quantrule-simulation-service` route suite: 17 passed.
- `cargo run -p quantrule-governance -- check --all`: `governance check ok`.
- `bun run check`: 0 errors, 0 warnings.
- `bun test`: 307 passed, 0 failed.
- `bun run e2e`: 171 passed, 1 skipped.
- The composed tier was not run; the live stack is the v1.9.7 release image, not
  HEAD. P-26 remains pending.
- Findings are `In progress`, not `Fixed` or `Verified`: no PR exists and the
  Improvement Verifier has not run. P-01–P-06 and P-20–P-21 also wait for the
  independent Quant Validator or human wording approval.

## Learning

- The audit’s model and execution findings are behavior changes; the goldens
  and the v5 fold digest changed deliberately and were regenerated, not edited
  to fit.
- “Event availability” means the model artifact’s declared active set, not
  whether the event happened to occur in this period. The legacy bundle has no
  declared set, so the exact-key filter and the v2 active set carry the boundary.
- The distributed worker’s config label can differ from the model artifact’s
  label while naming the same catalog digest; the local check compares labels
  only when a digest is absent, and treats a digest/label pair as one identity.
- The simulation review belonged in the service. Moving it removed the last
  client-side pairing logic and gave both clients one document.
- The full gate caught a dead static and the worker fixture’s reliance on an
  event that the model had stopped publishing; both were corrected rather than
  suppressed.

## Proposed versus implemented

Proposed: the audit findings, the remediation plan, and the verification rows.
Implemented: the work packages above in the task worktree, with the evidence
recorded in the plan table. Not implemented: commits, issues, PRs, merge,
release, deployment, composed-tier verification, and independent Quant Validator
or Improvement Verifier sign-off.
