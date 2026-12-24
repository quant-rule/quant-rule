# Quant Validator Record — Audit Remediation

- Date: 2026-12-24 (UTC)
- Scope: merged audit remediation PR #1837, commit `af2f7f0a` (version 2.5.2)
- Source plan: [`docs/execution-plans/2026-12-24/whole-project-audit-remediation.md`](../../execution-plans/2026-12-24/whole-project-audit-remediation.md)
- Audit: [`docs/audits/2026-12-23/whole-project-audit.md`](../../audits/2026-12-23/whole-project-audit.md)
- Nature of review: AI Quant Validator role pass using a separate read-only review session against the merged tree. This is a sequential disclosed pass, not an independent human review or independent model judgment.

## Commands and observed results

Run in `/home/zantgo/Proyectos/quant-rule--audit-closure` with `CARGO_TARGET_DIR=target/verify`:

| Command | Observed |
|---|---|
| `cargo test -p quantrule-model -p quantrule-backtest -p quantrule-research -p quantrule-simulation -q` | All test binaries passed, 0 failed; only pre-existing ignored regenerators/benchmarks remain ignored |
| `cargo test -p quantrule-app -p quantrule-model-service -p quantrule-governance -q` | All tests passed (app 474, model-service 8 + other suites, governance 470, 0 failed) |
| `cargo test -p quantrule-governance checks::registry -q` | 4 passed |
| `cargo run -q -p quantrule-governance -- check --checker registry` | `governance check ok` |
| `cargo run -q -p quantrule-governance -- check --checker port-parity` | `governance check ok` |
| `cargo test -p quantrule-model-service --test model -q` | 8 passed |
| `cargo test -p quantrule-app --test run_v5_e2e a_v5_run_matches_its_golden_digest -q` | 1 passed |
| `cargo test -p quantrule-app --lib artifact::model_bundle::domain_tests -q` | 12 passed |
| `cargo test -p quantrule-app close_convention_model_run_uses_declared_convention -q` | 1 passed |
| `cargo test -p quantrule-app every_single_series_domain_model_scoped_run_matches_the_filtered_full_run -q` | 1 passed |
| `cargo test -p quantrule-simulation-service --lib -q` | 41 passed |
| `git status --short` | clean |

## Verdicts by work package

| WP | Findings (prefix `AUD-2026-12-23-`) | Verdict | Reproduction evidence |
|---|---|---|---|
| WP-05 | 11, 12, 23 | Pass | DI gate only `len <= period`, ADX still gated independently; `volume_per_range` independent of mean volume; `obv_slope` from `flow_window`; targeted formula/prefix tests and justified golden changes |
| WP-06 | 14, 15 | Pass | Scoped event ownership filters legacy 50–52; registry event-level `inputs` (`rvol`, `volume_profile`) enter closure/fingerprint; scoped-vs-full tests |
| WP-07 | 13, 24, 25, 27, 56 | Pass | MACD zero-cross independent of signal; missing/zero ATR no rejection; configurable tolerance/default 0.25 threaded; explicit VWAP precedence registry/contract tests; registry ownership checks |
| WP-08 | 16, 26 | Pass | Timestamp convention carried into spec/session paths; Open/Close equivalence tests; session config validation prevents NaN/panic |
| WP-09 | 28 | Pass | Independent golden-policy, scoped-artifact, timestamp-convention, formula/availability/causality tests added |
| WP-10 | 17, 38 | Pass | Context availability uses view-local causal check; future context rejected; intrabar entry-bar excursions deferred to next bar |
| WP-12 | 19, 20 | Pass | Explicit metric unavailable reasons win; private validated split/cost structures with custom deserialization and sealed-fingerprint checks |
| WP-13 | 29, 30, 31, 32, 33 | Pass | 131-metric empty run, signed `gross_loss`, winning-trade cost-share denominator, `not_recovered` reason, consecutive-week returns tests |
| WP-23 | 34, 35, 36, 37, 59 | Pass | Missing half-years `—`; half-timeframe tolerance; viewport-filtered SVG marks; no backward review pairs; library/service validation alignment |
| WP-21 | 61 | Pass | Reference cause recorded; merged 2.5.2 composed run reproduced v4 `sha256:91a7aee3…` and v5 `sha256:adfe547a…` matching `docs/workflows/full-run.md` (evidence `composed-2.log`) |

## Golden and oracle diff assessment

- `extended_readings_golden.csv`: only `obv_slope` changes for bars 20–38; values equal `OBV[b] - OBV[b-20]`; prefix and formula tests justify the change.
- `extended_domain_readings_golden.csv`: only `volume_per_range` changes for bars 0–3; values equal `volume / (high - low)`; formula/null/causality tests justify the change.
- `run-v5/golden-digest.txt`: `sha256:954f7c11…` → `sha256:fa8002dc…` for deliberate model/reading/event and execution contract fixes; coupled digest test and concurrent-fold parity pass.
- `docs/port-parity/PORT-001.golden.json`: only rendered Markdown for missing `positive_half_years` changes from `0` to `—`; structured values unchanged.
- `crates/quantrule-model-service/tests/model.rs`: oracle hash updated for v2.5.1/v2.5.2 report version strings and remediation output; `BASELINE_BYTES = 67_593`, test passes.

## Causality, determinism, and rule purity

- No future-data, clock, unseeded-randomness, or unordered-iteration regression found in quant changes.
- Prefix causality tests cover DI, `volume_per_range`, `obv_slope`, scoped artifacts, and timestamp/spec behavior; future context remains rejected.
- Changes stay within arithmetic/comparison/config plumbing; no statistical, fitted, or ML term enters signal computation; diagnostic events remain excluded from strategy inputs.

## Test integrity and limitations

- No quant test assertions were removed or weakened; tests moved into dedicated modules were preserved/strengthened.
- Fail-before status was established by baseline code inspection and targeted pre-fix runs reported during implementation, not by building the full baseline tree in this pass.
- The merged 2.5.2 composed run reproduces the documented v4/v5 reference digests; post-remediation PDF and strict accounts checks are recorded in [`remediation-verification.md`](remediation-verification.md). Human acceptance of the updated full-run reference digests was recorded through the PR #1837 review/merge.
- Residual non-blocking note: `/inspect/events` still reads stored bytes with default open convention; it is outside the corrected run/model paths and is recorded as a residual risk, not a blocker for the audited fixes.
- No profitability or edge claim is made.
