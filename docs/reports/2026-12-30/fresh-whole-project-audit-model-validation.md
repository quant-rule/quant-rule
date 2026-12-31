# Fresh Whole-Project Audit Model-Event Validation Record

- Date: 2026-12-30 (UTC)
- Model: `model:price-core@2027-01-04`
- Registry: `2027-01-03.1`
- Audit: [`docs/audits/2026-12-30/fresh-whole-project-audit.md`](../../audits/2026-12-30/fresh-whole-project-audit.md)
- Plan: [`docs/execution-plans/2026-12-30/fresh-whole-project-model.md`](../../execution-plans/2026-12-30/fresh-whole-project-model.md)
- Freeze approval: [`docs/governance/2026-12-30/fresh-whole-project-audit-model-freeze-approval.md`](../../governance/2026-12-30/fresh-whole-project-audit-model-freeze-approval.md)
- AI log: [`docs/ai-transparency-log/2026-12-30/fresh-whole-project-model.md`](../../ai-transparency-log/2026-12-30/fresh-whole-project-model.md)
- Claim type: Behaviour Claim
- Validator: sequential role-specific pass by the implementation session (same model family; **not independent** and not a separate agent session). This limitation is disclosed. No edge, baseline, or profitability claim is made.

## Scope

Validated the model-event corrections and identity bookkeeping for audit findings
`AUD-2026-12-30-86` and `AUD-2026-12-30-87`:

- `signal.cmf_cross` (code 64) now emits `+1` on `cross_up(CMF, 0)` and `-1` on
  `cross_down(CMF, 0)`, independent of candle-body color. Regression tests cover
  cross-up on a red bar, cross-down on a green bar, and cross-up on a doji.
- Measured-move target state is keyed by the numeric target price. `measured_move_targets`
  (73) state is sticky per numeric target across pivot-pair changes and target
  disappearance/reappearance; `signal.measured_move_target_hit` (175) emits once per
  numeric target; `level.measured_move_target_test` (176) retains the new-target or
  prior-state-not-hit re-arm condition. The regression fixture constructs two confirmed
  pivot pairs with the same numeric target and asserts one hit and one target test.
- The corrections are frozen as `model:price-core@2027-01-04` / registry
  `2027-01-03.1` under the dated human exception recorded in the governance approval and
  `docs/registry/model-freeze-exceptions.json`. Historical editions and claims are
  unchanged; no baseline is accepted under this edition.

## Commands and observed results

Worktree `/home/zantgo/Proyectos/quant-rule--audit-fresh-whole-project-2026-12-30` on
branch `docs/audit-fresh-whole-project-2026-12-30`, baseline `9dd82ce4`. Cargo commands
used `CARGO_TARGET_DIR="$PWD/target/gate"`.

| Check | Command | Observed result |
|---|---|---|
| Focused audit regressions | `cargo test -p quantrule-model --lib 'events::extended::tests::audit'` | 15 passed, 0 failed; includes `cmf_cross_direction_follows_the_cross_not_the_candle_body` and `measured_move_target_identity_is_the_numeric_target_price`. |
| Model crate | `cargo test -p quantrule-model --no-fail-fast` | 729 library tests plus all integration binaries passed, 0 failed; ignored entries are deliberate fixture/regeneration tests. |
| Fixture audit | `git diff -- crates/quantrule-model/tests/fixtures` | Only `extended_events_golden.csv` changed: 9 `signal.cmf_cross` direction cells corrected. Extended readings fixture unchanged. Lock digest `sha256:ef2556201a89480c71b0a765e43441d493d5ab6df887f9a4e0414a1200db1fb8`. |
| Model service identity/oracle | `cargo test -q -p quantrule-model-service --test model --test bundle` | 5 + 8 passed, 0 failed; oracle moved to `sha256:a13df83c7a0e6d9fcd832e87fdaca7b05553a73feab1fac1aaf0181df164280c` at 67,624 bytes because the object embeds the model/registry identity; values unchanged relative to the previous edition. |
| App config and simulation identity | `cargo test -q -p quantrule-app --lib config::tests`; `cargo test -q -p quantrule-simulation-service --test simulation_identity --test concurrency --test retention_sweep` | App 41 passed; simulation 6 + 0 + 6 passed, 0 failed; 11 ignored Postgres tests. |
| Registry and verification regeneration | `cargo run --quiet -p quantrule-governance -- registry --write`; `cargo run --quiet -p quantrule-governance -- verification build --root .` | `wrote verification: 88 indicators, 187 events`; `indicators.md`, `verification.json`, and event/indicator matrices include the new audit regression test evidence. |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok`. |
| Formatting | `cargo fmt --all -- --check` | Clean. |
| Full gate | `tools/gate.sh` | `gate passed: full` with worktree-local `target/gate`: 5,335 Rust tests passed, 0 failed, 70 ignored; `governance check ok`; clippy and rustdoc passed; Svelte 0 errors/0 warnings; 397 Bun tests passed; Vite build succeeded; `tooling checks ok`. |

## Findings and limitations

- The two audited defects are corrected at their stated contract boundary. The CMF
  direction is now a pure function of the CMF crossing branch, and measured-move state
  identity is a pure numeric target key with deterministic ordered collections; no
  future data, clock, I/O, randomness, or unordered iteration was added.
- The measured-move regression covers two pivot pairs sharing target 130, sticky state
  across disappearance/reappearance, and one hit/target-test event at bar 21; it does
  not add a new golden fixture row for that case because the existing extended fixture
  did not contain the shared-target configuration. The code path is covered by the
  focused unit test, not a regenerated fixture.
- CMF fixture regeneration changed only direction cells for 9 existing cross events;
  no event count, bar, value, or other event type changed.
- No new event, parameter, indicator, dependency, or validation claim was added.
  Registry implementation revisions were bumped for `cmf`, `measured_move_targets`,
  and events 64, 175, 176. `docs/registry/validation.json` is unchanged and all claims
  remain pending/not accepted.
- Environment-gated Postgres tests (11 ignored in the simulation run) and composed,
  multi-host, HA, live-browser, Mailpit, and cross-CPU host verification were not run.
- This validation is a sequential same-agent/same-model-family pass, not an independent
  Quant Validator or separate session; human acceptance, commit, merge, and any later
  edge claim remain human-owned.

## Verdict

The two audited model-event defects match the frozen contract, focused regressions and
the model-service oracle pass, the full workspace gate passes, and the new
edition/registry identity is consistent across contracts, registry, locks, tests, and
generated evidence. No strategy eligibility, edge, or baseline is claimed. Approval
and merge remain human-owned.
