# Typed Claim Pilot — `model_dev` Result

- Date: 2026-12-14 (UTC)
- Status: Complete; exploratory; no model baseline, no edge claim
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Model Research](../../workflows/model-research.md), [Model Change](../../workflows/model-change.md)
- Plan: [`typed-model-claims.md`](../../execution-plans/2026-12-14/typed-model-claims.md) P7
- Contract: [`typed-claims.md`](../../model/2026-12-14/typed-claims.md)
- Claim type: model research; no strategy, EV, or baseline claim


> **Dated addendum (2026-12-15): Evidence advisory.** The evaluator defects
> recorded in [`ASSESS-2026-12-14-01`](../../assessments/2026-12-14/diagnosis/ASSESS-2026-12-14-01.md)
> and audit `AUD-2026-12-15-01..09` affect the magnitude/risk/context numeric
> results above (metric definitions, split/timestamp handling, contrast
> confidence bounds, risk calibration, replication count, and correlated
> voting). No model baseline was accepted from this pilot, and no baseline is
> invalidated. The pilot remains historical; a rerun requires a new
> pre-registration after evaluator remediation and Quant Validator review.

## 1. Purpose and boundary

Run the first claim-type-aware pilot on `model_dev`. The pilot tests 15
registered claims across direction, magnitude, risk, and context on BTCUSDT
2018–2020 and EURUSD 2018–2019 at 1h. It does not open `model_validation`, run a
strategy, accept a baseline, or claim EV. The pilot is exploratory and is not
corrected across its 15 claims; a campaign-level correction is recorded below.

## 2. Inputs and method

| Field | Value |
|---|---|
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` |
| Model config | `config/defaults/model.json`, SHA-256 `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Spec | `config/research/PROGRAM-2026-12-14-01/cells/spec-btcusdt.json`, SHA-256 `769c4634240e353f9ad135b59c85d01983713bb171275a80ea3869eca68eea2c`; EURUSD substitutes the instrument |
| Partition | `model_dev`, 2018-01-01..2020-12-31, 1h |
| Instruments | BTCUSDT 2018–2020; EURUSD 2018–2019 |
| Outcome | Per claim: direction 20 bars, 1 ATR target / 1 ATR stop; magnitude/risk 20 bars; context target as declared |
| Controls | Direction/context: direction-matched base, 1,000 random, 1,000 shuffle, back-lag 20. Magnitude event: 1,000 random draws. Dense magnitude/risk: block clusters of 20 bars |
| Cost | 0 bps |
| Correction | Exploratory only; no per-claim pass is a candidate. A campaign-level Bonferroni over 15 claims is `0.05/15 = 0.0033` |

The model bundles were generated per instrument-year from the M1 sources. The
context claims that target `signal.ema_pair_cross` and the direction claim for
`signal.opening_range_breakout` used prediction streams derived from the
bundle's `events.csv` at `available_bar_index` for the named event, because one
bundle carries one spec prediction event. The `signal.profile_poc_cross`
direction claim and `volume_profile` context claim used the spec's native
prediction stream.

## 3. Results

Lift and effect are fractions unless noted. `effect` is the claim's primary
metric: lift for direction, mean difference for magnitude, rank IC for risk, and
state increment for context. `LCB` is the cluster lower bound where the claim
type provides one.

| Claim | Type | n | Clusters | Effect | LCB | Verdict |
|---|---|---:|---:|---:|---:|---|
| `signal.ema_pair_cross` | direction | 1,158 | 498 | +0.69% | -2.42% | Fail |
| `signal.profile_poc_cross` | direction | 3,445 | 557 | +1.19% | -0.10% | Fail |
| `signal.opening_range_breakout` | direction | 933 | 757 | -0.17% | -3.47% | Fail |
| `atr` | risk | 38,224 | 1,917 | rank IC -0.176 | — | Fail |
| `downside_risk` | risk | 38,194 | 1,912 | rank IC -0.001 | — | Fail |
| `drawdown_atr` | risk | 38,199 | 1,917 | rank IC +0.004 | — | Fail |
| `volatility_asymmetry` | risk | 38,194 | 1,912 | rank IC +0.013 | — | Fail |
| `momentum` | magnitude | 38,194 | 1,912 | +0.110 ATR | +0.011 ATR | Pass (exploratory) |
| `range_expansion` | magnitude | 38,199 | 1,917 | -0.072 ATR | -0.196 ATR | Fail |
| `atr_term` | magnitude | 37,794 | 1,892 | -1.212 ATR | -1.337 ATR | Fail |
| `signal.compression_breakout` | magnitude | 406 | 394 | +0.411 ATR | +0.131 ATR | Pass (exploratory) |
| `context` (`context_code=1` on EMA cross) | context | 426 | 310 | +5.12% increment | — | Fail (back-lag) |
| `adx` (`adx_regime=1` on EMA cross) | context | 564 | 304 | -1.85% increment | — | Fail |
| `rvol` (`rvol_regime=1` on EMA cross) | context | 157 | 136 | +7.41% increment | — | Fail (sample) |
| `volume_profile` (`poc_distance_atr >= 1`) | context | 229 | 199 | -2.46% increment | — | Fail |

### 3.1 Detail

- **Direction.** No directional claim passes. `signal.profile_poc_cross` is the
  closest at +1.19% lift and a -0.10% LCB; `signal.ema_pair_cross` is +0.69%
  with a -2.42% LCB; `signal.opening_range_breakout` is negative. These
  reproduce the earlier Phase 0 direction result.
- **Magnitude.** `momentum` has a positive mean absolute-return difference of
  0.110 ATR (LCB 0.011) and a 1.045 top/bottom ratio. It has no random control
  because it is an indicator claim, and its 1,912 block clusters are dense.
  `signal.compression_breakout` has +0.411 ATR (LCB 0.131) and random p 0.011,
  which fails the 15-claim Bonferroni threshold of 0.0033. Both are exploratory
  observations, not candidates.
- **Risk.** The risk verdicts are fail. The `atr` result is particularly
  limited: the target `realized_range_atr` divides the realized range by
  `atr[t]`, the same reading used as the predictor, so a negative rank IC is
  not a clean statement that ATR fails to forecast risk. The risk target should
  be non-circular (raw price range or a separately normalized calibration)
  before any risk claim is treated as evidence. `downside_risk`,
  `drawdown_atr`, and `volatility_asymmetry` are near zero against their
  ATR-normalized targets.
- **Context.** `context_code=1` on the EMA pair cross adds +5.12% lift
  (unconditional +0.69%, state +5.81%, state LCB +0.76%); the controls and
  replication pass, but the back-lag control fails. `rvol_regime=1` (high)
  adds +7.41% (state lift +8.10%, LCB +0.02%); controls, back-lag, and
  replication pass, but the sample is 157, below the 200 minimum. Neither is a
  pass. `adx_regime=1` and `poc_distance_atr >= 1` are negative.

## 4. Defects found and fixed during the pilot

- The model-prediction state gate parsed `min`/`max` as integers, so a float
  context gate such as `poc_distance_atr >= 1.0` could not run. The gate now
  accepts floating-point bounds; a unit test covers it.
- The `rvol` pilot claim used `state_values: [2]`, but the published
  `rvol_regime` high code is `1` (`-1` low, `0` normal, `1` high). The claim was
  corrected to `[1]` and rerun. This was a claim-data defect, not a result-driven
  threshold change; the original run returned no samples.
- The context claim wrapper now reports `state_increment` as `effect` and also
  publishes `state_lift`, `state_lift_lcb`, and `unconditional_lift`. The first
  run reported the state lift as the effect.

## 5. Verdict and route

The pilot is **exploratory only**. No claim is a model baseline. No claim
survives a 15-claim campaign-level correction as a candidate. The magnitude
observations (`momentum`, `signal.compression_breakout`) are hypotheses for a
new pre-registered model programme, not evidence. The context observations
(`context_code=1`, `rvol_regime=1`) fail one gate each and are not retried as
variants of this pilot. The risk claims require a non-circular target before
they can be interpreted.

The next route is a Model Change or a new Model Research charter, not a
strategy run. A non-circular risk metric and a pre-registered magnitude
hypothesis are the two concrete follow-ups. No validation partition, strategy,
portfolio, baseline, or EV result is opened or claimed.

## 6. Limitations

- Two instruments and five instrument-years; 1h only; one 20-bar horizon; zero
  cost. The result does not test lower timeframes, other horizons, or costs.
- The pilot has 15 claims and no campaign-level correction in the per-claim
  verdicts. The 0.0033 correction is recorded for interpretation only.
- Context targets use the bundle prediction stream; the two derived prediction
  streams are event-availability projections, not a separate model run.
- Risk targets normalized by ATR are circular for the ATR claim. The risk
  outcomes are not a clean calibration evidence set.
- The dense magnitude/risk entries use 20-bar block clusters; the clusters are
  not independent across adjacent blocks.
- The review is a sequential same-agent pass, not an independent Quant
  Validator record. No edge or baseline is claimed.

## 7. Reproduction

| Item | Value |
|---|---|
| BTCUSDT source SHA-256 | `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1` |
| EURUSD source SHA-256 | `52dd8d1656fffdcb81921dc0dc27c175a6b74f42100c1d139eabee4142cafd50` |
| Model config SHA-256 | `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Spec SHA-256 | `769c4634240e353f9ad135b59c85d01983713bb171275a80ea3869eca68eea2c` |

```text
qr-governance improvement model-claim \
  --bundle BTCUSDT-2018=<bundle> --bundle BTCUSDT-2019=<bundle> \
  --bundle BTCUSDT-2020=<bundle> --bundle EURUSD-2018=<bundle> \
  --bundle EURUSD-2019=<bundle> --claim-id <claim-id> \
  --partition model_dev --split-start 2018-01-01 --split-end 2020-12-31 \
  --cost-bps 0 --seed 0 --random-draws 1000 --shuffle-draws 1000 \
  --out <claim-out>
```

Local bundles and claim outputs are under the pilot scratch workspace and are
not tracked. The report tables are the durable record.
