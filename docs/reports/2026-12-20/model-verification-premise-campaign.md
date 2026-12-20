# Model Verification Ten-Premise Campaign — Evidence Result

- Date: 2026-12-20 (UTC)
- Program: `PROGRAM-2026-12-20-01`
- Status: Closed `no_edge`; 10/10 exploratory cells failed the pre-registered screen and are retired; no claim accepted, no baseline changed, no validation/confirmatory access
- Owner: Quant Researcher / Quant Developer / sequential same-agent Quant Validator pass (not independent review)
- Workflow: [Model Research](../../workflows/model-research.md), [Improvement Workflow](../../workflows/improvement-workflow.md)
- Charter: [`model-verification-ten-premise-campaign.md`](../../governance/2026-12-20/model-verification-ten-premise-campaign.md)
- Pre-registration: [`claims.json`](../../../config/research/PROGRAM-2026-12-20-01/claims.json), [`program.json`](../../../config/research/PROGRAM-2026-12-20-01/program.json)
- Raw evidence: [`model-verification-results/`](model-verification-results/) (`cell-results.json`, `CELL-01`..`CELL-10`, evaluation manifests)
- Parent verification: [`elpm-production-reverification.md`](elpm-production-reverification.md)
- Quant validation: [`model-verification-ten-premise-validation.md`](model-verification-ten-premise-validation.md) (sequential same-agent; not independent)
- Claim type: Behaviour Claim; exploratory model research, no edge claim

## 1. Purpose and boundary

Evaluate ten previously untested, pre-registered model-tier premises once on
`model_dev` after verifying the ELPM production integration. The campaign reads
no validation, confirmation, strategy, or portfolio partition; it accepts no
claim, changes no accepted baseline, and keeps `model:price-core@2026-12-13`,
`MODEL-2026-12-15-01`, and ELPM's diagnostic-only status unchanged. The Quant
Researcher, Quant Developer, and Quant Validator passes were sequential
same-agent passes, not independent review.

## 2. Inputs and method

| Field | Value |
|---|---|
| Model portfolio | Existing 15-line model outputs; no model or configuration change |
| Registry | `docs/registry/indicators.json` `2026-12-20.1` |
| Evaluation bundles | Five archived full bundles: BTCUSDT 2018–2020, EURUSD 2018–2019, 1h |
| Bundle manifests | `docs/reports/2026-12-20/model-verification-results/evaluation-manifests/` (SHA-256 of each manifest in §6) |
| Claims config | `config/research/PROGRAM-2026-12-20-01/claims.json` SHA-256 `ce48b7fe26d03a6fb84f8ca033b23ec64eac7089f417687b04a685ff79891e0b` |
| Program manifest | `config/research/PROGRAM-2026-12-20-01/program.json` SHA-256 `3e7838cab838cbbda0657b0c068bce266a378930dc3d910b2b36c134afaec44d` |
| Partition | `model_dev` 2018-01-01..2020-12-31 |
| Horizon / costs / seed | 20 bars / 0 bps / 0 |
| Correction | Cumulative recorded search ledger 887 prior + 10 new = 897 opportunities; alpha `0.05 / 897 = 0.00005574136008918618` |
| Evaluator invocation | `qr-governance improvement model-claim --primary-cells 897 --random-draws 2000 --shuffle-draws 2000 --min-instruments 2`; the evaluator raises permutation draws to the resolution required by corrected alpha (17,918 draws) |
| Source CSV SHA-256 | BTCUSDT `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1`; EURUSD 2018 `675ae5723d9fc9dca979117edaeaf293c6eaf322aaae8afa47ff42cc42cc35d8`; EURUSD 2019 `deddd34016f37f92ae52b2dad1721b811bb21023cb1ed8188c7d7629f5590525` |

The ten claims are unchanged in `claims.json`: eight event-magnitude premises
(two Keltner breakout/position, two volatility-asymmetry, TSI cross, structure
change, fresh extreme, VWAP slope; `range_atr` or `abs_return_atr`), one
Keltner-test structure premise (`path_reaction`), and one ATR-bearish-divergence
direction premise (`barrier_net`). Every claim was run exactly once; no variant
or threshold change followed a result.

## 3. Results

Magnitude effect is event minus matched non-event mean forward outcome in ATR
(`range_atr` or `abs_return_atr`). Structure uses the registered `path_reaction`
outcome (`range_atr` comparison). Direction effect is direction-matched event
lift. `LCB95` is the evaluator's nominal 95% lower bound; `Corr LCB` is the
campaign-corrected bound at alpha `5.574e-5`. The screen requires
`campaign_verdict == pass`; a nominal `verdict == pass` does not pass the
campaign correction.

| Cell | Claim | Type / metric | n | Clusters | Effect | LCB95 | Corr LCB | Control p | Verdict / campaign | Screen |
|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| `CELL-01` | `signal.keltner_breakout` | M / `range_atr` | 1,224 | 825 | +0.1173 | -0.0778 | -0.2838 | 0.11784 | fail / fail | fail; retired |
| `CELL-02` | `signal.keltner_position` | M / `range_atr` | 2,419 | 1,397 | +0.0990 | -0.0367 | -0.1800 | 0.08004 | fail / fail | fail; retired |
| `CELL-03` | `level.keltner_test` | S / `path_reaction` | 2,113 | 895 | -0.0172 | -0.2074 | -0.4083 | 0.58389 | fail / fail | fail; retired |
| `CELL-04` | `signal.volatility_asymmetry_high` | M / `abs_return_atr` | 1,021 | 678 | +0.2408 | +0.0023 | -0.2496 | 0.00535 | pass / fail | fail; retired |
| `CELL-05` | `signal.volatility_asymmetry_low` | M / `abs_return_atr` | 955 | 608 | +0.0644 | -0.1298 | -0.3350 | 0.23846 | fail / fail | fail; retired |
| `CELL-06` | `divergence.atr_bearish` | D / `barrier_net` | 480 | 385 | -1.58% | -10.39% | n/a (controls fail; grade D) | random 0.77497 / shuffle 1.0 | fail / fail | fail; retired |
| `CELL-07` | `signal.tsi_cross` | M / `range_atr` | 1,093 | 802 | +0.0118 | -0.1955 | -0.4146 | 0.44649 | fail / fail | fail; retired |
| `CELL-08` | `signal.structure_change` | M / `range_atr` | 2,113 | 1,330 | -0.1104 | -0.2434 | -0.3838 | 0.93289 | fail / fail | fail; retired |
| `CELL-09` | `signal.extreme_new` | M / `range_atr` | 5,794 | 1,608 | +0.0920 | -0.0361 | -0.1714 | 0.01695 | fail / fail | fail; retired |
| `CELL-10` | `signal.vwap_slope` | M / `range_atr` | 861 | 726 | -0.0615 | -0.2730 | -0.4964 | 0.68701 | fail / fail | fail; retired |

`CELL-04` is the only cell with a nominal evaluator pass (`n` 1,021, effect
`+0.2408 ATR`, 95% LCB `+0.0023`). It fails the pre-registered campaign screen:
the corrected LCB is `-0.2496` and the random control p-value `0.005351`
exceeds the corrected alpha `0.00005574`. The declared `min_effect` was `0.05`
and the instrument means were not uniformly positive in the rank sense; the
recorded result is a nominal-pass/campaign-fail, not a candidate.

`CELL-06` registers a `direction` claim for `divergence.atr_bearish`; its
event direction was bearish in all 480 eligible entries across five bundles,
with two negative instrument lifts (BTCUSDT `-1.36%`, EURUSD `-2.48%`), grade
D, random p `0.77497`, shuffle p `1.0`, and back-lag lift `-0.0950`; it fails.

Every cell has n >= 200 and clusters >= 20. The evaluator's campaign-corrected
verdict and every cell's pre-registered screen fail; no cell is a development
candidate. Every cell is retired with `final_disposition: retired_no_edge`.

## 4. Per-instrument and fold evidence

Instrument entries and rank correlations are in
`model-verification-results/CELL-xx/claim.json`. Summary of the per-cell
eligible counts across the five bundles (BTCUSDT 2018/2019/2020, EURUSD
2018/2019): `CELL-01` 321/252/307/212/132; `CELL-02`
637/533/575/370/304; `CELL-03` 533/472/491/371/246; `CELL-04`
258/247/284/128/104; `CELL-05` 268/225/205/146/111; `CELL-06` pooled
instrument entries BTCUSDT 386, EURUSD 94; `CELL-07` 261/299/279/126/128;
`CELL-08` 543/569/562/239/200; `CELL-09` 1,413/1,282/1,440/946/713;
`CELL-10` 216/241/227/95/82. `CELL-06` year folds are 2018 n=188
lift -6.11%, 2019 n=160 +2.19%, 2020 n=132 +0.29%; no fold supports a
directional edge and the pooled result is negative.

## 5. Reproducibility and verification

- `CELL-04` was rerun into a second output directory; `claim.json` and
  `claim.md` were byte-identical (`claim.json` SHA-256
  `035defe7bd50a52a1d001c1de2891a9217217c124b9f51892797dbccc5cae3b2`).
- All ten raw `claim.json`/`claim.md` pairs are committed under
  `model-verification-results/CELL-01`..`CELL-10`.
- Evaluation manifest SHA-256: BTCUSDT-2018
  `7dbc0b997b1c65fad1996565354b7cdebfa9b742e2c1f3ececb46eb4d3f26733`;
  BTCUSDT-2019 `0dbdbfba0f18e7e1cb32df4fbb41dc001b0ae01984fdffc46471a76ff15068ac`;
  BTCUSDT-2020 `866edb2c8d9a06d7f5e2c8afc9080e1a8b46c92bcb374e52506a7ef0c377ca93`;
  EURUSD-2018 `352eed19f582fe25208ab67ddc7c9fc3d76d1f4d531f050c1e94bfa11a418131`;
  EURUSD-2019 `62d6147263dfbc0afa3b810a74a2d61347320741e004407af56151121fca2c74`.
- Structured summary: `model-verification-results/cell-results.json`
  SHA-256 `6a4b01671ee1743869031fd1ef2b939ac9b4092abcb45cc5f22e44f7bd72e2ec`.
- Commands executed: `cargo run -q -p quantrule-governance -- research program
  --program config/research/PROGRAM-2026-12-20-01/program.json --check` (ok,
  cells=10 primary=10) and ten `qr-governance improvement model-claim` runs
  using the five eval-all bundle directories, `--claims
  config/research/PROGRAM-2026-12-20-01/claims.json`, `--registry
  docs/registry/indicators.json`, `--partition model_dev --split-start
  2018-01-01 --split-end 2020-12-31 --timeframe 3600 --cost-bps 0 --seed 0
  --primary-cells 897 --random-draws 2000 --shuffle-draws 2000
  --min-instruments 2`.

## 6. Limitations and disposition

- Two instruments, five instrument-years, one timeframe, one 20-bar horizon,
  0 bps costs, and no execution, position sizing, or P&L; this is an
  exploratory model-information screen, not a strategy or edge claim.
- Forward windows overlap; clusters are horizon-gapped by the evaluator. The
  five bundles are reused development evidence; the cumulative 897-opportunity
  correction is used to avoid treating repeated development searches as
  independent.
- Direction and structure claims use the registered barrier/path evaluators;
  magnitude claims report event-minus-non-event means and rank-IC per bundle.
  `CELL-04`'s nominal pass is not a candidate; all ten cells are retired and
  no claim/baseline is accepted.
- The review is a sequential same-agent pass, not independent Quant Validator
  review; `ELPM-CPR-001` Record B remains incomplete and no validation or
  confirmation partition was accessed.

## 7. Route and stop

The campaign closes `no_edge` with all ten premises retired. No new hypothesis
is derived by changing a failed premise's threshold, horizon, state, target,
or timeframe. A future premise needs a new approved charter and must respect
the cumulative search ledger and disjoint development/validation rules.
