# RVOL Characterization — Development Run Result

- Date: 2026-12-16 (UTC)
- Status: Development run complete; no candidate passes; human reviewed 2026-12-16 and closed `no_edge`; no validation access opened
- Program: `PROGRAM-2026-12-16-01`
- Protocol: [`protocol.json`](../../../config/research/PROGRAM-2026-12-16-01/protocol.json) (amended admissible-year version approved 2026-12-16)
- Evidence: [`rvol-characterization-development.json`](rvol-characterization-development.json)
- Claim type: development result; no accepted baseline or edge claim

## 1. Boundary and setup

The development run used the approved candidate edition
`model:price-core@2026-12-16` and the amended protocol with admissible
2018–2020 instrument-years only; `GOOGLUSUSD` is excluded. Data were uploaded
to profile `rvol-development-2026-12-16` and modeled through the running data
model stage service with config `cfg_1906f4bbf50a` (model ladder `15m` and
`1h`), producing 14 year-slice model bundles. The extractor read only published
`readings.csv` files; no raw candle source was read by the evaluator.

The run followed the frozen 26-cell protocol: Bonferroni alpha `0.05/26`,
100,000 draws with seed `20261216`, domain seeds +1/+2, exact segment metrics,
cluster influence SE, block bootstrap, randomization and chunk-shuffle controls,
non-overlap sensitivity, count-only preflight, and the separate power/MDE gate.
`model_confirmation` was not opened and no validation partition was read.

## 2. Result

No cell passes the development gate. Twelve cells reach the outcome stage and
fail the corrected lower-bound/minimum-effect/control/sensitivity criteria;
fourteen cells stop at the pre-outcome count/power gate as `underpowered` and
report no outcome fields. The underpowered cells are not rescued by pooling.
The failed and underpowered cells are not promoted to confirmation; per the
charter, a failed claim is retired and an underpowered claim remains
unvalidated, subject to the human development-result review.

| Cell | Status | Effect | LCB | Bootstrap LCB | Random p | Shuffle p | Non-overlap LCB | Preflight n | MDE |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `RVOL-CHAR-A-ABS` | fail | 0.1527 | 0.0458 | 0.0481 | 0.497255 | 0.000010 | -0.1448 | 20239 | 0.0277 |
| `RVOL-CHAR-B-ABS` | underpowered | — | — | — | — | — | — | 5098 | 0.0552 |
| `RVOL-CHAR-C-ABS` | underpowered | — | — | — | — | — | — | 2547 | 0.0781 |
| `RVOL-CHAR-A-RANGE` | fail | 0.2647 | 0.1512 | 0.1511 | 0.498215 | 0.000010 | -0.1155 | 20239 | 0.0277 |
| `RVOL-CHAR-B-RANGE` | fail | 0.2304 | -0.0114 | -0.0073 | 0.498135 | 0.504135 | -0.0600 | 5098 | 0.0552 |
| `RVOL-CHAR-C-RANGE` | fail | 0.1646 | -0.2704 | -0.2701 | 0.497075 | 0.098659 | -0.3333 | 2547 | 0.0781 |
| `RVOL-CHAR-D-A-ABS-1-5` | underpowered | — | — | — | — | — | — | 20322 | 0.0277 |
| `RVOL-CHAR-D-A-ABS-6-10` | underpowered | — | — | — | — | — | — | 20292 | 0.0277 |
| `RVOL-CHAR-D-A-ABS-11-20` | underpowered | — | — | — | — | — | — | 20239 | 0.0277 |
| `RVOL-CHAR-D-A-ABS-21-40` | underpowered | — | — | — | — | — | — | 20129 | 0.0278 |
| `RVOL-CHAR-D-B-ABS-1-5` | underpowered | — | — | — | — | — | — | 5124 | 0.0551 |
| `RVOL-CHAR-D-B-ABS-6-10` | underpowered | — | — | — | — | — | — | 5114 | 0.0551 |
| `RVOL-CHAR-D-B-ABS-11-20` | underpowered | — | — | — | — | — | — | 5098 | 0.0552 |
| `RVOL-CHAR-D-B-ABS-21-40` | underpowered | — | — | — | — | — | — | 5084 | 0.0553 |
| `RVOL-CHAR-D-A-RANGE-1-5` | fail | 0.5793 | 0.4883 | 0.5066 | 0.497175 | 0.000010 | 0.5103 | 20322 | 0.0277 |
| `RVOL-CHAR-D-A-RANGE-6-10` | fail | 0.4835 | 0.3982 | 0.4136 | 0.498815 | 0.000010 | 0.1758 | 20292 | 0.0277 |
| `RVOL-CHAR-D-A-RANGE-11-20` | fail | -0.4407 | -0.5402 | -0.5306 | 0.500545 | 1.000000 | -0.7866 | 20239 | 0.0277 |
| `RVOL-CHAR-D-A-RANGE-21-40` | fail | 0.4786 | 0.3612 | 0.3681 | 0.496365 | 0.000010 | -0.2022 | 20129 | 0.0278 |
| `RVOL-CHAR-D-B-RANGE-1-5` | underpowered | — | — | — | — | — | — | 5124 | 0.0551 |
| `RVOL-CHAR-D-B-RANGE-6-10` | underpowered | — | — | — | — | — | — | 5114 | 0.0551 |
| `RVOL-CHAR-D-B-RANGE-11-20` | underpowered | — | — | — | — | — | — | 5098 | 0.0552 |
| `RVOL-CHAR-D-B-RANGE-21-40` | underpowered | — | — | — | — | — | — | 5084 | 0.0553 |
| `RVOL-CHAR-E-A-ABS` | fail | 0.7691 | 0.6478 | 0.6520 | 0.495795 | 0.000010 | 0.0773 | 86239 | 0.0134 |
| `RVOL-CHAR-E-B-ABS` | fail | 0.0219 | -0.4961 | -0.4799 | 0.499325 | 0.518435 | -0.6638 | 9628 | 0.0402 |
| `RVOL-CHAR-E-A-RANGE` | fail | 1.4728 | 1.3319 | 1.3389 | 0.498195 | 0.000010 | 0.5255 | 86239 | 0.0134 |
| `RVOL-CHAR-E-B-RANGE` | fail | -0.2752 | -0.8497 | -0.8293 | 0.496225 | 0.877851 | -0.9992 | 9628 | 0.0402 |

## 3. Interpretation and limitations

- The development gate stops the candidate family: there is no passing cell to
  submit for one-shot `model_confirmation` validation, and no strategy or
  portfolio tier is opened.
- Underpowered cells (`B-ABS`, `C-ABS`, and all `D-A-ABS`, `D-B-*` cells) did
  not reach outcome evaluation because the conservative pre-outcome power
  assumption (`sigma=1`, `design_effect=1`) yields MDE above their declared
  minimum effects. They remain unvalidated, not failed by outcome.
- The block-randomization and chunk-shuffle controls report p-values near 0.5
  for the outcome-evaluated cells (observed randomization p range 0.496–0.501
  and shuffle p mostly near the floor or 0.5); under the frozen block-resampling
  procedure these controls did not provide a rejection evidence and therefore no
  cell passes. This is recorded as a limitation of the frozen control/method for
  the development result; the protocol was not changed after seeing outcomes.
- No claim is accepted and no baseline is created. `MODEL-2026-12-15-01` remains
  the accepted model baseline and is unchanged.
- The result evidence is deterministic for the recorded protocol, bundles, seeds,
  and config; no post-result threshold, cell, or rule was changed.

## 4. Human review required

On 2026-12-16 the human reviewed the development result with instruction
`aproved proceed` and approved the `no_edge` closeout:

1. The 12 failed claims (`RVOL-CHAR-A-ABS`, `RVOL-CHAR-A-RANGE`,
   `RVOL-CHAR-B-RANGE`, `RVOL-CHAR-C-RANGE`, four `RVOL-CHAR-D-A-RANGE-*`, and
   four `RVOL-CHAR-E-*`) are recorded `retired` in `docs/registry/validation.json`.
2. The 14 underpowered claims remain `not_accepted`/pending with a recorded
   decision that they were not evaluated on outcomes; no new threshold or
   variant is allowed after the result.
3. `PROGRAM-2026-12-16-01` is closed `no_edge`; no `model_confirmation`
   validation access was opened and `MODEL-2026-12-15-01` is unchanged.
