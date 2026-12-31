# Model Audit Remediation — AUD-2026-12-30-58 and -60

- Date: 2026-12-31 (UTC)
- Tool: OpenCode (deepseek-v4.1-flash)
- Workflow: Model Change (`docs/workflows/model-change.md`)
- Status: Implemented and locally verified; human review/acceptance pending
- Plan: [`docs/execution-plans/2026-12-31/model-audit-58-60.md`](../../execution-plans/2026-12-31/model-audit-58-60.md)
- Validation record: [`docs/reports/2026-12-31/model-audit-58-60-validation.md`](../../reports/2026-12-31/model-audit-58-60-validation.md)

## Intent and boundary

Resolve the two remaining model-behavior findings `AUD-2026-12-30-58` and
`AUD-2026-12-30-60` after the human's `APROVE PROCEED` instruction on
2026-12-31. No strategy, execution, portfolio, baseline, live-trading, commit,
push, PR, merge, release, or board change is made.

Approved behavior boundary:

- `level.profile_va_reentry` requires the current close inside `[VAL, VAH]`; a
  jump across the whole value area emits no re-entry.
- `signal.ichimoku_cloud_break` and `signal.bollinger_breakout` publish the
  crossed boundary/band as primary and close as reference.
- Freeze as `model:price-core@2027-01-05` / registry `2027-01-04.1` under a
  dated future-dated exception; prior editions remain unchanged.

## Implementation

- `crates/quantrule-model/src/events/extended/profile.rs`: `level.profile_va_reentry`
  now requires `close` in `[VAL, VAH]` as well as the previous close outside;
  a jump from above VAH to below VAL (or the mirror) emits no re-entry.
- `crates/quantrule-model/src/events/extended/trend_volatility.rs`:
  `signal.ichimoku_cloud_break` and `signal.bollinger_breakout` publish the
  crossed boundary/band as `primary_value` and close as `reference_value`.
- `crates/quantrule-model/src/events/extended/tests/audit.rs`: added
  `profile_va_reentry_requires_close_inside_the_value_area`,
  `ichimoku_cloud_break_publishes_boundary_as_primary_and_close_as_reference`,
  and `bollinger_breakout_publishes_band_as_primary_and_close_as_reference`;
  updated the existing trend-volatility assertions.
- `crates/quantrule-model/tests/fixtures/extended_events_golden.csv`:
  regenerated via the ignored `regenerate_event_fixtures`; 26 rows changed only
  in primary/reference fields (20 code-159 and 6 code-160), no event additions
  or removals and no event-34 change.
- `docs/registry/indicators.json`, `contracts.json`,
  `claim-relationships.json`, `verification.json`, `indicators.md`, and
  `model-golden-lock.json`: advanced to registry `2027-01-04.1`; event formulas
  and triggers aligned; `volume_profile` (6->7), `ichimoku` (1->2),
  `bollinger_bands` (1->2), event 34 (2->3), event 159 (1->2), and event 160
  (1->2) revisions bumped.
- Created `docs/model/2027-01-05/` contracts; added the dated freeze approval
  and exception entries; advanced `REGISTRY_VERSION`, simulation criteria,
  model-service oracle, app/simulation fixtures, configs, and living docs while
  keeping historical editions, claims, and baselines unchanged.

## Verification and evidence

All Cargo commands ran in the worktree with
`CARGO_TARGET_DIR="$PWD/target/gate"`:

- `cargo test -q -p quantrule-model --lib 'events::extended::tests::audit'` —
  18 passed, 0 failed.
- `cargo test -q -p quantrule-model --no-fail-fast` — all library and
  integration tests passed, 0 failed; deliberate fixture regenerators ignored.
- `cargo test -q -p quantrule-model-service --test model --test bundle` — 5 + 8
  passed, 0 failed; oracle updated to
  `sha256:4849a65d4127d6f2d3df1e9445d573707e9c78926f75148fc2e3b0006455ae87` at
  67,624 bytes.
- `cargo test -q -p quantrule-app --lib config::tests` — 41 passed, 0 failed.
- `cargo test -q -p quantrule-simulation-service --test simulation_identity
  --test concurrency --test retention_sweep` — 6 + 0 + 6 passed, 0 failed; 11
  ignored Postgres-backed tests.
- `qr-governance registry --write`; `qr-governance verification build --root .` —
  wrote indicators and verification for 88 indicators and 187 events.
- `qr-governance check --all` — `governance check ok`.
- `cargo fmt --all -- --check` — clean.
- `tools/gate.sh` — `gate passed: full` with worktree-local `target/gate`;
  clippy/rustdoc passed, governance ok, Svelte 0 errors/0 warnings, 397 Bun
  tests passed, Vite build succeeded, tooling checks ok.

## Learning and corrections

- The audit contract wording already stated the intended primary/reference
  semantics for Bollinger and the interval-membership invariant for re-entry;
  the code was corrected rather than changing the contract. The trend-volatility
  contract's Bollinger event code was also corrected from 161 to the registered
  159 and its Ichimoku reference value is now explicit.
- Golden fixture regeneration confirmed the change was limited to event field
  swaps for codes 159/160; the existing fixture had no gap-through re-entry case,
  so the focused audit regression is the guard for finding 58.
- `extended_readings_golden.csv` and the model readings fixture digest did not
  change; no reading value changed.
- Sequential same-session Quant Researcher/Developer/Validator passes are not
  independent review; no separate agent sessions or independent model judgments
  were used. Human acceptance remains required.
