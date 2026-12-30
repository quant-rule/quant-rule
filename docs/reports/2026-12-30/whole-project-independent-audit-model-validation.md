# Whole-Project Independent Audit Model-Event Validation Record

- Date: 2026-12-30 (UTC)
- Model: `model:price-core@2027-01-03`
- Registry: `2027-01-02.1`
- Audit: [`docs/audits/2026-12-30/whole-project-independent-audit.md`](../../audits/2026-12-30/whole-project-independent-audit.md)
- Plan: [`docs/execution-plans/2026-12-30/whole-project-independent-audit-remediation.md`](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md)
- Freeze approval: [`docs/governance/2026-12-30/whole-project-independent-audit-model-freeze-approval.md`](../../governance/2026-12-30/whole-project-independent-audit-model-freeze-approval.md)
- AI log: [`docs/ai-transparency-log/2026-12-30/whole-project-independent-audit-remediation.md`](../../ai-transparency-log/2026-12-30/whole-project-independent-audit-remediation.md)
- Claim type: Behaviour Claim
- Validator: sequential role-specific pass by the implementation session (same model family; **not independent** and not a separate agent session). This limitation is disclosed. No edge, baseline, or profitability claim is made.

## Scope

Validated the model-event corrections and identity bookkeeping for audit findings
`AUD-2026-12-30-80` and `AUD-2026-12-30-81`:

- `level.vwap_cross` (code 21) now uses strict current-side crossing predicates:
  `previous_close <= previous_vwap && close > vwap` up, or
  `previous_close >= previous_vwap && close < vwap` down. Equality emits no cross,
  and the emitted direction is the side crossed into.
- `signal.vwap_slope` (29), `signal.obv_slope` (59), and `signal.profile_skew`
  (39) keep their sign-change emission condition and publish `sign(current)` as
  direction, so an exact-zero transition is neutral `0` instead of `-1`.
- The corrections are frozen as `model:price-core@2027-01-03` / registry
  `2027-01-02.1` under the dated human exception recorded in the governance
  approval and `docs/registry/model-freeze-exceptions.json`. Historical editions
  and claims are unchanged.

## Commands and observed results

Worktree `quant-rule--audit-whole-project-2026-12-30-independent` on branch
`docs/audit-whole-project-2026-12-30-independent`, baseline `main` `e1040655`.
Cargo commands used `CARGO_TARGET_DIR="$PWD/target/gate"`.

| Check | Command | Observed result |
|---|---|---|
| Focused audit regressions | `cargo test -p quantrule-model --lib 'events::extended::tests::audit'` | 13 passed, 0 failed; includes `vwap_cross_equality_is_not_a_cross` (both approach sides) and `sign_change_events_publish_neutral_direction_on_zero` (all three events). |
| Fixture regeneration | `cargo test -p quantrule-model --test event_validation -- --ignored regenerate_event_fixtures`; `git diff -- crates/quantrule-model/tests/fixtures` | Regenerated deliberately; diff empty: no fixture row changed, so the golden lock digest remained `sha256:0d940f070e8fd2248568d779cf18a56434b9730336cf9f030df858cc636fbc3c`. |
| Model service identity/oracle | `cargo test -q -p quantrule-model-service --test model --test bundle` | 5 + 8 passed, 0 failed; model object oracle moved to `sha256:12e4a9795150b4190e9ab6486c3314b9ecb00fafa0f3d45e18763aa50455a5fe` at 67,624 bytes because the object embeds the model/registry identity; values unchanged. |
| App config and simulation identity | `cargo test -q -p quantrule-app --lib config::tests`; `cargo test -q -p quantrule-simulation-service --test simulation_identity --test concurrency --test retention_sweep` | 41 passed; simulation: 6 + 6 passed, 0 failed, 11 ignored Postgres tests. |
| Registry and verification regeneration | `cargo run --quiet -p quantrule-governance -- registry --write`; `cargo run --quiet -p quantrule-governance -- verification build --root .` | `wrote verification: 88 indicators, 187 events`; `indicators.md` and the event matrix include the new audit regression test evidence. |
| Governance | `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok`. |
| Formatting | `cargo fmt --all -- --check` | Clean. |
| Full gate | `tools/gate.sh` | `gate passed: full`: 5,298 Rust tests passed, 0 failed, 70 ignored; `governance check ok`; `tooling checks ok`; Svelte 0 errors/0 warnings; 394 Bun tests passed; Vite build succeeded. |

## Findings and limitations

- No blocking behavioral defect found in the strict VWAP crossing or neutral
  zero-direction corrections.
- The corrections are stateless and causal: they inspect only the current and
  previous closed-bar readings; no future data, clock, I/O, randomness, or
  unordered iteration was added.
- No new event, parameter, indicator, dependency, claim, or baseline was added.
  Registry implementation revisions were bumped for `vwap`, `obv`,
  `volume_profile` and events 21, 29, 39, 59; `docs/registry/validation.json` is
  unchanged and all existing claims remain pending/not accepted.
- The 70 ignored database-backed tests require a disposable Postgres URL and
  were not run. Composed, multi-host, HA, live-browser, Mailpit, and cross-CPU
  host verification were not run.
- This validation is a sequential same-agent/same-model-family pass, not an
  independent Quant Validator or separate session; human acceptance, commit,
  merge, and any later edge claim remain human-owned.

## Verdict

The model-event corrections match the documented strict-cross and neutral
direction contracts, all focused regressions and the full workspace gate pass,
and the new edition/registry identity is consistent across contracts, registry,
locks, tests, and generated evidence. No strategy eligibility, edge, or baseline
is claimed. Approval and merge remain human-owned.
