# CELL-10 Validation Preflight — Underpowered

- Date: 2026-12-15 (UTC)
- Status: Complete; validation preflight underpowered; no outcome evaluation; `CELL-10` remains `development_only`
- Owner: Quant Researcher / Quant Validator (sequential same-agent pass)
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-15-01`](../../governance/2026-12-15/model-ten-premise-campaign.md)
- Development result: [`model-ten-premise-campaign.md`](model-ten-premise-campaign.md)
- Protocol: [`protocol.json`](../../../config/research/PROGRAM-2026-12-15-01/cells/CELL-10-VALIDATION/protocol.json)
- Claim type: Behaviour Claim; validation preflight, no edge claim

## 1. Protocol

| Field | Value |
|---|---|
| Cell | `CELL-10-VALIDATION` |
| Claim | `rvol_regime=1` on `signal.momentum_zero_cross` |
| Partition | `model_validation` 2021-01-01..2022-12-31 |
| Instruments | BTCUSDT 2021–2022; EURUSD 2021–2022 |
| Timeframe | 1h |
| Outcome | Barrier, target 1 ATR, stop 1 ATR, horizon 20 bars, cost 0 bps |
| Controls | Direction-matched base, 1,000 random draws, 1,000 shuffle draws, back-lag 20 |
| Correction | one validation cell, alpha 0.05 |
| Access | one-shot; human instruction 2026-12-15 (`continue with your recommendation`) |

The model, claim, state gate, timeframe, horizon, barrier, and controls are
unchanged from `CELL-10`. Prior use of the same validation partition by
`PROGRAM-2026-12-14-01` `CELL-03` is disclosed; `CELL-10` was never evaluated on
`model_validation`.

## 2. Power preflight

The preflight reads counts only: eligible entries matching `rvol_regime=1` with
a continuous 20-bar horizon. It computes no hit rate, base rate, lift, or
control. The validation outcome was not evaluated.

| Bundle | Eligible entries | Clusters |
|---|---:|---:|
| BTCUSDT 2021 | 63 | 57 |
| BTCUSDT 2022 | 91 | 85 |
| EURUSD 2021 | 2 | 1 |
| EURUSD 2022 | 6 | 5 |
| **Total** | **162** | **148** |

The declared minimum is **200 entries** and **20 clusters**. The sample gate
fails: 162 < 200. The cluster gate passes (148 ≥ 20).

## 3. Verdict

The validation cell stops at preflight as **underpowered**. No outcome
evaluation was run, the validation partition's outcomes were not read, and
`CELL-10` is not promoted. `CELL-10` remains a `development_only` exploratory
candidate and is retired from validation; it is not retried with a different
timeframe, filter, instrument set, or threshold. No model baseline is accepted
and the strategy tier remains closed.

Because this leaves no validated prediction to move to the strategy tier, the
next route is the Expert Assessment workflow with the ten-premise evidence and
this underpowered validation result in the dossier.

## 4. Limitations

- Two years, two instruments, one timeframe, one horizon, and zero cost.
- EURUSD 2021–2022 contributes only eight continuous 20-bar entries because of
  the archived hourly series gaps; the state-gated sample is concentrated in
  BTCUSDT.
- The preflight uses the same 200-entry minimum declared in the development
  screen; the threshold was not lowered after seeing the count.
- The review is a sequential same-agent Quant Researcher/Quant Validator pass,
  not an independent Quant Validator record.

## 5. Evidence

- Protocol: `config/research/PROGRAM-2026-12-15-01/cells/CELL-10-VALIDATION/protocol.json`
- Development result: [`model-ten-premise-campaign.md`](model-ten-premise-campaign.md)
- Archived validation bundles: five-year source provenance
  `cell03-validation:<instrument>:<year>`; model config SHA-256
  `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386`.
