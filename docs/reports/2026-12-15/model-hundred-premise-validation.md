# Hundred-Premise Candidate Validation — Result

- Date: 2026-12-15 (UTC)
- Status: Complete; two candidates pass validation (`CELL-15`, `CELL-57`); `CELL-52` retired; no baseline accepted
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-15-02`](../../governance/2026-12-15/model-hundred-premise-campaign.md)
- Development result: [`model-hundred-premise-campaign.md`](model-hundred-premise-campaign.md)
- Protocol: [`validation-protocol.json`](../../../config/research/PROGRAM-2026-12-15-02/validation-protocol.json)
- Claim type: Behaviour Claim; one-shot validation, no edge or strategy claim

## 1. Protocol

| Field | Value |
|---|---|
| Validation cells | `CELL-15-VALIDATION` (`rvol_fast`), `CELL-52-VALIDATION` (`bars_since_low`), `CELL-57-VALIDATION` (`signal.rvol_expansion`) |
| Model | `model:price-core@2026-12-13`, registry `2026-12-13.1` |
| Partition | `model_validation` 2021-01-01..2022-12-31, 1h |
| Instruments | BTCUSDT 2021–2022; EURUSD 2021–2022 |
| Outcome | 20-bar forward window; reading metrics `abs_return_atr` for `CELL-15`, `range_atr` for `CELL-52`/`CELL-57`; direction barrier fields unused by magnitude claims |
| Controls | 2,000 random draws for event magnitude (`CELL-57`); no random control for dense reading contrasts |
| Cost / seed | 0 bps / 0 |
| Correction | three validation cells; Bonferroni alpha 0.05/3 = 0.01667; corrected contrast LCB z = 2.394 |
| Access | one-shot, approved by human instruction 2026-12-15 (`continue continue continue`) |

Prior use of `model_validation` 2021–2022 by `PROGRAM-2026-12-14-01` `CELL-03`
and by the `CELL-10` count-only preflight is disclosed. This confirmation set
tests three new hypotheses; outcomes were not read before the protocol was
frozen.

## 2. Results

| Cell | Claim | n / clusters | Effect | 95% LCB | Corrected 98.33% LCB | Event random p | Verdict |
|---|---|---|---:|---:|---:|---:|---|
| `CELL-15-VALIDATION` | `rvol_fast` → `abs_return_atr` | 18,328 / 1,168 | +0.1862 ATR | +0.1165 | +0.1010 | n/a | **pass** |
| `CELL-52-VALIDATION` | `bars_since_low` → `range_atr` | 18,317 / 1,168 | +0.2272 ATR | +0.0280 | -0.0161 | n/a | **fail; retired** |
| `CELL-57-VALIDATION` | `signal.rvol_expansion` → `range_atr` | 1,562 / 924 | +0.2760 ATR | +0.1643 | +0.1396 | 0.00049975 | **pass** |

### 2.1 Stability by instrument-year

Per-bundle high-minus-low / event-minus-non-event effects:

| Cell | BTCUSDT 2021 | BTCUSDT 2022 | EURUSD 2021 | EURUSD 2022 |
|---|---:|---:|---:|---:|
| `CELL-15-VALIDATION` | +0.1448 | +0.2085 | +0.4998 | +0.3146 |
| `CELL-52-VALIDATION` | +0.1132 | +0.3139 | +0.8721 | +0.2590 |
| `CELL-57-VALIDATION` | +0.1281 | +0.4181 | +1.1279 | +0.3861 |

All four bundles are positive for all three cells; `CELL-15` and `CELL-57` also
clear the pre-registered corrected lower bound. `CELL-52` passes the evaluator
nominal 95% bound but fails the pre-registered validation-correction LCB
(-0.0161 < 0). It is retired and is not retried as a variant.

## 3. Verdict and route

Two magnitude claims pass the pre-registered validation screen:
`CELL-15` (`rvol_fast` ranks forward absolute movement) and `CELL-57`
(`signal.rvol_expansion` precedes wider realized range). `CELL-52` is retired.

These are **validated magnitude claims**, not a strategy edge, not directional
predictions, and not an accepted baseline. No model baseline is accepted; the
human must decide acceptance, and the claims must be typed/registered in the
model validation contract before a baseline can cite them (the reading names
belong to existing indicators whose current registry claims have different
targets). The strategy and portfolio tiers remain closed until human baseline
acceptance. The Quant Researcher/Quant Validator review is a sequential
same-agent pass, not an independent validator record.

## 4. Reproduction

```text
qr-governance improvement model-claim \
  --bundle BTCUSDT-2021=<bundle> --bundle BTCUSDT-2022=<bundle> \
  --bundle EURUSD-2021=<bundle> --bundle EURUSD-2022=<bundle> \
  --claim-id <claim-id> \
  --claims config/research/PROGRAM-2026-12-15-02/claims.json \
  --registry docs/registry/indicators.json \
  --partition model_validation --split-start 2021-01-01 --split-end 2022-12-31 \
  --timeframe 3600 --cost-bps 0 --seed 0 --primary-cells 3 \
  --random-draws 2000 --shuffle-draws 2000 --min-instruments 2 \
  --out <validation-cell-out>
```

All three validation cells were rerun; `claim.json` was byte-identical for each.
Archived validation bundles are `cell03-validation:<instrument>:<year>` with
model config SHA-256
`f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386`. Local raw
outputs are under
`/home/zantgo/quant-rule-data/tmp/model-hundred-premise-2026-12-15/validation/out/`
and are not tracked.
