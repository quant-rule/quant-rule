# Fresh Audit Model-Change Remediation

- Date: 2026-12-30 (UTC)
- Tool: OpenCode (deepseek-v4.1-flash)
- Workflow: Model Change (`docs/workflows/model-change.md`)
- Status: Implemented and locally verified; human review/acceptance pending
- Plan: [`docs/execution-plans/2026-12-30/fresh-whole-project-model.md`](../../execution-plans/2026-12-30/fresh-whole-project-model.md)
- Validation record: [`docs/reports/2026-12-30/fresh-whole-project-audit-model-validation.md`](../../reports/2026-12-30/fresh-whole-project-audit-model-validation.md)

## Intent and boundary

Resolve model-behavior findings `AUD-2026-12-30-86` and `AUD-2026-12-30-87` after the
human's `APPROVE PROCEED` instruction on 2026-12-30. The work was kept in the separate
model-change plan and its own implementation/verification pass; it was not mixed into
the program remediation plan. No strategy, execution, portfolio, baseline, live-trading,
commit, push, PR, merge, release, or board change was made.

Approved behavior boundary:

- `signal.cmf_cross` emits `+1` on a CMF cross up and `-1` on a CMF cross down; candle
  body color no longer determines direction.
- Measured-move target state is keyed by the numeric target price; sticky state survives
  pivot-pair changes, and `signal.measured_move_target_hit` emits once per numeric target.
- Freeze as `model:price-core@2027-01-04` / registry `2027-01-03.1` under a dated
  future-dated exception; prior editions remain unchanged.

## Implementation

- `crates/quantrule-model/src/events/extended/flow.rs`: removed candle-body sign from
  CMF cross direction and emit `+1`/`-1` from the cross branch; renamed the now-unused
  candle parameter.
- `crates/quantrule-model/src/readings/extended/domain_extra.rs`: replaced pivot-pair
  active state with a `BTreeMap<u64, f64>` keyed by numeric target bits; sticky state
  persists per target and malformed/unresolved target cases preserve prior semantics.
- `crates/quantrule-model/src/events/extended/domain_events.rs`: added a `BTreeSet<u64>`
  of emitted numeric targets so target hits emit once per target; kept target-test
  re-arm rule on new target or prior state != 1.
- `crates/quantrule-model/src/events/extended/tests/audit.rs`: added
  `cmf_cross_direction_follows_the_cross_not_the_candle_body` (red cross-up, green
  cross-down, doji cross-up) and `measured_move_target_identity_is_the_numeric_target_price`
  (two pivot pairs sharing one target, sticky state across disappearance/reappearance,
  one hit and one target-test event at bar 21).
- `crates/quantrule-model/tests/fixtures/extended_events_golden.csv`: regenerated via
  ignored `regenerate_event_fixtures`; only 9 CMF cross direction cells changed. The
  extended-domain readings fixture did not change.
- Created `docs/model/2027-01-04/price-core.md` and
  `docs/model/2027-01-04/volume-profile-fibonacci.md`; added the dated human approval
  record and exception entries; advanced current model/registry references while keeping
  historical editions/records unchanged.
- Registry `2027-01-03.1`: bumped `cmf` (1->2), `measured_move_targets` (3->4),
  `signal.cmf_cross` (1->2), `signal.measured_move_target_hit` (3->4), and
  `level.measured_move_target_test` (3->4); regenerated `indicators.md` and
  `verification.json`/matrices; cited the new audit regressions in formula evidence.
- Updated `REGISTRY_VERSION`, simulation criteria identities, model-service and app/
  simulation fixtures, config examples, model-service oracle hash/bytes, and the
  golden lock digest (`sha256:ef2556201a89480c71b0a765e43441d493d5ab6df887f9a4e0414a1200db1fb8`).

## Verification and evidence

All Cargo commands ran in the audit worktree with
`CARGO_TARGET_DIR="$PWD/target/gate"`:

- `cargo test -p quantrule-model --lib 'events::extended::tests::audit'` — 15 passed,
  0 failed; includes both new regression tests.
- `cargo test -p quantrule-model --no-fail-fast` — 729 library tests plus all
  integration tests passed, 0 failed (1 ignored fixture regeneration in several
  binaries).
- `cargo test -q -p quantrule-model-service --test model --test bundle` — 5 + 8 passed,
  0 failed; model-service oracle updated deliberately to
  `sha256:a13df83c7a0e6d9fcd832e87fdaca7b05553a73feab1fac1aaf0181df164280c` at 67,624
  bytes due to the embedded model/registry identity.
- `cargo test -q -p quantrule-app --lib config::tests` — 41 passed, 0 failed.
- `cargo test -q -p quantrule-simulation-service --test simulation_identity --test
  concurrency --test retention_sweep` — 6 + 0 + 6 passed, 0 failed; 11 ignored
  Postgres-backed tests.
- `qr-governance registry --write`; `qr-governance verification build --root .` —
  wrote verification manifest for 88 indicators and 187 events.
- `qr-governance check --all` — `governance check ok`.
- `cargo fmt --all -- --check` — clean.
- `tools/gate.sh` — `gate passed: full` with worktree-local `target/gate`: 5,335
  Rust tests passed, 0 failed, 70 ignored; `governance check ok`; clippy and rustdoc
  passed; Svelte 0 errors/0 warnings; 397 Bun tests passed; Vite build succeeded;
  `tooling checks ok`.

The initial full workspace test run failed only
`verification::tests::the_builder_reproduces_the_committed_artifacts` because the audit
test citations were first edited directly in `verification.json`; the citations were
moved into the governance evidence maps (`evidence.rs`/`evidence/events.rs`) and the
manifest was regenerated through the builder. A governance file-size failure (1008 vs
1000 lines in `evidence/events.rs`) was corrected by keeping the audit evidence helper
in `evidence.rs`, restoring the 999-line file before the final check.

## Learning and corrections

- The measured-move contract text already named numeric target identity; the code's
  pivot-pair identity was stale. Confirming the contract first avoided changing the
  frozen intended behavior.
- The model-service oracle moved because the model/registry identity is embedded in the
  serialized object; the byte count is unchanged at 67,624 and only the hash changed.
- Golden event fixture regeneration changed only 9 CMF direction cells; measured-move
  behavior lacked a fixture case with two pivot pairs sharing a target, so the focused
  regression test is the evidence for that correction.
- Verification evidence is generated from governance maps, not hand-edited JSON;
  regenerating through `verification build` keeps builder tests honest.
- Sequential same-session Quant Researcher/Developer/Validator passes are not
  independent review; no separate agent sessions or independent model judgments were
  used. Human acceptance remains required.
