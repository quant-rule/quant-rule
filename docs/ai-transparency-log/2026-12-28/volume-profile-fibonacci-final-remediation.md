# AI Transparency Log — Volume Profile and Fibonacci Final Remediation

- Date: 2026-12-28 (UTC)
- Tool: OpenCode agent
- Plan: [`volume-profile-fibonacci-final-remediation.md`](../../execution-plans/2026-12-28/volume-profile-fibonacci-final-remediation.md)
- Workflow: Audit Workflow + Model Change + Execution Plan
- Claim type: Behaviour Claim

## Intent and boundary

Close the two code-level edge defects and stale record defects identified in the
read-only verification of the volume-profile/Fibonacci overhaul: previous-bar
band occupancy must use the previous bar's ATR tolerance; Fibonacci
reaction/break episodes must expire by bar horizon even when ATR is unavailable;
and plan/changelog records must match the merged, cleaned-up state. Freeze
`model:price-core@2027-01-01` / registry `2026-12-31.1`. No strategy, edge claim,
baseline acceptance, new indicator, event, parameter, dependency, or command is
added.

## Verification and evidence

- Created worktree `../quant-rule--volume-profile-fibonacci-final-remediation`
  and branch `fix/volume-profile-fibonacci-final-remediation` from clean `main`
  at `e3567e48`; all edits remain uncommitted for the Git approval gate.
- Fixed profile band re-arm in `events/extended/profile.rs` by evaluating the
  previous bar with the previous bar's ATR-derived tolerance
  (`previous_test_tolerance`, `Option<f64>`); missing/non-positive previous ATR
  is not inside. Fixed Fibonacci band re-arm in `events/extended/fibonacci.rs`
  the same way, and changed the missing/non-positive ATR branch to expire open
  reaction/break episodes on the bar clock instead of pausing them.
- Added three focused unit tests in `profile_fib_extended.rs`:
  `profile_band_rearm_uses_the_previous_bar_atr`,
  `fibonacci_band_rearm_uses_the_previous_bar_atr`, and
  `fibonacci_episode_window_expires_while_atr_is_missing`. Observed
  `cargo test -q -p quantrule-model --lib profile_fib_extended`: 40 passed.
- Regenerated `crates/quantrule-model/tests/fixtures/extended_events_golden.csv`
  deliberately. Compared sorted event rows against HEAD: only two events added,
  event 149 (`level.fib_test`) at bar 67 and event 189 (`level.fib_break`) at
  bar 68; no removals or changed rows. Readings fixtures unchanged.
- Updated registry to `2026-12-31.1`, changed event formulas/revisions for 30, 31,
  32, 149, 181, 182, 183, 187, 188, 189, 191, updated contract triggers/source
  versions and claim-relationship version, regenerated `indicators.md`,
  `verification.json`, and both verification matrices, and regenerated labels.
  `docs/registry/validation.json` remains unchanged at 464 pending/not-accepted
  claims.
- Froze `model:price-core@2027-01-01` / registry `2026-12-31.1` with new dated
  contracts under `docs/model/2027-01-01/`; updated current identity pins in
  code, examples, simulation/model-service tests, and living docs. Model
  service oracle moved to
  `sha256:8f73878b3d89943b2a29b06de74a512cb4e338e7d43d4fb8c39adfdb06b369a0`;
  model golden lock digest moved to
  `sha256:057cc20cb40a23b4857da9702983f94d9aba800f5fcce963bf50335d6b7460ff`.
- Closed stale records: remediation plan marked `Verified`, PR #1851 marked
  merged, R-34/R-35 marked `Pass` with cleanup evidence; original plan marked
  `Verified` with V15 cleanup note updated; Unreleased changelog stale current-pin
  sentence corrected and new final-remediation entry added.
- Observed pre-gate checks: `cargo run -q -p quantrule-governance -- check --all`
  printed `governance check ok`; governance library tests 512 passed; focused
  model contract/remediation/golden/event suites passed (4 event validation, 9
  domain properties, 9 edge cases, 4 extended readings golden, 70 per-row
  extended indicators, 95 per-row extended session events, 4 profile/Fibonacci
  extended, 1 profile session golden, 9 volume-profile/Fibonacci contract, 10
  remediation); model-service model/bundle 13 passed; simulation entry identity
  6 passed; app v5 e2e 3 passed; backtest worker path 13 passed; `cargo fmt --all
  -- --check` clean.
- Full gate: `tools/gate.sh` printed `gate passed: full` after fmt, clippy,
  workspace tests, rustdoc, governance checks, and web checks/build (382 web
  tests passed, 0 failed). Follow-up plan/AI-log updates were checked with
  `governance check --all` afterward.
- With explicit human authorization (`APROVE PROCEED`), committed the
  remediation as `5bc08e76`, pushed `fix/volume-profile-fibonacci-final-remediation`,
  and opened PR #1852. The human then instructed `APROVE PROCEED` again to
  accept and merge PR #1852; the plan verification table is complete and marked
  `Verified`.

## Learning

- A previous-bar band predicate needs the previous bar's ATR, not the current
  bar's tolerance; otherwise the re-arm state depends on future ATR changes.
- A missing-ATR `continue` before episode processing silently changes a
  reaction window from a bar horizon to an ATR-observation horizon.
- Adding evidence rows to an already near-limit governance file crossed the
  1,000-line cap; moving the new profile/Fibonacci event evidence mapping into a
  small helper in `evidence.rs` kept the existing file below the cap and kept the
  change cohesive.
