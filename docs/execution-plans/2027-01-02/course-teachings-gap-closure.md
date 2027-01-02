# Course Teachings Integration — Gap Closure

- Status: Verified
- Date: 2027-01-02 (UTC)
- Issue: none — no issue number authorized or invented; this plan, the superseded integration plan, and the PR are the traceability record
- Claim type: Behaviour Claim
- Owner: Orchestrator / Software Architect / Release verifier
- Workflow: [Execution Plan](../../workflows/execution-plan.md) + [Release & Operations](../../workflows/release-operations.md)
- Approved: Human instruction `aprove proceed` on 2027-01-02 (UTC), confirming the C1–C7 recommendations
- AI log: [`docs/ai-transparency-log/2027-01-02/course-teachings-gap-closure.md`](../../ai-transparency-log/2027-01-02/course-teachings-gap-closure.md)
- Supersedes verification claims in [`course-teachings-integration.md`](course-teachings-integration.md)

## 1. Intent

Close every gap between the approved CM0474 / CM0546 / CM0631 / CM0639 course
teachings integration plan and the implementation merged in PR #1875. The
prior plan marked all phase rows `Pass` while several acceptance criteria were
only documented, only partly modelled, or contradicted by the repository. This
plan completes those criteria, corrects false documentation and verification
claims, and re-verifies the whole tree without changing the deterministic
rule-based signal path.

## 2. Scope

Included:

- Complete formal lifecycle/stage/auth models and performance/equivalence tests.
- Complete evaluation-only statistical/process diagnostics and a governance
  pre-registration protocol checker.
- Corrected threat model, per-route complete-mediation classification,
  exhaustive cross-user authorization matrix, key-management contract.
- Resource-limit/Slowloris hardening and tests, supply-chain diff/secret scan,
  audit-event evidence fallback, accurate hardening record.
- SMART characteristics, architecture fitness/coupling checker, ADR contract,
  cache/failure/offline evidence, methodology/flow/claim/review/schema/data
  governance contracts and enforced prospective templates/checkers.
- Release-readiness integration, AI-log/task-contract enforcement, evidence
  spine links, coherent course package/test inventory/PDF refresh, changelog,
  supersession of the old plan's false `Verified` claim.

Excluded:

- Model, strategy, execution, portfolio, signal-path or command/API contract
  behavior changes.
- New runtime dependencies, cloud/K8s runtime, tenancy, R/Python in the
  product, database migrations, passkeys/TOTP, or a release tag.
- Editing released release notes or moving tags.

## 2.1 Claim, evidence, and limit

- Claim: the approved course-teachings integration and every named verification
  criterion are implemented and evidenced on the current tree without changing
  the signal path.
- Evidence: targeted model/diagnostic/security/architecture tests, governance
  check, full gate, course inventory and PDF reconciliation.
- Limit: single-agent sequential role passes are disclosed, not independent
  review; no hosted production traffic; D5/D6 remain approved deferrals with
  recorded residual risk.

## 2.2 Abuse cases and security acceptance

- Abuse cases: unauthenticated/foreign-profile route access, replayed/expired
  code or token, revoked session, oversized upload, partial HTTP header, secret
  in source, expired CVE allowlist, stale/duplicate worker finalize, tampered
  audit/row evidence.
- Security acceptance: exhaustive route classification and cross-user denial
  tests; auth protocol model; guard/secret/SBOM checks; audit-event evidence
  map; formal stage/outbox models; any boundary without a test has a recorded
  residual owner.

## 3. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| C1 | One remediation worktree/branch/PR with phase-labelled commits | Smaller review overhead; deviation from D2 option A disclosed | Approved 2027-01-02 |
| C2 | Keep D5 audit hash-chain deferred; implement audit-event evidence contract/tests/doc | No schema migration; tamper-evidence residual risk remains owned | Approved 2027-01-02 |
| C3 | Keep D6 passkeys/TOTP deferred | Residual risk documented | Approved 2027-01-02 |
| C4 | Refresh course package as post-v2.7.0 evidence while keeping v2.6.0 baseline identified | Course sources/inventory/PDFs coherent; released v2.7.0 note stays immutable | Approved 2027-01-02 |
| C5 | No release tag in this plan | Separate human release decision | Approved 2027-01-02 |
| C6 | Mark old integration plan `Superseded` with correction note | False `Verified` claim removed without deleting history | Approved 2027-01-02 |
| C7 | Use existing Tokio/Axum for bounded request handling; no direct Hyper dependency unless approved later | No new dependency; Hyper default 30 s header-read documented and tested | Approved 2027-01-02 |

## 4. Work breakdown

| Phase | Work | Role | Depends on | Affected paths | Output |
|---|---|---|---|---|---|
| WP0 | Baseline, plan, AI log, supersession, methodology record | Orchestrator | — | this plan, AI log, old plan | Approved baseline and guardrail |
| WP1 | Formal lifecycle/stage/auth models, Tamarin assumptions | Architect / Test Engineer | WP0 | `docs/architecture/formal-models.md`, `tamarin-auth-model.md`, evidence/backtest/gateway tests | Complete exhaustive models |
| WP2 | CTMC/performance model, calibration, equivalence/cache | Architect / Test Engineer | WP0 | `performance-model.md`, `performance_model.rs`, web cache test, calibration report | Complete model and evidence |
| WP3 | Evaluation diagnostics, governance pre-registration checker, guards | Quant Researcher / Developer / Test | WP0 | `evaluation/` module, research fixtures, governance checker, py/R guard, boundary test | Complete evaluation-only API and checker |
| WP4 | Threat model, route matrix, exhaustive authz, key contract | Security Reviewer / Test Engineer | WP0 | threat model, templates, `authz_matrix.rs`, authz tests, key-management/audit docs | Complete mediation evidence |
| WP5 | DoS/input/supply-chain/audit fallback/hardening | Security / Test / Release | WP4 | gateway/runtime tests, security-hardening, release scripts, secret scan | Hardening and evidence |
| WP6 | Characteristics/fitness/ADR/cache/failure/offline | Architect / Test Engineer | WP0 | `characteristics.md`, governance fitness checker, ADR docs, failure/offline docs and tests | Architecture evidence |
| WP7 | Methodology/flow/claim/review/schema/data governance | Requirements Analyst / Test | WP6 | templates, checker extensions, compatibility fixtures, governance docs | Enforced process contracts |
| WP8 | Release readiness, AI log policy, evidence spine, course sync, changelog | Release verifier / Orchestrator | WP1–WP7 | release/AI/evidence docs, course sources/inventory/PDFs, `CHANGELOG.md`, `docs/README.md` | Coherent delivery evidence |
| WP9 | Full gate, inventory reconciliation, cleanup | Test Engineer / Release verifier | WP1–WP8 | plan/log, PR, worktree | Closure |

## 5. Verification

| Check | Command | Expected |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | Clean |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | No warnings |
| Targeted tests | `cargo test -p <crate> [--test <name>]` | Pass |
| Workspace | `cargo test --workspace --no-fail-fast` | Pass; ignored count recorded |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full` |
| Course PDFs | `tools/course/build_pdfs.sh`; `pdftotext` checks | Exit 0; coherent PDFs |
| Inventory | Re-run documented Rust/Bun/e2e extraction | Exact counts/names reconcile |
| Diff hygiene | `git diff --check`; `git diff --name-only` | Clean; no signal-path changes |
| Cleanup | `qr-governance worktree check <worktree>` | Clean after merge |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V0 | WP0 baseline, decisions, supersession, methodology record | Baseline recorded; C1–C7 approved; old plan superseded; AI log present | git baseline; read plan/log/old plan; `check --all` | Complete | Baseline `afe5f8cd`/`v2.7.0-4`, worktree clean; old plan `Superseded` with correction; plan/AI log written; methodology record included; `check --all` ok | Pass | Orchestrator | 2027-01-02 |  |
| V1 | WP1 formal models | Lifecycle/stage/outbox/auth models complete; exhaustive and deterministic tests; assumptions/limits recorded | `formal_lifecycle_model` (6 pass); `stage_lifecycle_model` (6 pass); `auth_protocol_model` (6 pass); formal-models.md, tamarin-auth-model.md | All pass; no signal changes | 6 + 6 + 6 tests pass; BTreeSet deterministic/repeated checks; P1–P8, A1–A7 documented; Tamarin artifact states optional/not run; no signal-path files | Pass | Test Engineer / Security Reviewer | 2027-01-02 | Sequential same-agent review disclosed |
| V2 | WP2 performance/equivalence | Multi-stage CTMC/queue model, calibration table, scale/promotion/cache equivalence tests | `performance_model` 8 pass; `worker/scale.rs` and `worker/promotion.rs` pass in full gate; `runsPanel.test.ts` 4 pass; calibration report | Pass; limits stated | 8 performance tests pass; full workspace includes scale/promotion equivalence; 4 Bun cache tests pass; calibration report written with gaps/limits | Pass | Architect / Test Engineer | 2027-01-02 |  |
| V3 | WP3 evaluation diagnostics | Distribution/uncertainty/multiple-testing/process diagnostics; golden fixtures; pre-registration checker; boundary and R guard | `cargo test -p quantrule-research` (104 pass); `cargo test -p quantrule-governance`; `check --checker research-protocol`; evaluation_boundary/secret/py guard tests | Pass; boundary preserved | 104 research tests pass including golden fixture; 4 research-protocol checker tests pass; boundary test 2 pass; py-guard R/Rscript tests pass; no client field added | Pass | Quant Researcher / Test Engineer | 2027-01-02 |  |
| V4 | WP4 security mediation | Threat model accurate; every route/method classified; exhaustive cross-user matrix; key contract and auth tests | `authz_matrix` 3 pass; `accounts` 29 pass; `auth_protocol_model` 6 pass; key-management/threat/audit docs; full gate | Pass; fail-closed | Routes 61 classified exactly; public set equals middleware OPEN_PATHS; independent user check expands to all profile route patterns/methods; key/audit docs and store-event test pass | Pass | Security Reviewer / Test Engineer | 2027-01-02 |  |
| V5 | WP5 hardening/supply chain/audit | Resource limits/deadlines/input tests; SBOM diff/secret scan; audit-event evidence; UID corrected | runtime partial-header test; `tools/test_release_contract.sh`; `security_hardening` 3 pass; `secret_scan` 2 pass; `check --all` | Pass; limits/evidence recorded | Partial-header test passes; release contract incl. SBOM diff passes; secret-scan checker passes; security-hardening/UID reconciliation tests pass; audit-events map written; D5 residual recorded | Pass | Security / Release verifier | 2027-01-02 |  |
| V6 | WP6 architecture | SMART characteristics; fitness/coupling checker; ADR template/checker; cache/failure/offline evidence | governance tests (555+ pass); `architecture`/`adr-index`/`security_hardening`; `structure --report`; `check --all` | Pass; docs within caps | SMART table with targets/evidence/limits/owners; architecture checker + coupling report; ADR template/checker fixture tests; failure matrix names tests; offline runbook command test | Pass | Software Architect | 2027-01-02 |  |
| V7 | WP7 methodology/governance | Templates/checkers prospective; compatibility fixtures; data/PII map; negative tests | `compatibility` api 4 + service-api 3 pass; governance tests; `check --all` | Pass; historical records untouched | New templates indexed; prospective plan/AI-log checker fixture; schema fixtures/tests; data-governance/schema docs; historical records untouched | Pass | Requirements Analyst / Test Engineer | 2027-01-02 |  |
| V8 | WP8 delivery/course sync | Release/AI/evidence links; inventory/PDFs/course narrative coherent; changelog/README updated | `tools/course/build_pdfs.sh` (13 PDFs); inventory extraction 5,527/70, 404 Bun, 250 e2e; `check --all` | Coherent and current | 13 PDFs rebuilt; inventory exact matches current lists (5,527/70, 404, 250; total 6,181); course/security docs updated; CHANGELOG/docs README updated | Pass | Release verifier | 2027-01-02 |  |
| V9 | WP9 closure | Full gate, governance, diff hygiene, no signal-path change; worktree/branch cleanup after merge | `tools/gate.sh` (5,457 passed, 0 failed, 70 ignored; Bun 404 pass); `check --all`; git diff | Gate passed; clean | Merged as `c66d5ea3` (PR #1876); governance ok; changed files contained no model/strategy/execution/portfolio/API production source; task worktree/branch absent at post-merge verification; follow-up correctness closure tracked in `course-teachings-final-closure.md` | Pass | Release verifier (sequential) | 2027-01-02 | Post-merge closure recorded; updated full-gate evidence in final closure plan |

## 6. Methodology decision record

- Date: 2027-01-02 (UTC); Owner: human; Claim type: Behaviour Claim
- Context: remediation of a merged integration whose verification overclaimed.
- Constraints: no signal-path/dependency/schema/command change; historical records preserved.
- Dominant uncertainty: integration and evidence consistency.
- Methodology / framework: iterative incremental remediation with test-first gap fixtures; existing Execution Plan and Release & Operations workflows.
- Lifecycle: plan-driven for the approved bounded gap list, incremental per work package; feedback after each work package and full gate.
- Evidence: targeted tests, governance check, full gate, course inventory/PDF reconciliation.
- Limit: single-agent sequential role passes are disclosed, not independent review; no hosted production traffic.
- Revisit trigger: any new gap, failed gate, or required boundary decision.
- Review / next check: human PR review and acceptance; cleanup only after merge.

## 7. Risks and stop conditions

## Risk control matrix

| Risk | Control | Effort | Residual risk | Owner | Review point |
|---|---|---|---|---|---|
| Checker breaks historical records | Prospective date/schema checks + fixtures | Low | Historical records unchanged | Tests owner | WP4/WP7 review |
| Hardening changes valid behavior | Narrow deadlines/tests, no signal changes | Medium | No server-wide middleware claim; Hyper default documented | Security reviewer | WP5 review |
| Course inventory/PDF drift | Regenerate after all tests; compare counts | Low | PDF tool uses Docker image | Release verifier | WP8 review |
| Scope expands to dependency/schema | Stop and request approval | Low | D5/D6 deferred | Human owner | Each gate |

| Risk | Control | Recovery |
|---|---|---|
| Checker breaks historical records | Date/schema-scoped prospective checks with fixtures | Narrow baseline or exempt only specific historical records |
| New hardening changes valid behavior | Narrow middleware/timeouts, no signal changes, fixture tests | Revert out-of-scope behavior and record limit |
| Course inventory/PDF drift | Regenerate after all tests; compare exact names/counts | Rebuild; never claim stale counts |
| Scope expansion into new dependency/migration | Stop and ask human | No silent dependency/schema change |
| Evidence overclaim | Observed column only after command; plan status reflects reality | Mark Pending/Blocked and record gap |

Stop conditions: any signal-path change; any unapproved dependency/schema
migration; failed full gate; unresolved contradiction in records; missing Git
authorization; cleanup blocker.

## Related documents

- [`AGENTS.md`](../../../AGENTS.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/release-operations.md`](../../workflows/release-operations.md)
- [`course-teachings-integration.md`](course-teachings-integration.md)
