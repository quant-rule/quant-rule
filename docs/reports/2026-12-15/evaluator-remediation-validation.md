# Evaluator Correctness Remediation — Validation Record

- Date: 2026-12-15 (UTC)
- Status: Complete; sequential same-agent Quant Validator pass (not independent)
- Owners: Quant Researcher, Quant Developer, Quant Validator (sequential same-agent passes)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), [Execution Plan](../../workflows/execution-plan.md)
- Plan: [`assess-2026-12-14-01-evaluator-remediation.md`](../../execution-plans/2026-12-15/assess-2026-12-14-01-evaluator-remediation.md)
- Audit: [`expert-assessment-evaluator-audit.md`](../../audits/2026-12-15/expert-assessment-evaluator-audit.md)
- Source diagnosis: [`ASSESS-2026-12-14-01`](../../assessments/2026-12-14/diagnosis/ASSESS-2026-12-14-01.md)
- Claim type: Behaviour Claim

## 1. Boundary and disclosure

This record covers evaluator correctness only. It does not rerun the original
OHLCV pilot, does not accept a model baseline, and makes no profitability or edge
claim. The Quant Researcher, Quant Developer, and Quant Validator passes were
performed sequentially by one agent session; this is not an independent review,
not an independent model judgment, and not a self-validation claim. The human
remains the decision owner.

## 2. Finding verification

| Finding | Severity | Observed fix | Evidence |
|---|---|---|---|
| `AUD-2026-12-15-01` | Critical | MFE is long-side favorable `max(0, Hmax - P0)/ATR0`; MAE is long-side adverse `max(0, P0 - Lmin)/ATR0`; contract updated | `crates/quantrule-governance/src/improvement/model_claim/outcomes.rs`; `model_claim/tests.rs::mfe_and_mae_are_directionally_distinct`; contract §5.1 |
| `AUD-2026-12-15-02` | Critical | Drawdown is max peak-to-trough decline of forward closes with P0 as initial peak; tail loss is entry-close-to-min-close excursion | `outcomes.rs`; `model_claim/tests.rs::drawdown_is_peak_to_trough_and_tail_loss_is_entry_to_min_close`; contract §5.1 |
| `AUD-2026-12-15-03` | Critical | Split filters fail closed for missing timestamps in `model_claim` and `model_prediction`; readings require timestamp values | `model_claim.rs::within_split`; `model_prediction.rs` evaluation split filter; `model_prediction/eval_body.inc::base_statistics`; `missing_timestamp_never_satisfies_a_split`; `missing_timestamps_are_refused_at_load` |
| `AUD-2026-12-15-04` | Critical | Reading metrics have one explicit dispatch table; unknown metric returns an error before any verdict | `outcomes.rs`; `unknown_metric_is_refused_instead_of_falling_back` |
| `AUD-2026-12-15-05` | Critical | Magnitude high-low and event conditional-vs-baseline bounds use cluster-robust contrast influence; method reported | `model_claim/stats.rs::contrast_se`; `model_claim.rs::effect_for`; `contrast_se_uses_the_difference_influence` |
| `AUD-2026-12-15-06` | Major | Risk calibration now enforces `target_coverage`, `min_rank_ic` with cluster-bootstrap LCB > 0, and `min_ratio` with LCB > 1; output carries coverage, rank-IC LCB, ratio LCB, monotonicity, stability | `model_claim.rs::verdict_for`; `stats.rs::risk_lcbs`; `risk_verdict_enforces_coverage_and_cluster_lower_bounds`; `risk_claim_writes_a_typed_document`; contract §§5.2, 4 |
| `AUD-2026-12-15-07` | Major | Instrument identity resolved from provenance or normalized bundle label; replication counts distinct instruments; year and regime folds separate | `model_prediction.rs::resolve_instrument`; `eval_body.inc::instrument_entries`; `model_prediction/tests.rs::replication_counts_distinct_instruments_not_bundles`; `instrument_identity_prefers_metadata_and_strips_year_suffixes`; contract §5.3 |
| `AUD-2026-12-15-08` | Major | Model-spec votes group by `(event_type, subtype)` family per bar; opposing same-family sides cancel; applies to vote and direction kinds | `crates/quantrule-model/src/spec/v2.rs::predict`; `spec/v2/tests.rs::correlated_events_in_one_family_count_once`; `independent_families_count_separately_and_conflicts_cancel`; contract §5.4 |
| `AUD-2026-12-15-09` | Major | Shared series validator rejects missing/duplicate/out-of-order/misaligned timestamp/bar inputs; aligned market gaps counted and gap-spanning outcomes excluded in both evaluators | `model_eval.rs`; `model_claim/outcomes.rs`; `model_prediction/eval_body.inc::window_continuous`; `model_eval::tests`; `a_gap_spanning_outcome_is_excluded`; `a_gap_inside_the_horizon_excludes_the_outcome`; `read_readings_requires_timestamps_and_continuous_bars` |

## 3. Commands and observed results

| Command | Observed |
|---|---|
| `cargo test -q -p quantrule-governance improvement::model_claim` | 20 passed |
| `cargo test -q -p quantrule-governance improvement::model_prediction` | 10 passed |
| `cargo test -q -p quantrule-governance improvement::model_eval` | 3 passed (within the 297-test governance suite) |
| `cargo test -q -p quantrule-governance` | 297 passed (unit suite), integration suites passed |
| `cargo test -q -p quantrule-model spec::v2` | 17 passed |
| `cargo test -q -p quantrule-model` | model suites passed (including 558 unit tests) |
| `cargo test -q -p quantrule-app config::spec` | 12 passed |
| `tools/gate.sh` | `gate passed: full` (fmt, workspace clippy, workspace tests, rustdoc, `check --all`, Bun check/test/build) |
| `qr-governance check --all` | `governance check ok` |

## 4. Evidence impact and limitations

- The prior `typed-claim-pilot.md` numeric results are advised as not acceptable
  as acceptance evidence; no model baseline existed and none is invalidated. The
  advisory is recorded in [`docs/improvement/INVALIDATIONS.md`](../../improvement/INVALIDATIONS.md)
  and as a dated addendum on the pilot report.
- No live model reading, event, level, progression, strategy, execution,
  portfolio, data, or runtime service behavior was changed. The model-spec vote
  semantics change only the research prediction/voting evaluation per contract
  §5.4.
- Tests use synthetic fixtures and the existing registered-claim fixtures; the
  original OHLCV pilot was not rerun. This record verifies evaluator correctness,
  not profitability.
- Findings moved to `Verified` in the audit after the merged closure check in
  section 5. That check was a sequential same-agent verifier pass and must not
  be represented as independent verification.

## 5. Merged closure verification

- PR #1697 merged at `d40542fb9d11524061e23ef2fce669f2edb1af50`.
- On merged `main`, targeted tests reran: `model_claim` 20 passed,
  `model_prediction` 10 passed, `model_eval` 3 passed, `quantrule-model
  spec::v2` 17 passed; `qr-governance check --all` reported `governance check
  ok`.
- `qr-governance worktree check` reported clean before the implementation
  worktree `/home/zantgo/Proyectos/quant-rule--assess-2026-12-14-01-evaluator-implementation`
  was removed; local and remote branch
  `fix/assess-2026-12-14-01-evaluator-remediation` were deleted.
- This merged closure check was a sequential same-agent verifier pass, not an
  independent verifier or independent model judgment.
