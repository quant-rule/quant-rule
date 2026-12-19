# Independent Code and Security Re-Review — WP0–WP6 Remediation

- Date: 2026-12-19 (UTC)
- Role: Fresh-context independent code/security review subagent re-review (not an external human security auditor)
- Worktree: `/home/zantgo/Proyectos/quant-rule--wp6-verification`
- Branch: `feat/wp6-verification`, uncommitted remediation changes on top of `3b32595a`
- Scope: re-review of the uncommitted `git diff` against findings F1–F6 in `docs/reports/2026-12-19/independent-code-security-review.md`, including strategy-selection validation, `TradingCalendar` canonical tokens and panel metadata handling, context/evaluator state validation, fail-closed verdict controls, model-contracts evidence checker hardening, and WP5 closure-record corrections.
- Only file written: `docs/reports/2026-12-19/independent-code-security-re-review.md` (this report).

## 1. Independence and limitations

- This is a fresh-context subagent re-review, not an external human security audit or independent external model validation.
- No code, registry, protocol, existing documentation, or external service was modified. Only this report was written.
- I did not run `tools/gate.sh`, the composed tier, the multi-host tier, a live PostgreSQL migration/rollback, or an external service; those remain unverified here.
- I did not recompute evaluator outcomes or backtests from raw data. Findings are based on the current diff, static inspection, and targeted tests run with `CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--wp6-verification/target`.
- I did not independently verify human authorship of recorded instructions.

## 2. Commands and evidence

| Check | Command / method | Observed result |
|---|---|---|
| Working tree / diff | `git status --short --branch`, `git diff --stat`, `git diff --name-only`, `git diff --numstat`, `git diff --check` | 27 modified files plus 4 untracked source/test files; no whitespace errors. |
| Formatting | `cargo fmt --all -- --check` | Exit 0 (clean). |
| Governance check | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Evidence selection tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-evidence-service --test runs_multi_model` | 7 passed, 0 failed |
| Evidence governance tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-evidence-service --test governance` | 6 passed, 0 failed |
| Existing run tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-evidence-service --test runs` | 26 passed, 0 failed |
| Stage selection tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-evidence-service --test stages` | 22 passed, 0 failed |
| Panel session-calendar test | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-app --test report_spec_isolation` | 2 passed, 0 failed |
| Calendar token tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-model --lib calendar` | 5 passed, 0 failed |
| Model-contract checker tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-governance model_contracts` | 3 passed, 0 failed |
| Governance validation tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-governance --lib validation` | 22 passed, 0 failed |
| Claim evaluator tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-governance --lib model_claim` | 36 passed, 0 failed |
| Model prediction tests | `CARGO_TARGET_DIR=... cargo test -q -p quantrule-governance --lib model_prediction` | 16 passed, 0 failed |
| Closure-record reconciliation | Python JSON check over `config/research/PROGRAM-2026-12-17-01/claims.json` and all 15 protocols | 150 premise cells; all 15 protocols have 10 cells and `outcome_summary` summing to 10; trend protocol has per-cell `status`/`verdict`/`outcome`/`final_disposition` and summary `fail: 10`. |
| Relationship reconciliation | Python JSON check over `docs/registry/claim-relationships.json` and `docs/registry/validation.json` | 447 entries match 447 claim IDs; condition counts now match the validator addendum (294 no-accepted + 131 mechanical + 2 development-screen no-edge + 10 mismatch + 2 overlap + 4 evaluator-stop + 2 accepted-baseline + 2 superseded); 5 unique evidence files exist. |

### Finding-by-finding verification

| Finding | Disposition | Evidence |
|---|---|---|
| **F1** baseline gate bypass | **Fixed** | `routes/strategy_selection.rs:20-124` now fails closed on missing/malformed strategy files, rejects legacy strategy + `run.json.models`, requires v12 selection, validates exact baseline map contents, and rejects baseline path tokens. `routes/runs/submit.rs:151-179` requires `require_accepted_model_baselines` for every v12 selection (single- and multi-model) and rejects `run.json.models` without a v12 selection. `routes/stages.rs:384-395, 436-447` applies the same accepted-baseline check to single- and multi-model strategy stages. New/changed tests (`tests/runs_multi_model.rs`, `tests/runs_support/mod.rs`, `tests/stage_cases/selection.rs`) cover accepted multi-model, legacy strategy rejection, missing strategy rejection, single-model unknown baseline rejection, accepted single-model baseline, missing/unknown/mismatched multi-model baselines. All 7 `runs_multi_model` tests and 22 `stages` tests pass. |
| **F2** session-calendar token/provenance | **Fixed** | `TradingCalendar::canonical_token`/`matches_token` and `UTC_24X7_TOKEN` added in `crates/quantrule-model/src/calendar.rs:14-164`; `DataConfig` uses `canonical_token()` (`config/data.rs:65`); `load_panel_series` uses `matches_token` (`stages/model.rs:222-229`); panel provenance uses `canonical_token()` (`artifact/model_bundle/provenance.rs:207-210`); docs updated; `report_spec_isolation` test passes and distinguishes matching `utc-24x7` from a mismatched weekly token. |
| **F3** strict context/evaluator state validation | **Fixed (with minor residual)** | New `checks/validation/context_state.rs` rejects missing/invalid legacy conditions, wrong types, mixing values and bounds, and min > max; `model_claim.rs:277-342` strictly parses state types; `interaction.rs:249-540` strictly parses clauses and requires a condition; `model_prediction/eval_body.inc:55-171` strictly parses state gates; negative tests added in `validation_tests.rs`, `model_claim/tests/gates.rs`, and `model_prediction/tests.rs`. Residual direct-evaluator gap noted as Minor M1 below. |
| **F4** missing bounds/controls fail closed | **Fixed (with minor behavioral note)** | `interaction.rs:155-190` and `verdict.rs:44-68` use `is_some_and` for required bounds; `verdict.rs:135-138` requires a present `random_p` control for campaign verdicts; negative tests in `model_claim/tests/gates.rs` cover missing lower/upper bounds and missing/weak controls. All tests pass. Minor consequence noted as M2. |
| **F5** checker scope/condition/path hardening | **Fixed** | `model_contracts.rs:58-80, 694-736` validates scope partitions joined by `+`, documented condition vocabulary, canonicalizes `root`, `docs/`, and resolved evidence paths, rejects symlink escape outside `docs/`, and adds negative/symlink tests. `check --all` and 3 checker tests pass. |
| **F6** closure records | **Fixed** | `trend-protocol.json` now has per-cell `status`/`verdict`/`outcome`/`final_disposition` and `outcome_summary` (10 fail); validator report has a dated addendum with corrected counts and historical snapshot note; trend-wave wording now names `CLM-0237`/`CLM-0238` vs remaining trend claims accurately. Reconciliation confirms 150 premises and 447 relationships remain consistent. |

### F1 boundary note (app loader vs public paths)

- All public submission paths remain protected: `/runs` (`routes/runs/submit.rs`), `/research/runs/{id}/submit` (`routes/research/create.rs:239` calls `submit_validated_pipeline`), `/research/governance/probes/{id}/execute` (`routes/governance.rs:440` calls `submit_validated_pipeline`), and stage submissions (`routes/stages.rs`) now use the fail-closed selection parser and accepted-baseline check. No direct public HTTP bypass remains.
- The app `RunConfig` loader (`crates/quantrule-app/src/config/selection.rs:173-212`) does **not** itself reject a legacy strategy combined with `run.json.models`, and does **not** check the accepted-baseline ledger; it only checks `model_id` membership in `models` and, when a v12 strategy has a non-empty `model_selection`, agreement with the strategy selection. Accepted-baseline enforcement is an evidence-service submission/stage control, not an app-config-loader invariant. A non-evidence caller using the app library directly, or a pre-existing queued run row created before this remediation, could still reach the worker with a legacy strategy + `models` config; the worker's `bundle_model_selection` does not independently reject that shape. This is not a reachable public submission bypass in the reviewed server paths, but it is worth documenting as a defense-in-depth boundary assumption (or duplicating the check in the worker/app loader later).

## 3. Findings

### Critical / Major

None. F1 and F2 are remediated, and no remaining public submission-path bypass or panel calendar fail-open was found.

### Minor

- **M1 (Minor) — Direct evaluator CLI still permits an event state filter with no condition as a no-op.** `crates/quantrule-governance/src/improvement/model_claim.rs:69-80` builds `EventStateFilter` whenever `state_column` is present, and `event_state_matches` at `:766-780` uses `is_none_or` for values/min/max, so a claim containing only `state_column` (or malformed/mixed direct-JSON state fields not rejected by `load_claim`) matches every finite reading value. `load_claim` at `:277-342` validates types but does not require at least one condition or reject `state_values` mixed with bounds/min>max. Governance `event_state`/`context_state` validation rejects this in the registry, so normal registered claims are safe, but `qr-governance improvement model-claim --claims <path>` can be invoked with an unvalidated custom claims file. Recommended hardening: enforce the same presence/mixing/range checks in `load_claim` (or reject event state filters lacking a condition), and align the numeric type rules (validation accepts numeric floats for `state_values` while `load_claim` and `load_state_gate` require integers).

- **M2 (Minor) — Non-event claims cannot pass `campaign_verdict` after the F4 fail-closed change.** `crates/quantrule-governance/src/improvement/model_claim/verdict.rs:135-138` now requires `effect.random_p.is_some()` for every claim, but `effect_for` hard-codes `random_p: None` for both non-event risk and non-event indicator branches (`crates/quantrule-governance/src/improvement/model_claim.rs:880,920`). The change is fail-closed (no false pass) and the synthetic `model_claim/tests/gates.rs` test supplies a `random_p`, but actual indicator magnitude/risk claims evaluated through `effect_for` will always receive `campaign_verdict = "fail"` even with passing bounds. Recommended: either compute a deterministic randomization control for non-event paths or explicitly document/return an unsupported/insufficient reason so the behavior is intentional and tested end-to-end.

- **M3 (Minor) — Domain and cross-asset provenance still record `TradingCalendar` via Rust `Debug`.** `crates/quantrule-app/src/artifact/model_bundle/bundle.rs:539,725` emit `"session": format!("{:?}", config.data.session)` in `canonical_input`, while canonical metadata and panel provenance now use `canonical_token()` (`config/data.rs:65`, `artifact/model_bundle/provenance.rs:209`). This is a remaining unstable-representation inconsistency in artifact provenance (fail-closed/read-only metadata, not a bypass). Recommended: use `canonical_token()` there too, or record why the legacy representation is intentionally frozen for existing artifact bytes.

## 4. Verdict

**Approve.**

The remediation closes F1–F6 as stated: all public run/research/probe/stage submission paths now fail closed on missing/malformed/legacy strategy selections, require accepted model baselines for every v12 selection (single- and multi-model), and reject legacy strategy + `run.json.models`; panel session-calendar comparison/provenance uses stable canonical tokens with a passing end-to-end test; context and evaluator state parsing and verdict bounds/controls fail closed with negative tests; the model-contracts checker validates scope/condition vocabulary and symlink-contained `docs/` evidence paths; and the WP5 closure records reconcile with the validator addendum. The remaining M1–M3 items are non-blocking hardening/consistency notes and do not create a public security bypass or claim-acceptance path.
