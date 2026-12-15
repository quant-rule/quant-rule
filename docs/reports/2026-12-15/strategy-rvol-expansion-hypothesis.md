# Strategy Research Hypothesis — RVOL Expansion Follow

- Date: 2026-12-15 (UTC)
- Status: Development failed — no edge recommended; retired; validation not opened
- Workflow: [Strategy Research](../../workflows/strategy-research.md)
- Charter: [`strategy-rvol-expansion-charter.md`](../../governance/2026-12-15/strategy-rvol-expansion-charter.md)
- Model baseline: [`MODEL-2026-12-15-01`](model-baseline-acceptance.md)
- Config: [`config/research/STRATEGY-2026-12-15-01/`](../../../config/research/STRATEGY-2026-12-15-01/)
- Claim type: strategy hypothesis; no edge or profitability claim

## 1. Hypothesis

A fast relative-volume expansion on the 1h bar (`signal.rvol_expansion`,
event code 43, type 3, subtype 11, source 6) marks a participation shock whose
direction persists far enough to cover 6 bps round-trip cost, with a 2 ATR
stop, a 4 ATR target, and a 20-bar time stop.

The falsifier is the pre-registered development gate: pooled cost-inclusive
return or profit factor must not meet the green criteria on `strategy_dev`, or
the rule must fail the 9 bps sensitivity or annual-fold stability checks. A
failed development is `no edge`; it is not tuned into a variant.

**Outcome (2026-12-15):** the development gate failed — pooled net P&L
-$8,032.28 (-5.3549%), profit factor 0.8584, 4/15 cells positive, 1/3
instruments positive, 0/5 annual slices positive, worst cell max drawdown
19.01%, and 14/15 cells halted. The hypothesis is retired; the result record is
[`strategy-rvol-expansion-result.md`](strategy-rvol-expansion-result.md).

## 2. What the accepted model baseline establishes

The accepted model baseline `MODEL-2026-12-15-01` contains two **magnitude**
claims validated on `model_validation` 2021–2022:

- `rvol` / `CELL-15`: `rvol_fast` ranks forward `abs_return_atr` (effect
  +0.1862 ATR, corrected LCB +0.1010).
- `signal.rvol_expansion` / `CELL-57`: the event precedes wider forward
  `range_atr` than matched non-event bars (effect +0.2760 ATR, corrected LCB
  +0.1396).

Neither claim is a directional prediction. The strategy hypothesis uses the
published event direction (`sign(close - open)` on the expansion bar) as its
side selector; **direction persistence is the strategy-tier hypothesis being
tested**, not a validated model claim. `rvol_fast` is a continuous reading and
is not directly readable by the strategy layer, so the strategy uses the
registered event `signal.rvol_expansion`.

## 3. Rule

| Item | Value |
|---|---|
| Engine | `event_composite` |
| Strategy identity | `strategy:rvol-expansion-follow@2026-12-15` |
| Execution timeframe | `1h` |
| Entry | Event `(type 3, subtype 11, source 6, event_code 43)`, `direction: 0`, `event_window_bars: 1` |
| Side | Matched event direction: long when event direction +1, short when −1 |
| Stop | 2 ATR |
| Target | 4 ATR (`reward_to_risk: 2.0`) |
| Time stop | 20 execution bars |
| Additional conditions | None |
| Contiguity | Required |

The rule complexity budget is one event condition, one event identity, and one
fixed risk block. Adding a filter or changing the threshold, stop, target,
time stop, timeframe, or cost after a result is a new hypothesis.

## 4. Data, cells, and costs

| Item | Value |
|---|---|
| Partition | `strategy_dev` 2018-01-01..2022-12-31 |
| Instruments | BTCUSD, ETHUSD, EURUSD |
| Folds | One calendar year per cell, 2018–2022 |
| Primary cells | 15 cells at 6 bps round trip: 2 bps commission per operation + 1 bps slippage per fill |
| Sensitivity cells | 15 pre-registered cells at 9 bps round trip: 3 bps commission per operation + 1.5 bps slippage per fill |
| Account | $10,000 per cell, fixed notional, 1x leverage, one position, funding 0.0, 15% drawdown halt |
| Execution | `market_next_open`, `stop_first` tie break, zero-volume reject |
| Model | `model:price-core@2026-12-13`, config SHA-256 `f3740f81b11c94f4331fc49a12196b7fa4995689513ccfdd39e970219fded386` |

The model is frozen at the accepted baseline `MODEL-2026-12-15-01`; execution
and portfolio are fixed across cells and identical between instruments except
for the declared 6 bps and 9 bps cost files.

## 5. Feasibility preflight

The deterministic preflight passed before the first backtest cell was
submitted. It reads only the strategy risk block, the data configuration, and
raw candles; it does not read an outcome.

| Instrument | Cost | Bars | Median ATR | Cost in ATR | Net target | Net stop | Breakeven win rate | P25 breakeven | Verdict |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| BTCUSD | 6 bps | 40,244 | 86.45 bps | 0.0694 | 3.9306 ATR | 2.0694 ATR | 34.49% | 34.94% | pass |
| BTCUSD | 9 bps | 40,244 | 86.45 bps | 0.1041 | 3.8959 ATR | 2.1041 ATR | 35.07% | 35.74% | pass |
| ETHUSD | 6 bps | 40,190 | 123.56 bps | 0.0486 | 3.9514 ATR | 2.0486 ATR | 34.14% | 34.40% | pass |
| ETHUSD | 9 bps | 40,190 | 123.56 bps | 0.0728 | 3.9272 ATR | 2.0728 ATR | 34.55% | 34.93% | pass |
| EURUSD | 6 bps | 31,183 | 11.60 bps | 0.5175 | 3.4825 ATR | 2.5175 ATR | 41.96% | 44.31% | pass |
| EURUSD | 9 bps | 31,183 | 11.60 bps | 0.7762 | 3.2238 ATR | 2.7762 ATR | 46.27% | 49.79% | pass |

All execution and context timeframes are 1h (ceiling 1h). Net targets are
positive and every breakeven is at or below 50%. The EURUSD 9 bps P25
breakeven (49.79%) is close to the limit and remains a material cost risk.

## 6. Development green criteria

The campaign is green only when all primary cells complete and:

- pooled net return after costs is positive;
- pooled profit factor is at least 1.10;
- pooled max drawdown is at most 15% (each cell halts at 15%);
- pooled closed trades are at least 300 (at least 20 per primary cell);
- at least 2 of 3 instruments have positive pooled net return;
- at least 3 of 5 annual slices have positive pooled net return;
- at least 8 of 15 primary cells have positive net return;
- the 9 bps sensitivity has pooled profit factor above 1.0;
- the primary run is reproducible byte for byte on a rerun.

Any fail is `no edge`; the validation partition remains closed. Full details
and the stop rule are in the charter.

## 7. Limitations

- The model baseline is magnitude-only; the directional side selector is not a
  model prediction and could fail even though the magnitude claim holds.
- BTCUSDT validated the model; the strategy_dev crypto instrument is BTCUSD, a
  different venue/series. EURUSD is present in both.
- The 6 bps and 9 bps costs are spot-style assumptions; funding is set to zero
  and slippage may understate gap or stop-fill slippage.
- Three instruments and five annual folds are a bounded campaign, not a
  parameter search. No threshold, filter, or exit variant is pre-registered.
- The feasibility preflight is structural; it is not evidence of an edge.
- The Quant Researcher/Quant Validator passes are sequential same-agent passes,
  not independent validation.
