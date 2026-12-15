# Model Ten-Premise Campaign — Evidence Result

- Date: 2026-12-15 (UTC)
- Status: Complete; `CELL-10` passed the exploratory screen then stopped at validation preflight as underpowered; `development_only`; no baseline
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-15-01`](../../governance/2026-12-15/model-ten-premise-campaign.md)
- Pre-registration: [`claims.json`](../../../config/research/PROGRAM-2026-12-15-01/claims.json), [`program.json`](../../../config/research/PROGRAM-2026-12-15-01/program.json)
- Claim type: Behaviour Claim; exploratory model research, no edge claim
- Addendum (2026-12-15): the cumulative 100-premise continuation
  [`model-hundred-premise-campaign.md`](model-hundred-premise-campaign.md)
  supersedes the 10-cell candidate interpretation. Under the cumulative
  Bonferroni correction over 100 cells (alpha 0.0005), `CELL-10` fails the
  random-control threshold (p 0.000999 > 0.0005) and remains `development_only`
  after its underpowered validation preflight. The continuation finds three new
  development candidates (`CELL-15`, `CELL-52`, `CELL-57`).

## 1. Purpose and boundary

Run ten distinct pre-registered model-tier premises on `model_dev` and record
whether any measurement carries forward magnitude, direction, or context
information. The campaign does not open `model_validation`, submit a strategy or
portfolio run, accept a baseline, or claim EV. The Quant Researcher and Quant
Validator passes were performed sequentially by one agent session; this is not
an independent review or independent model judgment.

## 2. Inputs and protocol

| Field | Value |
|---|---|
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` |
| Model config SHA-256 | `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Bundles | Five archived `campaign:<instrument>:<year>` bundles from the 2026-12-14 model-amplification run; spec SHA-256 `769c4634240e353f9ad135b59c85d01983713bb171275a80ea3869eca68eea2c` |
| Partition | `model_dev` 2018-01-01..2020-12-31, 1h |
| Instruments | BTCUSDT 2018–2020; EURUSD 2018–2019 |
| Outcome | 20-bar forward window; direction barrier 1 ATR target / 1 ATR stop; reading magnitude per typed claim |
| Controls | 1,000 random and 1,000 shuffle draws; back-lag 20 for direction/context |
| Cost | 0 bps |
| Seed | 0 |
| Correction | Bonferroni over 10 cells; corrected alpha 0.005; reading claims also require a 99.5% campaign-corrected contrast LCB > 0 (z = 2.807) |
| Source SHA-256 | BTCUSDT `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1`; EURUSD `52dd8d1656fffdcb81921dc0dc27c175a6b74f42100c1d139eabee4142cafd50` |

The ten exact claims were frozen before the first evaluation. Reading claims
were evaluated with `qr-governance improvement model-claim`; direction and
context claims use the same evaluator's barrier/state-gate path. Bundle
readings and events are unchanged; derived prediction streams for
`signal.opening_range_fade` and `signal.momentum_zero_cross` project the
registered event at `available_bar_index`.

## 3. Power preflight

Count-only preflight before the first outcome evaluation:

| Cell | Preflight entries | Minimum | Result |
|---|---:|---:|---|
| `CELL-01` `rvol` | 33,317 | 200 | pass |
| `CELL-02` `adx` | 33,285 | 200 | pass |
| `CELL-03` `rsi` | 33,337 | 200 | pass |
| `CELL-04` `vwap_distance_atr` | 33,301 | 200 | pass |
| `CELL-05` `poc_distance_atr` | 33,006 | 200 | pass |
| `CELL-06` `body_ratio` | 33,337 | 200 | pass |
| `CELL-07` `cmf` | 33,317 | 200 | pass |
| `CELL-08` `gap_atr` | 33,337 | 200 | pass |
| `CELL-09` `signal.opening_range_fade` | 769 | 200 | pass |
| `CELL-10` `momentum_zero_cross` + `rvol_regime=1` | 322 | 200 | pass |

## 4. Results

Magnitude effect is the high-half minus low-half mean forward outcome in ATR;
direction effect is lift; context effect is state increment. LCB is the
cluster-robust lower bound at the named confidence.

| Cell | Claim | Type | n | Clusters | Effect | 95% LCB / state LCB | Corrected LCB / criterion | Screen |
|---|---|---|---:|---:|---:|---:|---|---|
| `CELL-01` | `rvol` | magnitude | 33,317 | 1,872 | +0.0415 ATR | -0.0637 | -0.1091 | fail (effect < 0.1, LCB ≤ 0) |
| `CELL-02` | `adx` | magnitude | 33,285 | 1,868 | -0.3103 ATR | -0.5053 | -0.5895 | fail (negative effect) |
| `CELL-03` | `rsi` | magnitude | 33,337 | 1,872 | +0.1072 ATR | -0.0629 | -0.1364 | fail (LCB ≤ 0) |
| `CELL-04` | `vwap` | magnitude | 33,301 | 1,868 | +0.2269 ATR | +0.0255 | -0.0615 | fail campaign correction; retired |
| `CELL-05` | `volume_profile` | magnitude | 33,006 | 1,853 | +0.2649 ATR | +0.0345 | -0.0651 | fail campaign correction; retired |
| `CELL-06` | `candle_anatomy` | magnitude | 33,337 | 1,872 | +0.0150 ATR | -0.0432 | -0.0684 | fail (effect < 0.05, LCB ≤ 0) |
| `CELL-07` | `cmf` | magnitude | 33,317 | 1,872 | +0.0761 ATR | -0.1370 | -0.2291 | fail (effect < 0.1, LCB ≤ 0) |
| `CELL-08` | `gap` | magnitude | 33,337 | 1,872 | +0.0003 ATR | -0.0857 | -0.1228 | fail (LCB ≤ 0) |
| `CELL-09` | `signal.opening_range_fade` | direction | 767 | 619 | -2.29% lift | -7.57% | grade D | fail (controls, lift, replication) |
| `CELL-10` | `momentum_zero_cross_rvol_high` | context | 322 | 287 | +8.25% increment | +2.14% state LCB | grade A, alpha 0.005 | **pass; candidate** |

`CELL-04` and `CELL-05` reach the evaluator's nominal 95% lower bound but fail
the pre-registered campaign-corrected 99.5% lower bound. They are retired and
are not candidates. `CELL-09` is grade D: BTCUSDT lift is negative (-3.68%),
EURUSD is weakly positive (+1.70%), controls fail (random p 0.9171, shuffle p
1.0), and only one instrument is positive.

### 4.1 Candidate detail — `CELL-10`

| Field | Value |
|---|---|
| Claim | `rvol_regime=1` conditions `signal.momentum_zero_cross` direction |
| State gate | `rvol_regime` value `1` (high relative volume, `rvol >= 2.0`) at the prediction bar |
| Predictions / state entries | 4,120 / 322 (coverage 7.82%) |
| Clusters | 287 |
| Hit rate / base rate | 58.39% / 48.53% |
| State lift / LCB | +9.86% / +2.14% |
| State increment | +8.25% |
| Unconditional target lift | +1.60% (LCB -0.28%, random p 0.0330) |
| Controls | random p 0.000999, shuffle p 0.000999; back-lag lift -5.19% (n 30) |
| Replication | 2/2 distinct instruments positive: BTCUSDT n 252, lift +11.13%; EURUSD n 70, lift +5.26% |
| Year folds | 2018 n 81, +10.90%; 2019 n 155, +8.23%; 2020 n 86, +11.82% |
| Evaluator grade / verdict | A / pass at corrected alpha 0.005 |

`CELL-10` passes the declared exploratory screen as a **context claim candidate**,
not a standalone directional baseline. Its target claim
(`signal.momentum_zero_cross`) is currently `legacy` in the registry and the
context claim is pre-registered only in the campaign claims file; both require
registration/typing in the validation contract before a baseline could cite
them. No baseline is accepted and the strategy tier remains closed.

## 5. Validation preflight

One-shot validation access for `CELL-10` was approved on 2026-12-15 by the
human instruction to continue with the recorded recommendation. The validation
protocol is frozen in
`config/research/PROGRAM-2026-12-15-01/cells/CELL-10-VALIDATION/protocol.json`;
prior use of `model_validation` 2021–2022 by `PROGRAM-2026-12-14-01` `CELL-03`
is disclosed.

The count-only preflight on the archived `model_validation` bundles found 162
eligible state-gated entries (148 clusters) against the pre-registered minimum
of 200 entries: BTCUSDT 2021 63, BTCUSDT 2022 91, EURUSD 2021 2, EURUSD 2022 6.
The sample gate fails; validation outcomes were not evaluated and no hit rate,
lift, or control was computed. The cell stops as **underpowered** and is
`development_only`; it is not retried with a variant. The record is
[`cell-10-validation.md`](cell-10-validation.md).

## 6. Verdict and route

The ten-premise campaign produced one exploratory candidate, `CELL-10`, a
high-relative-volume context condition on momentum zero crosses on `model_dev`.
The other nine cells are retired, including the two nominal 95% magnitude
passes that fail the pre-registered campaign correction. The candidate's
validation preflight is underpowered, so there is no validated prediction and no
model baseline.

The campaign closes `development_only` and the strategy tier remains closed.
Because no validated prediction survived, the Expert Assessment workflow is
opened with the complete ten-premise evidence and the underpowered validation
preflight; the dossier is `ASSESS-2026-12-15-01`.

## 7. Limitations

- Two instruments and five development instrument-years; 1h only; one 20-bar
  horizon; zero cost; no execution or P&L.
- `CELL-10` has 322 state-gated entries (7.82% of 4,120 predictions), two
  instruments, and three year folds; it is exploratory and not out-of-sample.
- The state gate is `rvol_regime=1`; the target event claim is `legacy` and the
  context claim is not yet in the registry validation contract.
- The validation preflight found only 162 eligible entries (8 in EURUSD across
  2021–2022); outcomes were not evaluated and the threshold was not lowered.
- Reading magnitude effect is a high-half minus low-half contrast; it is a
  model-information diagnostic, not a strategy rule.
- The review is a sequential same-agent Quant Researcher/Quant Validator pass,
  not an independent validator record.
- Local raw outputs are under
  `/home/zantgo/quant-rule-data/tmp/model-ten-premise-2026-12-15/out/` and are
  not tracked; the tables above are the durable record.

## 8. Reproduction

```text
qr-governance improvement model-claim \
  --bundle BTCUSDT-2018=<bundle> --bundle BTCUSDT-2019=<bundle> \
  --bundle BTCUSDT-2020=<bundle> --bundle EURUSD-2018=<bundle> \
  --bundle EURUSD-2019=<bundle> --claim-id <claim-id> \
  --claims config/research/PROGRAM-2026-12-15-01/claims.json \
  --registry docs/registry/indicators.json \
  --partition model_dev --split-start 2018-01-01 --split-end 2020-12-31 \
  --timeframe 3600 --cost-bps 0 --seed 0 --primary-cells 10 \
  --random-draws 1000 --shuffle-draws 1000 --min-instruments 2 \
  --out <cell-out>
```

`CELL-10` was rerun to a second output directory and `claim.json` and
`direction/model_prediction.json` were byte-identical. The five bundle
provenance records are `campaign:BTCUSDT:2018`, `campaign:BTCUSDT:2019`,
`campaign:BTCUSDT:2020`, `campaign:EURUSD:2018`, and `campaign:EURUSD:2019`
with model `model:price-core@2026-12-13`.
