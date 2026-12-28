# AI Transparency Log — Balance Price Derived Constructs Model Change

- Date: 2026-12-28 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Plan: [`balance-price-model-change.md`](../../execution-plans/2026-12-28/balance-price-model-change.md)
- Workflow: Model Change + Execution Plan + Model Research campaign execution
- Claim type: Behaviour Claim

## Intent and boundary

Implement the human-approved prerequisite Model Change for
`PROGRAM-2026-12-28-01`: add the seven diagnostic `balance_price` derived
readings, the diagnostic `level.balance_price_test` event, and two fixed
parameters; freeze `model:price-core@2026-12-29` / registry `2026-12-29.1`
under the human one-freeze-per-day exception; add structure-event target
support to `interaction_delta`; regenerate fresh `model_dev` evaluation bundles;
run the ten pre-registered cells once with the cumulative 907-cell correction;
and record the observed results. The work does not accept a claim or baseline,
does not open validation/confirmation, and does not give strategy access.

## Verification and evidence

- Implemented the seven derived readings in the existing profile pass and the
  deterministic causal `level.balance_price_test` event (code 179); added the
  fixed `model.balance_price.migration_bars = 20` and
  `model.balance_price.test_atr = 0.25` parameters, `ExtendedConfig` /
  `ExtendedEventConfig` wiring, spec validation, and provenance fields.
- Registry `2026-12-29.1` adds the outputs, diagnostic event, two parameters,
  and diagnostic claim `CLM-0450` with contracts/relationships; generated
  `indicators.md`, verification manifest/matrices, and client labels; model
  contract is `docs/model/2026-12-29/price-core.md`.
- Regenerated `extended_readings_golden.csv` and
  `extended_events_golden.csv` deliberately; proved the 109 prior reading
  columns and prior event records are unchanged and that the new columns/records
  are additive. Updated model-service oracle to hash `sha256:402b6202…`
  (67,624 bytes), coupled-worker digest to `sha256:d8bd4c0c…`, and v5 golden
  digest to `sha256:4377ba5e…` after observing the deliberate changes.
- Added row, formula, causality, determinism, golden, edge, and property tests;
  added the diagnostic claim boundary test for `CLM-0450`.
- Fixed `interaction_delta` to map the structure `path_reaction` alias to
  `range_atr` for event targets, and fixed v2 claim loading to preserve an
  explicit claim `subject` instead of overwriting it with the claim id. This
  was required because `BP-07-test` and `BP-SUPPORT-va-direction` use
  arbitrary campaign claim ids with registered event subjects.
- Fresh `model_dev` evaluation bundles were generated for BTCUSDT 2018–2020 and
  EURUSD 2018–2019 at 1h from the new model (`model_report` +
  `evaluation-bundle`), with manifests committed under
  `docs/reports/2026-12-28/balance-price-results/evaluation-manifests/`.
- Ten evaluator passes were attempted once each with `--primary-cells 907`:
  `CELL-01`..`CELL-05` were run with the debug build; `CELL-06` timed out in
  the debug build before producing a result, so `CELL-06`..`CELL-10` were run
  with the release build of the same tree. `CELL-06` completed and failed;
  `CELL-07` initially failed on the v2 subject bug, which was fixed, then ran
  once to completion and failed; `CELL-08` and `CELL-09` ran and failed;
  `CELL-10` is an evaluator stop (`in=2541, out=0`) from a structurally
  degenerate frozen state gate. No completed cell was rerun and no cell was
  retuned.
- The full gate result and sequential same-agent Quant Validator record are in
  `docs/reports/2026-12-28/balance-price-model-change-validation.md` and the
  plan verification table; the pass is disclosed as sequential, not independent.
- No claim or baseline was accepted; no validation, confirmation, strategy, or
  portfolio partition was opened.

## Learning

- The campaign's pre-registered `CELL-10` state gate is structurally
  unsatisfiable: the volume-profile median lies inside the value area, so a
  value-area breakout close is always on the same side of `balance_price` as
  the breakout direction. The evaluator's refusal to fabricate an out-of-state
  comparison is correct; the cell is retired as an evaluator stop rather than
  retuned.
- The v2 claim loader previously overwrote an explicit `subject` with the claim
  `id`; prior claims used subject-shaped ids, so the campaign's arbitrary ids
  exposed the bug. Preserving an explicit subject fixes event lookup without
  changing existing subject-shaped claims.
- The risk cell's corrected-alpha bootstrap is heavy in the debug build; using
  the release build of the same source completed it while keeping the algorithm
  and deterministic output unchanged.
- `CELL-08`/`CELL-09` interaction results use the evaluator's existing
  interaction bounds and do not emit permutation control p-values; the campaign
  report records the observed evaluator outputs without inventing a control
  statistic.
