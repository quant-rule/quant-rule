# Strategy Research Charter — RVOL Expansion Follow (`STRATEGY-2026-12-15-01`)

- Date: 2026-12-15 (UTC)
- Status: Closed — development failed the pre-registered green criteria; no edge recommended; validation not opened
- Approval: human instruction 2026-12-15 (`you provide it`; `continue continue continue`); hypothesis and config drafted by the agent at human request
- Tier: strategy
- Model baseline: `MODEL-2026-12-15-01`
- Hypothesis: [`strategy-rvol-expansion-hypothesis.md`](../../reports/2026-12-15/strategy-rvol-expansion-hypothesis.md)
- Criteria: [`STRATEGY-2026-12-15-01-DEV.json`](../../../config/qualification/STRATEGY-2026-12-15-01-DEV.json)
- Claim type: strategy research charter; no edge claim

## 1. Premise

The accepted model baseline validates `signal.rvol_expansion` as a magnitude
event: it precedes a wider forward range than matched non-event bars. The
strategy hypothesis tests whether the direction of the expansion bar persists
over the next 20 bars after 6 bps round-trip cost. The accepted model claim is
magnitude only; the directional mapping is the strategy hypothesis.

## 2. Rule and frozen inputs

| Item | Value |
|---|---|
| Strategy | `strategy:rvol-expansion-follow@2026-12-15` |
| Engine | `event_composite` |
| Timeframe | `1h` |
| Entry | Event `(type 3, subtype 11, source 6, event_code 43)`, direction `0` |
| Side | Matched event direction (`sign(close - open)` of the event bar) |
| Stop / target / time stop | 2 ATR / 4 ATR / 20 bars |
| Model | `model:price-core@2026-12-13`, config SHA-256 `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |
| Frozen tiers | Data, model baseline, execution, portfolio, analytics |
| Changed tier | Strategy |
| Config tree | `config/research/STRATEGY-2026-12-15-01/cells/` |

## 3. Data and cost protocol

| Item | Value |
|---|---|
| Partition | `strategy_dev` 2018-01-01..2022-12-31 |
| Instruments | BTCUSD, ETHUSD, EURUSD |
| Primary cells | 3 instruments × 5 calendar-year folds = 15 cells at 6 bps round trip |
| Sensitivity cells | The same 15 cells at 9 bps round trip, submitted only after the primary cells complete |
| Base cost | 2 bps commission per operation + 1 bps slippage per fill = 6 bps round trip |
| Sensitivity cost | 3 bps commission per operation + 1.5 bps slippage per fill = 9 bps round trip |
| Other costs | Fees 0, funding 0, 15% drawdown halt per cell |
| Validation | `strategy_validation` 2024 is **not authorized**; closed until a frozen candidate and a separate human approval |

The primary and sensitivity configs are pre-registered under
`config/research/STRATEGY-2026-12-15-01/cells/`. Dataset slices are deterministic
calendar-year slices of the admitted M1 sources; the uploaded dataset digest is
recorded in the run pre-registration and results report.

## 4. Feasibility gate

`qr-governance improvement feasibility` passed at 6 bps and 9 bps for BTCUSD,
ETHUSD, and EURUSD before the first cell: every net target is positive and every
breakeven win rate is below 50% (worst: EURUSD at 9 bps, 46.27% median and
49.79% P25). The preflight is structural and does not read a backtest result.

## 5. Development green criteria

All primary cells must complete. The candidate is green only when:

1. pooled net return is positive;
2. pooled profit factor is at least 1.10;
3. pooled max drawdown is at most 15%;
4. pooled closed trades are at least 300 and every primary cell has at least 20;
5. at least 2 of 3 instruments have positive pooled net return;
6. at least 3 of 5 annual slices have positive pooled net return;
7. at least 8 of 15 primary cells have positive net return;
8. the 9 bps sensitivity has pooled profit factor above 1.0;
9. a repeat of one primary cell produces byte-identical artifacts.

Pooled figures are derived from the per-cell published portfolio artifacts; the
aggregation formula is fixed as equal-notional sum of net P&L over the primary
cells, with profit factor as gross profit over gross loss across cells and
drawdown from the worst published cell drawdown. No result may change the rule,
threshold, costs, or cells.

## 6. Human gates and stop rule

| Gate | Status |
|---|---|
| Strategy premise and rule budget | Approved by human instruction 2026-12-15; agent-drafted |
| Development result | Complete; failed six of eight scored criteria, pooled PF 0.8584, net -5.3549%, 4/15 cells positive; see [result](../../reports/2026-12-15/strategy-rvol-expansion-result.md) |
| Validation access (`strategy_validation` 2024) | Not authorized; not opened |
| Strategy baseline | None; no candidate frozen; no-edge decision pending |
| Portfolio tier | Closed |

Stop and record `no edge` when any green criterion fails, a cell cannot complete,
or the feasibility or reproducibility gate fails. A failed hypothesis is
retired, not re-registered as a variant. No model, execution, portfolio, data,
or workflow change is authorized by this charter.

## 11. Result

- Outcome: **development failed — no edge recommended** on 2026-12-15.
- Pooled: -$8,032.28 net P&L (-5.3549%), profit factor 0.8584, 1,341 trades,
  worst cell max drawdown 19.01%, 14/15 cells halted, 4/15 cells positive,
  1/3 instruments positive, 0/5 annual slices positive.
- The 9 bps sensitivity was not submitted after the primary stop; validation was
  not opened; no candidate or strategy baseline was created.
- Recording `no-edge` for `STRATEGY-2026-12-15-01`..`15` is a human decision.
