# AI transparency log — whole-project independent audit remediation 2026-12-30

- Date: 2026-12-30 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214) with shell and file editing tools
- Work item: whole-project independent audit remediation
- Plan: [`docs/execution-plans/2026-12-30/whole-project-independent-audit-remediation.md`](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md)
- Audit: [`docs/audits/2026-12-30/whole-project-independent-audit.md`](../../audits/2026-12-30/whole-project-independent-audit.md)
- Model validation: [`docs/reports/2026-12-30/whole-project-independent-audit-model-validation.md`](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md)
- Freeze approval: [`docs/governance/2026-12-30/whole-project-independent-audit-model-freeze-approval.md`](../../governance/2026-12-30/whole-project-independent-audit-model-freeze-approval.md)

## Intent and boundary

The human approved proceeding after the independent audit, then explicitly instructed
`do it now everytyhing even uf exception`, authorizing the two model-event fixes and their
future-dated model-edition/registry exception as well as the non-model scope. This work implements
the approved remediation plan: three living-document contract corrections
(AUD-2026-12-30-82, -83, -84), operator secret-write hardening (AUD-2026-12-30-85), and the
model-event boundary corrections (AUD-2026-12-30-80, -81) frozen as
`model:price-core@2027-01-03` / registry `2027-01-02.1`. No claim, baseline, strategy eligibility,
edge, commit, push, pull request, or merge is created.

## Verification and evidence

- `bash tools/test_secrets.sh` → `secrets self-test ok`, including symlink refusal and normal
  mode-600 token output coverage.
- `bash tools/tooling-checks.sh` → `tooling checks ok` (shell syntax checks, project-sync/verify/
  secrets/release-contract self-tests, Compose renders).
- Symlink reproduction before the fix overwrote the target; after the fix the same reproduction
  returned `env_file: refusing ...: not a regular file`, `token: cannot write ... safely`, and left
  the target unchanged.
- Model fixes implemented in `crates/quantrule-model/src/events/extended/vwap.rs`, `flow.rs`, and
  `profile.rs`; regressions added in `events/extended/tests/audit.rs` and mapped into
  `docs/registry/verification.json` and the generated event matrix.
- `cargo test -p quantrule-model --lib 'events::extended::tests::audit'` → 13 passed, 0 failed;
  includes `vwap_cross_equality_is_not_a_cross` and
  `sign_change_events_publish_neutral_direction_on_zero`.
- Deliberate fixture regeneration `cargo test -p quantrule-model --test event_validation --
  --ignored regenerate_event_fixtures` → diff empty; `extended_events_golden.csv` and
  `session_events_golden.csv` are byte-identical, so the golden lock digest is unchanged while the
  lock identity advances to `model:price-core@2027-01-03` / registry `2027-01-02.1`.
- `cargo test -q -p quantrule-model-service --test model --test bundle` → 5 + 8 passed; oracle moved
  to `sha256:12e4a9795150b4190e9ab6486c3314b9ecb00fafa0f3d45e18763aa50455a5fe` at 67,624 bytes
  because the object embeds the new model/registry identity; published readings/events are unchanged
  on the fixture.
- `cargo test -q -p quantrule-app --lib config::tests` → 41 passed; simulation identity/fast tests
  passed with the new identity (11 Postgres tests ignored); registry and verification rebuild wrote
  88 indicators and 187 events.
- `cargo run --quiet -p quantrule-governance -- check --all` → `governance check ok`; final check is
  repeated after the plan/audit/log record updates.
- `tools/gate.sh` → `gate passed: full`: 5,298 Rust tests passed, 0 failed, 70 ignored; governance
  check ok; tooling checks ok; Svelte 0 errors/0 warnings; 394 Bun tests passed; Vite build
  succeeded.
- CI on PR #1863 exposed a pre-existing `web-e2e` failure also present on `main`: the
  `dense-workbench-390` Playwright snapshot still expected the stage detail before the new
  `StageInput` `Selection digest` and `Model artifact ids` rows were added. Refreshed only
  `apps/web/e2e/visual.e2e.ts-snapshots/dense-workbench-390-chromium-linux.png`; the focused
  visual test and full `bun run e2e` pass locally.

## Learning, rejected and corrected suggestions

- The first plan draft used a non-vocabulary verification status and lacked the same-name AI log;
  the governance checker rejected both, and the plan/log names were corrected rather than weakening
  the checker.
- Early in remediation the model fixes were deliberately not applied under the frozen
  `model:price-core@2027-01-02` identity because that would change frozen output semantics. The
  human's subsequent instruction authorized the exception path, so the corrections were frozen as
  the next free edition `model:price-core@2027-01-03` with registry `2027-01-02.1` rather than
  re-dating or rewriting any historical identity.
- The first evidence-map edit in `verification/evidence/events.rs` pushed that file over the
  1,000-line limit; the mappings were moved to the existing fallback in `verification/evidence.rs`
  instead of suppressing the file-size check.
- The golden event fixture did not change on regeneration: the existing 260-bar fixture has no
  equality/zero-transition rows that exercise the defect, so the new focused audit tests are the
  regression guard and the fixture remains a valid byte-identical lock.
- The secrets hardening was implemented as one shared atomic writer in `tools/env_file.sh`,
  reused by both `tools/token.sh` and `tools/secrets.sh`, instead of duplicating path checks in two
  scripts. The restricted-PATH test exposed that the atomic writer introduced an `mv` dependency;
  the test allowlist was updated to include `mv` rather than reverting to a non-atomic write.
- The model validation pass is a sequential same-session/same-model-family review, not an
  independent Quant Validator; that limitation is disclosed in the validation record.
- Committed implementation as `996283d4`, record commit `84caec9f`, and snapshot fix `bfede9c0`;
  pushed branch `docs/audit-whole-project-2026-12-30-independent` and opened PR #1863. All PR
  checks passed (`plan_and_check`, `rust`, `web`, `web-cross-browser`, `web-e2e`, `sync`, `Gate`);
  a second human `APROVE PROCEED` authorized merge, and the worktree and local/remote branches
  were cleaned up after merge.
