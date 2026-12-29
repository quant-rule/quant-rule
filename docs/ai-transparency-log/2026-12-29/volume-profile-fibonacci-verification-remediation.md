# AI Transparency Log — Volume Profile and Fibonacci Verification Remediation

- Date: 2026-12-29 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Plan: [`volume-profile-fibonacci-verification-remediation.md`](../../execution-plans/2026-12-29/volume-profile-fibonacci-verification-remediation.md)
- Workflow: Audit Workflow + Model Change + Execution Plan
- Claim type: Behaviour Claim

## Intent and boundary

Remediate the read-only verification findings: make
`signal.profile_session_va_acceptance` emit once when its consecutive-close
streak reaches `acceptance_bars` instead of repeating on every later bar; align
`signal.fib_reaction` contract/registry wording with the approved one-per-test-
episode behavior without changing Fibonacci code; update stale living docs and
prior PR status; freeze a new model edition. No edge, strategy, baseline, new
event, parameter, dependency, or command claim is made.

## Work and evidence

- Created worktree `../quant-rule--volume-profile-fibonacci-verification-remediation`
  on branch `fix/volume-profile-fibonacci-verification-remediation` from clean
  `main` at `c506b96b`; committed plan and AI log in `09c51e61` before code.
- Implemented `session_close_beyond` and a transition check in
  `session_profile_acceptance` (`crates/quantrule-model/src/events/extended/profile.rs`)
  so session VA acceptance emits once when its streak reaches
  `acceptance_bars` and re-arms only after leaving that side or a new session.
- Added regression test `profile_session_va_acceptance_emits_once_per_streak_and_rearms`
  and mapped it into verification evidence.
- Regenerated the event golden fixture deliberately. Sorted diff removed only
  34 repeated code-185 rows (`signal.profile_session_va_acceptance`); no rows
  were added and no other event changed. `session_events_golden.csv` unchanged.
- Froze `model:price-core@2027-01-02` / registry `2027-01-01.1` after confirming
  both unused; added dated contracts under `docs/model/2027-01-02/`; updated
  registry formulas/revisions (`volume_profile` 5, event 185 revision 3, event
  188 revision 4), contracts/relationships, generated indicators/verification
  matrices, current-edition pins, lock digest, and model-service oracle.
- Corrected `signal.fib_reaction` wording to one reaction per retracement test
  episode in registry, contracts, dated contract, and generated matrix; no
  Fibonacci code changed.
- Updated stale living docs (`docs/registry/history.md`,
  `docs/workflows/model-change.md`, `docs/architecture/decision-layers.md`,
  `docs/config/2026-11-06/engine-artifacts.md`) and prior plan PR status.
- Observed verification so far:
  - `cargo test -q -p quantrule-model --lib profile_fib_extended`: 41 passed.
  - Focused integration suites (`event_validation`, contract, remediation,
    `profile_fibonacci_extended`, `profile_session_golden`,
    `extended_readings_golden`, `domain_properties`, `edge_cases`): all passed
    (ignored fixture-regeneration tests skipped).
  - `cargo test -q -p quantrule-model-service --test model --test bundle`:
    5 + 8 passed.
  - `cargo test -q -p quantrule-app --test run_v5_e2e`: 3 passed.
  - `cargo test -q -p quantrule-backtest-service --test worker path::a_queued_run_matches_the_coupled_baseline -- --exact`:
    1 passed.
  - `cargo test -q -p quantrule-simulation-service --test simulation_identity`:
    6 passed.
  - `cargo run -q -p quantrule-governance -- check --all`: `governance check ok`.
  - `cargo fmt --all -- --check`: clean.
  - `tools/gate.sh`: `gate passed: full` (fmt, clippy, workspace tests,
    rustdoc, governance checks, and web checks/build).
  - `docs/registry/validation.json` unchanged; all claims remain pending.
- Wrote sequential validation record
  `docs/reports/2026-12-29/volume-profile-fibonacci-verification-revalidation.md`.
  Available tools could not start a separate agent session, so the pass is
  disclosed as sequential same-agent/same-model-family, not independent; human
  acceptance remains required.
- Committed implementation as `f330bfdf`, pushed branch
  `fix/volume-profile-fibonacci-verification-remediation`, and opened PR #1853
  under the human `APROVE PROCEED` instruction; merge and cleanup remain
  pending human authorization.

## Learning

- Repeating "two consecutive closes" logic without a transition guard makes a
  state condition publish an event on every subsequent bar; the fix compares
  the bar before the streak within the same session so the detector stays
  stateless and causal.
- The registry wording for `signal.fib_reaction` had drifted from the approved
  one-per-retest-episode rule; aligning documentation avoids an unnecessary
  behavior change to Fibonacci code.
- Independent validation could not be obtained through the available tool
  surface; recording the limitation explicitly is preferable to claiming an
  independent review.
