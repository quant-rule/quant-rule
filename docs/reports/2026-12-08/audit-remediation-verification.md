# Audit Remediation — Independent Verification

- Date: 2026-12-08 (UTC)
- Work item: full-project audit remediation (#1570, PR #1571)
- Audit: [`docs/audits/2026-12-07/full-project-audit.md`](../../audits/2026-12-07/full-project-audit.md)
- Plan: [`docs/execution-plans/2026-12-07/audit-remediation.md`](../../execution-plans/2026-12-07/audit-remediation.md)
- Merge commit: `488412b5` (`main`, 2026-12-08)
- Verifier: Improvement Verifier (separate AI agent; not the Auditor, the Planner, or a human reviewer)
- Claim type: Behaviour Claim
- Decision: **closure not accepted**; 27 findings `Verified`, 6 remain `Fixed`

## 1. Scope and independence

The pass checks the merged PR #1571 against every finding in the 2026-12-07
full-project audit, with emphasis on the Critical/Major evidence boundaries and
on whether each fix carries a regression guard that exercises the defect. It
reads the merged diff, the audit, the plan, the model validation record, and the
AI transparency log. It edits only the audit status cells and addendum, the plan
verification cells, and this record; it changes no code, test, fixture,
configuration, migration, CI file, or changelog, and it does not commit, push,
or open a pull request.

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
| `git branch --contains 488412b5` | `main`; `origin/main` is `488412b5` |
| `tools/gate.sh` | `gate passed: full` (fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance checks) |
| `cargo test --workspace --no-fail-fast` (after the gate) | 3,993 passed, 0 failed, 53 ignored (211 test targets) |
| `qr-governance contract check` | `contract ok: 98 commands, 131 views, 48 errors` |
| `cd apps/web && bun install --frozen-lockfile` | 54 packages installed |
| `bun run check` | 0 errors, 0 warnings |
| `bun test` | 301 passed, 0 failed (46 files, 6,085 expect calls) |
| `bun run build` | Built; the only output is Vite's chunk-size advisory |
| `bun run e2e` (Chromium) | 160 passed, 1 skipped (2.2m) |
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
| AUD-2026-12-07-08 | **Fixed** | The fix `{#key selected}` is present, but no test changes the simulation hash from A to B; the adjacent deferred-detail test unmounts through the list, so it does not exercise the mounted-id change. |
| AUD-2026-12-07-09 | Verified | The Research erase action opens a typed dialog; the E2E asserts Cancel, the disabled button, and the typed id, and the full E2E suite passed. |
| AUD-2026-12-07-10 | **Fixed** | The three panels reset local state on `scopeRevision`/profile change, but no test fills a form or selection in A and asserts it is cleared in B. |
| AUD-2026-12-07-11 | **Fixed** | The route publishes `links.iterations_used` and the browser no longer clamps, but no test covers more than ten runs or the over-cap state. |
| AUD-2026-12-07-12 | Verified | `recordOrder.ts` sorts by `data_version`/`pack_id`, its unit test uses reversed input, and both panels call it. |
| AUD-2026-12-07-13 | Verified | All four completion scripts list command options; `every_shell_script_lists_command_options` exercises `--limit`, `--status`, and `--note`. |
| AUD-2026-12-07-14 | Verified | `parseHash` catches a malformed escape and keeps the literal segment; a unit test covers `#/runs/%`. |
| AUD-2026-12-07-15 | **Fixed** | The `openGeneration` guard is present, but no test delays dataset A and opens B. |
| AUD-2026-12-07-16 | **Fixed** | `PacksPanel` now uses `useRecordRoute("packs", …)`, but no test changes the pack route from A to B. |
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
| AUD-2026-12-07-30 | **Fixed** | Breadth is computed outside the own-return branch, but the new test's flat instrument has an own return of `Some(0.0)`, so the pre-fix `if let Some(own)` still computed breadth and the test passes before the fix. |
| AUD-2026-12-07-31 | Verified | `money_flow` returns `None` for a zero-range bar; `a_zero_range_bar_leaves_money_flow_unavailable` asserts `ad_line` and `cmf` are unavailable. |
| AUD-2026-12-07-32 | Verified | `set_readings`/`set_readings_default` rebuild `role_pairs`; `a_reading_override_rebuilds_the_ema_pairs` asserts `[(3,5),(5,8),(3,8)]`. |
| AUD-2026-12-07-33 | Verified | `verification.json` now points at the row test, and `signal_breakout_retest_hold_row_contract` asserts the record, availability, one occurrence, determinism, and prefix causality with compression enabled. |

The finding statuses in the audit record were updated to match this table:
27 `Verified` and 6 `Fixed`.

## 4. Regression-guard exceptions

The six findings left `Fixed` have the fix in the merged tree but not the
regression guard the audit's Verification column names:

- **AUD-08** — the `{#key selected}` remount is correct, but the only related
  E2E opens A, returns to the list, then opens B; it does not change the hash
  from `#/simulation/A` to `#/simulation/B` while the detail is mounted.
- **AUD-10** — the three panels reset local state in an `$effect`, but no test
  fills a Research form, a Pack selection, or an Operations verification in
  profile A and asserts the reset in profile B; the existing profile-scope test
  covers rows and registries.
- **AUD-11** — the server publishes `iterations_used` and the browser renders an
  over-cap notice, but no test creates more than ten runs or asserts `12 / 5`;
  the shell fixture hand-writes the field.
- **AUD-15** — `openGeneration` guards a stale dataset open, but no test delays A
  and then opens B.
- **AUD-16** — the pack panel follows the record route, but no test changes the
  pack hash from A to B.
- **AUD-30** — the new test is not a fail-before guard. Its flat instrument has
  `own = Some(0.0)` at the asserted bar, so the old `if let Some(own)` branch
  computed breadth and the test passes on `488412b5~1`. A guard needs an
  unavailable own return (for example, a missing prior bar or a zero ATR).

This is not a claim that the fixes are wrong; code review confirms each one.
It is a claim that the audit workflow's regression-guard green criterion is not
met for these six findings.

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
- The browser E2E suite was run and passed, but it does not contain tests for the
  six guard exceptions above.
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
- A future release note that cites this audit will fail the `release-audit`
  checker while the three Major findings (AUD-08, AUD-10, AUD-11) remain
  `Fixed`; that is the gate doing its job, not a defect in this record.
- Other local task branches (`docs/audit-full-project`, `fix/wp1-erase-fencing`,
  `fix/wp2-chart-marks`, `fix/wp4a-email-claim`, `test/wp3-client-parity`) remain;
  they are unrelated to PR #1571 and none is published on origin.

## 7. Decision

Closure is **not accepted** for AUD-08, AUD-10, AUD-11, AUD-15, AUD-16, and
AUD-30. The other 27 findings are `Verified`. The audit remains `Published`; the
plan remains `In Review` because its acceptance criteria require every Critical
and Major finding to be `Verified` and every fix to carry a regression guard.
The six findings return for regression-test remediation only; no product fix is
requested. The model behavior is not re-opened by this record.

No code, test, fixture, configuration, migration, CI file, or changelog was
changed by this verification, and nothing was committed, pushed, or opened as a
pull request.

**Closure: not accepted.**
