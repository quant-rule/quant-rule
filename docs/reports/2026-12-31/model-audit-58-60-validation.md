# Model Audit Remediation — Quant Validator Record

- Date: 2026-12-31 (UTC)
- Model: `model:price-core@2027-01-05`
- Registry: `2027-01-04.1`
- Findings: `AUD-2026-12-30-58`, `AUD-2026-12-30-60`
- Plan: [`model-audit-58-60.md`](../../execution-plans/2026-12-31/model-audit-58-60.md)
- Freeze approval: [`model-audit-58-60-freeze-approval.md`](../../governance/2026-12-31/model-audit-58-60-freeze-approval.md)
- AI log: [`model-audit-58-60.md`](../../ai-transparency-log/2026-12-31/model-audit-58-60.md)
- Claim type: Behaviour Claim
- Validator: sequential role-specific pass by the implementation session (same
  model family; **not independent** and not a separate agent session). This
  limitation is disclosed. No edge, baseline, or profitability claim is made.

## Scope

Validated the two model-event corrections deferred from the 2026-12-30 audit
follow-up:

- `level.profile_va_reentry` (code 34) now requires the current close inside
  `[VAL, VAH]`; a jump from above VAH to below VAL, or the mirror, emits no
  re-entry. The previous-close outside condition and the directions/references
  are unchanged for inside re-entries.
- `signal.ichimoku_cloud_break` (code 160) and `signal.bollinger_breakout`
  (code 159) now publish the crossed cloud boundary/band as `primary_value` and
  the close as `reference_value`, matching the model contract.

The corrections are frozen as `model:price-core@2027-01-05` / registry
`2027-01-04.1` under the dated human exception recorded in the governance
approval and `docs/registry/model-freeze-exceptions.json`. Historical editions,
claims, and baselines are unchanged.

## Commands and observed results

The implementation and verification ran in worktree
`/home/zantgo/Proyectos/quant-rule--model-audit-58-60-2026-12-31` on branch
`fix/model-audit-58-60-2026-12-31`, baseline `main` `77f06461`. Cargo commands
used `CARGO_TARGET_DIR="$PWD/target/gate"`.

| Check | Command | Observed result |
|---|---|---|
| Focused audit regressions | `cargo test -q -p quantrule-model --lib 'events::extended::tests::audit'` | 18 passed, 0 failed; includes re-entry gap-through/inside tests and boundary/primary-reference tests. |
| Model crate | `cargo test -q -p quantrule-model --no-fail-fast` | All model unit/integration tests passed, 0 failed; owned fixture regenerators remain ignored. |
| Fixture regeneration | `cargo test -q -p quantrule-model --test event_validation -- --ignored regenerate_event_fixtures` | Passed; `extended_events_golden.csv` changed only in 26 rows (20 code-159 and 6 code-160 primary/reference fields); event 34 rows unchanged and no rows added or removed. |
| Model service oracle | `cargo test -q -p quantrule-model-service --test model --test bundle` | 5 + 8 passed, 0 failed; oracle hash `sha256:4849a65d4127d6f2d3df1e9445d573707e9c78926f75148fc2e3b0006455ae87` at 67,624 bytes. |
| App config tests | `cargo test -q -p quantrule-app --lib config::tests` | 41 passed, 0 failed. |
| Simulation identity | `cargo test -q -p quantrule-simulation-service --test simulation_identity --test concurrency --test retention_sweep` | 6 + 0 + 6 passed, 0 failed; 11 ignored Postgres-backed tests. |
| Registry/generated artifacts | `cargo run -q -p quantrule-governance -- registry --write`; `verification build --root .` | `wrote docs/registry/indicators.md`; `wrote verification: 88 indicators, 187 events`. |
| Governance | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` after the validation record and identity updates. |
| Full gate | `tools/gate.sh` | `gate passed: full` with worktree-local `CARGO_TARGET_DIR`: format, clippy `-D warnings`, workspace tests, rustdoc, governance checks, Svelte 0 errors/0 warnings, 397 Bun tests passed, Vite build succeeded, tooling checks passed. |

## Assessment and limitations

- Both corrections match the frozen contracts and the audit findings. The
  re-entry interval membership prevents gap-through wrong-side events; the
  boundary/band primary and close reference align Ichimoku and Bollinger event
  fields with their contracts.
- The changes are stateless and causal: they inspect only the current and
  previous closed bars/readings and add no I/O, clock, randomness, unordered
  iteration, or new indicator/event/parameter/claim.
- The fixture diff changes only primary/reference values for the two affected
  events; no reading value or other event changed. The re-entry edge cases are
  covered by the new focused unit test because the existing fixture contains no
  gap-through re-entry case.
- No strategy, execution, portfolio, baseline, validation partition, or
  confirmation partition was accessed. No claim was accepted.
- The validation pass is a sequential same-agent/same-model-family pass, not an
  independent Quant Validator or separate session; human acceptance and merge
  remain pending.
- Composed, multi-host, HA/DR lab, browser e2e, and cross-CPU host verification
  were not run.

## Verdict

The two audited model-event defects are corrected, the registry/contracts,
golden lock, model-service oracle, and identity references agree, the focused
model/app/simulation/governance checks pass, and the full workspace gate passes.
No strategy eligibility, edge, claim, or baseline is accepted; approval and
merge remain human-owned.
