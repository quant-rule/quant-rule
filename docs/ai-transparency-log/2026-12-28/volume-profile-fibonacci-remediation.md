# AI Transparency Log — Volume Profile and Fibonacci Remediation

- Date: 2026-12-28 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Plan: [`volume-profile-fibonacci-remediation.md`](../../execution-plans/2026-12-28/volume-profile-fibonacci-remediation.md)
- Audit: [`volume-profile-fibonacci-remediation-audit.md`](../../audits/2026-12-28/volume-profile-fibonacci-remediation-audit.md)
- Workflows: Audit Workflow + Model Change + Execution Plan
- Claim type: Behaviour Claim

## Intent and boundary

Close verification findings F-01..F-06 for the merged volume-profile and Fibonacci
overhaul: leg-identity-scoped Fibonacci event state, session-boundary and
acceptance semantics for session profile events, appended typed claims for the
two revised indicators, stronger edge and evidence tests, a new frozen edition
`model:price-core@2026-12-31` / registry `2026-12-30.1`, generated artifacts,
and documentation corrections. No strategy, edge claim, baseline acceptance, new
dependency, or external data source is added.

## Verification and evidence

- Captured clean baseline on `main` at `3f26f96d`; created the task worktree
  `../quant-rule--volume-profile-fibonacci-remediation` and branch
  `fix/volume-profile-fibonacci-remediation`; left the project checkout on main.
- Confirmed `model:price-core@2026-12-31` and registry `2026-12-30.1` were unused.
- Implemented Fibonacci event state keyed to `fib_leg_ids`: open test episodes
  store the leg ID, leg changes clear open episodes and band occupancy, and
  prior-bar execution state cannot cross a leg change or invalidation.
- Added internal `profile_session_ids` to `ExtendedReadings`/`ProfileSeries`
  from the existing London session ranges without publishing a new column.
  Session POC tests and session VA break require the previous bar in the same
  session; session VA acceptance requires consecutive closes beyond the same
  session VAH/VAL in one session and no prior inside close (Option A).
- Added 10 integration regression tests in
  `crates/quantrule-model/tests/volume_profile_fibonacci_remediation.rs` and 10
  focused unit tests in `crates/quantrule-model/src/events/extended/tests/profile_fib_extended.rs`
  covering ties, exact naked-POC boundary, gaps, multiple POCs, partial and
  insufficient sessions, retention eviction, band re-arm, session resets,
  Option A acceptance, leg supersession with equal levels, second-leg
  invalidations, break suppression, reaction window expiry, and causality.
- Updated evidence maps in `crates/quantrule-governance/src/verification/` so
  new events and the two indicators cite the new behavior, causality,
  determinism, golden, and edge tests; regenerated verification manifest and
  matrices with `qr-governance verification build --root .`.
- Regenerated `extended_events_golden.csv` deliberately with
  `cargo test -p quantrule-model --test event_validation -- --ignored regenerate_event_fixtures`.
  Diff review: 2227 -> 2261 rows, 34 added events, zero removed or modified;
  all 34 are `signal.profile_session_va_acceptance` (code 185) bars enabled by
  Option A removing the prior inside-close requirement. No reading golden changed.
- Appended indicator claims `CLM-0463` (`volume_profile`, context state lift on
  `composite_poc_distance_atr`) and `CLM-0464` (`fibonacci`, direction on
  `fib_direction`), both pending, plus matching contract records and claim
  relationships; existing 462 claims and claim-contract records were left
  unchanged. Recomputed canonical `definition_sha256` hashes.
- Frozen `model:price-core@2026-12-31` / registry `2026-12-30.1`: updated
  `REGISTRY_VERSION`, registry/contracts/relationships versions, current-edition
  pins in config examples, architecture/manual/role/workflow docs, simulation
  criteria and fixtures, model-service bundle/model expectations and oracle,
  and docs model index. Added new dated contracts under `docs/model/2026-12-31/`
  (corrected `fib_confluence_atr` typo, documented age/naked-POC/session/leg
  rules); preserved `2026-12-30` history. Golden lock now records
  `sha256:1b3f3838f688c636f82a127d16f21a0cfb26bed2138a3c96be10bf3c164f7b3b`;
  model-service oracle now `sha256:523381b6534ed37baa4e187b40c35070c6e089edc23f4dde0859fdf58fabeafe`.
- Observed checks during implementation:
  - `cargo test -q -p quantrule-model` passed (719 library plus integration suites).
  - `cargo test -q -p quantrule-model --test volume_profile_fibonacci_remediation` 10 passed.
  - `qr-governance check --all` reported `governance check ok`.
  - `cargo test -q -p quantrule-model-service --test model --test bundle`: 13 passed.
  - `cargo test -q -p quantrule-simulation-service --test simulation_identity`: 6 passed.
  - `cargo test -q -p quantrule-app --lib artifact::`: 57 passed; config load test passed.
  - Backtest coupled baseline test and app `run_v5_e2e` passed (digests unchanged).
- Updated three hard-coded claim-count assertions from 462 to 464 after the first
  full gate run exposed them: `crates/quantrule-evidence-service/src/model_catalog.rs`,
  `crates/quantrule-evidence-service/tests/models.rs`, and
  `crates/quantrule-governance/src/claims/tests.rs`.
- Full gate: `tools/gate.sh` failed on those three stale claim-count assertions in
  its first run, then passed after the updates with
  `gate passed: full with CARGO_TARGET_DIR=.../target/gate` (fmt, clippy -D
  warnings, full workspace tests, rustdoc, governance checkers, web install/check/
  test/build). Re-ran the full gate after the final registry wording and plan
  documentation updates: `gate passed: full`.
- Independent validation: a separate read-only subagent session acted as Quant
  Validator/Code Reviewer and wrote
  `docs/reports/2026-12-28/volume-profile-fibonacci-revalidation.md`; it found no
  blocking behavioral defect and raised one non-blocking drift D-01 on
  `level.fib_confluence_test` (code 191). The implementation session fixed D-01
  (leg-scoped formula, revision 2, contract source version `2026-12-30.1`) and
  the validator's follow-ups verified D-01 and O-01 cleared and R-01/P-01
  resolved with no blocking defect remaining. The session VA acceptance wording
  was clarified to "same side (above VAH or below VAL) of each bar's developing
  session value area", and original plan V-29/V-39 rows were updated. The
  validator is a separate session but the same model family, not a human or
  separate-model independent review.

## Learning

- Option A (no prior inside close for session VA acceptance) changes the model
  output surface materially: 34 additional code-185 events appear in the
  260-bar event fixture. It therefore required a new edition and deliberate
  fixture regeneration rather than an in-place patch to the frozen edition.
- The existing duplicate-suppression guard compares source, bar, direction,
  primary, and reference; tests must use distinct levels/references to avoid
  accidental cross-event suppression, as found while building the re-arm test.
- Evidence maps that attach the same row-contract test to formula, causality,
  determinism, and golden classes overstate coverage; the remediation maps the
  new event rows to explicit behavior tests plus the shared causal/deterministic
  batch tests.
- The session identity needed by events is derived from the existing session
  calendar in the readings layer; duplicating the calendar in the event layer
  would risk convention drift.
- Hard-coded total claim counts in service/governance tests drift when claims
  are appended; update them deliberately with a registry version change.
- Event formulas/revisions change whenever event logic changes, even when the
  trigger shape is unchanged; the validator caught event 191 source-version drift
  after the leg-identity fix.
