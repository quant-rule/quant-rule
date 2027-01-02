# Course Teachings Verification Closure

- Status: Verified
- Date: 2027-01-02 (UTC)
- Issue: none — no issue number authorized or invented; this plan, its AI log, and the pull request are the traceability record
- Claim type: Behaviour Claim
- Owner: Orchestrator / Software Architect / Release verifier
- Workflow: [Execution Plan](../../workflows/execution-plan.md) + [Release & Operations](../../workflows/release-operations.md)
- Approved: Human instruction `aprove proceed` on 2027-01-02 (UTC)
- AI log: [`docs/ai-transparency-log/2027-01-02/course-teachings-verification-closure.md`](../../ai-transparency-log/2027-01-02/course-teachings-verification-closure.md)
- Predecessors: [`course-teachings-integration.md`](course-teachings-integration.md), [`course-teachings-gap-closure.md`](course-teachings-gap-closure.md), [`course-teachings-final-closure.md`](course-teachings-final-closure.md)

## 1. Intent

Close the 14 verification gaps found on the current `main` tree against the
approved CM0474 / CM0546 / CM0631 / CM0639 course-teachings integration plan,
correct stale or overclaimed records, and make the living contracts and checks
match the verified implementation. The change does not alter the deterministic
rule-based signal path, model/event definitions, strategy/execution/portfolio
behavior, API contract, schema, or dependencies.

## 2. Current state

Baseline: `main` at `da5eb021` (`v2.7.0-13-gda5eb021`), clean tracked tree, and
the full gate passed (5,470 Rust tests passed, 70 ignored, 404 Bun tests).
The audit found: stale auth attempt documentation (3 vs production 5);
order-dependent bootstrap interval; missing 4-worker scale test; stale failure
matrix test name; an unbacked operational-boundary test claim; path-only route
classification described as method-level fail-closed; missing integration-level
and deprecation/dual-read governance links; template/review gaps; calibration
without measured evidence; hardening coverage/documentation gaps; weak schema
compatibility assertions; a fail-open pre-registration checker with a seed-count
bug; an architecture parser blind to build-dependencies; and record/course drift
after new tests.

## 3. Scope

Included:

- Documentation and template corrections for the verified gaps.
- Test-only and evaluation-only Rust fixes in `quantrule-research` and
  `quantrule-governance`.
- Method-level gateway route classification tests, 1/2/4-worker scale test,
  compatibility/parser tests, and evidence checks.
- Record correction, changelog update, test-inventory regeneration, and course
  PDF refresh.
- Verification and a proposed release-readiness record; no tag creation without
  separate release approval.

Excluded:

- Any model, strategy, execution, portfolio, signal-path, API/command, schema,
  migration, dependency, cloud/runtime, R/Python, or hosted-production change.
- Moving or deleting tags; tag `v2.8.0` requires human release approval after
  this closure passes.

## 4. Claim, evidence, and limit

- Claim: every verification gap G1–G14 is closed with executable evidence or an
  explicit human-approved limit, and no signal-path behavior changes.
- Evidence: targeted unit/integration/golden tests, governance and tooling
  checks, exact test-inventory reconciliation, course PDF rebuild/checks, and
  the full gate.
- Limit: single-agent sequential role passes are disclosed, not independent
  review; composed/multi-host/HA tiers and hosted production are not claimed;
  D5 (audit hash chain) and D6 (passkeys/TOTP) remain recorded residual risks.

## 5. Abuse cases and security acceptance

- Abuse cases: stale auth-limit documentation causing mis-sized brute-force
  controls; new method on an existing public/account route escaping route
  classification; malformed pre-registration input bypassing the checker;
  unmeasured capacity claims; unverified SBOM/dependency changes; secret or
  signal-path leakage during the closure.
- Security acceptance: auth docs match the five-attempt production constant;
  route/method classification is fail-closed and seeded negative-tested;
  malformed research records fail closed; operational metrics remain outside
  evidence/digest/signal paths; no secrets or private data added; no dependency
  or schema change.

## 6. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| DC1 | Add this closure record and mark the prior final closure Superseded with a correction note | False `Verified` claims removed without deleting history | Approved with plan |
| DC2 | Satisfy G9 with a deterministic fixture/harness measurement report; no hosted traffic claim | Measured-vs-modeled evidence without new services or dependencies | Approved with plan |
| DC3 | Document the SBOM diff release step in release operations and verify its command contract; do not add a new release-workflow gate without separate approval | Honest release procedure; no unapproved CI behavior change | Approved with plan |
| DC4 | Do not tag `v2.8.0` in this closure; prepare only the record after all checks pass | Tag remains behind explicit human release approval | Approved with plan |

## 7. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output | Gate |
|---|---|---|---|---|---|---|
| W0 | Plan, AI log, baseline, correction note | Orchestrator | — | this plan, AI log, prior closure record | Approved baseline | `check --all` |
| W1 | Auth attempt documentation consistency | Security Reviewer / Test Engineer | W0 | `key-management.md`, `tamarin-auth-model.md`, doc test | G1 closed | Gateway/governance tests |
| W2 | Evaluation bootstrap and pre-registration checker fixes | Quant Researcher / Test Engineer | W0 | `quantrule-research/src/evaluation/`, golden fixture, `research_protocol.rs`, docs | G2, G12 closed | Research/governance tests |
| W3 | 4-worker scale equivalence and calibration evidence | Test Engineer / Release verifier | W0 | `worker/scale.rs`, calibration report | G3, G9 closed | Worker tests/report |
| W4 | Failure-matrix reference and method-level route classification | Security Reviewer / Test Engineer | W0 | `failure-matrix.md`, gateway route-matrix tests, audit/self-check wording | G4, G6 closed | Gateway tests |
| W5 | Operational boundary test, governance/template completeness | Requirements Analyst / Test Engineer | W0 | `security_hardening.rs`/new test, architecture/governance docs, templates | G5, G7, G8 closed | Governance tests/check |
| W6 | Hardening evidence: backpressure/slow body, escaping, SBOM-diff procedure | Security Reviewer / Release verifier | W0 | runtime/gateway tests, security-hardening, release-operations, release contract test | G10 closed | Targeted tests/tooling |
| W7 | Schema compatibility and architecture build-dep parser | Architect / Test Engineer | W0 | compatibility tests, architecture checker/tests, schema doc | G11, G13 closed | Compatibility/architecture tests |
| W8 | Records, changelog, inventory, course PDF refresh | Release verifier / Orchestrator | W1–W7 | plan/log, changelog, docs index, course inventory/sources/PDFs | G14 closed | Inventory/PDF/governance |
| W9 | Full verification and closure | Test Engineer / Release verifier | W1–W8 | verification table, worktree/branch closure | All checks pass | Full gate |

## 8. Verification

| Check | Command | Expected |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | Clean |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | No warnings |
| Targeted tests | `cargo test -p <crate> [--test <name>]` | Pass |
| Workspace tests | `cargo test --workspace --no-fail-fast` | Pass; ignored count understood |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Contract | `cargo run -q -p quantrule-governance -- contract check` | Contract unchanged |
| Tooling/release | `bash tools/test_release_contract.sh`; `bash tools/tooling-checks.sh` | ok |
| Web | `cd apps/web && bun run check && bun test && bun run build` | Pass |
| Full gate | `tools/gate.sh` | `gate passed: full`; counts recorded |
| Inventory | Re-run documented Rust/Bun/e2e extractions | Exact names/counts reconcile |
| Course PDFs | `tools/course/build_pdfs.sh`; `pdfinfo`; `pdftotext` | 13 PDFs rebuilt; pages/content coherent |
| Diff hygiene | `git diff --check`; `git diff --name-only` | Clean; approved paths only |
| Cleanup | `qr-governance worktree check <worktree>` | Clean after merge; no task worktree/branch |

## Risk control matrix

| Risk | Control | Effort | Residual risk | Owner | Review point |
|---|---|---|---|---|---|
| Bootstrap fix changes evaluation expectations | Evaluation-only module; add order/golden tests; boundary test stays green | Medium | Existing evaluation fixtures may need deliberate update | Quant Researcher / Test Engineer | W2 |
| Method-level route classification creates maintenance noise | Explicit method map + seeded negative fixture; central ownership gate unchanged | Medium | New route/method requires a planned classification | Security Reviewer | W4 |
| Calibration expands scope | No new service/dependency; deterministic harness or explicit limit | Medium | Hosted production is never claimed | Release verifier / Human | W3 |
| Hardening tests overstate what fast gate proves | Name actual tests and limits; opt-in broker timing remains marked opt-in | Medium | Fast gate cannot prove live broker timing | Security Reviewer | W6 |
| Test inventory/PDF drift after new tests | Regenerate inventory and PDFs after all code/tests | Low | Docker is needed for PDF build | Release verifier | W8 |
| Tag created before acceptance | Keep tag gate after closure and human acceptance; no tag in W0–W8 | Low | Release delayed | Human release owner | W9 |
| Signal-path leakage | Path guard + boundary tests; no engine/strategy changes | Low | None if diff remains docs/tests/evaluation-only | Quant Validator / Code Reviewer | Every phase |

## 9. Stop conditions

- Any required change to model, strategy, execution, portfolio, signal path,
  API/command contract, schema/migration, or dependency.
- Any new toolchain/runtime or mandatory external tool.
- Failed full gate, failed governance check, or cleanup blocker.
- Unresolved human decision on calibration acceptance, release workflow scope,
  or release tagging.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V0 | W0 baseline and records | Plan/AI log present; baseline recorded; prior closure corrected | git baseline; read files; `check --all` | Complete and clean | Baseline `da5eb021`; plan/AI log present; prior final closure marked Superseded with correction note; governance check ok | Pass | Orchestrator | 2027-01-02 |  |
| V1 | W1 auth docs | Docs state five/fifth attempts; no stale 3/third claims; doc test passes | `rg`; targeted doc test; gateway tests | Consistent with `MAX_LOGIN_ATTEMPTS = 5` | `key-management.md`/`tamarin-auth-model.md` corrected to five/fifth; `auth_attempt_documentation_matches_the_production_constant` passes; gateway tests pass | Pass | Security Reviewer | 2027-01-02 |  |
| V2 | W2 evaluation/protocol | Bootstrap order-invariant; malformed JSON fails; nested seed cases correct | `cargo test -p quantrule-research --lib evaluation`; golden; `cargo test -p quantrule-governance research_protocol` | All pass | 12 evaluation tests pass; golden bootstrap fixture/order test passes; 8 research_protocol tests pass including malformed JSON/top-level+nested seed/duplicate nested seed | Pass | Test Engineer | 2027-01-02 |  |
| V3 | W3 scale/calibration | 1/2/4 workers same digest and one model call; measured-vs-modeled evidence recorded | `cargo test -p quantrule-backtest-service --test worker scale`; read report | Pass; evidence recorded | `scale::four_workers_produce_the_same_digest_and_one_model_call` passes; calibration report records 1/2/4-worker counts + limits | Pass | Release verifier | 2027-01-02 |  |
| V4 | W4 failure matrix/routes | Correct test references; new route **and method** fail classification | gateway `authz_matrix`/accounts tests; docs read | Pass; fail-closed | 5 authz_matrix tests pass including new public/account method negatives; failure-matrix reference corrected and guard test passes; docs aligned | Pass | Security Reviewer | 2027-01-02 |  |
| V5 | W5 boundary/templates/docs | Operational-only test exists; integration/dual-read docs/templates complete | `security_hardening`/new test; `check --all` | Pass | 8 security_hardening tests pass including operational-metric boundary; data-governance/schema-evolution links and PR/plan/AI/requirements templates updated; check --all ok | Pass | Requirements Analyst | 2027-01-02 |  |
| V6 | W6 hardening evidence | Backpressure/slow-body/escaping/SBOM-diff evidence or accepted limit recorded | targeted runtime/gateway tests; `test_release_contract.sh`; docs | Pass or explicit limit | Queue backpressure/prefetch contract, body-deadline tests, raw-HTML-injection guard, and SBOM-diff release procedure documented/tested; tooling/release contract tests pass | Pass | Security Reviewer | 2027-01-02 |  |
| V7 | W7 schema/architecture | Compatibility assertions and build-dep parser tests pass | `cargo test -p quantrule-service-api --test compatibility`; architecture tests | Pass | 5 compatibility tests pass with unsorted/unknown-field/wrong-schema model-service consumer case; architecture build-dep cycle/forbidden test passes; architecture_fitness 2 pass | Pass | Architect | 2027-01-02 |  |
| V8 | W8 records/course sync | Inventory/PDF/counts exact; changelog/docs current | inventory extraction; `build_pdfs.sh`; `pdfinfo`; `check --all` | Exact match; PDFs current | Inventory 5,551 Rust/70 ignored/404 Bun/250 e2e exact; 13 PDFs rebuilt; security self-check 6 pages; counts updated; governance check ok | Pass | Release verifier | 2027-01-02 |  |
| V9 | W9 closure | Full gate passes; no signal/API/schema/dependency change; no tag created | `tools/gate.sh`; `git diff --name-only`; `git status` | `gate passed: full`; clean | `tools/gate.sh` -> gate passed: full; 5,481 passed, 0 failed, 70 ignored; Bun 404 pass; contract 111 commands/161 views/51 errors; no model/strategy/execution/portfolio/API/schema/dependency source change; no tag created | Pass | Code Reviewer / Release verifier | 2027-01-02 | Tag remains separately gated |

## Related documents

- [`AGENTS.md`](../../../AGENTS.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/release-operations.md`](../../workflows/release-operations.md)
- [`course-teachings-integration.md`](course-teachings-integration.md)
- [`course-teachings-final-closure.md`](course-teachings-final-closure.md)
