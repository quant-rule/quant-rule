# Defaults

- Date: 2026-11-03 (UTC)
- Issue: [#345](https://github.com/quant-rule/quant-rule/issues/345)
- Status: Current for run v4/v5

These are the defaults for a new run:

| File | Default |
|---|---|
| `portfolio.json` | 10% drawdown halt, 0.1% commission, 0.01% funding per 8h, 1x leverage, one position |
| `model.json` | `model:price-core@2027-01-07` (`quantrule.model/v5`): EMA 20/50/200, RSI 14, ATR 14, RVOL 20, MACD 12/26/9, ADX 14 threshold 25 slope 3 active, plus the momentum, volatility-asymmetry, and downside-risk families, range-aware volume-profile scopes, and multi-leg Fibonacci readings |

A current `run.json` also names `data.json` and `execution.json`; there are no
default files for them because the source path and fill timeframe are
run-specific. A v4 run requires `strategy.json`; only v3 omits it, and v5 names
a strategy pack instead. `analytics.json` is retired and is not part of a
current run. See
[`docs/config/2026-11-13/run-v4-strategy.md`](../../docs/config/2026-11-13/run-v4-strategy.md).

`config/examples/` keeps the settings each example was run with. The retired
model and strategy config trees were purged on 2026-12-12 and remain in Git
history. See `config/README.md`.
