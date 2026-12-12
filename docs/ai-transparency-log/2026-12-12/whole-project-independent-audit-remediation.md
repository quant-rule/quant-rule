# AI Transparency Log — Whole-Project Independent Audit Remediation

- Date: 2026-12-12 (UTC)
- Work item: independent whole-project audit and remediation plan
- Tool: OpenCode with DeepSeek V4.1 Flash (model ID `deepseek-v4.1-flash`)

## Intent and boundary

Run a fresh, read-only whole-project audit against the clean `main` baseline
`02cdfed05992783187005d346e1d3ce6f86d57d1`, without reading prior audit
records, and produce a published audit record plus a proposed remediation plan.
No code, test, issue, pull request, commit, or deployment was changed.

Specialist read-only passes covered the model engine, data engine/service,
services/security, and client/contract parity. The orchestrator re-read the
cited paths for the Critical and Major findings, verified the analytics and
shell/profile claims with standalone reproductions outside the repository, and
ran the full workspace gate. The Planner verification is a sequential
same-session pass; it is not independent review.

## Verification and evidence

- `tools/gate.sh` — passed at the baseline (`gate passed: full`).
- `cargo fmt`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`,
  `cargo doc --workspace --no-deps`, `qr-governance check --all` — passed inside
  the gate.
- `bun run check`, `bun test`, `bun run build` — passed; 330 tests, 0 Svelte
  errors.
- Standalone analytics reproduction outside the tree — confirmed the
  `return_fraction`/initial-cash basis mismatch and the mixed-unit outlier delta.
- Specialist data run — `cargo test -p quantrule-data --lib` 140 passed; data
  service non-ignored tests passed.
- Specialist gateway run — `cargo test -p quantrule-gateway --test accounts` 23
  passed.

The audit document is the evidence record:
`docs/audits/2026-12-12/whole-project-independent-audit.md`. The proposed plan is
`docs/execution-plans/2026-12-12/whole-project-independent-audit-remediation.md`.

## Learning and rejected suggestions

- Prior audit documents were deliberately not read; the audit is independent.
- The analytics defects were reproduced rather than accepted from a code read
  alone.
- The audit is published with `Triaged` findings; the remediation plan is
  `Proposed`. Architectural choices D1–D3 remain human decisions.
- The audit did not implement fixes, add dependencies, or create issues; those
  actions need the plan approval and the separate Git gates.
- The grouped Minor findings are code-read; the Planner should split them into
  individual fix issues before execution.

## Implementation and verification pass (2026-12-12)

### Intent and boundary

Execute the approved remediation plan for all 26 published findings in the
dedicated worktree `fix/whole-project-audit-remediation`. The human approved
D1–D5 and the plan before implementation. The implementation stayed inside the
plan's file boundaries, did not add a dependency, did not weaken a test, and did
not commit, push, open a pull request, merge, tag, deploy, or clean up Git state.

The model, identity, analytics, config, and auth work was performed by the main
session. The data (AUD-125/126), services (AUD-119–124), and client/docs
(AUD-113–116, 104–106) work was delegated to three child sessions. These were
sequential/parallel agent passes, not independent human or model review; the
orchestrator re-ran the gate and the affected suites and corrected integration
breaks.

### Changes

- Critical: the evidence stage gate uses `pg_try_advisory_lock` with connection
  release and backoff; analytics statistics use `return_fraction`, a
  two-sample bootstrap floor, compounded Monte Carlo, and absolute-return
  outlier selection.
- Identity: a current run requires `model_id`; a strategy pack carries a
  validated strategy identity and cannot freeze without it.
- Model: cross-code occurrence guard and retired duplicate level events; ATR-free
  publication; spec-only cross-asset/session diagnostics; MACD, panel,
  co-movement, absorption, reading-reason, direction-change, drawdown, and
  configured-threshold fixes; v2 expression validation; kernel constants and
  ADX bound registered; generated fixtures and verification evidence updated.
- Services: orphan-free duplicate research create, one baseline head per
  profile/tier with an advisory lock and repair migration, dead-letter re-arm,
  durable bounded reconciliation marks, bounded simulation criteria, async
  sign-in delivery, verify rate limit, email-log retention, non-overwriting file
  mailer, and closed-by-default registration.
- Data: line/field/row/skip caps, shared coverage denominator, H4 session
  rejection, extra-file and erase-action correctness, object healing, staging
  names, v5 fallback cross-check, partition instruments, retention retry, and
  memory timestamps.
- Clients/docs/config: profile environment precedence, Windows home fallback,
  contracted chart routes and checker, completion/headline/hint/bounds/profile
  and chart-folder fixes, doc-length and current-release checkers, and the
  current release/HTTP documentation.
- Removed: four duplicate level-break event codes are retired; their classified
  signal/structure event is the single publication.

### Verification and evidence

- `tools/gate.sh` — `gate passed: full with CARGO_TARGET_DIR=.../target/gate`.
  This covers `cargo fmt --check`, workspace clippy with `-D warnings`, the full
  workspace test suite, rustdoc with warnings denied, `qr-governance check
  --all`, and the Bun install/check/test/build.
- Targeted suites: model 551+ tests; app 401 lib tests; data 140; data service
  110 plus 8 pack/config integration suites; evidence service full non-ignored
  suite; simulation 85; simulation service 35; gateway accounts 25; shell 121
  HTTP cases; governance 249 tests; web 330 tests.
- `qr-governance check --all` — `governance check ok` after the registry,
  verification, validation, migration-ledger, labels, and documentation updates.
- Golden updates were deliberate and reviewed: the v5 run digest, the coupled
  baseline digest, the model bundle object key/hash/bytes, the extended/session
  event fixtures, the extended readings fixture, the panel readings fixture, and
  the family event fixture.
- Limitations: the Composed/Postgres tier was not run (no
  `QR_TEST_DATABASE_URL`), so the pool, baseline-head, DLQ, and object-store
  concurrency tests remain unverified locally. The HA/multi-host and Windows
  host tiers were not run.

### Learning and rejected suggestions

- The named duplicate pairs were resolved by retiring the generic level event in
  favour of the classified signal/structure event, with a permanent cross-code
  occurrence guard keyed by source, bars, direction, and reference.
- The session/panel families were made spec-only diagnostics rather than adding
  session/panel inputs to the coupled model.
- The model reading reason was added per scalar field; disabled families carry no
  reason because no measurement was requested.
- The verification manifest now marks generated extended/session fixtures as
  regression locks (`R`) rather than independent row-level golden evidence.
- An intermediate `qr-governance check --all` exposed file-size, migration-ledger,
  browser-route, and retired-event checks; the implementation was split or
  corrected rather than suppressing a checker.

### Post-integration correction

- The simulation service's accepted registry identity was still `2026-12-12.1`
  after the registry moved to `.2`; a real simulation run would have rejected a
  current model bundle. The constant, its fixtures, and the current simulation
  docs were updated, and the simulation/shell suites re-run.
- The final `tools/gate.sh` was re-run after the registry, simulation, changelog,
  audit, plan, and AI-log updates; it passed again.
- A Compose stack was already running, but `qr-governance worktree check` reported
  no container referencing this worktree. That stack belongs to another
  workspace, so the Composed tier was not started here; starting it would
  recreate the shared stack from this worktree and disrupt the other session.
