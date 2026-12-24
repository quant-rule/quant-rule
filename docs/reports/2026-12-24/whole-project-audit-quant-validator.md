# Quant Validator Record — Whole-Project Audit Remediation

- Date: 2026-12-24 (UTC)
- Tool: OpenCode agent, sequential Quant Validator pass (not an independent agent or human reviewer)
- Audit: [whole-project-audit.md](../../audits/2026-12-24/whole-project-audit.md)
- Plan: [whole-project-audit-2026-12-24.md](../../execution-plans/2026-12-24/whole-project-audit-2026-12-24.md)
- Implementation tree: `fix/whole-project-audit-remediation` commit `6a041185` at `/home/zantgo/Proyectos/quant-rule--audit-2026-12-24` (based on `5c082a7b`), including the D1 model-edition freeze and AUD-09 config-bundle follow-up
- Boundary: read-only verification of behavior-changing engine/model/research work; no code, test, data, baseline, or release edits were made by this pass. This record makes no profitability, edge, or baseline-acceptance claim.

## Scope

Behavior-changing findings: AUD-2026-12-24-02 (close timestamp convention), -03
(signal reference bracket parity), -04 (coupled RunFeed unavailable
measurement), -23 (model wick/opening-range edges), -24 (drawdown duration
metric), -25 (per-event evidence), and -01 (model edition/registry/baseline
revalidation as a follow-up pass).

## Reproduction observed

| Command | Observed |
|---|---|
| `CARGO_TARGET_DIR=$PWD/target/gate cargo test -p quantrule-app --lib close_convention_selects_the_context_bar_closed_at_the_execution_close` | 1 passed, 0 failed |
| `... cargo test -p quantrule-app --lib coupled_feed_projects_an_unavailable_measurement_as_none` | 1 passed, 0 failed |
| `... cargo test -p quantrule-app --lib an_intrabar_bracket_fill_does_not_stop_on_the_trigger_bar` | 1 passed, 0 failed |
| `... cargo test -p quantrule-backtest --lib advance_at_uses_the_explicit_bar_open_time_for_fills` | 1 passed, 0 failed |
| `... cargo test -p quantrule-model --lib level_wick_test_lower_uses_the_configured_threshold` | 1 passed, 0 failed |
| `... cargo test -p quantrule-model --lib a_zero_opening_range_extension_threshold_never_invents_a_flat_direction` | 1 passed, 0 failed |
| `... cargo test -p quantrule-research --lib an_open_underwater_run_counts_its_last_date_inclusively` | 1 passed, 0 failed |
| `./tools/gate.sh` | exit 0; `gate passed: full`; 5,109 Rust passed, 67 ignored, 0 failed; 376 Bun passed; Svelte 0 errors/0 warnings; governance check ok; rustdoc clean; web build ok |
| `COMPOSE_PROJECT_NAME=quantrule-audit-2026-12-24 ./tools/test_tiers.sh composed` | passed queue isolation, quorum/DLQ, 20 Postgres targets, v4 parity `sha256:91a7aee31215ad078040dfc14ff024e23bea0de2136acc66e74c9fa17eff23b6`, v5 parity `sha256:adfe547a4ae418c640cf20821c4b3afb784f868ee8ed6f60a6be45e2dbc643a1` |
| `./tools/postgres_composed.sh` | `postgres tier: 20 targets passed against a disposable Postgres` (includes migration 0046 baseline seed) |
| `qr-governance improvement model-claim` on archived validation bundles | `CELL-15` (`rvol_fast`) and `CELL-57` (`signal.rvol_expansion`) both verdict `pass`; effects +0.186199 and +0.276027 ATR, current corrected LCB +0.104238 / +0.142172; see `model-baseline-revalidation.md` |
| `./tools/gate.sh` after model-edition/config-bundle changes | exit 0; `gate passed: full`; 5,113 Rust passed, 67 ignored, 0 failed; 376 Bun passed; governance ok |

## Contract assessment

- **Close convention (AUD-02):** `run_stages`, execution, and portfolio replay
  now convert the source timestamp to canonical `bar_start` before funding,
  equity marks, decision `open_time`, and fill validation. The targeted
  close-convention test and `advance_at_uses_the_explicit_bar_open_time_for_fills`
  pass; the default open-convention v4/v5 digests are unchanged.
- **Signal reference parity (AUD-03):** an intrabar bracket trigger now carries
  its `intrabar` identity, suppresses same-entry-bar ATR stop/target evaluation,
  and zeros entry-bar excursions, matching the execution fold. The targeted
  reference test passes.
- **Coupled RunFeed (AUD-04):** a known model measurement column that is null
  during warm-up is projected as `None`; an unknown column still fails closed.
  The bar-0 `CLM-0038` test passes.
- **Model edges (AUD-23):** `level.wick_test` uses the configured candle wick,
  and a zero opening-range extension threshold no longer assigns a bearish
  sign to a flat excursion. Both row tests pass.
- **Drawdown duration (AUD-24):** an open-ended underwater run counts its last
  date inclusively; the targeted test passes.
- **Event evidence (AUD-25):** the verification manifest now maps active events
  to row-level evidence; the `verification` checker rejects family-only
  causality/determinism/golden evidence, and the full gate passes.

## Limitations and residual risk

- **AUD-01 / D1 follow-up:** the model identity is now
  `model:price-core@2026-12-24` and registry `2026-12-24.1`; the accepted
  baseline `MODEL-2026-12-24-01` supersedes `MODEL-2026-12-15-01`. The archived
  validation evaluation reproduces the accepted effects for `CLM-0038` and
  `CLM-0172` under the current HAC Bartlett evaluator; the immutable claim
  definitions retain their original registration metadata. Raw validation data
  was not re-uploaded in this pass, so the report relies on the archived
  validation bundles plus the unchanged `rvol_fast`/`signal.rvol_expansion`
  code paths and golden tests. The old baseline row and all historical release
  records remain untouched.
- Fail-before executions against the pre-fix tree were not repeated in this
  validation pass; the fix diffs and regression assertions were reviewed and the
  post-fix full gate passed.
- These are sequential AI role passes, not independent human review. No
  statistical, machine-learning, or out-of-sample validation claim is made.

## Verdict

**Pass for the scoped contract fixes and revalidation:** the targeted tests,
full gate, and default v4/v5 parity reproduce the corrected contracts; the new
edition/registry and revalidated baseline resolve the identity/implementation
drift without rewriting history. No strategy or portfolio baseline, edge, or
profitability claim is made; independent human acceptance remains required.
