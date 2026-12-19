# Independent Code and Security Review — WP0–WP6 Multi-Model Implementation

- Date: 2026-12-19 (UTC)
- Role: Fresh-context independent code/security review subagent (not an external human security auditor)
- Worktree: `/home/zantgo/Proyectos/quant-rule--wp6-verification`
- Branch/commit: `feat/wp6-verification` at `3b32595a` (same commit as `main`), with untracked WP6 plan/AI-log files under `docs/execution-plans/2026-12-19/` and `docs/ai-transparency-log/2026-12-19/`
- Scope: merged WP0–WP6 implementation and governance changes through PRs #1720–#1737, with focus on:
  canonical data metadata and availability, panel staleness, domain compute isolation, multi-model worker orchestration and persistence, model-service scoped/override computation, probe execution, evaluation/claim/relationship checker changes, migration/rollback safety, and the WP5 final closure records.
- Only file written: `docs/reports/2026-12-19/independent-code-security-review.md` (this report).

## 1. Independence and limitations

- This is a fresh-context subagent review, not an external human security audit or independent external model validation. The work was performed independently of the authoring session, but it is not a separate human review.
- No source code, registry, protocol, existing documentation, or external service was modified. Only this report was written.
- I did not run the full `tools/gate.sh`, the composed tier, the multi-host tier, a live PostgreSQL migration/rollback, or any external service. Those checks remain unverified here.
- I reviewed the key code diffs for PRs #1723–#1737 and the listed closure records, and ran targeted unit/integration tests. I did not exhaustively audit every line of all 114 changed files.
- I did not recompute evaluator outcomes or backtests from raw data, and I did not produce a historical byte-for-byte `price-core` artifact hash comparison against a pre-WP build. The `price-core` conclusion below is based on code inspection and existing tests only.
- Human authorship of the recorded instruction `aprove proceed` was taken from the repository records and not independently verified.

## 2. Commands and evidence

| Check | Command / method | Observed result |
|---|---|---|
| Repository state | `git status --short --branch`, `git log --oneline -30`, `git worktree list` | On `feat/wp6-verification` at `3b32595a`; `main` also at `3b32595a`; only untracked `docs/ai-transparency-log/2026-12-19/` and `docs/execution-plans/2026-12-19/`. |
| Governance check | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| Model-contract checker tests | `cargo test -q -p quantrule-governance model_contracts` | 2 passed, 0 failed (394 filtered) |
| Governance validation tests | `cargo test -q -p quantrule-governance --lib validation` | 21 passed, 0 failed |
| Claim evaluator tests | `cargo test -q -p quantrule-governance --lib model_claim` | 34 passed, 0 failed |
| Evidence governance routes | `cargo test -q -p quantrule-evidence-service --test governance` | 6 passed, 0 failed |
| Backtest worker tests (incl. multi-model) | `cargo test -q -p quantrule-backtest-service --test worker` | 66 passed, 0 failed |
| Model-service bundle tests | `cargo test -q -p quantrule-model-service --test bundle` | 5 passed, 0 failed |
| Model-bundle domain tests | `cargo test -q -p quantrule-app --lib artifact::model_bundle::domain_tests` | 10 passed, 0 failed |
| Claims inventory reconciliation | Python JSON check over `config/research/PROGRAM-2026-12-17-01/claims.json` | 150 unique premise cells; statuses: `retired_no_edge` 110, `retired_inconclusive` 3, `retired_pre_outcome_blocker` 21, `retired_claim_mismatch` 10, `retired_overlapping_evidence` 2, `retired_evaluator_stop` 4; `human_decision` present on exactly 37 cells; top status `closed_all_premises_resolved_no_accepted_claim`; closure/decision/strategy/Phase 7 references present. |
| Protocol reconciliation | Python JSON check over all 15 `*-protocol.json` files | Every protocol has 10 cells; the 14 remaining-wave protocols have `outcome_summary` summing to 10 and final closure fields; `trend-protocol.json` now has `status: closed_for_development` and final closure fields, but still has no `outcome_summary` or per-cell final disposition fields (see minor finding). |
| Validation registry immutability | `git diff --numstat main -- docs/registry/validation.json` | No output (zero diff): 447 claim records unchanged from `main`. |
| Claim relationships structure | Python JSON check over `docs/registry/claim-relationships.json` | 447 unique entries matching all 447 `validation.json` claim IDs; all `evidence_dependence` entries parse as `scope=...;condition=...;evidence=...`, 0 pending placeholders, all 5 referenced evidence paths exist; current condition counts are 294 `no_accepted_evidence_programme_closure_retired_or_untested`, 2 `development_screen_retired_no_edge`, 131 `development_screen_mechanical_outcome_retired_or_inconclusive`, 10 `human_approved_retired_claim_mismatch`, 2 `human_approved_retired_overlapping_evidence`, 4 `human_approved_retired_evaluator_stop`, 2 `accepted_baseline_model_validation`, 2 `superseded_claim_no_accepted_evidence`. |
| Queue payload boundary | Inspect `crates/quantrule-evidence-service/src/outbox.rs`, `crates/quantrule-runtime/src/queue.rs`, `crates/quantrule-service-api/src/run.rs`, `crates/quantrule-backtest-service/src/backtest/worker.rs` | Queue payload helper carries run id only; `run.requested`/`run.computed` messages carry no readings, events, claims, or evidence. `RunComputed.model_selection` is sent on the internal service HTTP route, not the queue, and contains only reference ids/digests/baseline refs. |
| Gateway/new route boundary | Inspect `crates/quantrule-gateway/src/server/proxy/{evidence,model}.rs`, `crates/quantrule-gateway/src/server/http.rs`, `crates/quantrule-evidence-service/src/routes/governance.rs` | Gateway validates profile ownership and injects `x-quantrule-profile`; `/research` is proxied and `/internal/v1` is never proxied (model proxy allows only `/model`). Probe execute route uses `request_profile` and profile-scoped probe, config, dataset, run, and experiment stores. |
| Migration/rollback inspection | Inspect `crates/quantrule-evidence-service/migrations/0039_run_model_selection.sql`, `migrations.rs`, `deploy/postgres/migration-ledger.json` | Migration 39 adds nullable `jsonb` column `runs.runs.model_selection` with `IF NOT EXISTS`, is registered in the migration list, and pinned in the ledger with checksum `4f34242c6b8a22b1`; additive change is compatible with the previous image reading/writing existing columns. No live PostgreSQL rollback was executed. |
| Frozen `price-core` inspection | Inspect `crates/quantrule-app/src/pipeline.rs` (`apply_model_config_gates`/`model_config_for_run`), `crates/quantrule-model/src/readings/extended.rs`, `timeframe/scoped.rs`, `model_bundle` tests | `price-core` disables wave-one/wave-two extended readings via `premise_wave1 = false`; scoped computation is only selected for candidate domain model lines and `ComputeScope::for_model("price-core")` returns `None`; the model-service/spec paths use the shared gate. Existing domain tests, including the `price-core` gate test, passed. No historical byte-hash comparison was run. |
| Determinism / fan-in inspection | Inspect `crates/quantrule-backtest-service/src/backtest/worker/multi.rs`, `crates/quantrule-app/src/stages/strategy/bundle_merge.rs`, `crates/quantrule-api/src/stage.rs` | Model selection is sorted in config/selection parsing; fan-out results are folded by model identity in sorted order; artifact merge sorts by name; selection digest is over sorted artifact ids. Worker tests include deterministic 15-model fan-out and reorder tests and passed. |

### Checks that did not reveal a defect

- Queue/control-plane boundary: no readings, events, claims, or evidence records are placed on the queue.
- Profile isolation on the new probe execute route, when reached through the gateway, uses the gateway-validated profile header and profile-scoped stores.
- New multi-model artifact materialization names are checked with `Workspace::safe_key`; config bundle file names use `relative_file`; gateway artifact paths reject traversal/encoded separators.
- Migration 39 is forward-safe and rollback-compatible at the schema level (additive nullable column).
- Partial-publish/cancellation controls in the worker still gate the visible manifest and `computed` write on lease/cancel checks; multi-model failures block publication.

## 3. Findings

Summary: 2 Major, 4 Minor findings. No Critical finding found.

### Major

#### F1 — Accepted-baseline gate is fail-open for v12 single-model selections and for multi-model configs without a v12 strategy

- Evidence:
  - `crates/quantrule-evidence-service/src/routes/runs/submit.rs:176-193` performs `require_accepted_model_baselines` only when `selected_models.len() > 1` **and** `strategy_selection` is `Some`. A v12 strategy selecting one model skips the accepted-baseline check entirely. A multi-model run whose strategy is not v12 (`strategy_selection == None`) also skips it.
  - `crates/quantrule-app/src/config/selection.rs:173-212` only compares `run.json.models` to the strategy selection when the strategy has a non-empty `model_selection`; a legacy strategy is accepted with `run.json.models` present.
  - `crates/quantrule-evidence-service/src/routes/stages.rs:209-230` returns `Ok(None)` from `parse_strategy_selection` for missing/malformed/non-v12 strategy files instead of failing closed.
  - Existing test fixtures prove the bypass: `crates/quantrule-evidence-service/tests/runs_support/mod.rs:152-173` defines `cfg_multi` with two models and `{"schema":"quantrule.strategy/v1"}` (no baselines), and `crates/quantrule-evidence-service/tests/runs.rs:842-865` expects `ACCEPTED`.
  - `crates/quantrule-backtest-service/src/backtest/worker.rs:241-249` recognizes any config with 2+ selected models as `multi_selection`; `worker/multi.rs` fans out and merges those bundles, and `bundle_merge.rs` merges their readings/events into one strategy snapshot.
- Impact: a coupled run can bypass the documented accepted model-baseline validation in the evidence submission path. A v12 strategy with a single model and an unknown/non-accepted `model_baselines` reference is accepted; a multi-model run with a legacy strategy can consume multiple domain-model event/reading sets without v12 selection validation or accepted baselines. This violates the documented model-before-strategy control boundary and the WP3 baseline gate, even though no claim acceptance is created.
- Recommended remediation:
  1. Reject any coupled config that declares `run.json.models` (or any v12 strategy with `model_baselines`) unless a v12 strategy selection is present and matches, and always call `require_accepted_model_baselines` for every v12 selection regardless of model count.
  2. Make `parse_strategy_selection` return an error for missing/malformed strategy files rather than `Ok(None)`.
  3. Add negative evidence-service tests: single-model v12 with unknown baseline rejected; multi-model with legacy strategy rejected; multi-model with missing/mismatched/unknown baseline rejected.

#### F2 — Panel `session_calendar` validation compares against unstable Rust `Debug` output and rejects the documented panel metadata token

- Evidence:
  - `crates/quantrule-app/src/config/data.rs:64-75` builds canonical metadata `session_calendar` as `format!("{:?}", self.session)`.
  - `crates/quantrule-app/src/stages/model.rs:222-228` compares panel metadata `session_calendar` against the same `format!("{:?}", config.data.session)`.
  - `TradingCalendar` derives `Debug` (`crates/quantrule-model/src/calendar.rs:15-33`), so the default 24x7 calendar renders as `Always` (and weekly calendars as a Rust struct dump), while the in-repo v2 spec fixture uses the documented token `"session_calendar": "utc-24x7"` (`crates/quantrule-app/src/config/spec/v2.rs:648`).
- Impact: a valid v2 panel spec that declares `panel.metadata.<name>.session_calendar` with a human-readable token such as `utc-24x7` is rejected as conflicting with a default `Always` run config. In addition, provenance embeds a Rust debug representation rather than a stable canonical token, so metadata comparison is brittle across enum changes. This fails closed (false rejection), not open, but it breaks the WP1 panel metadata boundary for documented inputs.
- Recommended remediation: define one explicit canonical token/string conversion for `TradingCalendar` (and parse/normalize panel metadata through that same function) instead of `Debug`; add a test that runs a v2 panel spec with `session_calendar: "utc-24x7"` through `load_panel_series` and expects success.

### Minor

#### F3 — Legacy context state-filter validation and state-gate parsing are not fully fail-closed

- Evidence:
  - `crates/quantrule-governance/src/checks/validation.rs:640-739`: a context claim with `state_column` and no `state_values`/`state_min`/`state_max` passes validation; non-numeric `state_min`/`state_max` are silently treated as absent because `has_bound` uses `.and_then(Value::as_f64).is_some()`. There is no check for presence of at least one condition or wrong-type bound for the legacy `state_column` path.
  - `crates/quantrule-governance/src/improvement/model_claim/interaction.rs:305-319, 362-378`: with absent values and bounds, `state_matches` evaluates `is_none_or`/`is_none_or` as true for any finite reading value, so a malformed or empty legacy gate acts as a no-op filter.
  - `crates/quantrule-governance/src/improvement/model_prediction/eval_body.inc:55-75` computes `has_value_condition` from successfully parsed min/max; non-numeric bounds are ignored when `values` is present instead of rejected.
- Impact: latent fail-open in the research evaluator: a malformed or incomplete context state declaration could be validated and then evaluated as an unfiltered condition. Current `validation.json` contains no malformed context state entries (54 context claims inspected; 47 use `state_all`, 7 use legacy `state_column` with valid conditions), so no existing claim is affected.
- Recommended remediation: require exactly one of `state_values` or numeric `state_min`/`state_max` for legacy `state_column` claims, reject wrong-type bounds and zero-condition gates, and mirror the same strict parser in `load_state_gate`.

#### F4 — Verdict paths treat missing confidence bounds (and missing non-event randomization p-values) as passing

- Evidence:
  - `crates/quantrule-governance/src/improvement/model_claim/interaction.rs:155-190`: both `verdict` and `campaign_verdict` use `lcb.is_none_or(|value| value > 0.0)` / `ucb.is_none_or(|value| value < 0.0)` / corrected equivalents. `contrast_se` legitimately returns `None` when no bundle has at least two horizon blocks (`stats.rs:94-131`); a large single-block sample can therefore pass on effect-size threshold alone with no confidence bound.
  - `crates/quantrule-governance/src/improvement/model_claim/verdict.rs:44-68`: `event_directional_verdict` similarly treats missing lower/upper bounds as `bound_ok = true`; `verdict_for_campaign` at `:135-143` uses `random_p.is_none_or(...)` for non-event claims, so a missing randomization control does not fail closed for those claims.
- Impact: latent governance fail-open: future claims evaluated on large single-block samples, or without a computed randomization p-value for non-event paths, could pass on point-estimate effect alone. No current claim is accepted or affected (mechanical outcomes are all failed/retired/inconclusive).
- Recommended remediation: treat missing required confidence bounds and required randomization control as fail/insufficient rather than pass; add negative unit tests for `None` bounds and `None` controls.

#### F5 — Model-contracts evidence checker does not validate scope/condition vocabulary or symlink containment

- Evidence: `crates/quantrule-governance/src/checks/model_contracts.rs:651-694` validates the `scope`/`condition`/`evidence` field shape, rejects `pending:`, rejects absolute/`..` paths outside `docs/`, and checks `root.join(path).is_file()`. It does not restrict `scope` or `condition` to an allowed vocabulary, and `is_file()` follows a symlink inside `docs/` that could point outside the repository. Current 447 records are consistent and clean (all 5 evidence files exist; scopes are `model_dev` or `model_dev+model_validation`), so this is hardening only.
- Recommended remediation: validate `scope` against the known partition set and `condition` against the documented disposition category set; canonicalize evidence paths and verify they remain under the repository `docs/` root (or reject symlinks).

#### F6 — WP5 closure records contain stale validator report counts/status and an incomplete trend protocol summary

- Evidence:
  - `docs/reports/2026-12-18/independent-quant-validator-review.md:28` states condition count 296 for `no_accepted_evidence_programme_closure_retired_or_untested`, while the committed `docs/registry/claim-relationships.json` has 294 of that condition plus 2 `development_screen_retired_no_edge` entries (`CLM-0237`, `CLM-0238`). The report snapshot is also tied to commit `e7f7da3f` with uncommitted changes (`:5-6, :22`), and its findings M1–M5 are still presented as open (`:44-48`), while `docs/execution-plans/2026-12-18/wp5-final-closure.md:51` (FC-03) states all five minor findings were remediated after review and `:49-50` marks the final state Pass.
  - `config/research/PROGRAM-2026-12-17-01/trend-protocol.json:136-139` has top-level final status/closure fields but no `outcome_summary` or per-cell `final_disposition`/`resolution` fields, unlike the 14 remaining-wave protocols; the trend dispositions are recorded in `claims.json` and the trend report instead.
- Impact: no security or acceptance impact; all 150 premise dispositions and 447 relationship entries still reconcile and no claim/baseline acceptance is fabricated. The stale review counts and mixed protocol metadata make independent re-verification slightly ambiguous.
- Recommended remediation: refresh the validator report snapshot/count notes to the final committed state (or record a dated addendum rather than editing the historical finding), and add the trend protocol `outcome_summary`/per-cell closure fields consistent with the other 14 protocols.

## 4. Other pre-existing observation (outside WP0–WP6 diff)

- `crates/quantrule-app/src/artifact/model_bundle/provenance.rs:248-258` resolves `panel.sources` paths against the spec directory and accepts absolute paths or `..` components. Git blame places this before WP0–WP6; it is reached by the local `quantrule-app` model-report example/stage rather than the gateway-proxied model-service bundle route. If model-spec files later become untrusted through a service route, constrain `panel.sources` to relative paths inside the config/spec directory.

## 5. Verdict

**Request changes.**

The queue boundary, profile-scoped probe route, migration 39 schema compatibility, multi-model deterministic fan-out/fold, scoped model-service computation, and frozen `price-core` gates look sound in the reviewed code and pass the targeted tests run here. However, **F1** is a Major governance/control-boundary bypass in the evidence submission path (a v12 single-model selection or a legacy-strategy multi-model config can skip accepted model-baseline validation), and **F2** is a Major correctness defect in the new panel metadata calendar validation. F1 should be fixed with negative tests before WP6 can be considered verified; F2 should be fixed in the same change set or explicitly scheduled with a regression test.
