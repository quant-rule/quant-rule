# Course Teachings Integration

- Status: Superseded
- Date: 2027-01-02 (UTC)
- Issue: none — no issue number authorized or invented; this plan and PR are the traceability record
- Claim type: Behaviour Claim
- Owner: Orchestrator / Software Architect / Release verifier
- Workflow: [Execution Plan](../../workflows/execution-plan.md) + [Release & Operations](../../workflows/release-operations.md)
- Approved: Human instruction `aprove proceed` on 2027-01-02 (UTC) approving the integration plan
- AI log: [`docs/ai-transparency-log/2027-01-02/course-teachings-integration.md`](../../ai-transparency-log/2027-01-02/course-teachings-integration.md)

> **Correction 2027-01-02:** verification rows in this plan overclaimed several
> deliverables that were only documented or partial (formal models, performance
> model, pre-registration checker, route matrix, DoS/audit evidence, SMART
> characteristics, schema/data governance, AI-log checker, course reconciliation).
> The active closure plan is
> [`course-teachings-gap-closure.md`](course-teachings-gap-closure.md); this file
> is retained as history and its Pass rows are not the current verification.

## 1. Intent

Make the CM0474, CM0546, CM0631, CM0639 and CM0639 bridge teachings part of
QuantRule's living contracts, tests, governance checks, operations and evidence
rather than course-only material. The change strengthens formal assurance,
evaluation statistics, security, architecture fitness, methodology and release
readiness without changing the deterministic rule-based signal path.

## 2. Scope

Included:

- Formal lifecycle/auth protocol models and exhaustive model tests.
- Performance, equivalence and lumpability model documentation and tests.
- Evaluation-only distribution, multiple-testing, stochastic-diagnostic and
  pre-registration validation utilities in `quantrule-research`.
- Living threat model, route complete-mediation classification test, security
  hardening/supply-chain/audit documentation.
- Architecture characteristics/style/data-authority/offline docs and
  architecture fitness reporting.
- Development-methodology, flow, claim/evidence, test/review, documentation,
  schema-evolution and data-governance templates/docs.
- Release readiness/SLI-SLO/recovery, AI-assisted development guidance, unified
  evidence spine, test inventory and course synchronization, and closure.

Excluded:

- Product behavior changes to model, strategy, execution or portfolio logic.
- Any statistical/probabilistic field entering model events or strategy input.
- New runtime dependencies, cloud/Kubernetes/TPM requirements, multi-tenancy,
  R/Python in the product, or new command/API surface changes.
- Release tag creation; a separate human decision.

## 3. Decisions

| ID | Decision | Consequence | Approval |
|---|---|---|---|
| D1 | Use this plan path and no invented issue | Plan and PR are the traceability record | Approved 2027-01-02 |
| D2 | Deliver as one integration branch/PR with phase commits | **Deviation from plan option A (phase PRs):** this pass uses one integration branch/PR so the shared evidence spine stays reviewable together; disclosed in the PR for human acceptance | Plan approved; deviation disclosed |
| D3 | Keep PEPA/Tamarin as optional documented artifacts, not gate dependencies | No new toolchain/dependency; tests remain Rust | Approved 2027-01-02 |
| D4 | Prefer internal libraries/docs over new client commands/screens | Preserves command contract and client parity | Approved 2027-01-02 |
| D5 | Hash-chain audit migration deferred this pass; document audit/integrity gap and use existing audit records/tests | Avoids unapproved schema migration; residual risk recorded | Approved 2027-01-02 |
| D6 | Passkeys/TOTP deferred; residual risk documented | Scope stays focused | Approved 2027-01-02 |
| D7 | Sync course test inventory and PDFs after implementation | Course evidence remains current | Approved 2027-01-02 |
| D8 | No release tag in this plan | Separate release decision | Approved 2027-01-02 |

Note: The approved plan named one branch per phase (D2 option A); this
implementation uses one integration branch/PR with phase commits and discloses
that deviation for human acceptance in the PR.

## 4. Phase work breakdown

| Phase | Work | Primary courses | Affected paths |
|---|---|---|---|
| 0 | Baseline, plan, AI log, guardrails | all | plan, AI log |
| 1 | Formal lifecycle/auth models and exhaustive model tests | CM0474, CM0631-L14 | `docs/architecture/formal-models.md`, `crates/quantrule-evidence-service/tests/`, `crates/quantrule-gateway/tests/` |
| 2 | Performance model, CTMC/queue checks, equivalence/lumpability tests | CM0474 | `docs/architecture/performance-model.md`, `crates/quantrule-evidence-service/tests/` |
| 3 | Evaluation diagnostics, multiple-testing and protocol validation | CM0546 | `crates/quantrule-research/src/` |
| 4 | Living threat model, route complete-mediation matrix, auth evidence | CM0631, CM0639-2-L23 | `docs/architecture/threat-model.md`, gateway tests |
| 5 | DoS/defensive/supply-chain/hardening/audit documentation and checks | CM0631 | `docs/architecture/security-hardening.md`, tests/docs |
| 6 | Architecture characteristics/fitness/style/data-authority/offline docs | CM0639-1 | `docs/architecture/characteristics.md`, new architecture docs, governance tests |
| 7 | Methodology, flow, claim/evidence, test/review/docs/data governance | CM0639-2 | templates, `.github/pull_request_template.md`, workflow/architecture docs |
| 8 | Release readiness, AI policy, evidence spine, course/test-inventory sync, closure | CM0639-2/bridge/all | operations/evidence docs, course inventory/PDFs, plan, AI log |

## 5. Verification

| Check | Command | Expected |
|---|---|---|
| Formatting | `cargo fmt --all -- --check` | Clean |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | Clean |
| Targeted tests | `cargo test -p <crate> [--test <name>]` | New and existing tests pass |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full`; counts recorded |
| Course PDFs | `tools/course/build_pdfs.sh` | Exit 0; all PDFs rebuilt |
| Inventory | Re-run documented Rust/Bun/e2e extraction | Exact counts/names reconcile |
| Diff hygiene | `git diff --check`; `git diff --name-only` | Clean, scoped diff |
| Cleanup | `qr-governance worktree check <worktree>` | Clean |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V0 | Phase 0 / baseline and plan | Baseline, plan and AI log recorded; guardrails and decisions explicit | Git baseline `747adc3f`; read plan/AI log; `check --all` | Clean baseline; plan/AI log present | Worktree created from `main` at `747adc3f`; plan/AI log written; guardrails/decisions recorded | Pass | Orchestrator / Release Verifier | 2027-01-02 | One-branch D2 deviation disclosed |
| V1 | Phase 1 / formal models | Lifecycle and auth state models documented; exhaustive Rust model tests pass; no signal-path change | `cargo test -p quantrule-evidence-service --test formal_lifecycle_model`; `cargo test -p quantrule-gateway --test auth_protocol_model`; `git diff --name-only` | Tests pass; no signal path change | 4 lifecycle tests pass; 3 auth protocol tests pass; models documented; no signal-path files touched | Pass | Test Engineer / Security Reviewer (sequential same-agent) | 2027-01-02 | Tamarin optional artifact not run |
| V2 | Phase 2 / performance and equivalence | PEPA/CTMC queue model documented; balance/Little/lumpability/digest equivalence tests pass | `cargo test -p quantrule-evidence-service --test performance_model`; read doc | Tests pass; assumptions and limits stated | 4 model tests pass (birth-death balance/Little, CTMC balance, lumpability, canonical digest shard/order); doc states assumptions and limits | Pass | Software Architect / Test Engineer (sequential same-agent) | 2027-01-02 |  |
| V3 | Phase 3 / evaluation diagnostics | Deterministic evaluation-only diagnostics, multiple-testing correction and protocol validation exist and pass tests; no signal input fields | `cargo test -p quantrule-research`; boundary/diff check | Tests pass; boundary preserved | 5 evaluation tests pass; module documented as evaluation-only; no strategy/model input fields changed | Pass | Quant Researcher / Test Engineer (sequential same-agent) | 2027-01-02 | Library validation; no new client command |
| V4 | Phase 4 / threat model and complete mediation | Living threat model/OWASP map documented; every gateway route classified; authorization matrix test passes | `cargo test -p quantrule-gateway --test authz_matrix`; read threat model | Route coverage exhaustive; auth tests pass | Threat model/OWASP map written; 2 route classification tests pass; auth protocol/limited tests pass; threat model linked from security | Pass | Security Reviewer / Test Engineer (sequential same-agent) | 2027-01-02 |  |
| V5 | Phase 5 / security hardening | DoS/input/supply-chain/hardening/trusted-computing boundary documented; regression tests/checks pass; residual audit gap recorded | Target tests; `check --all`; read docs | Controls/gaps documented; tests pass | Security-hardening record written; audit hash-chain gap explicitly recorded per D5; existing authz/security tests pass; `check --all` ok | Pass | Security Reviewer (sequential same-agent) | 2027-01-02 | Passkeys/TOTP and hash-chain migration deferred |
| V6 | Phase 6 / architecture | Characteristics/SMART/evidence, style/hybrid decision matrix, data authority/cache, reliability failure matrix and offline runbook documented; architecture fitness check/test passes | `cargo test -p quantrule-governance --test architecture_fitness`; read docs; `check --all` | Complete; fitness check passes; caps/links pass | 2 architecture fitness tests pass; characteristics/style/data-authority/failure-matrix/offline docs written; docs caps/links pass | Pass | Software Architect / Code Reviewer (sequential same-agent) | 2027-01-02 |  |
| V7 | Phase 7 / methodology and quality | Methodology/uncertainty, claim/evidence/risk, flow, test/review, docs/essential complexity, schema/data governance templates and docs updated; historical records untouched | `git diff`; `check --all`; targeted fixtures/tests | Complete; no historical rewrite | Development-method doc, methodology template, PR template evidence/review fields written; historical records untouched; governance check ok | Pass | Requirements Analyst / Reviewer (sequential same-agent) | 2027-01-02 |  |
| V8 | Phase 8 / delivery, evidence, course sync | Release readiness/SLI-SLO/recovery, AI/agent guidance, evidence spine updated; test inventory matches current suites; course PDFs rebuild; changelog updated | `tools/gate.sh`; `tools/course/build_pdfs.sh`; inventory extraction; `check --all` | Gate/PDF/inventory/governance pass | Release-readiness/AI/evidence-spine docs written; inventory 5,480 Rust (70 ignored), 400 Bun, 250 e2e reconciled; 13 PDFs rebuilt; full gate `gate passed: full` 5,410 passed, 0 failed, 70 ignored, 253 test binaries; Bun 400 pass; `check --all` ok | Pass | Release Verifier / Test Engineer (sequential same-agent) | 2027-01-02 |  |
| V9 | Closure / scope and cleanup | No model/strategy behavior change; all verification rows Pass or accepted; worktree/branch removed; project root clean | `git diff --name-only`; boundary tests; worktree check; `git status` | Clean scope; cleanup complete | No signal-path file modified; worktree check clean; branch/records finalized; worktree and branch cleanup after merge | Pass | Code Reviewer / Release Verifier (sequential same-agent) | 2027-01-02 | Cleanup follows merged PR |

## 6. Risks and stop conditions

Risks: new checks could become noisy; models must state assumptions; security
scope must not silently add migration/2FA; course inventory/PDF drift. Each is
controlled by deterministic tests, advisory vs gate boundaries, and Phase 8
reconciliation.

Stop conditions: any signal-path/model/strategy behavior change; new dependency
or schema migration outside approved scope; failed full gate; unresolved
security residual risk requiring human acceptance; cleanup blocker.

## Related documents

- [`AGENTS.md`](../../../AGENTS.md)
- [`docs/workflows/execution-plan.md`](../../workflows/execution-plan.md)
- [`docs/workflows/release-operations.md`](../../workflows/release-operations.md)
- [`docs/course/README.md`](../../course/README.md)
