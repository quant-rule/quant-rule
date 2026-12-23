# Evaluator Statistical-Validity Remediation — Validation Record

- Date: 2026-12-23 (UTC)
- Status: Complete and Verified; PR #1830 merged; sequential same-agent Quant Validator and Improvement Verifier passes (not independent)
- Owners: Quant Researcher, Quant Developer, Quant Validator (sequential same-agent passes)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), [Execution Plan](../../workflows/execution-plan.md)
- Plan: [`evaluator-statistical-validity-remediation.md`](../../execution-plans/2026-12-23/evaluator-statistical-validity-remediation.md)
- Audit: [`evaluator-statistical-validity-audit.md`](../../audits/2026-12-23/evaluator-statistical-validity-audit.md)
- Methodology: [`evaluator-statistical-validity-methodology.md`](../../governance/2026-12-23/evaluator-statistical-validity-methodology.md)
- Source diagnosis: [`ASSESS-2026-12-23-01`](../../assessments/2026-12-23/diagnosis/ASSESS-2026-12-23-01.md)
- Claim type: Behaviour Claim

## 1. Boundary and disclosure

This record covers evaluator correctness and statistical calibration only. It does
not change live model formulas, readings, events, indicators, data, claims,
baselines, strategies, portfolio accounting, or production state. It does not
accept or reject any claim or baseline, does not open validation or confirmation
partitions, and does not rerun historical or new predictive research.

The Quant Researcher, Quant Developer, and Quant Validator passes were performed
sequentially by one agent session; this is not an independent review, not an
independent model judgment, and not a self-validation claim. The human remains
the decision owner. The human authorized the commit on 2026-12-23; no push,
pull request, merge, or tag has been performed and the change remains
authored on branch `docs/assess-2026-12-23-01` for review.

## 2. Finding verification

| Finding | Severity | Observed fix | Evidence |
|---|---|---|---|
| `AUD-2026-12-23-01` | Critical | Typed magnitude/event/context-interaction contrasts use Newey-West Bartlett HAC over per-bundle calendar-bar influence series at primary bandwidth `3H` with `H`/`2H`/`3H` sensitivity; indicator-risk bounds use circular moving-block bootstrap; output records `dependence` method, primary bandwidth, and scales | `model_claim/stats.rs`; `model_claim/metadata.rs`; `model_claim/interaction.rs`; `model_claim/tests/remediation.rs::hac_contrast_includes_cross_block_overlap_covariance`, `primary_hac_bandwidth_scales_with_the_claim_horizon`; `model_claim/tests/calibration.rs::calibration_hac_covers_overlapping_autocorrelated_series` |
| `AUD-2026-12-23-02` | Major | Linear controls use block wild sign flips on centered influence block sums; risk controls use circular block permutation; directional random uses circular moving-block base-outcome bootstrap and shuffle uses block permutation of directions; deterministic seeds; known positive effect rejects | `model_claim/stats.rs`; `model_prediction/eval_metrics.rs`; `model_claim/tests/calibration.rs::calibration_block_control_null_rejection_is_controlled_across_dgps`, `calibration_block_control_detects_known_positive_effect_deterministically`; `model_prediction/tests/calibration.rs` |
| `AUD-2026-12-23-03` | Major | `cluster_stats` returns `se: None` when any contributing bundle has fewer than two clusters; Wilson fallback removed from the clustered path | `research/eval.rs`; `model_prediction/eval_metrics.rs`; `model_prediction/tests.rs::singleton_cluster_from_any_bundle_fails_closed` |
| `AUD-2026-12-23-04` | Major | Reading and interaction verdicts enforce distinct-instrument thresholded positive-effect count via `min_instruments`; canonical instrument identity from provenance or normalized year suffix; per-instrument effects and replication count emitted; pass demoted to fail when below minimum | `model_claim/replication.rs`; `model_claim/readers.rs`; `model_claim.rs`; `model_claim/interaction.rs`; `model_claim/tests/remediation.rs::replication_gate_counts_only_instruments_with_declared_direction`, `reading_claim_replication_failure_overrides_a_passing_verdict`, `same_instrument_year_bundles_count_once_for_replication`, `interaction_replication_counts_only_instruments_with_declared_effect`, `canonical_instrument_identity_prefers_provenance_and_normalizes_year_labels`, `replication_requires_the_declared_effect_threshold_not_just_a_positive_sign`, `replication_counts_two_positive_distinct_instruments`; audit probe rerun fails at `--min-instruments 2` with `replication=1` |
| `AUD-2026-12-23-05` | Major | Random/shuffle controls disclose valid draws, exceedances, minimum attainable p, and resolution-boundary flag; reading claims emit `random_*` fields and prediction metrics emit `random_*`/`shuffle_*`; no-control cases report null rather than fabricated draws | `research/eval.rs::ControlSummary`; `model_claim/metadata.rs`; `model_claim/stats.rs`; `model_claim.rs`; `model_prediction.rs`; `model_claim/tests/calibration.rs::calibration_control_summary_marks_resolution_boundaries`; `model_claim/tests/remediation.rs::zero_draws_report_null_resolution_fields_without_fabricating_a_control`, `resolution_and_dependence_metadata_are_present_on_reading_claims`; `model_prediction/tests.rs::control_summary_discloses_exceedances_and_resolution_boundary`, `metrics_output_includes_control_resolution_fields` |
| `AUD-2026-12-23-06` | Major | Deterministic synthetic calibration suite added for typed claims (IID, AR(1) phi 0.5/0.8/0.95, volatility cluster, regime change, overlapping horizon, risk null) and directional controls (IID/AR(1) nulls, known positive effect, singleton, resolution) | `model_claim/tests/calibration.rs`; `model_prediction/tests/calibration.rs`; `model_claim/tests/remediation.rs`; `model_prediction/tests.rs` |
| `AUD-2026-12-23-07` | Minor | Explicit `--shuffle-draws` is rejected on reading and `interaction_delta` claims with an explanatory error; supported only for direction and `lift_delta` context claims | `model_claim.rs::run`; `model_claim/tests/remediation.rs::shuffle_draws_is_rejected_for_reading_claims` |

Fail-before evidence is the published audit and its persistent probes under
`/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/` (baseline
`43813992e42d47cdb76b40784b0f371c40097849`); the new regression tests assert
behavior absent on that baseline (new fields, replication enforcement,
singleton fail-closed, and explicit flag rejection). The implementation worktree
was not rewound to re-run every new test against baseline; the audit probes and
recorded old behavior remain the fail-before evidence, and this limitation is
disclosed.

## 3. Commands and observed results

| Command | Observed |
|---|---|
| `cargo test -p quantrule-governance --lib model_claim` | 58 passed, 0 failed |
| `cargo test -p quantrule-governance --lib model_prediction` | 23 passed, 0 failed |
| `cargo test -p quantrule-governance --lib` | 461 passed, 0 failed |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy -p quantrule-governance --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p quantrule-governance --no-deps` | clean |
| `qr-governance check --all` | `governance check ok` |
| `tools/gate.sh` | `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--assess-2026-12-23-01/target/gate` (fmt, workspace clippy, workspace tests, rustdoc, `check --all`, Bun check/test/build: 364 web tests passed) |
| `git diff --check` | clean |
| Audit replication probe rerun (worktree binary, without explicit `--shuffle-draws`) | `verdict=fail`, `campaign_verdict=fail`, `replication=1`, `min_instruments=2`, `effect=0.5846153846153859`, `effect_lcb_corrected=0.2259908602961858`, `random_p=0.0009995002498750624`, `random_exceedances=1`, `random_valid_draws=2000`, `random_at_resolution_boundary=false`; instance A effect 1.123 positive, instance B effect 0.046 positive=false; output `/home/zantgo/quant-rule-data/tmp/evaluator-audit-2026-12-23/replication-probe/out-probe-remediated/claim.json` |
| Audit replication probe original command with explicit `--shuffle-draws 2000` | exits 1 with `error: claim probe_mag: --shuffle-draws is only supported for direction and lift_delta context claims; reading claims use --random-draws` |
| Calibration tests | typed 6 tests and directional 2 tests pass deterministically; observed typed null rejection 0.025, 0.083, 0.092, 0.117, 0.042, 0.050, 0.100; HAC coverage 0.908, 0.908, 0.917, 0.925 at phi 0/0.5/0.8/0.95 |

## 4. Determinism and schema compatibility

- Repeated evaluator runs are covered by existing byte-identical tests and the
  new deterministic control/calibration fixtures; all use fixed seeds and
  ordered `BTreeMap` traversal.
- Output changes are additive: `quantrule.model-claim/v1` and
  `quantrule.model-prediction` schema tokens are unchanged; old fields retain
  meaning; historical artifacts remain readable and untouched.
- `--shuffle-draws` is rejected only when explicitly supplied; default behavior
  for direction/`lift_delta` context is unchanged. Reading claims with default
  draws continue to use `--random-draws`.

## 5. Evidence impact and limitations

- Historical evidence, registry claims, `MODEL-2026-12-15-01`, and the
  2026-12-23 exploratory screen were not modified. The append-only advisory is
  [`evaluator-statistical-validity-advisory.md`](evaluator-statistical-validity-advisory.md)
  and the advisory registry row is in
  [`docs/improvement/INVALIDATIONS.md`](../../improvement/INVALIDATIONS.md).
  No baseline is accepted, retired, or invalidated; any rerun requires a new
  human-approved pre-registration.
- Calibration fixtures use bounded deterministic replication counts (120 for
  typed null/coverage tests, 80 for directional null controls, 60 for risk LCB
  null) rather than the audit's proposed >=1,000 where computationally feasible.
  The reduced counts are frozen in the methodology addendum and are a disclosed
  limitation, not a claim of full Monte Carlo precision.
- Strong-persistence HAC coverage is 0.925 at phi 0.95 versus nominal 0.95,
  within the frozen tolerance [0.88, 0.99] and improved over the baseline probe
  (0.85); primary bandwidth `3H` and sensitivity at `H`/`2H`/`3H` are emitted so
  readers can inspect bandwidth sensitivity.
- No live model reading, event, indicator, strategy, execution, portfolio, data,
  or runtime service behavior was changed.
- The change was merged to `main` in PR #1830 as `4553223f`; the task branch
  and worktree were removed after closure and cleanup verification.

## 6. Closure verification — 2026-12-23

- PR [#1830](https://github.com/quant-rule/quant-rule/pull/1830) merged to
  `main` at `4553223f` after GitHub CI passed (`plan_and_check`, `rust`, `Gate`,
  `sync`). Human instruction `aproved proceeed` accepted the verified result
  and authorized merge.
- Sequential same-agent Improvement Verifier pass on merged `main`/closure
  branch: `model_claim` 58 passed, `model_prediction` 23 passed, governance lib
  461 passed, audit probe `verdict=fail` with `replication=1 < min_instruments=2`,
  `qr-governance check --all` ok, `git diff --check` clean. This closure pass is
  sequential same-agent, not independent-agent verification.
- Generated blockers (`apps/web/dist`, `apps/web/node_modules`,
  `crates/quantrule-app/target`) were removed; `qr-governance worktree check`
  reported `status: clean`, empty blockers/local_data, and no containers. The
  task branch `docs/assess-2026-12-23-01` was deleted locally and remotely; the
  task worktree and closure worktree/branch were removed before the final
  report.
- Plan rows V01-V21 are `Pass`; audit findings `AUD-2026-12-23-01`..`07` are
  `Verified`; no baseline, claim, or historical artifact was changed.
