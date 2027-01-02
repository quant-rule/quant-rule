# Course Teachings Final Correctness Closure

- Status: Superseded
- Date: 2027-01-02 (UTC)
- Issue: none — no issue number authorized or invented; this plan, the prior closure plan, and the PR are the traceability record
- Claim type: Behaviour Claim
- Owner: Orchestrator / Software Architect / Release verifier
- Workflow: [Execution Plan](../../workflows/execution-plan.md) + [Release & Operations](../../workflows/release-operations.md)
- Approved: Human instruction `aprove proceed` on 2027-01-02 (UTC), approving decisions E1–E13
- AI log: [`docs/ai-transparency-log/2027-01-02/course-teachings-final-closure.md`](../../ai-transparency-log/2027-01-02/course-teachings-final-closure.md)
- Predecessor: [`course-teachings-gap-closure.md`](course-teachings-gap-closure.md)

> **Correction 2027-01-02:** A later verification pass found remaining gaps
> (G1–G14: stale auth-limit docs, order-dependent bootstrap CI, missing 4-worker
> scale coverage, stale failure-matrix test reference, unbacked operational
> boundary test, path-only route method classification, missing governance and
> template fields, unmeasured calibration, hardening evidence gaps, weak schema
> compatibility assertions, pre-registration checker fail-open/seed bugs,
> build-dependency parser blind spot, and record/course drift). The active
> closure record is [`course-teachings-verification-closure.md`](course-teachings-verification-closure.md);
> this file is retained as history and its Pass rows are not the current verification.

## 1. Intent

Close the remaining correctness, evidence, and recordkeeping gaps found when
verifying the merged CM0474 / CM0546 / CM0631 / CM0639 course-teachings
integration against the repository. This plan aligns the formal models with
production constants, makes pre-registration enforcement reachable for new
campaign records, closes the SEC-08 route-matrix evidence gap, fixes invalid
statistical documentation, restores the course package to its approved page
count, and completes the record and verification trail.

## 2. Current state

- `main` baseline: `c66d5ea3` (PR #1876), release `v2.7.0`.
- Existing targeted checks are green (`governance check ok`, formal/performance/
  authz/research tests, Bun 404 pass, inventory 5,527/70/404/250 exact match).
- Remaining gaps: formal model attempts/retry semantics mismatch production;
  stage model has a reachable stuck queued state; pre-registration checker only
  validates an unused schema; SEC-08 is still Open in the audit while the
  course self-check claims closure and the route matrix does not cover all
  methods; `student_t_interval_95` under-covers for `df > 30`; performance model
  doc has a wrong balance equation; `security-self-check.pdf` is 7 pages against
  the approved 6-page exception; schema compatibility claims unverified
  fixtures; prospective checker starts after the current date; data-governance
  wording implies an unimplemented account erasure; hardening has no bounded
  request admission and the Slowloris claim exceeds its test; no course-to-
  system mapping doc; prior closure record is still In Review/Pending.

## 3. Scope

Included:

- Formal model alignment with production constants and liveness without cancel,
  plus optional Tamarin `.spthy` specification artifact.
- Evaluation statistics correction and prospective pre-registration enforcement.
- Route/method authorization matrix and SEC-08 audit closure record.
- Security hardening admission limit, allowlist negative tests, and accurate
  hardening documentation.
- Performance model documentation correction.
- Schema compatibility fixtures; data-governance correction; prospective
  governance checker dates; PR/AI-log/research-decision template alignment.
- Course-to-system mapping, Q2/Q3 index pointer, course self-check page count,
  course wording, inventory/PDF refresh, changelog, plan/AI-log closure.

Excluded:

- Model, strategy, execution, portfolio, signal-path, API/command contract, or
  database schema changes (W8 D5/D6 remain approved deferrals under E12).
- New dependencies or toolchains.
- Release tag creation.

## 4. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| E1 | One worktree/branch/PR with phase commits | Reviewable single closure; project root stays on main | Approved 2027-01-02 |
| E2 | Align formal models to production constants/semantics (test-only) | Models become true abstractions; no product behavior change | Approved 2027-01-02 |
| E3 | Conservative Student-t 95% critical bound for df > 30, documented limit | No 95% under-coverage; no new dependency | Approved 2027-01-02 |
| E4 | Prospective pre-registration validation from 2027-01-02; historical records untouched | New campaigns enforced; no historical rewrite | Approved 2027-01-02 |
| E5 | Test-only route/method parser shared by authz and cross-user tests | Fail-closed on new route or method; no production change | Approved 2027-01-02 |
| E6 | Update SEC-08 to Verified with addendum and align course self-check | Audit and course evidence agree; original finding retained | Approved 2027-01-02 |
| E7 | Correct Slowloris claim; no timed 30 s dependency test | Honest evidence; no dependency | Approved 2027-01-02 |
| E8 | Add bounded in-flight admission using existing Tokio semaphore + `503 service.unavailable` | Hardens concurrent request admission; configurable, no new dependency | Approved 2027-01-02 |
| E9 | Add checked-in compatibility fixtures for stage/config/model/artifact contracts | Policy matches evidence | Approved 2027-01-02 |
| E10 | Compress security self-check to 6 pages and rebuild PDFs | Honors prior page-count exception | Approved 2027-01-02 |
| E11 | Enforce prospective plan/AI fields from 2027-01-02 with legacy exemptions; add PR bias/review and research-decision template | New records enforced; historical records preserved | Approved 2027-01-02 |
| E12 | Keep D5 hash-chain and D6 passkeys/TOTP deferred | Residual risk remains recorded and owned | Approved 2027-01-02 |
| E13 | No release tag in this closure | Separate release decision | Approved 2027-01-02 |

## 5. Claim, evidence, and limit

- Claim: every named gap G01–G14 is corrected and evidenced on the current tree
  without changing the deterministic signal path, API contract, or schema.
- Evidence: targeted tests, governance tests, `check --all`, full gate, course
  inventory/PDF reconciliation, and git diff review.
- Limit: single-agent sequential role passes are disclosed, not independent
  review; composed/multi-host/HA tiers are not run; hosted production is not
  claimed; D5/D6 remain recorded residual risk.

## 6. Abuse cases and security acceptance

- Abuse cases: unauthenticated/foreign-profile route access on every registered
  method, new unclassified route/method, concurrent request flood, partial HTTP
  header, expired/malformed CVE allowlist, replay/expired credential, stale
  lease finalization, tampered audit/evidence.
- Security acceptance: route/method matrix fail-closed, bounded admission
  returns stable `503 service.unavailable`, allowlist negatives fail, auth model
  matches the five-attempt production bound, no secret/private data added.

## 7. Work breakdown

| Phase | Work | Role | Affected paths | Output |
|---|---|---|---|---|
| W0 | Plan, AI log, guardrails, course mapping | Orchestrator | this plan, AI log, `docs/architecture/course-integration.md`, README/index | Records and mapping |
| W1 | Formal model alignment + Tamarin spec | Architect / Test Engineer | evidence/backtest/gateway model tests, `formal-models.md`, `security-audit-events.md`, `auth-protocol.spthy` | Correct exhaustive models |
| W2 | Evaluation statistics + prospective pre-registration | Quant Researcher / Test Engineer | `quantrule-research/src/evaluation/`, `quantrule-governance/src/checks/research_protocol.rs`, docs/fixtures | Corrected diagnostics and checker |
| W3 | Route/method matrix + SEC-08 closure | Security Reviewer / Test Engineer | gateway tests/common route parser, authz_matrix, signin, audit record, self-check, threat model | Fail-closed matrix and Verified audit |
| W4 | Performance model doc correction | Software Architect | `docs/architecture/performance-model.md`, tests | Correct equations |
| W5 | Schema fixtures, data governance, templates, prospective checker | Architect / Reviewer | fixtures/tests, `schema-evolution.md`, `data-governance.md`, templates, `execution_plans.rs` | Accurate policies and enforcement |
| W6 | Hardening admission, allowlist negatives, docs | Security / Release | gateway config/server/tests, `tools/release.sh`, `tools/test_release_contract.sh`, `security-hardening.md` | Bounded admission and evidence |
| W7 | Course sync, inventory/PDFs, closure | Release verifier | `docs/course/**`, `CHANGELOG.md`, prior plan/AI log, this plan/log | Coherent course and closure evidence |

## 8. Verification

| Check | Command | Expected |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | Clean |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | No warnings |
| Targeted tests | `cargo test -p <crate> [--test <name>]` | Pass |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Release/tooling | `bash tools/test_release_contract.sh`; `bash tools/tooling-checks.sh` | ok |
| Web | `cd apps/web && bun run check && bun test && bun run build` | Pass |
| Course PDFs | `tools/course/build_pdfs.sh`; `pdfinfo`; `pdftotext` | 13 PDFs; approved page counts |
| Inventory | Rust/Bun/e2e extraction commands in inventory | Exact names/counts |
| Full gate | `tools/gate.sh` | `gate passed: full`; counts recorded |
| Cleanup | `qr-governance worktree check <worktree>` | Clean after merge |

## Risk control matrix

| Risk | Control | Effort | Residual risk | Owner | Review point |
|---|---|---|---|---|---|
| Admission limit changes valid behavior under load | Configurable generous default, `503 service.unavailable`, focused tests | Medium | Operator must size limit | Security Reviewer | W6 |
| Prospective pre-registration breaks historical records | Date cutover + explicit legacy tests | Low | None for historical records | Test Engineer | W2 |
| Formal model still diverges from production | Import production constants, liveness without cancel | Medium | Abstraction omits DB/transport | Architect | W1 |
| Course page compression loses evidence | Retain all evidence, compact formatting; verify pdftotext | Medium | None | Release verifier | W7 |
| New fixtures drift from production schemas | Fixtures exercise real readers; update on version change | Low | None | Reviewer | W5 |

## 9. Risks and recovery

| Risk | Control | Recovery |
|---|---|---|
| Admission middleware breaks proxy tests | Apply after routing/static layer consistently; run gateway suites | Narrow to configured limit/disable via env default; fix tests |
| Pre-registration checker rejects current configs | Cutover excludes historical approved records; fixtures | Adjust cutover/exemption only with recorded decision |
| Page count still >6 after compaction | Measure PDF and trim prose, keep evidence tables | Ask human to record 7-page exception only if needed |
| Full gate fails | Fix within scope; do not weaken tests | Mark row Failed and stop |

## Stop conditions

- Any required change to model/strategy/execution/portfolio/signal-path behavior.
- Any new dependency, schema migration, or API/command contract change outside
  approved scope (W8 remains deferred).
- Any new route/command without human approval.
- Failed full gate after within-scope repair, or cleanup blocker.

## Related documents

- [`AGENTS.md`](../../../AGENTS.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/release-operations.md`](../../workflows/release-operations.md)
- [`course-teachings-gap-closure.md`](course-teachings-gap-closure.md)

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | W0 records and guardrails | Plan/AI log present; decision E1–E13 recorded; no signal-path diff | Read plan/log; `git status --short --branch`; `git diff --name-only 747adc3f..HEAD` | Complete; clean | Plan and matching AI log present; branch worktree built from `c66d5ea3`; diff touches test/docs/gateway admission/runtime env declaration only; no model/strategy/execution/portfolio/signal path, API contract, or schema migration changes | Pass | Orchestrator (sequential) | 2027-01-02 | Admission E8 is the only production behavior change |
| V2 | W0 course mapping | Course-to-system mapping exists, linked, ≤170 lines; Q2/Q3 pointer present | Read `course-integration.md`; `check --all`; `wc -l` | Complete; caps/links pass | `course-integration.md` 48 lines with CM0474/0546/0631/0639 map and guardrails; linked from architecture/docs indexes; architecture README 162 lines; `governance check ok` | Pass | Architect (sequential) | 2027-01-02 |  |
| V3 | W1 formal models | Auth model uses 5-attempt production bound; run/stage models use 3-attempt semantics; no stuck non-terminal state without cancel; deterministic | `cargo test -p quantrule-evidence-service --test formal_lifecycle_model`; `cargo test -p quantrule-backtest-service --test stage_lifecycle_model`; `cargo test -p quantrule-gateway --test auth_protocol_model` | All pass; properties hold | 7 formal lifecycle, 7 stage, 7 auth protocol tests pass; production `MAX_ATTEMPTS`/`MAX_LOGIN_ATTEMPTS` imported and asserted; environment-transition liveness without cancel; deterministic exploration | Pass | Test Engineer (sequential) | 2027-01-02 |  |
| V4 | W1 formal docs and Tamarin | `formal-models.md`/`security-audit-events.md` corrected; optional `.spthy` artifact present and honest limits | Read docs; `check --all` | Accurate; limits stated | Docs describe 5-attempt auth, 3-attempt claim semantics, environment liveness and abstraction limits; `auth-protocol.spthy` added as optional manual rule skeleton; governance ok | Pass | Security Reviewer (sequential) | 2027-01-02 |  |
| V5 | W2 evaluation | Conservative t interval documented/tested; stale path fixed; boundary unchanged | `cargo test -p quantrule-research`; `cargo test -p quantrule-governance --test evaluation_boundary` | Pass; boundary green | 106 research tests pass including df>30 conservative bound and Markov-unvisited tests; evaluation boundary 2 pass; doc path fixed; no signal-path field | Pass | Quant Researcher (sequential) | 2027-01-02 |  |
| V6 | W2 pre-registration | New program/protocol records missing seed/family/metric/correction/sample/stop fail; historical records untouched; duplicate seed/post-hoc metric fail | `cargo test -p quantrule-governance research_protocol`; `check --checker research-protocol`; `check --all` | Pass; only prospective records enforced | 6 research_protocol tests pass (historical untouched, new program missing protocol fails, new protocol schema enforced, duplicate/ambiguous seed, malformed/post-hoc metrics); `check --all` ok | Pass | Test Engineer (sequential) | 2027-01-02 |  |
| V7 | W3 route/method matrix | Every route and registered method classified; seeded new route/method fails; cross-user denial across profile methods incl. PUT/HEAD/OPTIONS | `cargo test -p quantrule-gateway --test authz_matrix`; `cargo test -p quantrule-gateway --test accounts` | Pass; fail-closed | 4 authz_matrix tests pass with source-derived route/method parser; 29 accounts tests pass; cross-user matrix drives all registered profile route/method pairs including `any` PUT/HEAD/OPTIONS | Pass | Security Reviewer (sequential) | 2027-01-02 |  |
| V8 | W3 SEC-08 record | Audit SEC-08 status Verified with addendum; course self-check aligned | Read audit/self-check; `check --all` | No Open SEC-08 mismatch | SEC-08 finding/addendum set Verified 2027-01-02 with parser/cross-user evidence; self-check T2/cross-user path corrected; PDF rebuilt at 6 pages | Pass | Security Reviewer (sequential) | 2027-01-02 |  |
| V9 | W4 performance model | Balance equations correct; tests pass | Read `performance-model.md`; `cargo test -p quantrule-evidence-service --test performance_model`; grep bad equation | Pass; equation correct | Performance model 8 tests pass; doc states W/F/Q balances and normalization correctly; bad `πQ = 0` removed | Pass | Architect (sequential) | 2027-01-02 |  |
| V10 | W5 schema fixtures | Stage manifest/config bundle/model bundle/artifact fixtures parse and reject incompatible schema; policy matches | `cargo test -p quantrule-service-api --test compatibility`; `cargo test -p quantrule-api --test compatibility` | Pass; claims match fixtures | API 5 and service-API 5 compatibility tests pass; added analysis-metric, stage-manifest, config-bundle, model-bundle, canonical-digest fixtures; policy table matches strict readers | Pass | Reviewer (sequential) | 2027-01-02 |  |
| V11 | W5 data/governance | Data-governance retention wording matches implementation; prospective checker enforces new 2027-01-02 plans/logs with legacy exemptions; templates updated | `cargo test -p quantrule-governance`; inspect templates/docs | Pass; no historical rewrite | 558 governance tests pass; prospective cutover 2027-01-02 with named legacy exemptions; PR bias/risk template, AI review field, research-decision template added; data-governance wording corrected | Pass | Reviewer (sequential) | 2027-01-02 |  |
| V12 | W6 hardening | Bounded admission returns 503 at limit; partial-header test passes; allowlist negatives pass; docs accurate | Gateway admission test; runtime partial-header test; `bash tools/test_release_contract.sh`; `bash tools/tooling-checks.sh` | Pass; claims match tests | Gateway 86 lib tests pass including admission 503/recovery; runtime config tests 37 pass; release contract test covers valid/expired/missing-owner/malformed allowlist; tooling checks ok; full gate includes partial-header test | Pass | Security Reviewer (sequential) | 2027-01-02 |  |
| V13 | W7 course package | Security self-check PDF 6 pages; PDFs rebuilt; counts/inventory exact; wording coherent | `tools/course/build_pdfs.sh`; `pdfinfo`; `pdftotext`; inventory extraction | 13 PDFs; exact counts; 6 pages | 13 PDFs rebuilt; page counts match exception including security 6; General Notes/Checkpoint C show 5,540 Rust/70 ignored/404 Bun/250 e2e; inventory exact diff 0; baseline/current wording corrected | Pass | Release verifier (sequential) | 2027-01-02 |  |
| V14 | W7 closure | Prior plan/status updated; changelog updated; task worktree/branch cleanup after merge | Read plan/log/diff; `qr-governance worktree check` | Complete; clean | Prior plan/AI log updated; changelog updated; PR #1877 merged as `e3a82e41`; `qr-governance worktree check` returned clean; task worktree removed and local/remote branch deleted | Pass | Release verifier (sequential) | 2027-01-02 | Post-merge closure recorded; worktree/branch absent |
| V15 | Full gate and diff | Full gate passes; allowed paths only; no signal/API/schema production change | `tools/gate.sh`; `git diff --name-only`; review diff | `gate passed: full`; scoped | `tools/gate.sh` → `gate passed: full`; 5,470 passed, 0 failed, 70 ignored; Bun 404 pass; governance/tooling ok; no model/strategy/API/schema production change; approved gateway admission + runtime env list only | Pass | Test Engineer (sequential) | 2027-01-02 |  |
