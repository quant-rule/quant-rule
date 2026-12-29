# Volume Profile and Fibonacci Verification Remediation — Validation Record

- Date: 2026-12-29 (UTC)
- Model: `model:price-core@2027-01-02`
- Registry: `2027-01-01.1`
- Plan: [`volume-profile-fibonacci-verification-remediation.md`](../../execution-plans/2026-12-29/volume-profile-fibonacci-verification-remediation.md)
- AI log: [`volume-profile-fibonacci-verification-remediation.md`](../../ai-transparency-log/2026-12-29/volume-profile-fibonacci-verification-remediation.md)
- Claim type: Behaviour Claim
- Validator: sequential role-specific pass by the implementation session (same model family; **not independent** and not a separate session — available tools could not start a separate agent session). This limitation is disclosed. No edge, baseline, or profitability claim is made.

## Scope

Validated the remediation of the four verification findings:

- F-01: `signal.profile_session_va_acceptance` now emits once when its streak reaches `acceptance_bars` within one session, and re-arms after leaving that side or starting a new session.
- F-02: `signal.fib_reaction` contract/registry wording is aligned to one reaction per retracement test episode; Fibonacci code was not changed.
- F-03: stale living model links, registry history table, and prior plan PR status were corrected.
- F-04: new frozen edition `model:price-core@2027-01-02` / registry `2027-01-01.1`; prior editions and claims remain unchanged and pending.

## Commands and observed results

Worktree `../quant-rule--volume-profile-fibonacci-verification-remediation` on branch `fix/volume-profile-fibonacci-verification-remediation`, baseline `main` `c506b96b`. Cargo commands used `CARGO_TARGET_DIR="$PWD/target/gate"`.

| Check | Command | Observed result |
|---|---|---|
| Focused unit tests | `cargo test -q -p quantrule-model --lib profile_fib_extended` | 41 passed, 0 failed; includes `profile_session_va_acceptance_emits_once_per_streak_and_rearms`. |
| Focused integration/model suites | `cargo test -q -p quantrule-model --test event_validation --test volume_profile_fibonacci_contract --test volume_profile_fibonacci_remediation --test profile_fibonacci_extended --test profile_session_golden --test extended_readings_golden --test domain_properties --test edge_cases` | All passed: 4 + 9 + 9 (+1 ignored) + 4 (+1 ignored) + 1 (+1 ignored) + 1 (+1 ignored) + 9 + 10; 0 failed. Ignored tests are deliberate fixture regeneration. |
| Golden fixture diff | Sorted comparison excluding generated row index | 34 repeated code-185 rows removed; 4 code-185 events remain; no additions and no non-185 changes; session fixture unchanged. |
| Model service | `cargo test -q -p quantrule-model-service --test model --test bundle` | 5 + 8 passed, 0 failed; oracle updated to `sha256:9c3b6a4f…` (67,624 bytes). |
| App e2e | `cargo test -q -p quantrule-app --test run_v5_e2e` | 3 passed, 0 failed. |
| Backtest coupled baseline | `cargo test -q -p quantrule-backtest-service --test worker path::a_queued_run_matches_the_coupled_baseline -- --exact` | 1 passed, 0 failed; coupled digest unchanged. |
| Simulation identity | `cargo test -q -p quantrule-simulation-service --test simulation_identity` | 6 passed, 0 failed. |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok`. |
| Verification rebuild | `cargo run -q -p quantrule-governance -- verification build --root .`; governance builder test | `wrote verification: 88 indicators, 187 events`; builder reproducibility test passed. |
| Formatting | `cargo fmt --all -- --check` | Clean. |
| Full gate | `tools/gate.sh` | `gate passed: full` (fmt, clippy, workspace tests, rustdoc, governance checks, web checks/build) on the implementation tree; post-PR-record governance check repeated after the plan status update. |

## Findings and limitations

- No blocking behavioral defect found in the session acceptance transition fix or wording alignment.
- The fix is stateless and causal: it checks the prior bar at `bar - acceptance_bars` within the same session to detect a new streak; no future data, clock, I/O, randomness, or unordered iteration was added.
- `docs/registry/validation.json` is unchanged; existing claims remain immutable and all new claims remain `pending` / `not_accepted` with no accepted baseline.
- This validation is a sequential same-agent pass, not an independent Quant Validator or separate session; human acceptance remains required.
- Predictive performance, strategy/edge claims, composed/multi-host/HA tiers, and baseline acceptance were not evaluated and are outside scope.
- Full gate web build emitted the existing Vite chunk-size advisory only; no error or test failure.

## Verdict

The remediation passes the focused tests, governance checks, identity rebuild, and full gate. No behavioral or contract drift remains in the inspected scope. Approval and merge remain human-owned.
