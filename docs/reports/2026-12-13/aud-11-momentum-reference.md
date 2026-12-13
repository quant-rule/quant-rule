# AUD-11 Momentum Slope-Flip Reference Validation

- Date: 2026-12-13 (UTC)
- Scope: `signal.momentum_slope_flip` reference value
- Plan: [`whole-project-audit-model-remediation.md`](../../execution-plans/2026-12-13/whole-project-audit-model-remediation.md), MWP1
- Claim type: implementation validation; no edge claim

## 1. Boundary

This record covers one published event field: the `reference_value` of
`signal.momentum_slope_flip`. The model contract says `0.0`; the detector
published the previous slope. The change publishes `0.0`.

It does not accept a model baseline, claim an edge, or open the strategy or
portfolio tier. The Quant Researcher, Quant Developer, and Quant Validator
passes were performed sequentially by the same agent. They are not independent
agents or independent model judgments. The human approved M1 before the change.

## 2. Reproduced checks

| Check | Command | Observed |
|---|---|---|
| Model tests | `cargo test -p quantrule-model` | Pass |
| Event fixture | `cargo test -p quantrule-model --test event_validation` | 9 passed, 1 ignored |
| V5 golden digest | `cargo test -p quantrule-app --test run_v5_e2e` | 3 passed |
| Coupled worker baseline | `cargo test -p quantrule-backtest-service --test worker path::a_queued_run_matches_the_coupled_baseline` | Pass |
| Formatting and lints | `cargo fmt --all -- --check`; clippy via `tools/gate.sh` | Clean |
| Governance | `qr-governance check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full` |

## 3. Value evidence

- `signal.momentum_slope_flip` now publishes `reference_value = 0.0` in
  `crates/quantrule-model/src/events/extended/families/momentum.rs`.
- The unit contract in `crates/quantrule-model/src/events/extended/families.rs`
  asserts `0.0`.
- `family_events_golden.csv` changed one row (code 153) from `0.1` to `0`.
- `extended_events_golden.csv` changed 54 code-153 rows from the previous slope
  to `0`; no other event row changed.
- The occurrence-uniqueness test now includes the primary measurement in its
  key. Two different momentum events can share a source, bar, direction, and
  zero reference while publishing different primary values; without that field
  the test conflated them. The duplicate-record guard is otherwise unchanged.
- The canonical digest is sensitive to the event bytes, so the v5 and coupled
  baselines moved deliberately:
  - v5: `sha256:b4d7ae52…` → `sha256:954f7c11…`
  - coupled worker: `sha256:c93b39a7…` → `sha256:9232bbff…`

## 4. Causality and determinism

- The detector reads `momentum_atr_slope[t]` and `momentum_atr_slope[t-1]`; the
  reference value is a constant `0.0`, so no later bar enters the field.
- The model prefix tests, the event causality test, and the repeated-run test
  pass.
- The fixture regeneration was deterministic: rerunning
  `regenerate_event_fixtures` produced byte-identical fixture files (SHA-256
  compared before and after).

## 5. No look-ahead and no statistics

The change publishes a constant reference defined by the contract. It adds no
statistic, fitted coefficient, or future input. The event remains `signal`, and
its predictive status remains `pending` in `docs/model/2026-11-06/event-verification.md`.

## 6. Result

The AUD-11 implementation evidence passes: the contract, code, unit test, family
fixture, and extended fixture agree on `0.0`. No model baseline or edge claim is
made.

## 7. Limitations

- No composed or multi-host stack was started; those are release gates.
- The validation is a sequential same-agent pass, not independent review.
- The predictive status is unchanged; this is a contract-correctness change, not
  new evidence for or against the event.
