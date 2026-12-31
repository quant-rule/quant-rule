# Liquidity ELPM Development Screen — Charter

- Date: 2026-12-31 (UTC)
- Program ID: `PROGRAM-2026-12-31-01`
- Status: Closed `no_edge`; 1 cell failed, 1 evaluator stop; no claim or baseline accepted
- Owner: human
- Approved by: human instruction, 2026-12-31 (UTC), `aprove proceed with the full implementation ... then verify everything ... next minor tag`
- Contract: [research-mandate.md](../2026-11-04/research-mandate.md), [program-charter-template.md](../2026-11-04/program-charter-template.md)
- Pre-registration: [`program.json`](../../../config/research/PROGRAM-2026-12-31-01/program.json), [`claims.json`](../../../config/research/PROGRAM-2026-12-31-01/claims.json)
- Claim type: Behaviour Claim; exploratory model-tier screen, no edge claim

## 1. Premise and boundary

The unified `liquidity` line publishes two derived scalar readings and one
threshold signal from estimated liquidation-pressure (ELPM) mass:
`liquidation_pressure_abs_imbalance` and
`signal.liquidation_pressure_imbalance` (code 192). The two pre-registered
claims test forward magnitude (`range_atr`) and direction (`barrier_net`) on
`model_dev`. This is exploration only; it does not accept a claim, open a
validation/confirmation partition, or change a baseline. The result is recorded
in [`liquidity-elpm-development-screen.md`](../../reports/2026-12-31/liquidity-elpm-development-screen.md): CELL-01 failed and CELL-02 is an evaluator stop; both cells are retired and the programme closed `no_edge`.

## 2. Frozen inputs and measurements

| Field | Value |
|---|---|
| Model / registry | `model:liquidity@2026-12-31` / `2027-01-05.1` |
| Measurement | 10x scenario, near bands A+B, exact `u128` total denominator; threshold ±0.10 |
| Partition | `model_dev` 2018-01-01..2020-12-31, 1h |
| Cohort | BTCUSDT 2018, 2019, 2020 and EURUSD 2018, 2019 |
| Grid BTCUSDT | `k_min=-2000`, `k_max=2000`, `anchor=10000`, `multiplier=1.0025`, `price_scale=10000`, `mass_scale=100`, `lookback 1h=60` |
| Grid EURUSD | `k_min=-500`, `k_max=500`, `anchor=1.1`, `multiplier=1.0025`, `price_scale=10000`, `mass_scale=100`, `lookback 1h=60` |
| Horizon / costs / seed | 20 bars / 0 bps / 0 |
| Evaluation bundles | `liquidity` + `volatility` closed artifacts composed on common bar identity; no model recomputation |

The grid anchors were chosen before any outcome read to place each
instrument's development price range inside the finite ELPM grid; the scalar
formula and threshold are unchanged from the approved model contract.

## 3. Cells and green criteria

| Cell | Claim | Type | Metric | Minimum effect |
|---|---|---|---|---|
| `CELL-01` | `LP-01-abs-imbalance` | magnitude | `range_atr` | 0.05 increase |
| `CELL-02` | `LP-02-imbalance-cross` | direction | `barrier_net` | 0.05 matched-barrier direction |

Correction: cumulative opportunities `958 + 2 = 960`; alpha `0.05 / 960`.
A cell passes only when evaluator and campaign verdicts pass at that corrected
alpha, with at least 200 entries, 20 clusters, and two positive instruments.
Iteration cap is 1; a failed cell is retired and never retuned. The programme
stops `no_edge` when both cells fail or stop, and no validation access occurs.
