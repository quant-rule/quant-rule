# Balance Price Diagnostic Reading — Quant Validator Record

- Date: 2026-12-28 (UTC)
- Model: `model:price-core@2026-12-28`
- Registry: `2026-12-28.1`
- Claim: `CLM-0449` (`balance_price`, diagnostic)
- Plan: [balance-price.md](../../execution-plans/2026-12-28/balance-price.md)
- Claim type: Behaviour Claim
- Verdict: Pass, with the process limitation disclosed below
- Disclosure: This was a sequential same-agent Quant Validator pass. No separate
  independent agent or model judgment was available; it is not an independent
  review.

## Reproduction and evidence

| Check | Command | Observed result |
|---|---|---|
| Model row and golden tests | `cargo test -q -p quantrule-model --test per_row_extended_indicators --test extended_readings_golden --test edge_cases --test domain_properties` | Passed: 4, 9, 4 (+1 ignored), 70 (+1 ignored) tests |
| Full model suite | `cargo test -q -p quantrule-model` | Passed, including portfolio ownership count 88 |
| Strategy claim boundary | `cargo test -q -p quantrule-backtest --lib strategy::claim` | 15 passed; `CLM-0449` is diagnostic and rejected as `ClaimIneligible` |
| Model bundle artifact tests | `cargo test -q -p quantrule-app --lib artifact::model_bundle` | 37 passed; `balance_price` present in flat and volume slices |
| Model service oracle | `cargo test -q -p quantrule-model-service` | Passed; updated model identity `model:price-core@2026-12-28`, registry `2026-12-28.1`, oracle hash `sha256:f1e801e5ca07df38464521eee5bac0a115681c51f3e2241c9b8ec17323bdf61c`, byte length 67,593 |
| Prior fixture columns | Compare `HEAD` and working `extended_readings_golden.csv` columns 1..108 | Identical; 108 old columns unchanged, 109th column is `balance_price` |
| Governance checks | `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` (88 indicators, 174 events, 449 claims, 152 parameters) |
| Full gate | `tools/gate.sh` | `gate passed: full`; fmt, clippy `-D warnings`, workspace tests, rustdoc, checkers, svelte-check (0 errors/warnings), bun test (382 passed), and vite build passed |

## Assessment

- The implementation matches the approved contract: window 96 bars
  (`model.profile.window`), 24 bins (`model.profile.bins`), typical-price
  allocation, lowest bin index crossing half of total volume, bin-center price,
  null on incomplete/missing/zero volume or `high <= low`.
- The reading is causal and deterministic; it lives inside the existing profile
  pass and introduces no I/O, clock, randomness, unordered iteration, new
  parameter, event, or dependency.
- `balance_price` is diagnostic-only, has no events, is not strategy-readable,
  and does not change existing readings. No realized-price proxy or metrics
  layer was added.
- The accepted baseline `MODEL-2026-12-25-01` is untouched history for
  `model:price-core@2026-12-25`; no baseline is accepted for this edition.
- Golden fixture, model-service oracle hash, v5 end-to-end digest, and worker
  coupled-baseline digest were updated deliberately for the new model edition.

## Residual risks

- No independent Quant Validator agent ran; the pass is a disclosed sequential
  same-agent review.
- The new edition has no accepted model baseline; any strategy use remains
  blocked by the existing claim and baseline gates.
- The 96-bar window is the existing profile window and is not intended as a
  long-horizon realized-price/balance proxy.
