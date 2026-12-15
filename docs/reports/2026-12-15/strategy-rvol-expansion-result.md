# Strategy Research Result — RVOL Expansion Follow (`STRATEGY-2026-12-15-01`)

- Date: 2026-12-15 (UTC)
- Status: Development complete; **failed green criteria — no edge recommended**; validation not opened; no candidate frozen; no strategy baseline
- Workflow: [Strategy Research](../../workflows/strategy-research.md), [Improvement Workflow](../../workflows/improvement-workflow.md)
- Charter: [`strategy-rvol-expansion-charter.md`](../../governance/2026-12-15/strategy-rvol-expansion-charter.md)
- Hypothesis: [`strategy-rvol-expansion-hypothesis.md`](strategy-rvol-expansion-hypothesis.md)
- Model baseline: [`MODEL-2026-12-15-01`](model-baseline-acceptance.md)
- Config: [`config/research/STRATEGY-2026-12-15-01/`](../../../config/research/STRATEGY-2026-12-15-01/)
- Gateway profile: `strategy-rvol-2026-12-15`
- Claim type: strategy development evidence; no edge or profitability claim

## 1. Protocol

| Field | Value |
|---|---|
| Strategy | `strategy:rvol-expansion-follow@2026-12-15`, `event_composite`, 1h |
| Entry | `signal.rvol_expansion` `(3,11,6, event_code 43)`, direction `0`, matched event side |
| Risk | 2 ATR stop, 4 ATR target (`reward_to_risk 2.0`), 20-bar time stop |
| Model | `model:price-core@2026-12-13`, config SHA-256 `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Partition | `strategy_dev` 2018-01-01..2022-12-31 |
| Instruments | BTCUSD, ETHUSD, EURUSD |
| Cells | 3 instruments × 5 calendar-year folds = 15 primary cells |
| Cost | 6 bps round trip: 2 bps commission per operation + 1 bps slippage per fill; fees 0, funding 0 |
| Account | $10,000 per cell, fixed notional 1x, one position, 15% drawdown halt |
| Pre-registration | `STRATEGY-2026-12-15-01`..`15` in the evidence service; data, model, execution, and portfolio fixed before outcomes |
| Validation | `strategy_validation` 2024 **not opened** |
| 9 bps sensitivity | Pre-registered configs staged but **not submitted** after the primary development failed the stop rule |

All 15 primary pipeline runs succeeded and published a canonical digest. The
Quant Researcher/Quant Validator pass is a sequential same-agent pass, not an
independent validator record.

## 2. Cell results

Each row is one published `portfolio/metrics.json` for the named
`STRATEGY-2026-12-15-NN` record. `halted` means the 15% drawdown halt latched;
the halt blocks new entries and does not force-close an open position, so the
reported max drawdown can finish above the 15% threshold after a gap or stop.

| Cell | Improvement ID | Trades | Net P&L | Total return | Profit factor | Max DD | Commission | Halted |
|---|---|---:|---:|---:|---:|---:|---:|---|
| `btcusd-2018` | `STRATEGY-2026-12-15-01` | 4 | -1374.33 | -13.7433% | 0.0680 | 0.1901 | 15.6743 | yes |
| `btcusd-2019` | `STRATEGY-2026-12-15-02` | 75 | 105.49 | 1.0549% | 1.0158 | 0.1582 | 325.1887 | yes |
| `btcusd-2020` | `STRATEGY-2026-12-15-03` | 54 | 1806.30 | 18.0630% | 1.3353 | 0.1606 | 218.5496 | yes |
| `btcusd-2021` | `STRATEGY-2026-12-15-04` | 13 | 885.91 | 8.8591% | 1.3073 | 0.1587 | 58.9063 | yes |
| `btcusd-2022` | `STRATEGY-2026-12-15-05` | 42 | -96.26 | -0.9626% | 0.9809 | 0.1634 | 179.1283 | yes |
| `ethusd-2018` | `STRATEGY-2026-12-15-06` | 7 | -609.20 | -6.0920% | 0.6235 | 0.1650 | 28.7629 | yes |
| `ethusd-2019` | `STRATEGY-2026-12-15-07` | 21 | -970.10 | -9.7010% | 0.7997 | 0.1756 | 83.1489 | yes |
| `ethusd-2020` | `STRATEGY-2026-12-15-08` | 9 | -1481.21 | -14.8121% | 0.3857 | 0.1733 | 34.7446 | yes |
| `ethusd-2021` | `STRATEGY-2026-12-15-09` | 6 | -935.11 | -9.3511% | 0.5855 | 0.1756 | 24.4106 | yes |
| `ethusd-2022` | `STRATEGY-2026-12-15-10` | 53 | 743.16 | 7.4316% | 1.1035 | 0.1714 | 230.8559 | yes |
| `eurusd-2018` | `STRATEGY-2026-12-15-11` | 200 | -1374.92 | -13.7492% | 0.6088 | 0.1519 | 749.3276 | yes |
| `eurusd-2019` | `STRATEGY-2026-12-15-12` | 266 | -1493.07 | -14.9307% | 0.5378 | 0.1512 | 984.6284 | yes |
| `eurusd-2020` | `STRATEGY-2026-12-15-13` | 201 | -1487.67 | -14.8767% | 0.6004 | 0.1522 | 738.5270 | yes |
| `eurusd-2021` | `STRATEGY-2026-12-15-14` | 237 | -372.87 | -3.7287% | 0.8833 | 0.0817 | 952.0286 | no |
| `eurusd-2022` | `STRATEGY-2026-12-15-15` | 153 | -1378.41 | -13.7841% | 0.5846 | 0.1527 | 578.3779 | yes |

## 3. Pooled result

Pooled from the 15 published cell artifacts using the charter's fixed
aggregation: equal-notional sum of net P&L, pooled profit factor as gross profit
over gross loss across cells, and worst cell max drawdown.

| Measure | Value |
|---|---:|
| Initial capital across 15 cells | $150,000.00 |
| Net P&L | -$8,032.28 |
| Pooled net return | -5.3549% |
| Gross profit / gross loss | $48,647.10 / $56,672.26 |
| Pooled profit factor | 0.8584 |
| Closed trades | 1,341 (501 wins, 840 losses) |
| Commission | $5,202.26 |
| Gross P&L before costs | -$2,830.03 |
| Worst cell max drawdown | 19.01% |
| Cells halted at 15% | 14 / 15 |
| Positive cells | 4 / 15 |
| Positive instruments | 1 / 3 (BTCUSD +$1,327.10; ETHUSD -$3,252.46; EURUSD -$6,106.93) |
| Positive annual slices | 0 / 5 (2018 -$3,358.45; 2019 -$2,357.68; 2020 -$1,162.58; 2021 -$422.07; 2022 -$731.51) |

Costs are the dominant result: commission alone ($5,202.26) exceeds the
pre-cost loss and turns an already negative gross result into a wider net loss.
The EURUSD cells trade most often and lose the most; EURUSD 2021 had the lowest
ATR/cost margin and did not halt, but still lost 3.73%.

## 4. Green criteria

| # | Criterion | Observed | Result |
|---:|---|---|---|
| 1 | Pooled net return positive | -5.3549% | fail |
| 2 | Pooled profit factor at least 1.10 | 0.8584 | fail |
| 3 | Pooled max drawdown at most 15% | worst cell 0.1901; 14/15 halted | fail |
| 4 | At least 300 pooled trades and at least 20 per cell | 1,341 total; 5 cells under 20 | fail |
| 5 | At least 2/3 instruments positive | 1/3 | fail |
| 6 | At least 3/5 annual slices positive | 0/5 | fail |
| 7 | At least 8/15 primary cells positive | 4/15 | fail |
| 8 | 9 bps sensitivity pooled profit factor above 1.0 | not run after primary stop | not met/not run |
| 9 | Byte-identical repeat of one primary cell | duplicate submit returns same run id; fetch hashes verified; no independent second run | partial |

The 9 bps sensitivity cells remain staged under
`config/research/STRATEGY-2026-12-15-01/cells/*-9bps/` and were not submitted:
the charter's stop rule fires once the primary development fails, and a
higher-cost sensitivity cannot be green when the 6 bps primary is not green.

## 5. Verdict and route

The pre-registered development gate fails on six of eight scored criteria plus
the sensitivity criterion. The strategy hypothesis is **no edge** and is
retired; no candidate is frozen, `strategy_validation` 2024 is not opened, and
no strategy baseline is accepted. The portfolio tier remains closed.

The 15 research records remain in `submitted` state with a linked canonical
digest and no decision. Recording `no-edge` is a human decision through
`research decide`; this report recommends that decision for all 15 records.

## 6. Reproduction

The evidence service profile is `strategy-rvol-2026-12-15`; the config tree is
`config/research/STRATEGY-2026-12-15-01/cells/`. The commands that created and
submitted each cell were:

```text
quantrule --profile strategy-rvol-2026-12-15 research create \
  --tier strategy --hypothesis <fixed hypothesis> --partition strategy_dev \
  --data-version <cell digest> --config <cell config id> \
  --criteria Q-STRATEGY-RVOL-1H-DEV-01 --green-criteria <fixed JSON> \
  --code-commit a33c48ec8319d598e46c7a6e2d0f2b2c09b0630a \
  --baseline MODEL-2026-12-15-01 --seed 0 --analytics true
quantrule --profile strategy-rvol-2026-12-15 research submit <STRATEGY-2026-12-15-NN>
quantrule --profile strategy-rvol-2026-12-15 run report <run id> --json
quantrule --profile strategy-rvol-2026-12-15 run trades <run id> --limit 1000 --json
```

Feasibility preflight used the same strategy with each instrument's raw 2018–2022
M1 source and `--cost-bps 6` and `--cost-bps 9`; all six verdicts passed. The
preflight JSON files and full cell metrics/trades JSON are under
`/home/zantgo/quant-rule-data/tmp/strategy-rvol-2026-12-15/` and are not tracked.

## 7. Run identities

| Cell | Improvement ID | Pipeline run ID | Canonical digest |
|---|---|---|---|
| `btcusd-2018` | `STRATEGY-2026-12-15-01` | `sha256:dc6750bf77636f4a4be4c5482b2c45b6948d050e3932f29418bc96b674495b99` | `sha256:8485a44c5aea5a3105e634c6827620ca3c00e1912c956bef470e18411039ada8` |
| `btcusd-2019` | `STRATEGY-2026-12-15-02` | `sha256:7c1788dec7c945f060c12b2e2139a2921cdd48ea69433e9e8af8125e05936414` | `sha256:43fdaa9880c6efbd00e0b32305e9cd1bc1fce88500b9faa80c29f60ce1ac5b42` |
| `btcusd-2020` | `STRATEGY-2026-12-15-03` | `sha256:209aac0a36047e9c02df91657852f142a1ec6fefe5a80532df161680e13f4e30` | `sha256:4ecf81018d081a10a0ccc9628cc3df67233fdecf5eabb1d972e49c0d7241212f` |
| `btcusd-2021` | `STRATEGY-2026-12-15-04` | `sha256:f2e46fc939163e83191ce40e322eefca7eef07120e492d668261df8711d9aaff` | `sha256:da360a65e995d32be3a70c44cf00acb334a14e670f6cfd4f6d99ec5db859bbfe` |
| `btcusd-2022` | `STRATEGY-2026-12-15-05` | `sha256:47040062583635dbf3e090bc06b29a6d85c7a4ecf317dc57609b04bf07f4b4ee` | `sha256:1c8b00a912df49d29c672b97dbeb94412abce73ce87c2a6aa4b139b27f5b2447` |
| `ethusd-2018` | `STRATEGY-2026-12-15-06` | `sha256:6253c2621d856ed94191eceef3c874f491b9295a69b0e9094531a0bbe55d2d8a` | `sha256:fea8f04d31b033bf01b333833f3b9e0cc0c8cd257dc019bd838267e387c33803` |
| `ethusd-2019` | `STRATEGY-2026-12-15-07` | `sha256:b238e1c3d50dac68ec0fba4b244fcc2073705b25562e89238f8fc5465fbfd891` | `sha256:ced6ba0f56c9f62ed8e0ece6c3f6619173d9d8c730fc33e442a90660b78265da` |
| `ethusd-2020` | `STRATEGY-2026-12-15-08` | `sha256:2a547a754506e2fbd0496cec5b8c2fa3b8166063edaf384dcaa3abacfcfed55a` | `sha256:e79a91438ed438869cdb487498af336cd4d8c479b729efda7222848add50f0aa` |
| `ethusd-2021` | `STRATEGY-2026-12-15-09` | `sha256:a1030e287239cafb8abf43577550ba690b6bdbacf3258beebe44181ab9d29768` | `sha256:739b4f63d2a6c067bd22b6da7b921864d188aa0150a22ba717ad3f1b7853a587` |
| `ethusd-2022` | `STRATEGY-2026-12-15-10` | `sha256:e48a7c1dc34a5fb93e95cddd836c6220d032e3e1990e78f730908a995a3ed2c0` | `sha256:e7f3a76325960d9d5948f88d831258afc5303f4d030b5d73eda587f4982ba1e2` |
| `eurusd-2018` | `STRATEGY-2026-12-15-11` | `sha256:04bc563d1a87f7a71b611f4d4b19d1b2d3901cbdd3abff2f9517bd4b36524df2` | `sha256:746fb542306a3ee5d30b40bc809d3325f5c01050c73ab53b70180fd877b4ac04` |
| `eurusd-2019` | `STRATEGY-2026-12-15-12` | `sha256:a37ce9afb96e42641ed575549d4dd2bbc2be2a7d273ed40f27e7092fc90cee0b` | `sha256:6e69c4911fac782a7734a032a6c15dd9d2c4356dddfbdd23dc11b355927490ce` |
| `eurusd-2020` | `STRATEGY-2026-12-15-13` | `sha256:ed34c8cf12850a21a21650b3fff5451350a6e14c764cb616ee9b3f6f0da92bf5` | `sha256:b406199f98ce7ad5f10361ac9b04a1241103a87c6cda292fbd3f4161a02338ea` |
| `eurusd-2021` | `STRATEGY-2026-12-15-14` | `sha256:5edabfedddd4d1e1029f60f2d435e473d7fbaa4a2a91ae22591e9fd0d07a94d6` | `sha256:45d3a10a03f1f295c105450a87407716fb7ce3abd4eca662d76bcb46c9dd6e34` |
| `eurusd-2022` | `STRATEGY-2026-12-15-15` | `sha256:a090fd79354146324eb7f853774fbe335d10ebff57cac30199a2ab9fe9253892` | `sha256:fa672f42bb8013ec8eb8bc921f924ab34c0491292cd11da064c35ceca9c074a6` |

The manifest `code_commit` is `a33c48ec8319d598e46c7a6e2d0f2b2c09b0630a`, the
engine tree at pre-registration; the config tree is identified by its content
hashes in each manifest and is committed in the following repository commit.
No engine code changed.

## 8. Limitations

- The model baseline is magnitude-only; the event direction was the strategy
  hypothesis, not a validated model prediction. The magnitude claim survives;
  this directional mapping does not.
- BTCUSDT validated the model claim while the strategy_dev crypto instrument is
  BTCUSD; venue and series differences remain.
- The 15% drawdown halt latches on a bar-close breach and does not force-close an
  open position; observed cell max drawdowns therefore exceed 15% in most cells.
- Costs are spot-style (6 bps base), funding is zero, and slippage is 1 bps per
  fill; the result fails already at these costs and is not run at 9 bps.
- Five cells have fewer than 20 trades and several halt early; the result is
  dominated by EURUSD turnover and by 2018–2020 draws.
- The review is a sequential same-agent pass, not independent validation.
