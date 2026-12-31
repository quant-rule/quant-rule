# Liquidity ELPM Development Screen — Evidence Result

- Date: 2026-12-31 (UTC)
- Program: `PROGRAM-2026-12-31-01`
- Status: Closed `no_edge`; 1 cell failed, 1 evaluator stop; no claim or baseline accepted; no validation, confirmation, strategy, or portfolio partition opened
- Owner: sequential Quant Researcher / Quant Developer / Quant Validator pass (not independent review)
- Workflow: [Model Research](../../workflows/model-research.md), [Improvement Workflow](../../workflows/improvement-workflow.md)
- Charter: [`liquidity-elpm-screen.md`](../../governance/2026-12-31/liquidity-elpm-screen.md)
- Pre-registration: [`claims.json`](../../../config/research/PROGRAM-2026-12-31-01/claims.json), [`program.json`](../../../config/research/PROGRAM-2026-12-31-01/program.json)
- Raw evidence: [`liquidity-elpm-results/`](liquidity-elpm-results/) (`CELL-01`, `CELL-02`, evaluation manifests)
- Claim type: Behaviour Claim; exploratory model research, no edge claim

## 1. Purpose and boundary

Evaluate the two pre-registered model-tier claims for the unified ELPM surface
on `model:liquidity@2026-12-31` / registry `2027-01-05.1`: indicator magnitude
claim `CLM-0465` (`liquidation_pressure_abs_imbalance` → forward `range_atr`)
and event direction claim `CLM-0466` (`signal.liquidation_pressure_imbalance`
→ forward `barrier_net`). No claim was accepted and no baseline changed.

## 2. Inputs and method

| Field | Value |
|---|---|
| Model / registry | `model:liquidity@2026-12-31` / `2027-01-05.1` |
| Evaluation bundles | Five fresh `model_dev` 1h bundles: BTCUSDT 2018–2020, EURUSD 2018–2019 |
| Sources | Closed `liquidity` and `volatility` artifacts composed on the common bar identity through `qr-governance improvement evaluation-bundle`; no indicator recomputation |
| ELPM grids | BTCUSDT `k_min=-2000,k_max=2000,anchor=10000`; EURUSD `k_min=-500,k_max=500,anchor=1.1`; multiplier `1.0025`, price scale `10000`, mass scale `100`, lookback 60 |
| Claims config | `config/research/PROGRAM-2026-12-31-01/claims.json` |
| Partition | `model_dev` 2018-01-01..2020-12-31 |
| Horizon / costs / seed | 20 bars / 0 bps / 0 |
| Correction | Cumulative recorded search ledger 958 prior + 2 new = 960 opportunities; alpha `0.05 / 960 = 0.00005208333333333333` |
| Evaluator | `target/release/qr-governance improvement model-claim --claim-id <id> --claims config/research/PROGRAM-2026-12-31-01/claims.json --partition model_dev --split-start 2018-01-01 --split-end 2020-12-31 --timeframe 3600 --cost-bps 0 --seed 0 --min-instruments 2 --primary-cells 960 --random-draws 2000`; CELL-02 adds `--shuffle-draws 2000` |

The grids were fixed before any outcome read to cover each instrument's
development price range; the scalar formula and threshold remained the frozen
model contract. The five evaluation manifests are committed under
`liquidity-elpm-results/evaluation-manifests/` with SHA-256:
BTCUSDT-2018 `0dc6b2e0…`, BTCUSDT-2019 `f45389fa…`, BTCUSDT-2020 `5ec88184…`,
EURUSD-2018 `737839bb…`, EURUSD-2019 `60bccb46…` (full hashes in the files).

## 3. Results

| Cell | Claim | Type / metric | n | Clusters | Effect | LCB95 | Corr LCB | Positive instruments | Verdict / campaign |
|---|---|---|---:|---:|---:|---:|---:|---|---|
| `CELL-01` | `LP-01-abs-imbalance` (`CLM-0465`) | M / `range_atr` | 33,138 | 215 | -0.3920 | -0.6638 | -0.9530 | 1 (EURUSD +0.0545; BTCUSDT -0.4955) | fail / fail |
| `CELL-02` | `LP-02-imbalance-cross` (`CLM-0466`) | D / `barrier_net` | — | — | — | — | evaluator stop | — | no result |

`CELL-01` fails the nominal and corrected criteria: effect is negative,
coverage `0.9940`, rank-IC `-0.1145`, top-bottom ratio `0.8669`, random
p `0.998958`, and only one positive instrument. `CELL-02` is an evaluator stop:
the EURUSD-2018 bundle has no `signal.liquidation_pressure_imbalance` event
(code 192) available, so the evaluator reports no prediction rows for that
bundle; the BTC bundles have 343/177/154 code-192 events, while both EURUSD
bundles have none under the frozen measurement. No retuning or replacement
was attempted.

## 4. Disposition

Both cells are retired and the programme closes `no_edge` under the stop rule.
`CLM-0465` and `CLM-0466` remain pending/not accepted; `CLM-0448` remains
historical diagnostic; no model baseline is accepted and no validation or
confirmation partition was opened. The raw `claim.json`/`claim.md` for CELL-01
and `error.txt` for CELL-02 are committed under `liquidity-elpm-results/`.
