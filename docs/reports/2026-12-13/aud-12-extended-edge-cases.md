# AUD-12 Extended-Model Edge-Case Validation

- Date: 2026-12-13 (UTC)
- Scope: extended-model zero-volume, zero-ATR, zero-gap, and unavailable-reason handling
- Plan: [`whole-project-audit-model-remediation.md`](../../execution-plans/2026-12-13/whole-project-audit-model-remediation.md), MWP2
- Claim type: implementation validation; no edge claim

## 1. Boundary

This record covers four contract corrections:

- a zero-volume fast window with positive slow and long baselines publishes
  `RV50=0` and `VO=-1`;
- a measured zero ATR no longer suppresses the extended level tests;
- `level.gap_test` is narrowed to `0 < abs(gap_atr) <= 0.2`;
- a flat RSI/ADX/DI window after sufficient history reports
  `InvalidDenominator`.

It does not accept a model baseline, claim an edge, or open the strategy or
portfolio tier. The Quant Researcher, Quant Developer, and Quant Validator
passes were performed sequentially by the same agent. They are not independent
agents or independent model judgments. The human approved M2a–M2d before the
change.

## 2. Reproduced checks

| Check | Command | Observed |
|---|---|---|
| Model tests | `cargo test -p quantrule-model` | Pass |
| Fail-before: zero volume | Temporary worktree at the pre-change commit, new test | Failed on `rvol_slow.get(59) == None` |
| Fail-before: zero ATR | Temporary worktree at the pre-change commit, new test | Failed on the missing `LEVEL_VWAP_TEST` |
| Fail-before: reasons | Temporary worktree at the pre-change commit, new test | Failed on `InsufficientBars` instead of `InvalidDenominator` |
| Extended readings fixture | `cargo test -p quantrule-model --test extended_readings_golden -- --ignored regenerate_extended_readings_fixture` | Pass; no fixture row changed |
| Event fixture | `cargo test -p quantrule-model --test event_validation -- --ignored regenerate_event_fixtures` | Pass; no fixture row changed |
| V5 golden digest | `cargo test -p quantrule-app --test run_v5_e2e` | 3 passed |
| Coupled worker baseline | `cargo test -p quantrule-backtest-service --test worker path::a_queued_run_matches_the_coupled_baseline` | Pass |
| Formatting | `cargo fmt --all -- --check` | Clean |
| Lints | `cargo clippy -p quantrule-model --all-targets -- -D warnings` | Clean |
| Governance | `qr-governance check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full` |

The pre-change runs used a detached temporary worktree at `95a0bcb9` with only
the new tests copied in; the task worktree was not modified by that check.

## 3. Value evidence

- (a) `participation_series` no longer skips the slow reading and oscillator
  when the fast mean is zero. `a_zero_fast_window_still_publishes_the_slow_reading_and_oscillator`
  uses 55 bars of volume 10 followed by 5 bars of volume 0 and asserts
  `rvol_fast[59] = None`, `rvol_slow[59] = 0.0`, and
  `volume_oscillator[59] = -1.0`.
- (b) `ExtendedEventSeries::compute` and `level_extended_events` now pass a
  measured zero ATR instead of filtering it out. `a_zero_atr_flat_series_emits_a_level_test`
  builds 30 flat bars and asserts `LEVEL_VWAP_TEST` at bar 29.
- (c) The `level.gap_test` registry formula in `docs/registry/indicators.json`
  and the event-verification table now say `0 < abs(gap_atr) <= 0.2`. The code
  already required a non-zero gap, and `a_flat_open_is_not_a_gap_test` still
  asserts no event for an exact zero gap.
- (d) `rsi_reason`, `adx_reason`, and `di_reason` distinguish the seed shortage
  from a zero denominator. `a_flat_family_reports_an_invalid_denominator`
  asserts all four flat-window reasons at bar 40, and the existing short-series
  test still asserts `InsufficientBars` for RSI, ADX, `+DI`, and `-DI`.

## 4. Causality and determinism

- The changed readings use the same rolling windows ending at the current bar;
  no later bar enters a value.
- The changed event path reads only the current bar's ATR and the current
  level/reading, so a zero ATR cannot make an earlier bar change.
- The model prefix, event causality, repeated-run, and canonical-digest tests
  pass. The v5 and coupled worker digests are unchanged.

## 5. No look-ahead and no statistics

The changes use comparison, sign, multiplication, division, and the existing
rolling means. They add no statistic, fitted coefficient, percentile, or future
input. No strategy decision or edge claim is made.

## 6. Result

The AUD-12 implementation evidence passes. Each of the four disputed cases now
has one exact boundary test, the registry and code agree on the gap band, and
the full gate passes. No model baseline or edge claim is made.

## 7. Limitations

- No composed or multi-host stack was started; those are release gates.
- The validation is a sequential same-agent pass, not independent review.
- The checked-in family and extended fixtures do not contain these edge cases,
  so the regeneration produced no row change; the four boundary tests are the
  direct evidence for the corrected values.
- The predictive status of the affected events is unchanged; this is a
  contract-correctness change, not new evidence for or against them.
