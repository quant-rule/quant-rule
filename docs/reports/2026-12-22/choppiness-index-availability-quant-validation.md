# AUD-2026-12-22-01 Choppiness Index — Quant Validator Record

- Date: 2026-12-22 (UTC)
- Status: Verification record
- Role: Sequential same-agent Quant Researcher / Quant Developer / Quant Validator pass, disclosed as not independent
- Plan: [`docs/execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md`](../../execution-plans/2026-12-22/whole-project-audit-2026-12-22-remediation.md)
- Finding: `AUD-2026-12-22-01`
- Claim type: Behaviour Claim
- Scope: Contract restoration for `choppiness_index`; no claim or baseline acceptance

## 1. Contract ruling and boundary

The registry defines `choppiness_index` (code 78) as
`100*log10(sum(TR,14)/(highest(high,14)-lowest(low,14)))/log10(14)` with
availability `bar 13` and parameter `model.choppiness.window = 14`
(`docs/registry/indicators.json:2795-2813`). Option A of the audit finding was
implemented:

- The choppiness block is no longer nested under the 20-bar `path_window`
  availability gate; it runs on its own `choppiness_window` gate.
- The true-range accumulation covers all 14 bars in the window (the first bar
  uses high-low when no prior close exists; later bars use the previous close),
  matching the registry's 14-TR numerator.
- The extended domain golden fixture was regenerated deliberately. A column
  comparison against baseline `c4092df9` confirmed that only the
  `choppiness_index` column changed.
- A regression test asserts unavailability through bar 12 and availability from
  bar 13.

No event, progression, strategy, execution, or portfolio rule was changed.
`choppiness_index` has no registered events (`"events": []` in the registry).
No claim, baseline, validation partition, or confirmatory partition was
accessed.

## 2. Reproduction evidence

Commands were run in the repository working tree with
`CARGO_TARGET_DIR="$PWD/target/gate"`:

| Check | Command | Observed |
|---|---|---|
| Model crate | `cargo test -p quantrule-model` | All unit, integration, and doctest suites passed; 0 failed |
| Choppiness row contract | `cargo test -p quantrule-model --test per_row_extended_indicators` | 68 passed, 0 failed, 1 ignored regeneration helper |
| Fixture availability | `awk -F, 'NR==1{for(i=1;i<=NF;i++) if($i=="choppiness_index") c=i; next} $c!=""{print "first_nonempty_bar=" $1; exit}' crates/quantrule-model/tests/fixtures/extended_domain_readings_golden.csv` | `first_nonempty_bar=13` |
| Fixture scope | Column-by-column `awk` comparison of the regenerated fixture against `git show HEAD:...` | `only choppiness_index column changed` |
| Format | `cargo fmt --all -- --check` | Pass |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| Docs | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | Pass |

The dedicated regression test is
`choppiness_index_starts_at_registry_availability` in
`crates/quantrule-model/tests/per_row_extended_indicators.rs`. It fails on the
baseline (first non-null at bar 19) and passes after the fix (first non-null at
bar 13).

## 3. Causality and determinism

- The existing `assert_domain_indicator` contract checks prefix causality at
  `CUTOFF = 200`, repeated-run determinism, and empty/single/short inputs for
  `choppiness_index`; the test passes with the regenerated fixture.
- The model crate's `domain_properties`, `edge_cases`, and hardening suites pass,
  including later-bar append invariance and repeated-run determinism.
- The change adds no wall-clock read, randomness, unordered iteration, thread
  order dependence, transcendental operation, or new parameter. It uses the
  existing fixed rational `log10_fixed` helper.

## 4. Residual risks and limitations

- Independent review was not available; the Quant Researcher, Quant Developer,
  and Quant Validator passes were performed sequentially by the same agent and
  are not represented as independent review.
- The golden fixture is a regression lock generated from the implementation, not
  an independent oracle. The registry formula and the explicit TR-count
  correction are the contract basis for the changed values.
- Any model bundle that published `choppiness_index` will change its values from
  bar 13 onward and now publish bars 13–18 that were previously null. No
  backtest, strategy baseline, or claim was re-run or accepted here; a later
  model/strategy run that consumes the reading must use a fresh model artifact.
- Postgres-only concurrency tests, composed, multi-host, HA, and browser E2E
  tiers were not run.
