# Volume Profile and Fibonacci Remediation — Independent Quant Validator Revalidation

- Date: 2026-12-28 (UTC)
- Model: `model:price-core@2026-12-31`
- Registry: `2026-12-30.1`
- Edition context: new frozen edition superseding `model:price-core@2026-12-30` / registry `2026-12-29.2`; 88 indicators, 187 active events, 464 validation claims (was 462), 166 fixed parameters. Prior editions and historical baselines remain preserved.
- Plan: [`volume-profile-fibonacci-remediation.md`](../../execution-plans/2026-12-28/volume-profile-fibonacci-remediation.md)
- Audit: [`volume-profile-fibonacci-remediation-audit.md`](../../audits/2026-12-28/volume-profile-fibonacci-remediation-audit.md)
- AI log: [`volume-profile-fibonacci-remediation.md`](../../ai-transparency-log/2026-12-28/volume-profile-fibonacci-remediation.md)
- Claim type: Behaviour Claim
- Validator: separate read-only Quant Validator / Code Reviewer subagent session (DeepSeek V4.1 Flash 1214). This is a separate session from the implementation session but the same model family; it is **not** a human independent review or a separate-model review. Only this report file was written by the validator.
- Worktree / branch: `/home/zantgo/Proyectos/quant-rule--volume-profile-fibonacci-remediation` / `fix/volume-profile-fibonacci-remediation`, HEAD `92f88b31340d67b9feba03618f4448f8df05b760`.

## Scope

Validated the F-01..F-06 remediation of the merged volume-profile / Fibonacci overhaul:

- F-03: Fibonacci event state scoped by `fib_leg_ids` instead of `(low, high, direction)` values, including band re-arm, reaction/break episode reset, and invalidation-per-leg behavior.
- F-04: same-session session-scoped profile events using internal `profile_session_ids`, with Option A for `signal.profile_session_va_acceptance` (consecutive closes beyond the same session VAH/VAL side within one session, no prior inside close; rolling acceptance unchanged).
- F-02: appended indicator claims `CLM-0463` (`volume_profile`) and `CLM-0464` (`fibonacci`) with contract records and claim relationships, preserving existing claims.
- F-05: added edge/causality/determinism tests, evidence-map remapping, and fixture regeneration.
- F-06 and edition pins: new dated `2026-12-31` contracts, corrected docs, current-edition pins, golden lock, generated matrices/registry, and verification that no stale current-edition references remain outside historical records.
- F-01: this separate-session reproduction with the same-model-family limitation disclosed.

No strategy rule, backtest result, validation partition, edge claim, or baseline acceptance was evaluated or accepted.

## Snapshot and concurrent-work note

The working tree was being edited by the implementation session during the start of validation. At initial inspection there were 56 tracked modifications and two untracked entries (new test file and `docs/model/2026-12-31/`). At 17:46 local (16:46 UTC) three additional tracked edits appeared: `crates/quantrule-evidence-service/src/model_catalog.rs`, `crates/quantrule-evidence-service/tests/models.rs`, and `crates/quantrule-governance/src/claims/tests.rs`; all three are simple claim-count pin updates from 462 to 464. Those diffs were reviewed and are consistent with the 464-claim registry. The validation commands below ran after those updates; the worktree snapshot is not immutable and should be re-checked if further edits occur before merge.

## Commands run and observed results

Cargo commands used `CARGO_TARGET_DIR="$PWD/target/gate"` to keep the target directory inside this worktree per `tools/gate.sh` isolation.

| Check | Command | Observed result |
|---|---|---|
| Git state / scope | `git status --short --branch`, `git diff --stat HEAD` | Branch `fix/volume-profile-fibonacci-remediation`, HEAD `92f88b31`; 59 tracked files modified and 2 untracked entries at final inspection; diff limited to model remediation, tests, fixtures, registry/generated artifacts, docs, and edition pins. |
| Required focused tests | `cargo test -q -p quantrule-model --test volume_profile_fibonacci_remediation --test volume_profile_fibonacci_contract --test profile_fibonacci_extended` | Passed: 10 + 9 + 4 = 23 tests passed, 0 failed (order printed by cargo: 4 extended, 9 contract, 10 remediation). |
| Required unit filter | `cargo test -q -p quantrule-model --lib profile_fib_extended` | Passed: 37 passed, 0 failed, 682 filtered out. |
| Requested governance command (exact form) | `cargo test -q -p quantrule-governance -- check --all` | **Failed as written**: exit 101, `error: Unrecognized option: 'all'` (the `cargo test` harness rejects `--all`; this is not the CLI governance checker invocation). |
| Governance checker (correct invocation) | `cargo run -q -p quantrule-governance -- check --all` | Passed: `governance check ok`. |
| Governance unit tests | `cargo test -q -p quantrule-governance --lib` | Passed: 512 passed, 0 failed. |
| Full model crate tests | `cargo test -q -p quantrule-model` | Passed: 719 library tests plus all integration/doc suites; only intentionally ignored tests skipped (fixture regeneration, benchmark, and other ignored fixtures). |
| Fixture/causality/contract suites | `cargo test -q -p quantrule-model --test event_validation --test per_row_extended_session_events --test domain_properties --test extended_readings_golden --test profile_session_golden` | Passed: 4, 9, 4, 95, and 1 passed respectively; 0 failed; intentionally ignored regeneration/other items skipped. |
| Formatting | `cargo fmt --all -- --check` | Clean. |
| Claim/registry checks | `jq`, `git diff --numstat HEAD -- docs/registry/validation.json`, `sha256sum` | `docs/registry/validation.json` has 464 claims (HEAD had 462) and the diff is 88 additions / 0 deletions (append-only at the end). New claims `CLM-0463`, `CLM-0464` are history seq 1, date 2026-12-28, `predictive_status: pending`, `trust_grade: null`, `acceptance_status: not_accepted`, `validation_results: []`. Validation file SHA-256 `8c458eac3fe76ebe4d081d67e9d0d42e58e23ae6d2c32f2cbd2becc70272942b` matches the `config/research/PROGRAM-2026-12-17-01/program.json` pin. |
| Golden fixture diff | `git show HEAD:crates/quantrule-model/tests/fixtures/extended_events_golden.csv` vs working file, compared with `sort`/`comm`/`awk` excluding the generated row-index column | 2227 -> 2261 data rows (+34), zero removed or modified events; all added rows are event code 185 (`signal.profile_session_va_acceptance`); non-185 rows are identical in order and values. Header unchanged. No reading golden fixture changed. |
| Registry/contracts inspection | `jq` on `docs/registry/indicators.json`, `contracts.json`, `validation.json`; `git diff HEAD` | Registry `2026-12-30.1`; indicator revisions `volume_profile` 3->4 and `fibonacci` 2->3; event revisions/formulas updated for 149, 183, 184, 185, 187, 188, 189, 190; contracts/relationships version updated; new claim contracts/relationships appended. See Defect D-01 for event 191. |
| Stale current-edition scan | `rg` for `2026-12-30`, `2026-12-29.2`, `2026-12-31`, `2026-12-30.1` across `crates/`, `config/`, `docs/` | No stale current-edition pins found in current code/config/docs; remaining old-edition references are historical (old dated docs, old reports/logs, previous-claim records, and historical comments). |
| Documentation/contracts | Review of new `docs/model/2026-12-31/{price-core,volume-profile-fibonacci}.md`, `docs/model/README.md`, registry/history/living docs, CHANGELOG | New dated contracts exist; `fiber_confluence_atr` typo corrected in the new volume-profile/Fibonacci contract; old `2026-12-30` contracts untouched; line limits respected (`price-core.md` 330 lines, `volume-profile-fibonacci.md` 237 lines); CHANGELOG Unreleased entry present. |

## Code and diff findings

### F-03 Fibonacci leg identity — correct

`crates/quantrule-model/src/events/extended/fibonacci.rs` now tracks `previous_leg_id` and `previous_active`, stores `leg_id` on each `OpenTest`, clears open episodes and band occupancy on a new active leg (`!previous_active || previous_leg_id != current_leg_id`), clears on invalidation state, and only uses previous-bar band levels when `previous_same_leg` is true. `LegTracker` assigns monotonically increasing IDs, so equal-price replacement legs are distinct identities. The invalidation branch emits once per leg identity and resets state; reaction/break episodes are cancelled by invalidation or supersession. Code is pure, causal, deterministic, and uses no unordered-iteration-dependent data. No `unwrap`/`expect` in library code introduced; new tests cover supersession, equal-level replacement, invalidation-per-leg, break suppression, and reaction-window expiry.

### F-04 session-boundary profile events — correct

`crates/quantrule-model/src/readings/extended/profile.rs` populates internal `session_ids` from the existing session ranges; `ExtendedReadings` exposes only `pub(crate)` `profile_session_ids` and the engine propagates it. `crates/quantrule-model/src/events/extended/profile.rs` adds `same_session_as_previous` and gates:

- `level.profile_session_poc_test` re-arm using same-session previous bar;
- `level.profile_session_va_break` requiring both bars in the same session;
- `signal.profile_session_va_acceptance` via `session_profile_acceptance`, which requires `bars` consecutive closes beyond the current side within the same `profile_session_ids` and has no prior inside-close requirement (Option A);
- rolling `profile_acceptance` / `signal.profile_va_acceptance` retains its prior inside-close rule.

`profile_session_ids` is internal and does not add a published output column. Tests cover session-boundary non-emission, session POC re-arm, Option A no-inside-close emission, non-span across sessions, and causality/determinism prefix+mutation checks.

### F-02 claims — correct

Existing `CLM-0000`..`CLM-0462` are byte-identical (validation.json diff is append-only, 88 additions / 0 deletions). `CLM-0463` and `CLM-0464` are appended with typed definitions, matching contract records, claim relationships, valid `definition_sha256` values (governance checks pass), and remain `pending` / `not_accepted` / `trust_grade: null`. No existing claim history or status was changed.

### F-05 tests/evidence/fixtures — substantially correct

New regression tests exist in `crates/quantrule-model/tests/volume_profile_fibonacci_remediation.rs` (10) and `crates/quantrule-model/src/events/extended/tests/profile_fib_extended.rs` (10 new focused tests), covering ties, exact naked-POC boundary, gap-through, same-bar multi-touch determinism, partial/insufficient sessions, retention eviction, session resets, Option A, Fibonacci supersession/invalidation, break suppression, reaction window expiry, and causality. `crates/quantrule-governance/src/verification/{build.rs,evidence.rs,evidence/events.rs}` now maps substantive tests into causality/determinism/golden classes and the new event rows; generated `verification.json` reflects this and `check --all` passes. Fixture diff contains only the +34 code-185 events expected from Option A and no reading changes.

### F-06 docs and edition pins — correct

New dated contracts under `docs/model/2026-12-31/` correct the typo and document the session/leg rules; `docs/model/2026-12-30/` history is untouched. Current-edition pins are updated across configs, README/manual/architecture/roles/workflows/templates, simulation criteria/fixtures, model-service expectations/oracle, `REGISTRY_VERSION`, registry/contracts/relationships versions, golden lock, and claim-count assertions. Remaining old-edition mentions are historical (prior dated docs, prior reports/logs, prior claim records, and historical descriptive comments). `README.md`'s current-model paragraph still enumerates the previous edition's additions without explicitly naming the 2026-12-31 remediation (cosmetic completeness only; the edition pin is current).

## Defects and residual risks

### D-01 (non-blocking, contract/registry drift): `level.fib_confluence_test` (code 191) registry entry not updated for the leg-identity behavior change

The code change in `fibonacci.rs` also changes event 191 behavior for equal-value replacement legs (band occupancy is now scoped by leg identity via `previous_same_leg` instead of the old value key), and the new `2026-12-31` contract says "Band-entry tests ... are scoped to the confirmed primary leg identity." However:

- `docs/registry/indicators.json` still has the old formula ("bar range intersects the nearest confluence cluster within test_atr*ATR on entering the band; one event per band entry") and `implementation_revision: "1"` for `level.fib_confluence_test`;
- `docs/registry/contracts.json` event 191 still has `source_version: docs/registry/indicators.json@2026-12-29.2` and the old trigger;
- generated `docs/model/2026-11-06/event-verification.md` row 191 mirrors the old formula (its test list was regenerated, but formula remains old);
- the new contract's event table row 191 does not explicitly say "within one confirmed leg" although section 3.6 does.

No test fails and no runtime behavior is wrong; this is a contract/registry completeness inconsistency (R-10 coherence and the F-02/F-06 intent). Recommend bumping `implementation_revision` and updating the formula/trigger/source version for event 191 (and regenerating contracts/verification matrix) before merge, or explicitly recording why 191 is exempt.

### O-01 (minor, non-blocking): non-semantic Unicode normalization in generated registry files

`docs/registry/indicators.json` and `docs/registry/contracts.json` change `\u2014` / `\u00b1` escapes to literal UTF-8 characters in unrelated pre-existing records (3 level-event claims in indicators; 4 RSI divergence event triggers in contracts). JSON string values are semantically identical, but this touches historical trigger text bytes outside the remediation scope and adds diff noise. Recommend using a consistent serializer for registry writes or accepting as cosmetic.

### P-01 (process, non-blocking for model correctness): verification records not yet updated

The original `docs/execution-plans/2026-12-28/volume-profile-fibonacci.md` rows V-29 and V-39 are still `Partial` / `Pending`, and the remediation plan verification table still shows `Pending` except R-04 as of this snapshot. R-24/R-32/R-33 and the plan closure update remain for the orchestrator after this record; the implementation AI log presently says full gate/independent validation will be recorded after their runs. This is expected sequencing, not a code defect.

### R-01 (residual interpretation ambiguity, non-blocking): session VA acceptance boundary reference

`session_profile_acceptance` compares each consecutive close against that bar's own developing session VAH/VAL on the same side rather than requiring one identical numeric boundary value across the window. This agrees with the rolling acceptance pattern and the contract's "same session VAH/VAL side" wording, but the registry formula says "same session VAH/VAL boundary". Confirm intended semantics or tighten wording in the contract/registry.

## Limitations

- Same-model-family separate subagent session, not human or separate-model independent review; F-01 is only partially independent under the audit's definition and a human acceptance/waiver decision remains.
- Did not run `tools/gate.sh`, clippy, rustdoc, web/bun checks, composed/multi-host/HA tiers, or the service crates' full test suites independently; those remain engineering verification. Ran the full `quantrule-model` crate suite, governance library tests, `check --all`, focused tests, and formatting check.
- Did not independently regenerate golden fixtures; verified the committed fixture diff against HEAD analytically. Fixture regeneration test is `#[ignore]` and was not run.
- Did not evaluate predictive performance, statistics, or any strategy/edge/baseline claim; none are claimed by this remediation.
- Concurrent edits by the implementation session occurred during validation (three claim-count test pins); the exact worktree snapshot is HEAD `92f88b31` plus the working-tree changes as of this record. Re-run focused checks if further edits are made.

## Claim status and acceptance boundary

- `CLM-0463` (`volume_profile`, context, target `CLM-0163`, `composite_poc_distance_atr` state lift): `pending`; `not_accepted`; `trust_grade: null`.
- `CLM-0464` (`fibonacci`, direction, `fib_direction`): `pending`; `not_accepted`; `trust_grade: null`.
- All existing claims `CLM-0000`..`CLM-0462` unchanged; no predictive status, acceptance status, baseline, or edge claim changed.
- No edge, profitability, or baseline claim is made. No validation or confirmation partition was opened.

## Verdict

No blocking behavioral defect found in the F-03 Fibonacci leg-identity fix, the F-04 session-boundary/Option A fix, the appended claims, the fixture change, or the current-edition pins in the inspected snapshot. One non-blocking contract/registry drift remains for event `level.fib_confluence_test` (code 191) and should be corrected before merge or explicitly justified; minor generated-file Unicode churn and process/documentation follow-ups are recorded above. Approval and acceptance remain human-owned.

## Follow-up addendum — D-01 verification (2026-12-28 UTC, read-only)

Rechecked the D-01 fix in the same worktree/branch (HEAD `92f88b31` plus working-tree changes); only this report file was edited by the validator.

- **D-01 resolved:** `docs/registry/indicators.json` now gives `level.fib_confluence_test` (code 191) the leg-scoped formula ("...on entering the band within one confirmed leg; one event per band entry; re-arms after leaving or on a new leg identity") and `implementation_revision: "2"`. `docs/registry/contracts.json` event 191 trigger matches and its `source_version` is `docs/registry/indicators.json@2026-12-30.1`. `docs/model/2026-11-06/event-verification.md` row 191 now carries the updated formula, and the `2026-12-31` contract table row 191 states "within one confirmed leg; re-arms after leaving or on a new leg identity". Registry, contracts, relationships, and verification remain version `2026-12-30.1`; golden lock remains `model:price-core@2026-12-31` / `sha256:1b3f3838…`.
- **O-01 also cleared:** the unrelated `\u2014` / `\u00b1` escape-normalization diff in `docs/registry/indicators.json` and `docs/registry/contracts.json` is gone; the `indicators.json` diff now contains only the registry version, the two indicator revisions, and the nine changed event formulas/revisions (149, 183, 184, 185, 187, 188, 189, 190, 191).
- **No new drift found:** `docs/registry/validation.json` remains 464 claims with an append-only 88-addition / 0-deletion diff and the same SHA-256 (`8c458eac…`) as before; `extended_events_golden.csv` hash is unchanged (`68cc53d8…`); no source or test change beyond the previously reviewed set was introduced by the registry fix.
- **Re-run commands:** `CARGO_TARGET_DIR="$PWD/target/gate" cargo run -q -p quantrule-governance -- check --all` -> `governance check ok`; `cargo test -q -p quantrule-model --test volume_profile_fibonacci_remediation --test volume_profile_fibonacci_contract --test profile_fibonacci_extended` -> 10 + 9 + 4 passed, 0 failed; `cargo test -q -p quantrule-model --lib profile_fib_extended` -> 37 passed, 0 failed, 682 filtered out.
- **Full gate:** the implementation session reports `tools/gate.sh` passed (`gate passed: full`); this was not independently rerun by the validator in this read-only pass.
- **Outstanding non-blocking items:** P-01 (plan verification rows/closure records) and R-01 (session VA acceptance boundary wording) remain as previously recorded. No blocking defect remains.

## Second addendum — R-01 and P-01 final status (2026-12-28 UTC, read-only)

Rechecked the final wording and verification-record updates in the same worktree/branch; only this report file was edited by the validator.

- **R-01 resolved:** `docs/registry/indicators.json` event 185 (`signal.profile_session_va_acceptance`) and `docs/registry/contracts.json` code 185 trigger now state "two consecutive closes beyond the same side (above VAH or below VAL) of each bar's developing session value area within one developing session; available on the second close"; `implementation_revision` remains `"2"` and contract `source_version` is `2026-12-30.1`. The `2026-12-31` contract (body and event table row 185) and generated `event-verification.md` row 185 match the clarified semantics. No old "same session VAH/VAL boundary" wording remains for event 185.
- **P-01 resolved:** `docs/execution-plans/2026-12-28/volume-profile-fibonacci-remediation.md` verification rows R-01..R-37 are filled with observed evidence and reviewer/date (R-34 and R-35 remain `Pending` only because PR/approval and post-merge cleanup gates have not occurred yet); `docs/execution-plans/2026-12-28/volume-profile-fibonacci.md` V-29 and V-39 are now `Pass` with references to this report and the same-model-family limitation disclosed.
- **No new drift:** `docs/registry/validation.json` remains 464 claims with the same 88/0 append-only diff and SHA-256 (`8c458eac…`); fixture SHA-256 unchanged (`68cc53d8…`); versions remain `2026-12-30.1`, golden lock `model:price-core@2026-12-31` / `sha256:1b3f3838…`; no Unicode escape churn; indicators/contracts numstat unchanged apart from the event 185 wording update.
- **Re-run checks:** `CARGO_TARGET_DIR="$PWD/target/gate" cargo run -q -p quantrule-governance -- check --all` -> `governance check ok`; focused model tests 10 + 9 + 4 passed, 0 failed; `profile_fib_extended` 37 passed, 0 failed. The implementation session reports `tools/gate.sh` printed `gate passed: full` after the final update (not independently rerun by the validator).
- **Final status:** no blocking defect remains; claims remain pending and no edge/baseline claim is made. Human acceptance and Git approval gates remain.
