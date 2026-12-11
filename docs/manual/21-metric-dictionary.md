# 21. Metric Dictionary

- Status: Current in v2.0.2
- Audience: researcher reading the Analysis tab or `run analysis`
- Scope: the metric ids, units, and the formula or definition behind each row

The browser Help screen and `help metrics` render the same generated dictionary.
The dictionary publishes 117 metric ids across the sections below. Every row
carries a `source` (`published`, `derived`, or `linked`), a `status`, and a
stable `reason` when the value is absent. A null is never zero.

| Section | Metrics |
|---|---|
| Trades | win rate, loss rate, wins/losses, average win/loss, average risk/reward, expectancy, expectancy return, profit factor, total trades, max consecutive wins/losses, average holding bars/days, largest win/loss, median trade return, trade frequency per day/week/month, gross profit/loss |
| Returns | total return, simple annualized return, CAGR, weekly/monthly return mean and dispersion, best/worst month and year, positive month/year share, return consistency |
| Risk | max drawdown, average drawdown, max drawdown duration bars/days, recovery time, annualized volatility, downside deviation, historical VaR/CVaR 95/99, largest daily/monthly loss, configured risk per trade, largest loss as % of initial cash, observed/configured max exposure, observed/configured leverage |
| Risk-adjusted | Sharpe, Sortino, Calmar, return/max drawdown, return/volatility, recovery factor, Ulcer Index |
| Benchmark | benchmark return, excess return, annualized alpha, beta, correlation, information ratio, upside capture, downside capture |
| Costs | commission, execution fees, funding paid/received, net costs, slippage cost/bps, turnover total/annualized, gross/net return, fill rate, order/fill/rejection counts, cost drag bps, cost share of gross profit |
| Statistics | observations, standard error, 95% bootstrap interval, t-statistic, bootstrap p-value, Monte Carlo p05/p50/p95 and max drawdown, skewness, excess kurtosis, lag-1 autocorrelation, outlier sensitivity |
| Exposure | average/max long, short, net, gross exposure, time in market, position concentration, portfolio volatility/drawdown |
| Regime | bull, bear, sideways, high/low volatility performance, day and trade counts |
| Robustness | in/out-of-sample, holdout, multiple testing, walk-forward, parameter sensitivity, cost/slippage stress, look-ahead, survivorship, data snooping, Monte Carlo, regime |

## Core formulas

| Metric | Definition |
|---|---|
| Win rate | `wins / total_trades` |
| Average risk/reward | `average_win / abs(average_loss)` |
| Expectancy | `win_rate × average_win − loss_rate × abs(average_loss)` |
| Profit factor | `sum(winning net_pnl) / abs(sum(losing net_pnl))` |
| CAGR | `(final_equity / initial_cash)^(365 / period_days) − 1` |
| Sharpe | `mean(daily_return) / stdev(daily_return) × sqrt(periods_per_year)` |
| Sortino | `mean(daily_return) / downside_deviation × sqrt(periods_per_year)` |
| Calmar | `CAGR / abs(max_drawdown)` |
| Ulcer Index | `sqrt(mean(drawdown²))` |
| VaR 95 | `−percentile(daily_returns, 5%)` |
| CVaR 95 | `−mean(returns ≤ VaR threshold)` |
| Beta | `cov(strategy, benchmark) / var(benchmark)` |
| Information ratio | `mean(active_return) / stdev(active_return) × sqrt(periods_per_year)` |

## Assumptions

Risk-free `0`, confidence `95%`, bootstrap `5000`, Monte Carlo `5000`, seed `0`,
CAGR over calendar days, risk metrics annualized from observed return frequency,
historical VaR/CVaR, benchmark close-to-close with no costs, regime rule trailing
20-day return ±2% and median 20-day volatility. The response carries the actual
period, observed annualization, benchmark basis, regime rule, and seed.

## Explicitly unavailable

`expectancy_r` (initial risk not published), spread, market impact, borrowing,
partial fills, capacity, liquidity regimes, asset correlation, diversification,
single-run walk-forward, parameter sensitivity, cost/slippage stress, and the
process checks the research record has not recorded. Each carries a reason code.
