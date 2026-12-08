# Audit Remediation — Independent Verification

- Date: 2026-12-08 (UTC)
- Work item: full-project audit remediation (#1570, PRs #1571 and #1572)
- Audit: [`docs/audits/2026-12-07/full-project-audit.md`](../../audits/2026-12-07/full-project-audit.md)
- Plan: [`docs/execution-plans/2026-12-07/audit-remediation.md`](../../execution-plans/2026-12-07/audit-remediation.md)
- First-pass merge: `488412b5` (`main`, 2026-12-08)
- Guard commit: `62b0d476` (PR #1572, merged into the verification branch as `a190e703`)
- Verifier: Improvement Verifier (separate AI agent; not the Auditor, the Planner, or a human reviewer)
- Claim type: Behaviour Claim
- Decision: first pass **rejected closure** (27 `Verified`, 6 `Fixed`); re-verification **accepted closure** (all 33 `Verified`)

## 1. Scope and independence

The pass checks the merged PR #1571 against every finding in the 2026-12-07
full-project audit, with emphasis on the Critical/Major evidence boundaries and
on whether each fix carries a regression guard that exercises the defect. It
reads the merged diff, the audit, the plan, the model validation record, and the
AI transparency log. It edits only the audit status cells and addendum, the plan
verification cells, and this record; it changes no code, test, fixture,
configuration, migration, CI file, or changelog. The verifier commits only the
record updates locally; nothing is pushed or opened as a pull request.

The first pass on `488412b5` rejected closure for six findings because their
fixes were present but their regression guards were missing or ineffective.
PR #1572 (`62b0d476`) adds only test files and the panel test fixture; the
second pass re-ran the six guards on the merged verification branch `a190e703`
and accepted closure. This record keeps the first-pass outcome and records the
re-verification.

This is a separate agent pass, not a human review and not an independent model
judgment. The Quant validation remains the sequential AI record at
[`docs/reports/2026-12-07/audit-remediation-model-validation.md`](../2026-12-07/audit-remediation-model-validation.md);
this record does not claim independent Quant validation.

## 2. Commands and observed results

| Check | Observed |
|---|---|
| `git worktree list` | Only `/home/zantgo/Proyectos/quant-rule` (`main`) and this verification worktree; no remediation worktree |
| `git branch -a` | No `fix/audit-2026-12-07-remediation`; `main` and unrelated task branches only |
| `git ls-remote --heads origin` | Only `refs/heads/main` |
| `git branch --contains 488412b5`; `git branch --contains 62b0d476` | Both are on `main`; `62b0d476` is also the upstream guard merge on this verification branch |
| `tools/gate.sh` | First pass on `488412b5`: `gate passed: full`; re-verification on `a190e703`: `gate passed: full` (fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance checks) |
| `cargo test --workspace --no-fail-fast` (after the gate) | 3,993 passed, 0 failed, 53 ignored (211 test targets) |
| `qr-governance contract check` | `contract ok: 98 commands, 131 views, 48 errors` |
| `cd apps/web && bun install --frozen-lockfile` | 54 packages installed |
| `bun run check` | 0 errors, 0 warnings |
| `bun test` | 301 passed, 0 failed (46 files, 6,085 expect calls) |
| `bun run build` | Built; the only output is Vite's chunk-size advisory |
| `bun run e2e` (Chromium, first pass) | 160 passed, 1 skipped (2.2m) |
| `git diff 62b0d476^1 62b0d476` | Only five E2E files and the `panel.rs` test module; no production code |
| `cargo test -p quantrule-model --lib a_flat_instrument_still_gets_the_cross_section_breadth` | 1 passed; the fixture is now a zero-range series with no ATR |
| Targeted Chromium E2E for the seven new guard tests | 7 passed |
| Five affected E2E files (`simulation-screens`, `profile-scope`, `programme`, `datasets`, `packs`) | 43 passed |
| `bun run check` / `bun test` (re-verification) | 0 errors/0 warnings; 301 passed, 0 failed |
| Composed/Postgres/quorum/multi-host/HA tiers | **Not run**: Docker is unavailable in this environment |

The workspace test totals were re-read after the gate; every target reported
`ok`, with only the documented ignored tests. The local gate target directory
(`target/gate`) was used.

## 3. Per-finding verdicts

| Finding | Verdict | Evidence |
|---|---|---|
| AUD-2026-12-07-01 | Verified | The checker matches any `BEGIN … PRIVATE KEY` line, adds `.ppk`/`.p8`, and has OpenSSH/encrypted and PuTTY/P12 fixtures. |
| AUD-2026-12-07-02 | Verified | `tools/composed.sh` invokes `tools/quorum_composed.sh`, which runs the ignored `rabbitmq_quorum` test; the Composed tier itself was not run here. |
| AUD-2026-12-07-03 | Verified | `Candle::new` normalizes `-0.0`; `canonical_line` emits `0`; `a_signed_zero_volume_has_one_identity` fails on the old code. |
| AUD-2026-12-07-04 | Verified | `[Unreleased]` has one `Changed` and one `Fixed` heading; the changelog checker passed in the gate. |
| AUD-2026-12-07-05 | Verified | Living docs say 98 commands in the current tree and 92 shipped in v1.9.3; the contract check reports 98. |
| AUD-2026-12-07-06 | Verified | The two reviewed documentation paths are exempt; an unlisted Markdown example and a real key still fail, covered by `a_documentation_example_is_allowed_only_on_the_reviewed_path`. |
| AUD-2026-12-07-07 | Verified | The retry loop keeps the last retryable response; `a_permanent_retryable_get_keeps_the_gateway_code` asserts the 503 prints `service.unavailable` after three attempts. |
| AUD-2026-12-07-08 | Verified | `a simulation route change opens the second run` changes the hash while the detail is mounted and asserts B; the old `{#if}` reused the component and kept A. |
| AUD-2026-12-07-09 | Verified | The Research erase action opens a typed dialog; the E2E asserts Cancel, the disabled button, and the typed id, and the full E2E suite passed. |
| AUD-2026-12-07-10 | Verified | Three profile-scope tests fill the Research form, select the Packs/Signals tab, and verify a run in the default profile, then assert the reset under `alpha`. |
| AUD-2026-12-07-11 | Verified | `shows the published iteration count over the cap` serves 12 runs with cap 5, asserts `12 / 5`, and asserts the over-cap notice; the old clamp displayed `5 / 5`. |
| AUD-2026-12-07-12 | Verified | `recordOrder.ts` sorts by `data_version`/`pack_id`, its unit test uses reversed input, and both panels call it. |
| AUD-2026-12-07-13 | Verified | All four completion scripts list command options; `every_shell_script_lists_command_options` exercises `--limit`, `--status`, and `--note`. |
| AUD-2026-12-07-14 | Verified | `parseHash` catches a malformed escape and keeps the literal segment; a unit test covers `#/runs/%`. |
| AUD-2026-12-07-15 | Verified | `a delayed dataset open cannot replace the newer selected dataset` gates A, opens B, then releases A and asserts the detail stays on B. |
| AUD-2026-12-07-16 | Verified | `a pack route change opens the second pack` changes the hash from A to B and asserts B; the old mount-only read stayed on A. |
| AUD-2026-12-07-17 | Verified | `clampWatch` uses the contract's 1..60 and 1..3600 bounds; the unit test rejects 300, 86400, 0, and NaN, and the inputs call it. |
| AUD-2026-12-07-18 | Verified | The contract and generated manual name `client_contract`; the contract check passed. |
| AUD-2026-12-07-19 | Verified | Migration `0033_run_lease_epochs.sql` and the claim transaction keep an epoch tombstone; `a_recreated_run_starts_above_the_erased_lease_term` asserts the re-created run claims term 2 and a stale term 1 fail is a no-op. Postgres was not run. |
| AUD-2026-12-07-20 | Verified | Failed/cancelled writes clear `digest`; the digest route returns `None` and the artifact route returns 404 for a non-succeeded run; the lifecycle test covers both. |
| AUD-2026-12-07-21 | Verified | `remove_expiry` re-checks the live stage row and leaves the batch's blobs; `a_recreated_stage_keeps_its_manifest_after_an_old_deletion` covers the re-create case. |
| AUD-2026-12-07-22 | Verified | Bundles are keyed by the full hash and insert-only; the worker recomputes `fingerprint_bundle`; the short-id collision, changed-bundle, and worker-re-hash tests pass. Postgres was not run. |
| AUD-2026-12-07-23 | Verified | Every audited direction/OBV site uses the kernel `sign`; the equal-close OBV test fails on the old `signum`, and the golden fixture was regenerated. The only remaining `signum` is the spec vote-threshold reduction, where `min_votes >= 1` makes zero unreachable. |
| AUD-2026-12-07-24 | Verified | `rvol_ratio` is published only when `slow_value > 0`; the zero-volume test asserts `None`, and the readings golden was regenerated. |
| AUD-2026-12-07-25 | Verified | `macd_enabled` defaults to true; `the_default_config_publishes_macd` asserts a non-null line at the first available bar. |
| AUD-2026-12-07-26 | Verified | Spec v2 rejects `readings.extended`; `a_v2_fixture_rejects_extended_overrides` covers `vwap_window`, `cmf_threshold`, `candle_body`, and `candle_wick`. |
| AUD-2026-12-07-27 | Verified | The detector uses two independent `if` branches; `an_outside_bar_emits_both_new_extreme_directions` asserts both directions. |
| AUD-2026-12-07-28 | Verified | The registry and event-verification formulas now state the implemented `p±w` min/max; the detector's `rsi_window_value` matches, and the existing window/availability tests pass. This follows the human-approved plan decision D7. |
| AUD-2026-12-07-29 | Verified | The break requires `previous_close` inside `[VAL, VAH]`; `a_value_area_break_requires_a_previous_close_inside` asserts the gap-through case emits nothing. |
| AUD-2026-12-07-30 | Verified | The test now uses a zero-range series (ATR 0), so the own return is genuinely unavailable; the old `if let Some(own)` would leave breadth `None`, and the test passes only with the fix. |
| AUD-2026-12-07-31 | Verified | `money_flow` returns `None` for a zero-range bar; `a_zero_range_bar_leaves_money_flow_unavailable` asserts `ad_line` and `cmf` are unavailable. |
| AUD-2026-12-07-32 | Verified | `set_readings`/`set_readings_default` rebuild `role_pairs`; `a_reading_override_rebuilds_the_ema_pairs` asserts `[(3,5),(5,8),(3,8)]`. |
| AUD-2026-12-07-33 | Verified | `verification.json` now points at the row test, and `signal_breakout_retest_hold_row_contract` asserts the record, availability, one occurrence, determinism, and prefix causality with compression enabled. |

All 33 findings are `Verified`. The first pass's six `Fixed` findings were
re-verified after PR #1572.

## 4. Re-verification of the six guards

The first pass rejected closure because the fix was present but the guard did
not exercise the defect. PR #1572 adds five E2E files and the panel test
fixture only; on `a190e703`:

- **AUD-08** — `a simulation route change opens the second run` changes the
  hash directly; the old mount-only child kept run A.
- **AUD-10** — the three profile-scope tests fill the Research form, switch the
  Packs/Signals tab, and verify a digest, then switch profile and assert the
  local state is cleared; the old panels had no scope effect.
- **AUD-11** — the programme test serves 12 runs with cap 5 and asserts
  `12 / 5` plus the over-cap notice; the old clamp showed `5 / 5` without a
  notice.
- **AUD-15** — the dataset test holds A open, opens B, then releases A and
  asserts B remains; the old late assignment overwrote B with A.
- **AUD-16** — the pack test changes the hash from A to B while mounted; the old
  `onMount`-only read stayed on A.
- **AUD-30** — the panel fixture is a zero-range series, so ATR and the own
  return are unavailable; the old breadth lived inside `if let Some(own)` and
  stayed `None`.

The seven new E2E tests pass, the five affected E2E files pass (43), and the
model test passes (1). The guard commit changes no production behavior.

## 5. Model validation and fixture change

The two model fixtures changed deliberately: `extended_events_golden.csv`
(1,844 changed lines) and `extended_readings_golden.csv` (414 changed lines).
The changes match the OBV/flow, `rvol_ratio`, CMF/AD, and dependent-slope
corrections. The validation record is present and records a sequential AI pass,
not an independent agent or human Quant Validator. This verification does not
claim independent Quant validation, an edge, or a profitability result.

## 6. Residual risk and limits

- The composed, Postgres, quorum, multi-host, and HA tiers were not run because
  Docker is unavailable; the migrations and the quorum script are reviewed and
  covered by fast tests or static wiring, not by a live database or broker.
- The full browser E2E suite passed on the first-pass tree; the five affected
  files and the seven new guard tests passed again on the re-verification tree.
- The audit's structure and event-verification documents are data/contracts, not
  an independent oracle; the model fixtures remain locks generated from the
  implementation.
- AUD-12 and AUD-17 have unit guards on the new comparator and clamp but not
  the rendered-panel fixture the audit names; they are accepted because the
  panels call those helpers directly. AUD-23's behavioral guard is the
  equal-close OBV test; the audit's additional grep-gate clause was not
  implemented, and the only remaining `signum` is the safe spec vote-threshold
  reduction.
- No cross-machine digest experiment was run; the fast gate and local E2E are
  the evidence here.
- Other local task branches (`docs/audit-full-project`, `fix/wp1-erase-fencing`,
  `fix/wp2-chart-marks`, `fix/wp4a-email-claim`, `test/wp3-client-parity`) remain;
  they are unrelated to PRs #1571/#1572 and none is published on origin.

## 7. Decision

Closure is **accepted**. All 33 findings are `Verified`. The first pass
rejected closure for six findings; PR #1572 added their guards, and the
re-verification on `a190e703` passed the seven guard tests, the five affected
E2E files, the web checks, and the full gate. The audit remains `Published` and
the plan is `Verified`; the composed, Postgres, quorum, multi-host, and HA tiers
remain release checks. The model behavior is not re-opened by the guard commit.

This verification changed only records; PR #1572 changed only test files and
the panel test fixture. Nothing was pushed or opened as a pull request.

**Closure: accepted.**
