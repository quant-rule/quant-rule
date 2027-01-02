# AI Transparency Log — Course Teachings Final Correctness Closure

- Date: 2027-01-02 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Work item: close remaining correctness, evidence, and recordkeeping gaps in the course-teachings integration
- Plan: [`docs/execution-plans/2027-01-02/course-teachings-final-closure.md`](../../execution-plans/2027-01-02/course-teachings-final-closure.md)
- Claim type: Behaviour Claim

## Task contract

- Outcome: every G01–G14 gap from the verification report is corrected with
  executable tests/checkers and accurate records, without changing the signal
  path, API contract, or schema.
- Context: baseline `main c66d5ea3`, PRs #1875/#1876; `governance check ok`;
  targeted tests passed; remaining gaps were model constants/liveness,
  pre-registration enforcement, SEC-08 route/method closure, evaluation
  statistics, hardening admission/allowlist evidence, schema fixtures,
  prospective governance fields, data-governance wording, course mapping, and
  course page/inventory closure.
- Boundary: test-only code, docs, templates, fixtures, and bounded gateway
  admission control approved as E8; no model/strategy/execution/portfolio
  changes, no new dependency, no database migration, no API command or schema
  change, no tag, D5/D6 remain deferred under E12.
- Permissions and tools: local reads/builds/tests in the task worktree; no
  secrets; branch/commits/PR under human instruction `aprove proceed`; merge
  left to the human.
- Evidence and oracle: repository contracts, production constants, independent
  arithmetic references, governance check, full gate, inventory/PDF
  reconciliation, and diff review.

## Intent and boundary

The human reviewed the verification report and approved the closure plan and
decisions E1–E13 with `aprove proceed`. This work corrects the gaps rather than
re-stating the earlier Pass claims.

## Approach

Spec-driven/agentic incremental remediation, phase-by-phase with targeted tests
after each work package, followed by inventory/PDF regeneration and the full
gate.

## Work performed

- W0: added this plan/AI log; added `docs/architecture/course-integration.md`
  (course-to-contract map and guardrails), indexed it in architecture/docs
  READMEs, and surfaced the Q2/Q3 authority/retry pointer in the architecture
  index.
- W1: rewrote `formal_lifecycle_model.rs` (`attempts` from production
  `MAX_ATTEMPTS`, environment-transition liveness without cancel),
  `stage_lifecycle_model.rs` (same claim-attempt semantics, no stuck queued
  state), and `auth_protocol_model.rs` (production `MAX_LOGIN_ATTEMPTS = 5`,
  ownership checks over all states). Corrected `formal-models.md`,
  `security-audit-events.md`, `tamarin-auth-model.md`; added the optional
  `auth-protocol.spthy` rule skeleton.
- W2: made `student_t_interval_95` use the conservative df-30 critical bound
  for df > 30 and documented the limit; documented Markov unvisited behavior;
  fixed `evaluation-methods.md`; extended `research_protocol.rs` to require a
  valid `statistical_protocol` in new programmes and the protocol schema in new
  protocol files from 2027-01-02 while leaving historical records untouched;
  added fixture/unit tests including duplicate seed, malformed/post-hoc
  metrics, historical programme exemption, and new programme enforcement.
- W3: added test-only source-derived route/method extraction in
  `crates/quantrule-gateway/tests/common/route_matrix.rs`, updated
  `authz_matrix.rs` and the exhaustive cross-user test to drive every
  registered profile route/method (including `any` PUT/HEAD/OPTIONS), and
  verified SEC-08 in the audit review with a dated addendum; aligned the course
  security self-check.
- W4: corrected the performance-model balance equations and state labels.
- W5: added checked-in analysis-metric, stage-manifest, config-bundle,
  model-bundle, and canonical-digest fixtures with compatibility tests; updated
  `schema-evolution.md`; corrected active-account erasure wording in
  `data-governance.md`; added PR bias/risk checklist, AI-log review evidence,
  and `research-decision-record.md`; changed prospective plan/AI enforcement to
  2027-01-02 with named legacy exemptions and normalized numbered headings.
- W6: added bounded gateway admission with `QR_MAX_INFLIGHT_REQUESTS` (default
  256, existing `503 service.unavailable`), exposed gateway allowlist validation
  via `tools/release.sh allowlist-check`, added valid/expired/missing-owner/
  malformed allowlist contract tests, and corrected the Slowloris/admission
  documentation.
- W7: updated course baseline/current wording, compressed the security
  self-check to 6 pages, refreshed the Rust inventory to 5,540/70 and total
  counts, rebuilt all 13 PDFs, and updated the prior closure record in progress.

## Verification and evidence

Observed in this worktree:
- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean (inside full
  gate).
- Formal/performance tests: `formal_lifecycle_model` 7 pass,
  `stage_lifecycle_model` 7 pass, `auth_protocol_model` 7 pass,
  `performance_model` 8 pass.
- Evaluation/governance: `quantrule-research` 106 pass; `quantrule-governance`
  558 pass (including research_protocol 6 and execution_plans 5);
  `evaluation_boundary` 2 pass.
- Gateway/API: `quantrule-gateway` lib 86 pass; `authz_matrix` 4 pass;
  `accounts` 29 pass including exhaustive cross-user matrix; API compatibility
  5 pass; service-API compatibility 5 pass; runtime config tests 37 pass.
- `tools/test_release_contract.sh`: `release contract test ok` (valid/expired/
  missing-owner/malformed allowlist cases); `tools/tooling-checks.sh`: ok.
- `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
- `tools/course/build_pdfs.sh`: exit 0, 13 PDFs rebuilt; `pdfinfo` page counts
  match the approved exception (security self-check 6 pages); `pdftotext`
  confirms 5,540 Rust/70 ignored/404 Bun/250 e2e counts.
- Inventory exact equality: `cargo test --workspace -- --list` 5,540 names and
  ignored 70 names exactly match `test-inventory.md` (diff 0); Bun 404 and e2e
  250 unchanged.
- `tools/gate.sh`: `gate passed: full`; 5,470 passed, 0 failed, 70 ignored;
  Bun 404 passed, 0 failed; governance and tooling checks ok.
- Final diff: no model/strategy/execution/portfolio/API/schema production
  changes; gateway admission and runtime env declaration are the only
  production changes and are approved E8 scope.

Limits: single-agent sequential role passes are disclosed, not independent
review; composed/multi-host/HA tiers and production traffic are not claimed;
D5/D6 remain approved deferrals.

## Review evidence

- Reviewer / decision: sequential same-agent review pass — approve within accepted limits; human review remains the review gate.
- Independent oracle / contract checked: production constants, independent arithmetic references, repository checkers/tests.
- Bias and limitation check: earlier Pass claims were rechecked against the current tree; sequential review is disclosed as not independent.
- Follow-up / residual owner: D5/D6 residual risk owner remains the human release owner.

## Rejected or corrected

The verification pass rejected several earlier claims: three-attempt auth model
mismatch, off-by-one run/stage retry semantics, stuck stage queued state,
unwired pre-registration checker, still-Open SEC-08 audit record, invalid
Student-t coverage for df > 30, wrong performance-model balance equation,
7-page security self-check against a 6-page exception, missing schema fixtures,
future-dated prospective checker cutover, missing course mapping, and
unimplemented account-erasure wording. The implementation corrected each
within the approved scope rather than weakening tests.

## Limits

Single-agent sequential role passes are disclosed, not independent review;
composed/multi-host/HA tiers and production traffic are not claimed; D5/D6
remain approved deferrals.

## Learning

Verification must check production constants and record status, not only the
existence of tests and documentation.

## Post-merge closure addendum (2027-01-02)

PR #1877 merged as `e3a82e41`. The task worktree passed
`qr-governance worktree check` after removing generated build artifacts
(`apps/web/dist`, `apps/web/node_modules`, `crates/quantrule-app/target`),
then was removed and its local and remote branch deleted. This addendum records
the closure; the implementation and verification evidence above is unchanged.

## Post-verification correction addendum (2027-01-02)

A later independent verification pass found G1–G14 (stale auth-attempt docs,
order-dependent bootstrap interval, missing 4-worker scale coverage, stale
failure-matrix test reference, unbacked operational-boundary test claim,
path-only route method classification, missing governance/template fields,
unmeasured calibration, hardening evidence gaps, weak schema compatibility
assertions, pre-registration checker fail-open/seed bugs, architecture
build-dependency parser blind spot, and record/course drift). This plan is
marked `Superseded`; the active record is
[`course-teachings-verification-closure.md`](../../execution-plans/2027-01-02/course-teachings-verification-closure.md)
and this log is retained as history.
