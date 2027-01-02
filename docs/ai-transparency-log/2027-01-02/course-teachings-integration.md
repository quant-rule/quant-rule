# AI Transparency Log — Course Teachings Integration

- Date: 2027-01-02 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Work item: integrate course teachings into QuantRule living contracts and tests
- Plan: [`docs/execution-plans/2027-01-02/course-teachings-integration.md`](../../execution-plans/2027-01-02/course-teachings-integration.md)
- Claim type: Behaviour Claim

## Intent and boundary

The human approved the integration plan after a complete reading of the
course summaries and study guides for CM0474, CM0546, CM0631, CM0639-1,
CM0639-2 and the CM0639 bridge. The work adds formal lifecycle/performance/
security models, evaluation-only statistical diagnostics, security threat-model
and route classification tests, architecture and methodology contracts, and
release/evidence documentation.

Boundary: docs, tests and evaluation-only Rust utilities. No signal-path model,
strategy, execution or portfolio behavior, schema, migration, dependency,
command surface or release tag changed. The implementation used one integration
branch/PR with phase-labelled commits rather than the approved plan's option of
one PR per phase; the deviation is disclosed in the plan and PR for acceptance.

## Proposed vs implemented

Implemented in the task worktree:

- `docs/architecture/formal-models.md` plus
  `crates/quantrule-evidence-service/tests/formal_lifecycle_model.rs` (4 tests)
  and `crates/quantrule-gateway/tests/auth_protocol_model.rs` (3 tests):
  exhaustive small-state abstractions for run/stage/lease/publication and
  passwordless auth/session/ownership invariants.
- `docs/architecture/performance-model.md` plus
  `crates/quantrule-evidence-service/tests/performance_model.rs` (4 tests):
  birth–death/M/M/1/K balance and Little's Law checks, two-state CTMC balance,
  strong-lumpability check and canonical-digest order/shard invariance.
- `crates/quantrule-research/src/evaluation.rs` (5 tests): evaluation-only
  distribution summary/quantiles/zero-inflation, Holm/Bonferroni correction,
  pre-registration protocol validation, empirical transition matrix and
  overdispersion; exported through `quantrule-research`.
- `docs/architecture/threat-model.md`,
  `docs/architecture/security-hardening.md`, and
  `crates/quantrule-gateway/tests/authz_matrix.rs` (2 route classification
  tests); link added from `docs/architecture/security.md`.
- `docs/architecture/style-decisions.md`, `data-authority.md`, `failure-matrix.md`,
  `offline-operations.md`, updated `characteristics.md`, and
  `crates/quantrule-governance/tests/architecture_fitness.rs` (2 tests).
- `docs/architecture/development-method.md`,
  `docs/workflows/templates/methodology-decision.md` (listed in the workflow
  index), and updated `.github/pull_request_template.md` claim/scope/evidence/
  limit and review decision fields.
- `docs/architecture/release-readiness.md`, `ai-assisted-development.md`,
  `evidence-spine.md`; `CHANGELOG.md` `[Unreleased]` entries; refreshed
  `docs/course/methodology/test-inventory.md` (5,480 Rust names, 70 ignored,
  400 Bun, 250 Playwright titles) and course counts/PDFs.

## Verification and evidence

Observed in the integration worktree at baseline `747adc3f`:

- `cargo test -p quantrule-research evaluation`: 5 passed.
- `cargo test -p quantrule-evidence-service --test formal_lifecycle_model --test performance_model`:
  8 passed (4 + 4).
- `cargo test -p quantrule-gateway --test auth_protocol_model --test authz_matrix`:
  5 passed (3 + 2).
- `cargo test -p quantrule-governance --test architecture_fitness`: 2 passed.
- `cargo test --workspace -- --list` / `--list --ignored`: 5,480 Rust names
  and 70 ignored; exact lists refreshed in the course inventory.
- `tools/course/build_pdfs.sh`: exit 0; 13 PDFs rebuilt.
- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`;
  `tools/gate.sh`: exit 0; `gate passed: full`; 253 test binaries, 5,410
  passed, 0 failed, 70 ignored; 400 Bun tests pass; governance and tooling
  checks ok.
- `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`
  after the final doc/plan update.

Limits: the audit hash-chain schema migration was deferred per D5 and recorded
as a residual gap; passkeys/TOTP were deferred per D6; Tamarin/PEPA external
tooling was not run (models are Rust exhaustive tests/docs per D3); no new
client command or screen was added.

## Learning

- Formal state-machine abstractions expose lifecycle invariants cheaply and
  deterministically; keep them test-only and state assumptions honestly.
- Evaluation diagnostics must remain outside model/strategy types; a separate
  research module plus boundary checks is safer than extending decision types.
- Route classification tests are a practical complete-mediation fitness
  function and immediately surface new unclassified routes.
- Refreshing the course test inventory/PDFs is necessary whenever tests are
  added so course evidence does not go stale.
- One integration branch reduced review/CI churn but deviated from the approved
  phase-PR plan; the deviation is explicitly recorded rather than hidden.
- Rejected: adding R/R Markdown, PEPA/Tamarin as gate dependencies, new
  schema migration, or passkey implementation in this pass because each
  violates the approved boundary or adds unapproved risk.
