# Model-Dev Data Validation — BTCUSDT Replacement

- Date: 2026-12-14 (UTC)
- Status: Complete; model_dev data gate passes for BTCUSDT and EURUSD 2018–2019
- Owner: Data Steward / Test Engineer (sequential same-agent pass)
- Workflow: [Data Lifecycle](../../workflows/data-lifecycle.md)
- Data change: [`DATA-2026-12-14-BTCUSDT-MODEL-DEV-01`](../../config/2026-12-14/data-change-BTCUSDT-MODEL-DEV-01.md)
- Claim type: data lifecycle; no model, strategy, or edge claim

## 1. Purpose

Resolve the Phase 0 data gate. The original diagnosis found BTCUSD and
ESANDP500 inadmissible on `model_dev`. This validation admits the dense BTCUSDT
series to the model-tier partitions and records the instrument-years that remain
inadmissible.

## 2. Sources and coverage

| Instrument | Source | 1h coverage 2018 / 2019 / 2020 | Decision |
|---|---|---|---|
| BTCUSDT | Binance spot, `binance-spot-btcusdt-m1-2018-01-01_2025-12-31-v1` | 99.201% / 99.635% / 99.727% | Admit to `model_dev` and `model_validation` |
| BTCUSD | Dukascopy, existing source | 60.7% / 78.3% / 88.8% of 24×7 hours | Remove from model-tier partitions; keep in later partitions |
| EURUSD | Dukascopy, existing source | 98.4% / 97.3% / 93.5% before holidays | Admit 2018–2019; exclude 2020 pending the holiday calendar |
| XAUUSD | Dukascopy, existing source | 91.7% / 87.1% / 93.3% before holidays | Exclude from `model_dev`; keep in later partitions |
| ESANDP500 | Dukascopy, existing source | span 24.1% / 23.8% / 49.5%; no declared calendar | Remove from model-tier partitions; keep in later partitions |

BTCUSDT is USDT-quoted, not USD. It is a separate instrument, not a splice or a
repair of BTCUSD. The 2018-02 gap is recorded in the source record and is not
filled.

## 3. Quality checks

| Check | Result |
|---|---|
| Header | Expected OHLCV header |
| Parse | All rows parse |
| Order | Strictly increasing |
| Duplicates | 0 |
| Gaps | 31; 8,065 missing minutes; longest 2,010 minutes |
| Zero volume | 307 flat zero-volume bars |
| Coverage | Full 1h above 95% in every model_dev year |
| Partition | `qr-governance check --checker partitions` passes after the change |

## 4. Handoff to Phase 0

The rerun uses BTCUSDT 2018–2020 and EURUSD 2018–2019. The model, event
definitions, spec, timeframe, horizon, barrier, and controls are unchanged from
the original diagnosis. The v1 data-gate report remains the record of the failed
series; this validation is the admission record for the rerun.

## 5. Limitations

- Two instruments and five instrument-years; breadth is the minimum, not the
  previous four-instrument set.
- The USDT quote is not converted to USD. The basis is recorded in the source
  record and is not spliced.
- EURUSD 2020 is excluded conservatively because the holiday calendar is not
  recorded. XAUUSD and ESANDP500 remain available to later partitions but are
  not admissible for the model-tier diagnosis.
- This is a data validation, not a model or strategy result. No baseline is
  accepted.
