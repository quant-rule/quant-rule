# AI Transparency Log — ELPM Production Integration

- Date: 2026-12-20 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash)
- Work item: ELPM production integration
- Plan: `docs/execution-plans/2026-12-20/elpm-production-integration.md`

## Intent and boundary

The human approved the ELPM production integration plan and all decisions
D1–D7 and instructed the agent to complete it. The agent committed and merged
the verified development baseline (WP0) and implemented the registry, additive
typed sparse output, sixteenth candidate line, v5 model configuration, scoped
engine computation, production artifact and provenance, model-service bundle,
shared reporting API, shell command, and browser panel.

The agent did not accept any ELPM claim or baseline, did not make ELPM
strategy-eligible, did not open `ELPM-CPR-001` Record B or confirmatory access,
did not change the approved ELPM mathematics, and did not change the existing
fifteen model outputs or strategy selection.

## Verification and evidence

- WP0: `feat/elpm-development` committed as `fd1022bf` and merged into `main`
  as `a1785a57`.
- `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
- `cargo test -q -p quantrule-model`: passed; new `elpm_activity_golden` and
  `elpm_scope` integration tests passed (golden, causality, determinism,
  conservation, coverage, edge cases, scope isolation, legacy path equality).
- `cargo test -q -p quantrule-app`: passed; new `elpm_production` tests passed
  (v4/v5 config compatibility, selection errors, 80 mass columns, separate
  canonical distribution, provenance grid hash and scales, cache sensitivity,
  no partial bundle, flat report variant, strategy v12 rejection, selective
  invalidation).
- `cargo test -q -p quantrule-model-service`: passed; new `elpm` tests passed
  (flat report variant, bundle manifest and distribution, canonical digest
  coverage, cache key changes, shared report route available/unavailable
  semantics, v4 override refusal without publication).
- `cargo test -q -p quantrule-shell`: passed, including deterministic `model
  elpm` text and JSON output tests.
- `cargo test -q -p quantrule-evidence-service` and
  `cargo test -q -p quantrule-simulation-service`: passed; model catalog shows
  16 lines and 448 claims with ELPM diagnostic-only.
- `cd apps/web && bun run check && bun test`: `svelte-check` 0 errors and 336
  tests passed across 54 files.
- `tools/gate.sh`: `gate passed: full` with local `target/gate`; cargo fmt,
  clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance
  checkers, bun check, bun tests, and vite build all passed.
- Quant Validator record:
  `docs/reports/2026-12-20/elpm-production-validation.md` is a disclosed
  sequential same-agent pass, not independent review. It records the
  reproduction commands, invariants, and residual risks.

## Corrections and learning

- The first live claim definition draft carried `predictive_status` inside the
  immutable definition; `quantrule.validation/v3` records it in history, so the
  claim definition was corrected and the validation-manifest hash was
  recomputed.
- `registry.rs` exceeded the 1,000-line file-size cap after adding typed output
  validation; the validation was split into
  `checks/registry/output_contract.rs`.
- One distribution-order test initially sorted leverage tokens
  lexicographically; the test was corrected to compare scenario ordinal order
  (`5x`, `10x`, `20x`, `50x`, `100x`), matching the registered canonical order.
- The ELPM bundle parameters hash was made sensitive to the complete ELPM
  configuration metadata (not only the grid) so mass-scale and lookback changes
  move the bundle cache key.
- Existing model report serialization stays conditional so non-ELPM reports do
  not gain an `elpm: null` field and preserve their bytes.

## Re-verification corrections

A second read-only verification pass on 2026-12-20 found five gaps that the
first pass had marked Pass: the flat and shared report schemas shared one token
with incompatible shapes; two living model inventories and several count/command
references were stale; browser parity had no rendered component test or ELPM
parity fixture; an extreme grid range could allocate an unbounded table before
validation; and distribution masses were raw JSON numbers instead of exact
decimal strings. The human approved proceeding, and the fixes were applied on
`fix/elpm-production-integration-gaps` with regression tests, updated docs,
changelog, plan evidence, and this log. The pass remains sequential and is not
independent review.

Verification after the fixes:

- `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
- `cargo test -q -p quantrule-model -p quantrule-app -p quantrule-model-service -p quantrule-shell`: passed, including the bounded-grid and
  `u128::MAX` distribution-string regression tests and the shared shell/browser
  ELPM parity fixture.
- `cd apps/web && bun run check && bun test`: `svelte-check` 0 errors; 336 tests
  passed across 54 files.
- `cd apps/web && bunx playwright test --project=chromium e2e/programme.e2e.ts`:
  4 passed, including rendered partial-coverage and unavailable ELPM states.
- `tools/gate.sh`: `gate passed: full` with local `target/gate` after the fixes.
