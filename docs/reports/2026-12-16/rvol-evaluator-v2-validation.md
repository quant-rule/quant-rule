# RVOL Evaluator v2 — Quant Validator Reproduction Record

- Date: 2026-12-16 (UTC)
- Status: Verification recorded for P5; sequential same-agent Quant Validator pass, not independent external review
- Claim type: Behaviour Claim (evaluator correctness/calibration evidence; no model, strategy, or edge claim)
- Source audit: [`AUD-2026-12-16-01..09`](../../audits/2026-12-16/rvol-evaluator-audit.md)
- Methodology: [`rvol-evaluator-v2-methodology.md`](../../governance/2026-12-16/rvol-evaluator-v2-methodology.md) (Approved)
- Plan: [`rvol-evaluator-remediation.md`](../../execution-plans/2026-12-16/rvol-evaluator-remediation.md) (In Progress; P5)
- Implementation baseline: `69c65f17` on `docs/rvol-evaluator-remediation` (based on `247bb42c`)

## 1. Scope and boundary

This validation reproduces the v2 evaluator's P2-P4 correctness and synthetic
calibration behavior. It does **not** rerun the historical RVOL 26-cell
development evidence on local bundles, assert an edge, accept a claim, open
`model_confirmation`, or change `MODEL-2026-12-15-01`. The historical v1
evaluator and artifacts remain unchanged.

The validation was performed sequentially by the same OpenCode agent that
implemented the remediation (Quant Developer/Test Engineer then Quant
Validator pass). It is not an independent agent or external quantitative
review. The independent Improvement Verifier step remains P7.

## 2. Commands and observed results

| Command | Observed result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy -p quantrule-governance --all-targets -- -D warnings` | Passed |
| `cargo test -p quantrule-governance improvement::model_characterization` | Passed: 43 tests (23 v1 + 20 v2) |
| `cargo test -p quantrule-governance v2::calibration_tests -- --nocapture` | Passed: 2 calibration tests, 5.1 s; rates below |
| `tools/gate.sh` (full gate, `CARGO_TARGET_DIR=<worktree>/target/gate`) | Passed: workspace fmt/clippy/tests/doc, `check --all`, Bun check/test/build (335 web tests passed) |
| `qr-governance check --all` | `governance check ok` |
| `git diff --check` | Passed |

The full gate logs `gate passed: full`; the workspace tests include the 43
governance characterization tests (23 v1 + 20 v2). The web suite reported 335
passing tests and a production build.

## 3. Synthetic calibration evidence

The calibration suite is in
`crates/quantrule-governance/src/improvement/model_characterization/v2/calibration_tests.rs`.
Seeds and data are deterministic. The final calibration uses a realistic
per-stratum series length (2,000 bars, ≥20 time blocks) so the preflight
minimum is representatively exercised.

| Calibration check | Setup | Observed | Acceptance used |
|---|---|---|---|
| Null rejection, iid labels | 300 replications, AR(1) phi=0.6, 2,000 bars, block sign length 40, 2,000 draws, alpha 0.05 | 16/300 = 5.33% | 15 ± 10 (5–25/300) |
| Null rejection, block labels | Same, labels in 20-bar blocks independent of outcomes | 15/300 = 5.00% | 15 ± 10 (5–25/300) |
| HAC lower-bound coverage | 300 replications, AR(1) phi=0.5, 2,000 bars, block labels, true effect 0.5, bandwidth 40, z=1.645 (nominal 95%) | 0.943 | 0.92–0.98 |
| Moving-block lower-bound coverage | Same, circular block length 40, 1,000 draws, alpha_corr=0.10 (95% one-sided) | 0.943 | 0.92–0.98 |
| Constant positive effect null | `sign_flip_null_does_not_reproduce_constant_positive_effect` (P3) | p < 0.05, not 1.0; deterministic | Must reject; must not reproduce observed effect |

The earlier small-series exploratory check (300 bars, only 6–8 blocks) showed
anti-conservative behavior; that size is below the frozen `min_clusters = 20`
preflight minimum and is not an admissible v2 cell. The calibration suite uses
2,000 bars (≥20 blocks) to match the protocol's minimum dependence coverage.
Calibration is synthetic AR(1)/Gaussian evidence, not a proof for all market
processes; it supports calibration under the tested dependent designs.

## 4. Finding verification

| Finding | Implemented evidence | Verification |
|---|---|---|
| `AUD-2026-12-16-01` invalid randomization null | `v2/inference.rs` block wild sign-flip null; constant-effect fixture rejects | `sign_flip_null_does_not_reproduce_constant_positive_effect`; null rejection calibration 16/300 and 15/300 at alpha 0.05 |
| `AUD-2026-12-16-02` dependence model / one offset | Calendar-grid influence series, Bartlett HAC and circular moving-block LCB across H/2H/3H scales, all fixed offsets | HAC formula fixture, calibration coverage 0.943 for HAC and bootstrap, CLI result has 3 scales and 20 offsets for 1h fixture |
| `AUD-2026-12-16-03` pooled preflight/power | Per-declared-stratum preflight and design-correct MDE; no pooled rescue | `preflight_per_stratum_cannot_be_rescued_by_other_strata` yields `underpowered`/no effect; `matched_mde_uses_pair_count_and_frozen_variance` matches formula |
| `AUD-2026-12-16-04` Experiment A drops groups / no monotonicity | All five groups extracted and reported; monotonicity gate applied to reading cells | `extract_a_retains_all_five_value_groups`, `five_group_gate_rejects_non_monotone_pooled_means` |
| `AUD-2026-12-16-05` matched control time identity lost | Pair record retains event/control bars, timestamps, window ends, values; both enter calendar-time inference | `matched_pairs_keep_event_and_control_times`, `inference_uses_both_event_and_control_calendar_times` |
| `AUD-2026-12-16-06` timestamp continuity / gaps | Strict monotonic timestamp/bar load, phase, exact elapsed cadence, full-window timestamp check, gap purge | 15m gap fixture keeps 80 valid windows and purges 120 crossing/incomplete entries; loader rejects non-monotonic/off-phase timestamps |
| `AUD-2026-12-16-07` singleton variance omission | `SeriesSet::from_extracted` errors when a contributing stratum has fewer than two observation times | `inference_fails_closed_on_singleton_stratum` |
| `AUD-2026-12-16-08` unenforced cohort | Protocol cohort/admissible-year/exclusion validation plus exact cohort manifest and bundle validation before extraction | cohort/manifest/GOOGLUSUSD/undeclared-year tests pass |
| `AUD-2026-12-16-09` double-counted non-overlap windows | Generic non-overlap selection counts pair units and supports all offsets | `non_overlap_counts_one_window_per_matched_pair`, `matched_non_overlap_threshold_is_counted_in_pairs` (49 fails, 50 passes) |

## 5. Verdict and limitations

- The v2 evaluator implementation satisfies the synthetic correctness,
  dependence, null, gate, cohort, timestamp, pair-identity, and calibration
  checks recorded above. No unresolved Critical or Major implementation defect
  was observed in this sequential review.
- This is not an independent external review and does not establish an RVOL
  edge. Historical 26-cell artifacts and accepted baseline remain untouched.
  The append-only methodology advisory and final independent verification/PR
  closure are P6/P7 actions.
- No new dependency, data access, claim, registry, baseline, or protocol run was
  introduced. A future v2 protocol still needs its own human-approved
  variance/power assumptions from a legitimate pre-outcome source.
