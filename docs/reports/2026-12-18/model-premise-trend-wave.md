# Model Premise Campaign — Trend Wave Result

- Date: 2026-12-18 (UTC)
- Program: `PROGRAM-2026-12-17-01` (trend wave `TR-01`..`TR-10`)
- Status: Closed for `model_dev`; all 10 primary trend cells failed the frozen development screen and are retired; no baseline, validation access, or edge claim
- Owner: Quant Researcher / Quant Developer / sequential same-agent Quant Validator pass (not independent)
- Workflow: [Model Research](../../workflows/model-research.md)
- Protocol: [`trend-protocol.json`](../../../config/research/PROGRAM-2026-12-17-01/trend-protocol.json)
- Claims: [`validation.json`](../../registry/validation.json) `CLM-0289`..`CLM-0300`, `CLM-0237`, `CLM-0238`
- Claim type: Behaviour Claim; exploratory development result, no edge claim

## 1. Purpose and boundary

Execute the preregistered ten-cell trend wave exactly once on `model_dev`,
after the trend claims and protocol were frozen and under the human's
2026-12-18 instruction `foix everything` (development execution only). The run
reads no `model_validation`, `model_confirmation`, strategy, or portfolio
partition; it accepts no claim and changes no baseline. `model:price-core@2026-12-13`
and `MODEL-2026-12-15-01` remain frozen.

## 2. Inputs and method

| Field | Value |
|---|---|
| Model | `model:trend@2026-12-17` (trend artifact) with `model:volatility@2026-12-17` (ATR outcome denominator) |
| Registry | `docs/registry/indicators.json` version `2026-12-17.2`, SHA-256 `1f2f0e41a6b286fa...` |
| Model config | `config/defaults/model.json`, SHA-256 `f3740f811b1c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Partition | `model_dev`, 2018-01-01..2020-12-31, 1h, 20-bar forward horizon, 0 bps, seed 0 |
| Cohort | BTCUSDT 2018–2020; EURUSD 2018–2019 (five instrument-years) |
| Source SHA-256 | BTCUSDT `46af1a54a82a809cc4eb8e14ddda9dfbe04c0670ad143faaaad1c2bf7fb7c1b1`; EURUSD `52dd8d1656fffdcb81921dc0dc27c175a6b74f42100c1d139eabee4142cafd50` |
| Correction | historical evaluation: two-level equal Bonferroni over 150 primary cells (`0.0003333333333333334`); version 3 reconciliation: full recorded search ledger `0.05/884 = 0.00005656108597285068` (all fail dispositions preserved) |
| Controls | 2,000 random and 2,000 shuffle draws; back-lag 20 bars; min 2 instruments |

The closed domain artifacts contain only their bound reading columns and owned
events, so they omit the shared ATR denominator used by outcome metrics and
barrier evaluation. Each instrument-year was evaluated from a deterministic
evaluation bundle composed from the closed `trend` and `volatility` artifacts:

```text
cargo run -q -p quantrule-app --example model_report -- --config <run.json> --out <dir>
qr-governance improvement evaluation-bundle \
  --source trend=<trend-bundle> --source volatility=<volatility-bundle> \
  --out <eval-bundle>
qr-governance improvement model-claim \
  --bundle BTCUSDT-2018=<eval>/BTCUSDT-2018 ... \
  --claim-id <claim-id> --claims docs/registry/validation.json \
  --registry docs/registry/indicators.json --partition model_dev \
  --split-start 2018-01-01 --split-end 2020-12-31 --timeframe 3600 \
  --cost-bps 0 --seed 0 --primary-cells 150 --random-draws 2000 \
  --shuffle-draws 2000 --min-instruments 2 --out <claim-out>
```

Evaluation bundles (`readings_rows` / `events_rows`):
BTCUSDT-2018 8,690 / 11,922; BTCUSDT-2019 8,728 / 11,584; BTCUSDT-2020
8,760 / 11,638; EURUSD-2018 6,142 / 8,280; EURUSD-2019 6,074 / 8,236.
Readings SHA-256 values are recorded in each `evaluation-manifest.json` and are
reproducible from the closed artifacts. One claim (`CLM-0291`) was rerun to a
second output directory; `claim.json` was byte-identical.

Two evaluator/tooling defects found before recording outcomes were corrected
without changing any hypothesis, threshold, metric, or model formula: a closed
artifact needed the deterministic evaluation-bundle join for shared ATR, and
indicator-state direction claims had used a separate ad-hoc path instead of the
registered `model-prediction` barrier evaluator. The final results use the
registered `model-prediction` path and corrected-alpha bounds.

## 3. Primary cell results

Direction effect is lift; magnitude effect is conditional minus baseline
(ATR); context effect is the state increment from the target direction claim.
For direction and context claims, `model-prediction` evaluates controls and
lift LCB at the corrected alpha. For magnitude claims, the table reports both
the nominal 95% cluster-robust LCB and the campaign-corrected LCB.

| Premise | Claim | Type | n | Clusters | Effect | 95% LCB / state LCB | Corrected LCB / control | Screen |
|---|---|---|---:|---:|---:|---:|---|---|
| `TR-01` | `CLM-0289` `ema_stack` sign → `barrier_net` | direction | 23,902 | 357 | +2.61% | -0.20% | graded C; back-lag fails | fail; retired |
| `TR-02` | `CLM-0290` `signal.ema_pair_cross` → `abs_return_atr` | magnitude | 1,023 | 665 | -0.2288 | -0.3990 | corrected LCB -0.5403; random p 0.9950 | fail; retired |
| `TR-03` | `CLM-0291` `signal.macd_line_signal_cross` → `range_atr` | magnitude | 2,568 | 1,456 | +0.1789 | +0.0372 | corrected LCB -0.0806; random p 0.0050 > 0.000333 | nominal pass; fail campaign correction and control; retired |
| `TR-04` | `CLM-0293` `macd_state` aligned with `signal.macd_zero_cross` | context | 992 | 610 | -0.45% | state LCB -5.02% | state increment -0.0045 < 0.01 | fail; retired |
| `TR-05` | `CLM-0295` `adx_regime=1` and `adx_slope>0` on `signal.di_cross` | context | 31 | 29 | -3.25% | state LCB -41.24% | underpowered; state increment -0.0325 | fail; retired |
| `TR-06` | `CLM-0297` `ema_stack` + `di_state` aligned on `signal.trend_continuation` | context | 635 | 462 | -2.80% | state LCB -8.99% | state increment -0.0280 | fail; retired |
| `TR-07` | `CLM-0298` `signal.di_cross` → `range_atr` | magnitude | 2,516 | 1,128 | -0.0590 | -0.2215 | corrected LCB -0.3565; random p 0.8096 | fail; retired |
| `TR-08` | `CLM-0300` `adx_regime=1` on `signal.ema_stack_change` | context | 187 | 182 | -0.13% | state LCB -13.82% | underpowered; state increment -0.0013 | fail; retired |
| `TR-09` | `CLM-0237` `signal.supertrend_flip` → `barrier_net` | direction | 653 | 540 | -1.15% | -8.19% | graded D; controls and replication fail | fail; retired |
| `TR-10` | `CLM-0238` `signal.ichimoku_cloud_break` → `barrier_net` | direction | 1,669 | 518 | +1.27% | -3.40% | graded C; controls and back-lag fail | fail; retired |

No primary cell meets the pre-registered screen. `CLM-0291` is the only cell
whose nominal 95% interval clears zero; it fails the declared full-search
correction (`-0.0806`; `0.0050 > 0.000056561`) and the event random control.
`TR-05` and `TR-08` are also below the 200-entry sample floor. There is no
development candidate and no promotion to validation.

## 4. Support target claims

The four supporting target direction claims were evaluated as part of the
context cells and retired with the failed trend wave: `CLM-0292`
(`signal.macd_zero_cross`, lift +0.90%, LCB -4.12%, grade C), `CLM-0294`
(`signal.di_cross`, lift -0.54%, LCB -3.57%, grade D), `CLM-0296`
(`signal.trend_continuation`, lift +1.14%, LCB -6.19%, grade C), and `CLM-0299`
(`signal.ema_stack_change`, lift -0.47%, LCB -9.67%, grade D). None passes the
development screen; none is accepted or eligible for strategy selection.

## 5. Disposition

All ten primary trend cells and the four support target claims are recorded
`retired` with `predictive_status: no_edge` under the human's 2026-12-18
instruction. Each failed cell is retired and is not retried as a variant in
this programme. The claim-relationship `evidence_dependence` scope references
this report for `CLM-0237`/`CLM-0238` and the programme final-closure report for
the remaining trend claims (`CLM-0289`..`CLM-0300`). No model baseline is
accepted, the strategy tier remains closed, and no confirmation partition was
accessed.

## 6. Limitations

- Two instruments, five instrument-years, one timeframe, one 20-bar horizon,
  and zero cost; no execution, position sizing, P&L, or portfolio result.
- Overlapping forward windows are clustered by `(bundle, bar / horizon)`, and
  replication uses two instruments; neither is a claim of statistical
  independence between model families.
- The checks are a sequential same-agent pass, not an independent Quant
  Validator record.
- `TR-05` and `TR-08` are underpowered at the declared state gate; their
  negative point estimates are descriptive, not evidence of an effect.


## 7. Version 3 reconciliation

The historical raw claim JSON files were generated with
`--primary-cells 150` and carry `corrected_alpha: 0.0003333333333333334`.
Programme version 3 (migration `0041_programme_search_space_v3`) recorded the
884-opportunity envelope at `0.05/884 = 0.00005656108597285068`; programme
version 4 (migration `0042_programme_search_space_v4`) supersedes that
accounting with the complete 887-opportunity envelope and alpha
`0.05/887 = 0.000056369785794813985`, including all three prior
`PROGRAM-2026-12-14-01` cells. Every recorded trend verdict was fail; a
stricter alpha cannot create a pass. Raw claim outputs and evaluation
manifests are committed under
`docs/reports/2026-12-18/model-premise-results/`; the ledger references those
files. No claim was accepted and no baseline changed.
