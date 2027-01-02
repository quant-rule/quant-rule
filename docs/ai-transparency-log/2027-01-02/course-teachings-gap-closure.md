# AI Transparency Log — Course Teachings Gap Closure

- Date: 2027-01-02 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Work item: close every gap between the approved course-teachings integration plan and main
- Plan: [`docs/execution-plans/2027-01-02/course-teachings-gap-closure.md`](../../execution-plans/2027-01-02/course-teachings-gap-closure.md)
- Claim type: Behaviour Claim

## Task contract

- Outcome: complete the missing models, tests, checkers, documentation, and course evidence, and correct overclaimed verification rows.
- Context: baseline `afe5f8cd` (PR #1875), governance check green, targeted added tests pass, inventory 5,480/70 ignored.
- Boundary: no signal-path/model/strategy/execution/portfolio/command/API contract change; no new dependency or schema migration; no release tag; historical records preserved.
- Permissions: local reads/builds/tests in the task worktree only; no secrets; branch/commits/PR under human instruction `aprove proceed`; merge left to the human.
- Evidence and oracle: repository contracts, AGENTS rules, tests, governance check, full gate, course PDF/inventory reconciliation.
- Approach: spec-driven/agentic incremental remediation with test-first fixtures.

## Intent and boundary

The human read the gap checklist and approved the closure plan with
`aprove proceed`. The prior integration was real but partial; this work closes
the remaining acceptance criteria and corrects inaccurate documentation and
claims (wrong UID 65532, false public-route classification, overstated
pre-registration/route/architecture evidence, stale course snapshot wording).
No model or strategy behavior, command contract, dependency, or schema changed.

## Work performed

- Formal assurance: detailed explicit state/transition/property model docs;
  extended run model with outbox/retry/DLQ/cancel/liveness; new exhaustive
  backtest stage lifecycle model; expanded auth credential/session/token/rate
  model; optional Tamarin artifact specification.
- Performance/equivalence: multi-stage CTMC/queue equations, retry amplification,
  scaled-worker checks, calibration report, browser report-cache scope tests,
  named scale/promotion/cache evidence.
- Evaluation: split evaluation module; added CDF/survival, mixture/zero-inflation,
  heavy-tail, IQR/MAD/trim/outlier, deterministic seeded bootstrap and fixed
  CLT/t intervals, Poisson dispersion, intervals, compound counts, Markov
  holding/jump/stationary diagnostics; golden JSON fixture; governance
  `research-protocol` checker; evaluation boundary test; R/Rmd/Rscript guard.
- Security: corrected threat model and OWASP/ASVS map; exhaustive per-route
  class check matching middleware `OPEN_PATHS`; expanded cross-user test across
  every profile route pattern and method; key-management contract; audit-event
  map with deferred hash-chain gap; store revocation/hash test; security
  hardening record corrected to UID 10001; partial-header runtime test; SBOM
  diff command/test; deterministic secret-scan checker.
- Architecture/methodology: SMART characteristics with owners/limits; new
  architecture fitness checker and advisory coupling report; ADR template and
  prospective field checker; schema-evolution doc with API/service compatibility
  fixtures; data-governance/PII/retention map; failure matrix named-test map;
  offline command test; development-method flow/test guidance; testable-claim
  and AI-log templates; prospective plan/AI-log checker; PR/requirements/plan/
  release templates updated; new docs indexed and linked.
- Delivery: release-readiness links/template fields; refreshed course sources,
  README/version narrative, security self-check SEC-08 status; regenerated test
  inventory (5,527 Rust/70 ignored, 404 Bun, 250 e2e, 6,181 total) and rebuilt
  13 PDFs; CHANGELOG `[Unreleased]` Fixed entry; old integration plan marked
  `Superseded` with correction note.

## Verification and evidence

Observed in the task worktree:
- `cargo fmt --all -- --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean.
- Targeted tests: research 104 passed; governance suites passed (including new
  protocol/architecture/secret/ADR/plan/security-hardening tests); evidence
  formal 6/performance 8; backtest stage model 6; gateway auth 6/authz 3/accounts 29;
  API compatibility 4; service-api compatibility 3; runtime partial-header 1;
  web `bun run check` 0 errors, `bun test` 404 passed.
- `tools/gate.sh`: `gate passed: full` with 5,457 passed, 0 failed, 70 ignored,
  404 Bun tests pass; governance and tooling checks ok.
- `tools/course/build_pdfs.sh`: exit 0, 13 PDFs; `pdftotext` confirms refreshed
  counts in General Notes and Checkpoint C.
- `cargo test --workspace -- --list` / `--list --ignored`: 5,527 and 70; inventory
  exact match; Bun 404 and e2e 250 unchanged/matched.
- `tools/test_release_contract.sh` and `tools/tooling-checks.sh`: ok.
- `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
- No model/strategy/execution/portfolio/API production source changed; no
  dependency or schema migration added; no release tag created.

Limits: single-agent sequential role passes are disclosed, not independent
review; composed/multi-host/HA tiers were not run; Hyper 30 s header-read default
is documented and partial-header non-blocking behavior tested, not a new
connection timeout implementation; D5 audit chain and D6 passkeys/TOTP remain
deferred with recorded residual risk; course PDFs use the pre-existing Docker
Pandoc build tool.

## Rejected or corrected

- Rejected adding a direct Hyper/hyper-util dependency for header-timeout
  configuration because the existing stack already bounds header reading and
  the plan forbids new dependencies without approval; documented and tested the
  behavior instead.
- Rejected claiming additive unknown-field compatibility for the improvement
  manifest after the compatibility fixture proved its strict reader rejects
  unknown fields; corrected the schema policy and fixture to require a new
  schema version.
- Corrected the initial evaluation golden calculations and holding-time
  expectations against computed sample behavior; corrected the mistaken
  post-edit resource-protocol checker branch and clippy range-loop warnings.

## Learning

- Exhaustive route classification must be checked against the actual middleware
  open-path set; prefix allowlists hide new routes.
- Documentation-only statements for invariants/contracts fail the acceptance
  test unless paired with a fixture or executable check; the gap audit caught
  several such claims from the first pass.
- Regenerating inventory/PDFs after all tests and checking exact list equality
  prevents stale course evidence.

## Post-merge closure addendum (2027-01-02)

This work merged as `c66d5ea3` (PR #1876). The task worktree and branch were
removed; the follow-up verification found remaining correctness/evidence gaps
(G01–G14) and opened `course-teachings-final-closure.md`, which corrects them
and updates the current full-gate evidence. This addendum records the merge and
does not alter the original worktree observations above.
