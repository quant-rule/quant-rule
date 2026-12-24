# AI Transparency Log — Whole-Project Audit 2026-12-24

- Date: 2026-12-24 (UTC)
- Work item: `whole-project-audit-2026-12-24`
- Tool: OpenCode agent (AI-assisted)
- Intent: Run a fresh whole-project audit of baseline `5c082a7b`, exercise the
  application end to end on an isolated single-host stack, and produce a
  proposed remediation plan. Earlier audit, refactor, plan, and assessment
  records were excluded as inputs.
- Boundary: Read-only code/test/issue/PR audit; runtime verification used an
  isolated Compose project and a shell built in the task worktree; only the
  audit, proposed plan, this log, and the verification report were written. No
  commits, pushes, PRs, releases, merges, or source/test edits were made.

## Evidence and verification observed

- Baseline clean checkout `5c082a7bb838676515d8593281e435704426d530`; task
  worktree `/home/zantgo/Proyectos/quant-rule--audit-2026-12-24` on
  `docs/audit-whole-project-2026-12-24`.
- Sequential Audit Agent review passes (not independent agents/verdicts):
  docs/governance, engines/determinism, services/infrastructure, clients/parity,
  security/auth, plus Planner code-read/reproduction and our own live probes.
- `qr-governance check --all` on baseline: `governance check ok`.
- Full gate in worktree: `CARGO_BUILD_JOBS=2 ./tools/gate.sh` → `gate passed:
  full`; 5,061 Rust tests passed, 63 ignored, 0 failed; rustdoc clean; Svelte
  check 0 errors/0 warnings; 369 Bun tests passed; Vite build succeeded. An
  earlier concurrent gate attempt exited 101 under host memory/disk pressure
  while another Cargo build was running; the serialized rerun above passed all
  stages.
- End-to-end runtime on isolated project `quantrule-audit-2026-12-24`:
  `make compose-check` → `compose config ok`; fresh `make up` reached
  `QuantRule v2.5.2 ready → http://localhost:8080` after environment retries
  (host pre-existing default-project volume password state; one transient
  RabbitMQ `.erlang.cookie: eacces` first start); `/ready` healthy for postgres,
  data, model, evidence, simulation, strategy; image digest
  `sha256:0be2f788…`; v4 parity `verified sha256:91a7aee3…` (13 artifacts,
  3,857,897 bytes/run); v5 parity `verified sha256:adfe547a…` (13 artifacts,
  3,538,189 bytes/run); `tools/check_queue_isolation.sh` passed; manual shell
  profile/dataset/inspect/config/submit/status/fetch/verify succeeded; the
  tutorial's `b2a814…` expected digest failed against current output
  (AUD-06).
- Health outage probe: stopping `data` left `/health` 200 healthy (only
  postgres) and shell `health` healthy while `/ready` returned 503 down naming
  data/model/evidence/strategy (AUD-05).
- Plan status: Proposed, 35 findings (3 Critical, 16 Major, 15 Minor, 1 Info),
  all Triaged; no finding Planned/Fixed/Verified; no issue/PR created.

## Learning and corrections

- The current release's documented tutorial reference digest drifted from the
  full-run reference; the failure was a documentation defect, not a
  non-deterministic run (both equivalent runs matched per version).
- The full gate passes, but several contract/compliance defects are not covered
  by its checkers (model identity/registry drift, `design-conformance` `.any`
  bug, client health/readiness, deployment healthchecks, docs/status drift);
  the proposed plan adds targeted regression tests/checkers.
- The Planner/Audit/Release-Operations passes were sequential AI passes, not
  independent human or agent verdicts; human approval is required for the plan,
  the model edition/baseline decision, and the updated verification reference.
- Environment observations (host stale default volume, one-time RabbitMQ
  startup failure, first gate resource abort) are recorded as limitations, not
  silently treated as passes or as confirmed product defects.

## Implementation pass — 2026-12-24

- Date and tool: 2026-12-24 (UTC), OpenCode coding agent; sequential
  implementation, Quant Validator, Security/Privacy, and verification passes,
  not independent agents or human review.
- Intent and boundary: implement the approved remediation plan on branch
  `fix/whole-project-audit-remediation` based on `5c082a7b` in worktree
  `/home/zantgo/Proyectos/quant-rule--audit-2026-12-24`, with implementation
  changes left uncommitted. The audit/plan/report/AI log live on
  `docs/audit-whole-project-2026-12-24`; this pass added their implementation
  evidence in a separate docs worktree. The implementation is committed as
  `6a041185` on `fix/whole-project-audit-remediation` and the records as
  `cd4288a1`, `98e5fd76`, and the follow-up docs commit; no push, PR, merge,
  issue creation, release, board write, or cleanup was performed.
- Work implemented: AUD-2026-12-24-02 through -35 in the working tree. This
  includes close/open timestamp threading, signal bracket parity, coupled
  RunFeed null measurements, model edge guards, drawdown duration, per-event
  verification evidence, 47 governance checkers (new adr-index,
  reference-digests, status-records, model-identity; extended command-surface,
  legacy, doc-length, execution-plans, py-guard, living-docs, workflows, and
  verification checks), gateway Host/Origin and bind guards, auth-limit
  isolation, error/path sanitization, readiness counters/coalescing and client
  `/ready` surfaces, mail/secret hardening, document-email claim ordering,
  multi-host healthchecks, percent-decoded v3 URL credentials, RabbitMQ
  publisher recovery, erase cleanup race and advisory-gate release fixes,
  browser simulation/review/download/accessibility/state fixes, and current
  docs/changelog/reference updates.
- Verification and evidence observed: `./tools/gate.sh` exited 0 with
  `gate passed: full` (5,109 Rust tests passed, 67 ignored, 0 failed; 376 Bun
  tests passed; Svelte check 0 errors/0 warnings; rustdoc clean;
  `governance check ok`; Vite build succeeded). Chromium Playwright passed 243
  tests with 2 opt-in accounts tests skipped; the separate live accounts suite
  passed 2/2 and `accounts-smoke` passed 17/17. `tools/test_tiers.sh composed`
  passed queue isolation, quorum/DLQ, 20 Postgres targets, and v4/v5 parity
  (`sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6`
  and
  `sha256:adfe547a4ae418c640cf20821c4b3afb784f868ee8ed6f60a6be45e2dbc643a1`).
  A live stop-data probe returned `/ready` 503 naming data/model/evidence/
  strategy, `/health` 200, and shell `health` rendered the degraded report with
  `workers: 1`. Targeted Quant Validator tests reproduced the engine/model/
  research fixes. Records:
  `docs/reports/2026-12-24/whole-project-audit-quant-validator.md` and
  `docs/reports/2026-12-24/whole-project-audit-security-review.md`.
- Corrections and learning: prior to implementation the contiguous report-email
  change surfaced path encoding for dotted names and attachment-plan manifest
  expectations; path-segment encoding was made dot-safe only between
  alphanumerics, and tests were updated for the delivery manifest. The task
  found `AUD-09` cannot take the recommended mounted-config route without a
  product decision, so v3 was made upload-only (Option B) and explicitly left
  pending human acceptance. `AUD-01` was not implemented because D1 remains a
  human decision and `MODEL-2026-12-15-01` needs Quant Validator revalidation;
  no registry/revision/baseline rewrite was made. D2/D3/D4 were implemented per
  recommendations and remain pending human acceptance. No test was weakened,
  skipped, or removed.
- Proposed versus implemented (at that pass, superseded by the follow-up and
  closure sections below): implementation was in the working tree with 34
  findings `Fixed`; AUD-01, AUD-09 Option A, verifier closure, and Git/board
  gates remained. No release or edge claim was made.

## Follow-up pass — D1 model edition and AUD-09 config bundle — 2026-12-24

- Date and tool: 2026-12-24 (UTC), OpenCode agent; sequential implementation and verification passes, not independent agents or human review.
- Intent and boundary: apply the human instruction `aproved proceed with your recomendation` to the remaining audit decisions: D1 new model edition + registry/golden/config/baseline revalidation, D2 reference acceptance, D3 Host/Origin allowlist, D4 percent-decoded v3 credentials, and AUD-09 Option A read-only repository config bundle for v3. Changes were committed as `6a041185` on `fix/whole-project-audit-remediation`; no push, PR, merge, issue creation, release, or cleanup was performed.
- Work implemented: froze `model:price-core@2026-12-24` with registry `2026-12-24.1`; bumped implementation revisions for changed indicators/events; updated current configs, model-service golden oracle and tests, docs/model contracts/index/registry history and living references; added forward-only migration `0046_seed_revalidated_model_baseline.sql` (ledger pinned) and updated memory/Postgres baseline seeds/tests for `MODEL-2026-12-24-01` superseding `MODEL-2026-12-15-01`; added `docs/reports/2026-12-24/model-baseline-revalidation.md` with archived-bundle evaluator reproduction. For AUD-09 added a deterministic build-time `config/` bundle to `qr-deploy`, rendered `config-bundle.tar`, added the `quantrule_config_bundle` Swarm config mount and data env, unpacked it in the entrypoint with a fail-closed missing-bundle test, updated render/bootstrap fixtures and deployment docs, and added render/entrypoint tests.
- Verification and evidence observed: `./tools/gate.sh` exit 0 with `gate passed: full`; 5,113 Rust tests passed, 67 ignored, 0 failed; 376 Bun tests passed; Svelte 0 errors/0 warnings; `governance check ok`; Vite build succeeded. Chromium Playwright rerun passed 243 with 2 opt-in skips. Rebuilt isolated stack verified v4/v5 digests unchanged (`sha256:91a7aee3…` and `sha256:adfe547a…`, 13 artifacts each) at image digest `sha256:c67c9a05…`; composed tier passed queue isolation, quorum/DLQ, 20 Postgres targets including migration 0046, and v4/v5 parity. Baseline evaluation rerun on archived validation bundles: `CELL-15` and `CELL-57` passed with effects +0.186199 and +0.276027 ATR and current HAC Bartlett corrected LCBs +0.104238 / +0.142172. Records updated: `docs/reports/2026-12-24/model-baseline-revalidation.md`, audit/plan/QV/security records.
- Corrections and learning: the archived 2026-12-15 claim JSON differs in confidence-bound metadata because the later evaluator remediation changed the dependence method; the effects and counts reproduce and both cells remain pass. The current model goldens do not change because the edition/registry metadata is provenance and the corrected readings/events were already locked; only the model-service object hash moved with identity/registry. The v3 config bundle is tested statically and through entrypoint extraction; the live v3/multi-host lab remains unverified. The old baseline and all historical docs/releases were left intact.
- Proposed versus implemented (superseded by the closure section below): changes are committed as `6a041185` on `fix/whole-project-audit-remediation`; the sequential Improvement Verifier cast all 35 findings to `Verified`; push/PR/merge, human acceptance, and worktree/branch cleanup remain pending. No baseline acceptance beyond the recorded human instruction, no release, and no edge claim is made.

## Improvement Verifier closure pass — 2026-12-24

- Date and tool: 2026-12-24 (UTC), OpenCode agent; sequential Improvement Verifier pass, not an independent agent or human reviewer.
- Intent and boundary: read-only verification of all 35 audit fixes and regression guards in the fix worktree; no implementation edits were made by this role pass. Record: `docs/reports/2026-12-24/whole-project-audit-improvement-verifier.md`.
- Verification and evidence: checked the diff against the findings, confirmed no test removal/weakening (two retest fixtures refactored into shared helpers used by new per-event tests; two new ignored Postgres guards ran in the composed tier), and reviewed final observed results: full gate `gate passed: full` with 5,113 Rust passed, 67 ignored, 0 failed and 376 Bun passed; Chromium Playwright 243 passed / 2 opt-in skips; accounts smoke 17/17 and live Playwright 2/2; composed tier queue/quorum/20 Postgres targets/v4-v5 parity; v4/v5 digests unchanged; archived baseline revalidation `CELL-15` and `CELL-57` pass. All 35 findings were moved from `Fixed` to `Verified`; V10 in the plan is `Pass`.
- Learning and limitations: the pass is sequential AI verification, not independent human or separate-agent sign-off; the v3/multi-host live lab remains `Unverified`; the implementation commit `6a041185` already existed or was committed with the approved changes, and no push, PR, merge, issue creation, release, or cleanup was performed. Git/board authorization and worktree/branch cleanup remain pending human action.
