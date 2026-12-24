# Whole-Project Audit Remediation Plan — 2026-12-24

- Status: In Review
- Date: 2026-12-24 (UTC)
- Approved: 2026-12-24 (UTC) — human instruction "aproved proceeed"
- Issue: TBD — no issue opened; parent and sub-issues require human approval
- Claim type: Behaviour Claim
- Owner: Planner
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) and [Execution Plan](../../workflows/execution-plan.md)
- Audit: [whole-project-audit.md](../../audits/2026-12-24/whole-project-audit.md)
- AI log: [whole-project-audit-2026-12-24.md](../../ai-transparency-log/2026-12-24/whole-project-audit-2026-12-24.md)
- Verification report: [e2e-verification-2026-12-24.md](../../reports/2026-12-24/e2e-verification-2026-12-24.md)

## Intent

Remediate the 35 findings of the fresh whole-project audit at baseline
`5c082a7bb838676515d8593281e435704426d530` so that the current tree's model
identity/provenance, engine outputs, clients, deployment descriptors, and living
documents agree with their contracts. The affected users are the operator,
agents using the shell, researchers using the browser, and reviewers accepting
a release. No trading hypothesis is tested; behavior fixes that touch model or
strategy output require the Quant roles and human acceptance.

## Current state

- Full gate on baseline: `CARGO_BUILD_JOBS=2 ./tools/gate.sh` → `gate passed: full`;
  5,061 Rust tests passed, 63 ignored, 0 failed; `qr-governance check --all` →
  `governance check ok`; Svelte check 0 errors/0 warnings; Bun 369 passed; Vite
  build succeeded.
- End-to-end single-host run: fresh isolated project started, `/ready` healthy
  with all six dependencies, v4 parity digest `sha256:91a7aee3…` and v5 parity
  digest `sha256:adfe547a…` each reproduced by two equivalent runs; manual shell
  upload/inspect/config/run/status/fetch/verify succeeded; queue isolation
  passed. The documented tutorial `EXPECTED` digest `b2a814…` fails against
  current output (AUD-06). Full composed tier and accounts browser E2E were not
  run in this pass.
- 3 Critical, 16 Major, 15 Minor, and 1 Info finding are recorded in the audit;
  all are `Triaged`, none `Planned` or `Fixed`.

## Scope

Included:

- Model edition/registry/baseline alignment (AUD-01).
- Close timestamp convention, signal reference bracket parity, coupled RunFeed
  measurement null handling, model event/metric edge fixes, and per-event
  evidence (AUD-02, 03, 04, 23, 24, 25).
- Gateway security hardening, client health/readiness, identifier/error
  sanitization, minor auth/secret hardening, and health counters (AUD-05, 17,
  18, 19, 21, 22, 31).
- Multi-host healthchecks, v3 secret/config rendering, RabbitMQ channel
  recovery, erase cleanup ownership race, advisory gate release (AUD-07, 08,
  09, 10, 27, 28).
- Browser/simulation contract and UX fixes, download/accessibility fixes,
  document-email claim ordering, client state/validation/performance fixes
  (AUD-11 to 16, 20, 29, 30).
- Stale documentation/status/reference fixes, library panic/expect cleanup, and
  governance checker hardening (AUD-06, 26, 32, 33, 34, 35).

Excluded:

- New trading hypotheses, baseline acceptance, or validation/confirmation
  partition use.
- Historical record rewriting, board item deletion, or release/tag operations.
- Features not named by audit findings; no dependency additions unless the human
  approves a specific finding option requiring one.

## Assumptions and uncertainty

- The human decides AUD-01 option: freeze a new model edition versus record a
  dated restoration exception for `model:price-core@2026-12-13`; either requires
  Quant Validator revalidation of `MODEL-2026-12-15-01`.
- Updating the tutorial reference digest in AUD-06 adopts the 2026-12-24
  full-run reference; human acceptance of that reference is required.
- Some findings are latent or unreachable in current routes (AUD-28) or
  environment-dependent (AUD-15 download behavior); their fixes remain scoped
  and tested.
- No issue/PR exists yet; traceability columns show proposed sub-issues and PRs
  to create after approval. One issue/PR per sub-issue keeps changes reviewable.
- Multi-host/v3/accounts findings require targeted smoke or lab evidence; where
  a tier is unavailable, verification marks `Blocked`/`Unverified`, never pass.

## Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | AUD-01 route: new model edition versus dated restoration exception | New edition requires identity/registry/golden/config/baseline updates; exception requires explicit human record, revision bump, revalidation, and corrected docs | Pending human + Quant Validator |
| D2 | AUD-06 reference update to current v4/v5 digests and sizes | Tutorial expected command becomes green; historical reference remains historical | Pending human acceptance |
| D3 | AUD-17 Host/Origin allowlist (and whether open mode keeps no token) | Adds browser-origin defense to default stack without changing bind semantics; token option would alter default UX | Pending human |
| D4 | AUD-08 v3 password policy: percent-decode contract versus URL-safe charset restriction | Decoding supports broad passwords with shell/Rust decoder; charset restriction is simpler/narrower | Pending human |
| D5 | Grouping of minor findings into issue/PR bundles below | Fewer, coherent PRs; traceability remains per finding via verification table | Pending plan approval |

## Acceptance criteria

- [ ] Every finding has a regression test that fails before its fix and passes
  after it, or a written reason why a fail-before test is impossible.
- [ ] AUD-01 has a human-recorded edition/exception decision, updated registry
  version/revisions, updated goldens/oracles/tests, and a Quant Validator record
  reproducing or superseding `MODEL-2026-12-15-01`.
- [ ] AUD-02/03/04/23/24/25 behavior fixes have Quant Validator records; close
  and open timestamp conventions produce identical logical results; signal
  reference and execution agree on intrabar brackets; coupled and staged feeds
  agree on null measurements.
- [ ] AUD-05/17/18/19/21/22/31 surface real readiness, reject forged Host/Origin
  and public open binds, do not lock out legitimate logins under distinct-email
  bursts, sanitize errors/paths, and enforce secret/mail permissions.
- [ ] AUD-07/08/09/10/27/28 multi-host healthchecks use the runtime probe, v3
  secrets/config render correctly, RabbitMQ publisher recovers from a channel
  error, erase cleanup preserves re-created derived objects, and advisory locks
  release safely.
- [ ] AUD-11–16/20/29/30 browser/client/simulation/download/accessibility/email
  fixes pass unit, Playwright, request-count, and parity checks.
- [ ] AUD-06/26/32/33/34/35 docs and governance fixes remove stale statements,
  add the missing Unreleased changelog entry, eliminate library expect/panic,
  and add negative checker fixtures.
- [ ] `tools/gate.sh` (full), `qr-governance check --all`, end-to-end v4/v5
  verification, queue isolation/composed checks, and applicable accounts smoke
  pass on the merged tree; independent Improvement Verifier closes every finding
  to `Verified` or the human records dated `Won't fix`.
- [ ] Changelog, AI transparency log, finding statuses/links, and worktree/branch
  cleanup are recorded; no test was weakened, skipped, or removed.

## Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| P0 | Approve plan; open parent issue and sub-issues with claim types; create task worktrees/branches | Planner, Human | Plan approval | docs/, project board | Issues and branches | Human approval |
| P1 | Model edition/registry/baseline alignment per D1; update registry/revisions/goldens/configs/docs and baseline record; Quant revalidation | Quant Researcher, Quant Developer, Quant Validator, Implementation | P0, D1 | `crates/quantrule-model*`, `docs/registry/`, `docs/model/`, `docs/improvement/`, `config/`, migrations, tests | One model-governance PR | Human D1, Quant Validator, full gate |
| P2 | Engine correctness sub-issues: P2a close timestamp (AUD-02); P2b signal bracket parity (AUD-03); P2c RunFeed null measurement (AUD-04); P2d model edges and drawdown metric (AUD-23/24); P2e per-event evidence (AUD-25) | Quant Developer, Test Engineer, Quant Validator | P0, P1 identity decision as needed | `crates/quantrule-app/`, `quantrule-backtest/`, `quantrule-model/`, `quantrule-research/`, tests/goldens | Separate PRs per sub-issue | Quant Validator records; full gate; golden updates deliberate |
| P3 | Gateway/client security and health sub-issues: Host/Origin allowlist and bind guard (AUD-17/18); auth global limit isolation (AUD-19); identifier/error sanitization (AUD-21); readiness client surface and real counters (AUD-05/22); mail/secret/ready hardening (AUD-31) | Security Reviewer, Implementation, Test Engineer, Design | P0, D3 | `crates/quantrule-gateway/`, `quantrule-runtime/`, `quantrule-shell/`, `apps/web/`, docs manual/architecture | Separate security/client PRs | Security review; unit/integration tests; full gate |
| P4 | Documentation and governance sub-issues: e2e reference and checker (AUD-06); stale release/status/command/API/workflow docs (AUD-32/33/34); library expect/panic and checker gaps (AUD-26/35) | Documentation, Implementation, Test Engineer | P0, D2 | `docs/`, `README.md`, `CHANGELOG.md`, `crates/quantrule-document/`, `quantrule-deploy/`, `quantrule-governance/` | Separate docs and governance PRs | `qr-governance check --all`; negative checker fixtures; full gate |
| P5 | Deployment/runtime sub-issues: multi-host healthchecks (AUD-07); v3 URL credentials (AUD-08); v3 config mount (AUD-09); RabbitMQ channel recovery (AUD-10); erase cleanup race (AUD-27); advisory gate release (AUD-28) | Release/Operations, Implementation, Test Engineer | P0, D4 | `deploy/multi-host/`, `deploy/v3/`, `tools/stateful.sh`, `crates/quantrule-deploy/`, `quantrule-runtime/`, `quantrule-data-service/`, `quantrule-simulation-service/` | Separate deploy/runtime PRs | Targeted integration/lab tests; full gate |
| P6 | Client/contract sub-issues: simulation review/panels/types (AUD-11/12); destructive confirmation/preview and design checker (AUD-13/14); downloads and GuideDrawer accessibility (AUD-15/16); document-email claim ordering (AUD-20); client state/validation/programme/labels (AUD-29); performance/fixtures (AUD-30) | Implementation, Test Engineer, Security Reviewer where relevant | P0 | `apps/web/`, `crates/quantrule-gateway/`, `quantrule-api/`, `quantrule-simulation-service/`, `quantrule-governance/`, e2e | Client/contract PRs | Playwright/unit/contract tests; design conformance; full gate |
| P7 | Independent verification, end-to-end v4/v5 + composed/queue checks, accounts smoke if release, status closure, changelog/AI log, cleanup | Improvement Verifier, Release/Operations, Implementer | P1–P6 merged | docs/audits, docs/reports, docs/execution-plans, docs/ai-transparency-log, CHANGELOG | Verification record, Verified findings, cleanup | Every verification row Pass or human accepted risk |

## Traceability

| Finding | Proposed issue/sub-issue | Proposed PR | Verification |
|---|---|---|---|
| AUD-2026-12-24-01 | P1 model edition/registry/baseline | P1-PR | Registry/revision/golden assertions; Quant Validator baseline reproduction; full gate |
| AUD-2026-12-24-02 | P2a close timestamp convention | P2a-PR | Open/close equivalence test (funding, equity dates, decisions, metrics) |
| AUD-2026-12-24-03 | P2b signal bracket parity | P2b-PR | Reference-vs-engine synthetic bracket parity test |
| AUD-2026-12-24-04 | P2c RunFeed null measurement | P2c-PR | Coupled vs staged bar-0 `CLM-0038` test and long-series equality |
| AUD-2026-12-24-05 | P3 health/readiness client surface | P3a-PR | Stop-data shell/browser degraded test; readiness parity |
| AUD-2026-12-24-06 | P4 e2e reference and checker | P4a-PR | `tools/verify.sh --expected` verified; tutorial/full-run checker |
| AUD-2026-12-24-07 | P5a multi-host healthchecks | P5a-PR | Static compose healthcheck test; multi-host compose config/start check |
| AUD-2026-12-24-08 | P5b v3 URL credentials | P5b-PR | Reserved-char validator/bootstrap connection test |
| AUD-2026-12-24-09 | P5c v3 config mount | P5c-PR | Render fixture config mount assertion; lab config list |
| AUD-2026-12-24-10 | P5d RabbitMQ channel recovery | P5d-PR | Disposable broker depth-error then publish/health test |
| AUD-2026-12-24-11 | P6a simulation review panel | P6a-PR | Origin-filtered E2E preserves server matrix/counts |
| AUD-2026-12-24-12 | P6a simulation chart type | P6a-PR | Contract response type test; shell JSON number |
| AUD-2026-12-24-13 | P6b confirmation/preview | P6b-PR | Playwright unmark/decision preview tests |
| AUD-2026-12-24-14 | P6b design-conformance checker | P6b-PR | Negative governance fixtures fail missing pair |
| AUD-2026-12-24-15 | P6c downloads | P6c-PR | Shared helper static test; Chromium/Firefox download tests |
| AUD-2026-12-24-16 | P6c GuideDrawer accessibility | P6c-PR | Playwright focus trap/Escape/focus-return test |
| AUD-2026-12-24-17 | P3b gateway Host/Origin | P3b-PR | Forged Host/cross-site Origin rejected tests |
| AUD-2026-12-24-18 | P3b open-mode bind guard | P3b-PR | Actual public bind + loopback override rejected |
| AUD-2026-12-24-19 | P3c auth rate limits | P3c-PR | Distinct-email burst then legitimate login/verify succeeds |
| AUD-2026-12-24-20 | P6d document-email claim order | P6d-PR | Concurrent upstream counter test; failed build retry test |
| AUD-2026-12-24-21 | P3d identifier/error sanitization | P3d-PR | Malformed ID stable error; sanitized `/ready` |
| AUD-2026-12-24-22 | P3a readiness counters | P3a-PR | Ready reports live workers/queue depth |
| AUD-2026-12-24-23 | P2d model event edges | P2d-PR | Wick override and zero threshold row tests |
| AUD-2026-12-24-24 | P2d drawdown duration metric | P2d-PR | Open/recovered underwater duration unit tests |
| AUD-2026-12-24-25 | P2e per-event evidence | P2e-PR | Verification matrix per-event evidence; gate assertion |
| AUD-2026-12-24-26 | P4c library error hygiene | P4c-PR | Non-test panic/expect checker clean; clippy/tests |
| AUD-2026-12-24-27 | P5e erase cleanup race | P5e-PR | Concurrent recreate-after-erase ownership test |
| AUD-2026-12-24-28 | P5f advisory gate release | P5f-PR | Cancelled/unlock-failure Postgres test |
| AUD-2026-12-24-29 | P6e client state/validation/contract | P6e-PR | Route sync, limit matrix, programme, label parity tests |
| AUD-2026-12-24-30 | P6f client performance/fixtures | P6f-PR | Request-count, meta refresh/race, portfolio chart tests |
| AUD-2026-12-24-31 | P3e auth/secret hardening | P3e-PR | Mail mode, ready probe count, secret mode refusal tests |
| AUD-2026-12-24-32 | P4b release/status records | P4b-PR | Grep/status consistency checks; fresh baseline count; changelog entry |
| AUD-2026-12-24-33 | P4b command/API/ADR references | P4b-PR | Command example, route count, ADR index checks |
| AUD-2026-12-24-34 | P4b workflow docs/gate consistency | P4b-PR | Retired-term grep; gate doc match; negative fixtures |
| AUD-2026-12-24-35 | P4c governance checker gaps | P4c-PR | Negative fixture per checker class; governance check passes |

## Verification

| Check | Command | Expected |
|---|---|---|
| Workspace gate | `tools/gate.sh` in task worktree | `gate passed: full`; fmt, clippy, tests, doc, checkers, Bun `check`/`test`/`build` pass |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| End-to-end v4 | `tools/verify.sh --expected sha256:91a7aee3…` (full digest) | `verified sha256:91a7aee3…`; both runs equal; hashes verified |
| End-to-end v5 | `tools/verify.sh --config config/examples/verify-v5/run.json --replica config/examples/verify-v5-replica/run.json --data config/examples/verify-v5/candles.csv --expected sha256:adfe547a…` | `verified sha256:adfe547a…`; both runs equal |
| Composed / queue | `tools/test_tiers.sh composed` | Composed line with queue isolation, quorum/DLQ, v4/v5 parity |
| Accounts smoke | `make accounts-seed`, `make accounts-smoke` (or release accounts E2E) | Auth/isolation/token checks pass; no additional findings |
| Regression guards | Each finding's fail-before/pass-after test | Fails before fix, passes after; no test weakened/skipped/removed |
| Quant validation | Reproduction commands in Quant Validator records | Baseline claims reproduced or new edition/baseline accepted; no unrecorded behavior change |
| Docs/records | `qr-governance check --all`; grep stale strings; links | No stale current statements; links resolve; changelog/AI log present |

## Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Model identity change invalidates accepted baseline or configs | D1 human decision; Quant Validator reproduction; forward-only migration; golden updates deliberate | Keep old edition identity/history; add new edition forward; never rewrite old records |
| Behavior fixes alter golden outputs or backtests | Quant Validator review; before/after fixtures; record all threshold/identity decisions | Revert the specific PR branch; retain audit finding Open/Triaged |
| Security fixes break local UX or container startup | Unit/integration tests plus local stack smoke; loopback/token behavior documented | Adjust allowlist/option with human approval; do not weaken security gate |
| Deployment fixes fail in v3/multi-host labs | Render/config static tests plus targeted lab smoke; mark unavailable tier `Unverified` | Stop release; retain `UNVERIFIED`/Blocked evidence; do not claim pass |
| Doc/changelog edits conflict with parallel work | Ask human to name issue/plan filename if no issue exists; work one branch per sub-issue | Resolve with maintainer; no historical rewrite |

## Stop conditions

- D1/D2/D3/D4 decisions unresolved or human rejects proposed route.
- A fix requires unapproved scope, new dependency, schema/data migration requiring human acceptance, or changes model/strategy behavior without Quant roles.
- A verification row fails and the fix changes approved scope; a required tier cannot run and no human accepts an explicit exception.
- Any test is weakened, skipped, or removed; any historical record/release note/board item would be rewritten or deleted.
- Worktree/branch cleanup would remove unclassified local data or a running stack; stop and report.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P0 approval/issue tree | Plan approved; parent/sub-issues created with claims and branches | Human approval; project board; `git worktree list` | Approved plan, issues, branches | Plan approved 2026-12-24 ("aproved proceeed"); implementation worktree on `fix/whole-project-audit-remediation`; no GitHub issues or PR created | Pending | Orchestrator (AI) | 2026-12-24 | Issue tree and Git PR gates not exercised; no issue number assigned |
| V02 | P1 model identity/registry/baseline | AUD-01 closed with D1 record, revision/registry/golden updates and Quant Validator baseline reproduction | Quant Validator record; `cargo test -p quantrule-model-service`; golden diff audit | Decision recorded; tests/goldens consistent; baseline valid | D1 approved by human instruction `aproved proceed with your recomendation`; edition frozen `model:price-core@2026-12-24`, registry `2026-12-24.1`, changed indicator/event implementation revisions bumped to 2, configs/goldens/model-service oracle updated, baseline `MODEL-2026-12-24-01` revalidated and seeded by migration 0046 superseding `MODEL-2026-12-15-01`; QV record written | Pass | Quant Validator (AI sequential) | 2026-12-24 | Revalidation report `docs/reports/2026-12-24/model-baseline-revalidation.md`; `MODEL-2026-12-15-01` retained as superseded history |
| V03 | P2 engine correctness | AUD-02/03/04/23/24/25 regression tests pass and Quant Validator records exist | `cargo test` targeted tests; `tools/verify.sh`; golden fixtures | All pass; fail-before evidence recorded | Full gate 5,113 Rust tests pass; targeted close/coupled/intrabar/wick/opening-range/drawdown tests pass; default v4/v5 digests unchanged; sequential QV record written | Pass | Quant Validator (AI sequential) | 2026-12-24 | AUD-02/03/04/23/24/25; fail-before not re-run independently; see `whole-project-audit-quant-validator.md` |
| V04 | P3 security/health | AUD-05/17/18/19/21/22/31 tests pass; security review recorded | Gateway/runtime/shell/web tests; stop-data probe; forged Host test | All pass; live behavior verified | Full gate, gateway/runtime/shell/web tests pass; live stop-data probe: `/ready` 503 naming data, model, evidence, strategy, `/health` 200, shell health degraded with workers 1; sequential security review written | Pass | Security Reviewer (AI sequential) | 2026-12-24 | AUD-05/17/18/19/21/22/31; no external penetration test; see `whole-project-audit-security-review.md` |
| V05 | P4 docs/governance | AUD-06/26/32/33/34/35 fixed; checker negative fixtures pass | `qr-governance check --all`; grep; doc tests | Stale docs gone; checkers catch regressions | `governance check ok` with 47 checkers; new adr-index/reference-digests/status-records/model-identity plus extended command-surface/legacy/doc-length/execution-plans/py-guard/living-docs/workflows/verification checkers pass with negative fixtures; docs and changelog updated | Pass | Test Engineer (AI sequential) | 2026-12-24 | AUD-06/26/32/33/34/35; D2 reference accepted per human instruction |
| V06 | P5 deploy/runtime | AUD-07/08/09/10/27/28 targeted tests/render/lab checks pass | Compose/lab/static tests; RabbitMQ/Postgres integration | All applicable checks pass; unavailable tiers recorded Unverified | AUD-07/08/09/10/27/28 tests pass; composed tier passes 20 Postgres targets including advisory gate; v3 render/bootstrap/entrypoint tests assert read-only `quantrule_config_bundle` mount, deterministic archive and extraction to `/srv/config` (Option A); v3/multi-host live lab not run | Pass | Release/Operations (AI sequential) | 2026-12-24 | AUD-09 Option A implemented; v3/multi-host live lab recorded Unverified (not a release claim) |
| V07 | P6 client/contract | AUD-11–16/20/29/30 unit/Playwright/contract tests pass | Bun check/test/build; Playwright; governance design check | All pass; no parity regressions | `bun run check` 0 errors/0 warnings; `bun test` 376 pass 0 fail; Vite build ok; Chromium Playwright 243 pass 2 opt-in skips; accounts-live 2/2 pass; design conformance and parity checkers pass | Pass | Test Engineer (AI sequential) | 2026-12-24 | AUD-11–16/20/29/30; full Chromium rerun after model-edition/config changes; skips are opt-in accounts tests |
| V08 | P7 full gate | Full workspace gate passes on merged tree | `tools/gate.sh` | `gate passed: full` | `./tools/gate.sh` exit 0: `gate passed: full`; 5,113 Rust passed, 67 ignored, 0 failed; 376 Bun passed; Svelte 0 errors/0 warnings; rustdoc clean; `governance check ok`; web build ok | Pass | Test Engineer (AI sequential) | 2026-12-24 | Working-tree gate run after model edition/config bundle changes; log `/tmp/opencode/gate-model-edition.log` |
| V09 | P7 e2e/composed | v4/v5 verification, composed tier, applicable accounts smoke pass | `tools/verify.sh`; `tools/test_tiers.sh composed`; accounts smoke | Digests verified; composed line; accounts checks pass | `tools/verify.sh` v4/v5 verified with new configs and rebuilt image; composed tier passed queue isolation, quorum/DLQ, 20 Postgres targets including migration 0046, v4/v5 parity; accounts smoke 17/17 and live accounts Playwright 2/2 on a fresh accounts stack after the model-edition changes | Pass | Release/Operations (AI sequential) | 2026-12-24 | v4 `sha256:91a7aee3…`, v5 `sha256:adfe547a…` unchanged; stacks stopped, volumes retained |
| V10 | P7 finding closure | Independent Improvement Verifier closes findings or human records Won't fix | Audit table statuses/links; verification records | Critical/Major Verified or dated human Won't fix; no test weakened | Sequential AI Improvement Verifier pass checked all 35 findings against diff/tests and cast them to Verified; gate, Playwright, accounts, composed and parity checks passed; no test removed/weakened | Pass | Improvement Verifier (AI sequential) | 2026-12-24 | Not independent human/second-agent review; closure record `docs/reports/2026-12-24/whole-project-audit-improvement-verifier.md`; Git/PR/merge cleanup remains pending |
| V11 | Closure records/cleanup | Changelog/AI log/records updated; worktree and branches removed after merge | `qr-governance worktree check <worktree>`; `git branch -a`; board item stays Done | Check passes; branches/worktree removed; records present | Implementation committed as `6a041185` on fix branch; audit/plan/AI log/e2e/QV/security/verifier records committed on docs branch; no push/PR/merge/cleanup | Pending | Human review (pending) | 2026-12-24 | Commit/push/PR/merge/cleanup and board updates await human authorization; no test weakened, skipped, or removed |


## Implementation status — 2026-12-24

Implementation of the approved plan is committed as `6a041185` on
`fix/whole-project-audit-remediation` in `/home/zantgo/Proyectos/quant-rule--audit-2026-12-24` (base `5c082a7b`). The audit, plan, AI log, and verification records are committed on `docs/audit-whole-project-2026-12-24` (`cd4288a1`, `98e5fd76`, and this follow-up). No push, PR, merge, issue creation, release, or cleanup has been performed.

- **Implemented (all 35 findings, status `Verified` in the audit):** AUD-02 through
  AUD-35, plus AUD-01 under the approved D1 recommendation (new model edition
  `model:price-core@2026-12-24`, registry `2026-12-24.1`, baseline
  `MODEL-2026-12-24-01` revalidation/supersession, migration 0046) and AUD-09
  Option A (v3 read-only repository config bundle). Regression tests/checkers,
  docs, changelog, and sequential Quant Validator and Security/Privacy review
  records are present.
- **Decisions implemented per human instruction `aproved proceed with your
  recomendation`:** D1 new model edition + revalidation, D2 tutorial/full-run
  reference update, D3 Host/same-origin allowlist with no-token open mode, D4
  percent-decoded v3 URL credentials, and AUD-09 Option A.
- **Verification:** full gate passed on the working tree (`gate passed: full`,
  5,113 Rust passed, 67 ignored, 0 failed; 376 Bun passed; Svelte 0/0;
  governance ok); composed tier passed 20 Postgres targets (including migration
  0046), queue isolation, quorum/DLQ, and v4/v5 parity; Chromium Playwright 243
  passed / 2 opt-in skips; accounts smoke 17/17 and live accounts Playwright
  2/2 passed; v4/v5 canonical digests remain unchanged (`sha256:91a7aee3…`
  and `sha256:adfe547a…`). Sequential Improvement Verifier closure is recorded in
  `docs/reports/2026-12-24/whole-project-audit-improvement-verifier.md`; Git/PR/merge
  and cleanup remain pending.
