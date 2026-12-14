# Model Information Diagnosis v2 — Admissible Data

- Date: 2026-12-14 (UTC)
- Status: Complete; data gate passes; no event family carries timing information
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md), [Data Lifecycle](../../workflows/data-lifecycle.md)
- Contract: [decision-layers.md](../../architecture/decision-layers.md), [model-research.md](../../workflows/model-research.md)
- Supersedes: the model-information conclusion in [`model-information-diagnosis.md`](model-information-diagnosis.md); the v1 data-gate record remains
- Claim type: Behaviour Claim; model-information diagnosis, no edge claim

## 1. Purpose

Repeat Phase 0 on the admissible model-tier series after
[`DATA-2026-12-14-BTCUSDT-MODEL-DEV-01`](../../config/2026-12-14/data-change-BTCUSDT-MODEL-DEV-01.md).
The v1 diagnosis found the data inadmissible; this run asks the model question
on a clean series. It does not open `model_validation`, read strategy P&L, accept
a baseline, or claim an edge.

## 2. Inputs and method

| Field | Value |
|---|---|
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` |
| Model config | `config/defaults/model.json`, SHA-256 `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Spec | `quantrule.model-spec/v2`, all 69 signal-role events, London session 08:00–16:00 local (DST-aware), opening range 2 bars |
| Partition | `model_dev`, 2018-01-01..2020-12-31, 1h, no 2023 |
| Instruments | BTCUSDT 2018–2020; EURUSD 2018–2019 |
| Bars | 38,394 hourly bars |
| Events | 222,871 signal-event records; 214,441 directional |
| Outcome | Barrier, target 2 ATR, stop 1 ATR, horizon 20 bars, cost 0 bps |
| Controls | Direction-matched base, 1,000 random and 1,000 shuffle draws, back-lag 20 |
| Correction | 22 taxonomy tests, alpha 0.05/22; six family tests, alpha 0.05/6; the all-signal aggregate is descriptive |

The model-tier partition uses the dense Binance BTCUSDT series and EURUSD
2018–2019. XAUUSD, ESANDP500, and BTCUSD are outside this run; their coverage
records are in the data validation and the v1 diagnosis.

## 3. Data gate

| Instrument | 1h bars | Coverage | Decision |
|---|---:|---:|---|
| BTCUSDT 2018 | 8,690 | 99.20% | Pass |
| BTCUSDT 2019 | 8,728 | 99.63% | Pass |
| BTCUSDT 2020 | 8,760 | 99.73% | Pass |
| EURUSD 2018 | 6,142 | 98.4% session | Pass |
| EURUSD 2019 | 6,074 | 97.3% session | Pass |

**Gate result: pass.** The result below is not data-limited in the way the v1
result was.

## 4. Family result

Unique-bar density is the share of the 38,394 bars with a non-zero family
prediction. Lift, LCB, and back-lag are percentage points.

| Family | Unique-bar density | n | Clusters | Lift | LCB | Random p | Shuffle p | Back-lag lift | Grade |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `trend` | 40.6% | 15,544 | 5 | +0.51% | -0.49% | 0.0547 | 0.7114 | -0.82% | D |
| `momentum` | 49.1% | 18,788 | 5 | -0.11% | -1.01% | 0.6468 | 0.8507 | +2.16% | D |
| `structure` | 76.6% | 29,314 | 6 | +0.07% | -0.41% | 0.4179 | 0.7761 | +4.11% | D |
| `volume` | 57.3% | 21,931 | 6 | +0.26% | -0.07% | 0.1393 | 0.5224 | -0.53% | D |
| `session` | 4.8% | 1,842 | 1,267 | -0.35% | -3.35% | 0.6368 | 0.7612 | +2.93% | D |
| `volatility` | 4.5% | 1,737 | 748 | -4.08% | -6.97% | 1.0000 | 1.0000 | -10.36% | D |
| `all` | 85.9% | 32,866 | 5 | -0.36% | -0.86% | 0.9602 | 0.9851 | +1.97% | D |

No family has a positive lower bound. The all-signal aggregate fires on 85.9%
of bars and has a negative lift. The event families are state-like, not sparse
entry rules.

## 5. Taxonomy result

| Taxonomy | Unique-bar density | n | Clusters | Lift | LCB | Random p | Shuffle p | Back-lag lift | Grade |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `volume_profile` | 19.1% | 7,313 | 318 | +2.45% | +0.48% | 0.0010 | 0.0010 | +6.92% | C |
| `ema` | 3.0% | 1,158 | 498 | +1.64% | -3.14% | 0.1219 | 0.0380 | +8.72% | C |
| `obv` | 17.1% | 6,537 | 471 | +1.09% | -0.56% | 0.0270 | 0.4266 | -4.08% | C |
| `fibonacci` | 66.0% | 25,274 | 101 | +0.94% | -0.33% | 0.0010 | 0.1019 | +4.41% | C |
| `macd` | 34.5% | 13,187 | 6 | +0.53% | -0.25% | 0.0719 | 0.8651 | -1.20% | D |
| `dmi` | 7.7% | 2,958 | 651 | +0.48% | -1.97% | 0.2867 | 0.6394 | -4.47% | C |
| `vwap` | 14.1% | 5,397 | 483 | +0.37% | -1.81% | 0.2507 | 0.6573 | -1.12% | C |
| `momentum` | 40.3% | 15,447 | 8 | +0.31% | -1.00% | 0.1808 | 0.4555 | +3.28% | D |
| `pivots` | 63.7% | 24,382 | 9 | +0.09% | -0.60% | 0.3447 | 0.8561 | +3.77% | D |
| `mfi` | 18.8% | 7,190 | 200 | -0.08% | -1.71% | 0.5524 | 0.8422 | -5.29% | D |
| `rvol` | 14.7% | 5,609 | 99 | -0.09% | -1.90% | 0.5814 | 0.6384 | -0.76% | D |
| `ad_line` | 14.9% | 5,714 | 481 | -0.15% | -1.91% | 0.6124 | 0.7832 | -3.60% | D |
| `cmf` | 14.5% | 5,541 | 532 | -0.16% | -2.47% | 0.6184 | 0.9491 | -2.93% | D |
| `opening_range` | 4.8% | 1,842 | 1,267 | -0.35% | -3.82% | 0.6204 | 0.7313 | +2.93% | D |
| `pivot_sequence` | 2.7% | 1,028 | 458 | -0.40% | -5.60% | 0.6364 | 1.0000 | +23.24% | D |
| `volume_climax` | 3.0% | 1,154 | 778 | -0.52% | -4.69% | 0.6583 | 0.3806 | -17.59% | D |
| `adx` | 1.9% | 733 | 513 | -0.60% | -6.09% | 0.6484 | 0.6833 | +22.46% | D |
| `rsi` | 19.4% | 7,421 | 245 | -0.86% | -2.37% | 0.9590 | 0.9690 | -2.05% | D |
| `horizontal_band` | 13.0% | 4,961 | 299 | -1.07% | -4.91% | 0.9580 | 0.9990 | +0.18% | D |
| `atr_term` | 3.0% | 1,147 | 748 | -3.13% | -7.07% | 0.9920 | 0.9570 | -18.65% | D |
| `context` | 1.5% | 593 | 363 | -6.07% | -12.43% | 0.9990 | 0.9990 | +5.57% | D |
| `absorption` | 0.0% | 4 | 4 | -32.87% | -32.87% | 1.0000 | 1.0000 | +42.13% | D |

`volume_profile` remains the only taxonomy with a positive LCB and both
controls below the corrected alpha. Its back-lag lift (+6.92%) is larger than
its own lift (+2.45%), so the event timing adds nothing beyond a persistent
positioning state. No taxonomy passes the information gate.

## 6. State and event drill-down

The raw volume-profile states and the published events were tested separately
because the taxonomy aggregate can hide a timing effect. The state rows are
dense; the transition rows are event-timed.

| Test | n | Clusters | Lift | LCB | Random p | Shuffle p | Back-lag lift | Grade |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| state `poc_distance_atr` | 37,818 | 5 | +0.76% | +0.16% | 0.0010 | 0.0010 | +13.29% | D |
| state `va_position` | 37,817 | 5 | +0.64% | +0.04% | 0.0010 | 0.0010 | +8.66% | D |
| state `poc_migration` | 37,339 | 5 | -0.09% | -0.69% | 0.7083 | 0.6633 | +1.08% | D |
| state `profile_skew` | 37,819 | 5 | +0.08% | -0.53% | 0.3317 | 0.3556 | +2.25% | D |
| transition `poc_zero_cross` | 3,444 | 557 | +1.73% | -0.13% | 0.0180 | 0.2478 | -1.11% | C |
| transition `va_zero_cross` | 1,660 | 419 | +1.34% | -1.47% | 0.1379 | 0.3636 | -1.01% | C |
| transition `poc_migration_flip` | 984 | 337 | +0.12% | -3.15% | 0.4745 | 0.5744 | +3.17% | C |
| transition `poc_atr_band_cross` | 2,348 | 602 | -0.28% | -3.24% | 0.6324 | 0.8132 | +7.00% | D |
| event `divergence.profile_poc_bullish` | 438 | 385 | -2.31% | -7.80% | 0.8681 | 1.0000 | -17.61% | D |
| event `divergence.profile_poc_bearish` | 438 | 386 | -1.69% | -7.34% | 0.8262 | 1.0000 | -18.81% | D |
| event `signal.profile_va_breakout` | 3,278 | 634 | +4.50% | +1.63% | 0.0010 | 0.0010 | +21.04% | C |
| event `signal.profile_poc_cross` | 3,445 | 557 | +1.75% | -0.12% | 0.0200 | 0.2438 | -1.12% | C |

The state readings carry persistent information: `poc_distance_atr` and
`va_position` have positive LCBs and both controls pass, but the same direction
is much stronger 20 bars earlier. The published `signal.profile_va_breakout`
has a strong nominal lift and controls, but a +21.04% back-lag lift; it is a
persistent state, not a timing event. `signal.profile_poc_cross` is the closest
timing candidate: +1.75% lift, a negative back-lag, and 557 clusters, but its
LCB is -0.12% and its shuffle p is 0.2438. It is a hypothesis, not evidence.

## 7. Context gates

| Gate | State n | State lift | Increment | State LCB | Random p | Shuffle p |
|---|---:|---:|---:|---:|---:|---:|
| `context_code=1` | 7,277 | +1.21% | +1.56% | -0.46% | 0.0010 | 0.0320 |
| `context_code=2` | 12,865 | -1.03% | -0.68% | -2.53% | 1.0000 | 0.9990 |
| `context_code=3` | 6,212 | -1.06% | -0.70% | -2.90% | 0.9950 | 0.9840 |
| `context_code=4` | 6,448 | -0.23% | +0.12% | -2.13% | 0.6943 | 0.7652 |
| `adx_regime=0` | 16,366 | -0.32% | +0.04% | -1.59% | 0.8961 | 0.8531 |
| `adx_regime=1` | 16,459 | -0.44% | -0.08% | -1.74% | 0.9461 | 0.9810 |
| `adx_regime=2` | 0 | — | — | — | — | — |

The `context_code=1` increment is +1.56%, but its LCB is negative and its
shuffle p is above the corrected alpha. No context gate passes.

## 8. Diagnosis

| Field | Value |
|---|---|
| Phase 0 outcome | `information_missing` at the current event timing |
| Route | Model amplification / Model Change |
| Strategy Research | Blocked; no model baseline |
| Baseline | None accepted |
| Edge claim | None |

The data gate passes, so this is a model result, not a data result. The current
directional event families have no event-timed information on the admissible
series. The volume-profile state is a persistent positioning measurement, and
the published POC-cross event is the only near-timing candidate; it fails the
LCB and shuffle controls. A strategy that reads the persistent state would be a
strategy hypothesis on a context measurement, not a validated model baseline.

## 9. Recommendation

The next hypothesis is a **timing measurement on the volume-profile state**, not
another aggregation of the current events:

- **H1.** A POC-cross event with a confirmation bar or a retest, tested against
  the persistent-state base and the back-lag control.
- **H2.** A value-area breakout with a hold/acceptance condition, separated from
  the persistent `va_position` state.
- **H3.** A volatility-term-structure filter on H1/H2, since the current
  `atr_term` family is negative and the `context_code=1` gate is the only
  positive context.

H1–H3 are Model Change hypotheses. They need a Model Change plan, registry and
test updates, and a pre-registered model cell before any run. They are not
strategy rules and no cell is authorized by this diagnosis.

## 10. Limitations

- Two instruments and five instrument-years; breadth is the minimum.
- One timeframe (1h), one horizon (20 bars), one barrier, and zero cost. Lower
  timeframes, other horizons, and costs are untested.
- The state rows are dense and collapse to five clusters; their LCBs use the
  Wilson fallback, not a cluster-robust interval.
- BTCUSDT is USDT-quoted; it is not converted to USD.
- The review is a sequential same-agent pass, not an independent Quant Validator
  record. No baseline or edge is claimed.

## 11. Reproduction

| Item | Value |
|---|---|
| BTCUSDT source SHA-256 | `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1` |
| EURUSD source SHA-256 | `52dd8d1656fffdcb81921dc0dc27c175a6b74f42100c1d139eabee4142cafd50` |
| Model config SHA-256 | `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Data change | `DATA-2026-12-14-BTCUSDT-MODEL-DEV-01` |
| Data validation | [`model-dev-data-validation.md`](model-dev-data-validation.md) |

The evaluator command shape is the same as the v1 diagnosis:

```text
qr-governance improvement model-prediction \
  --spec-id phase0v2-<family> --family <family> --partition model_dev \
  --split-start 2018-01-01 --split-end 2020-12-31 --timeframe 3600 \
  --horizon 20 --outcome barrier --target-atr 2.0 --stop-atr 1.0 \
  --cost-bps 0 --primary-cells <6 or 22> --seed 0 --back-lag 20 \
  --bundle <instrument>-<year>=<bundle> ... --out <out>
```

The local analysis artifacts are under `data/research/phase0-v2/` and are not
tracked. They are archived at cleanup; the tables above are the durable record.
