# Model Baseline Acceptance — `MODEL-2026-12-15-01`

- Date: 2026-12-15 (UTC)
- Status: Accepted; model baseline claim set; no strategy edge or EV claim
- Owner: Human (acceptance) / Quant Researcher / Quant Validator
- Workflow: [Improvement Workflow](../../workflows/improvement-workflow.md), [Model Research](../../workflows/model-research.md)
- Charter: [`PROGRAM-2026-12-15-02`](../../governance/2026-12-15/model-hundred-premise-campaign.md)
- Validation: [`model-hundred-premise-validation.md`](model-hundred-premise-validation.md)
- Claim type: Behaviour Claim; model baseline record, no edge claim

## 1. Baseline

| Field | Value |
|---|---|
| Baseline | `MODEL-2026-12-15-01` |
| Tier | Model |
| Model | `model:price-core@2026-12-13` |
| Registry | `2026-12-13.1` (claim metadata updated; model outputs unchanged) |
| Accepted by | Human, 2026-12-15, via instruction `continue continue continue` following the baseline decision request |
| Scope | Magnitude claim set `CELL-15` + `CELL-57`; validation on `model_validation` 2021–2022, 1h, 20-bar horizon, 0 bps |
| Status | Accepted model baseline; strategy and portfolio baselines remain none |

## 2. Accepted claim set

| Claim | Type | Target | Validation result |
|---|---|---|---|
| `rvol` / `CELL-15` | magnitude | `rvol_fast` → `abs_return_atr` | effect +0.1862 ATR, 95% LCB +0.1165, validation-corrected LCB +0.1010, n 18,328, clusters 1,168; all four instrument-years positive |
| `signal.rvol_expansion` / `CELL-57` | magnitude | event → `range_atr` vs matched non-event | effect +0.2760 ATR, 95% LCB +0.1643, validation-corrected LCB +0.1396, n 1,562, clusters 924; random p 0.00049975; all four instrument-years positive |

`CELL-52` (`bars_since_low`) failed validation and is retired. The 100-premise
campaign correction and three-cell validation correction (alpha 0.01667) are
recorded in the campaign and validation reports.

## 3. Registry changes

`docs/registry/validation.json` now records:

- `rvol`: magnitude claim `abs_return_atr`, source column `rvol_fast`,
  horizon 20, unconditional baseline, min effect 0.05, `predictive_status:
  pass`; this replaces the retired context claim on `signal.ema_pair_cross`.
- `signal.rvol_expansion`: magnitude event claim `range_atr`, horizon 20,
  matched-non-event baseline, min effect 0.1, `predictive_status: pass`.

No model code, formula, event publication, or strategy/execution/portfolio
behavior changed. `qr-governance check --all` passes.

## 4. Limitations and handoff

- The baseline is a **magnitude/range claim set**, not directional prediction,
  not a cost-inclusive strategy edge, and not an EV estimate.
- Only two instruments and two validation years; EURUSD 2021 has 161 windows
  for `CELL-15` and 15 events for `CELL-57`; overlapping 20-bar windows remain.
- `rvol_fast` is a reading; the strategy layer reads registered signal/context
  events and discrete states, not arbitrary readings. `signal.rvol_expansion`
  is a registered signal event with its own event direction.
- The Quant Researcher/Quant Validator passes are sequential same-agent passes,
  not independent validation.
- The strategy file remains human-owned. Opening Strategy Research still needs a
  human-owned hypothesis, feasibility preflight, and pre-registration; no
  strategy run is submitted by this record.
