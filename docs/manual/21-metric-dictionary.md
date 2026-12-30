# 21. Metric Dictionary

- Status: Current in v2.5.2
- Audience: researcher reading the Analysis tab or `run analysis`
- Scope: the metric ids, units, and the formula or definition behind each row

The browser Help screen and `help metrics` render the same generated dictionary.
The dictionary publishes 131 metric ids across the sections below. Every row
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

## EV and expectancy

**Expectancy** is a realized trade-level metric:
`win_rate × average_win − loss_rate × abs(average_loss)`. **Expectancy return**
is the mean realized trade return.

**EV** (expected value) is the out-of-sample expected net P&L of a strategy
after costs. It is not a model output: the model publishes measurements, and
analytics estimates EV from the strategy, execution, and portfolio chain. A
model can contain forward information and a strategy can still have negative EV.
The layer boundary is
[`decision-layers.md`](../architecture/decision-layers.md).

## Model claim metrics

A model claim is evaluated against its own target, not a single directional
hit rate. The claim types and their metrics are:

| Claim type | Metrics |
|---|---|
| `direction` | lift, mean net R, target-before-stop |
| `magnitude` | absolute ATR return, realized range, MFE/MAE, continuation rate |
| `risk` | realized range, downside, tail loss, drawdown, rank IC, risk ratio, coverage |
| `context` | target-claim lift delta, mean-R delta, coverage |
| `structure` | path reaction, hold/break, target-before-stop |
| `diagnostic` | none; descriptive only |

These are research and validation metrics. They do not enter the strategy as a
statistical or fitted field. The contract is
[`typed-claims.md`](../model/2026-12-14/typed-claims.md).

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
20-day return ±2% and median 20-day volatility. The first UTC month and year
return compare period-end equity with `initial_cash`; later periods compare with
the prior period-end equity, and a trade's regime is the entry-day trailing
regime with entries before the 20-day warmup excluded. The response carries the
actual period, observed annualization, benchmark basis, regime rule, and seed.

## Explicitly unavailable

`expectancy_r` (initial risk not published), spread, market impact, borrowing,
partial fills, capacity, liquidity regimes, asset correlation, diversification,
single-run walk-forward, parameter sensitivity, cost/slippage stress, and the
process checks the research record has not recorded. Each carries a reason code.

## Metric ids

| Metric id | Label | Formula |
|---|---|---|
| `win_rate` | Win rate | wins / total_trades |
| `loss_rate` | Loss rate | losses / total_trades |
| `win_count` | Winning trades | count(net_pnl > 0) |
| `loss_count` | Losing trades | count(net_pnl < 0); zero-PnL trades are neither wins nor losses |
| `average_win` | Average win | mean(net_pnl where net_pnl > 0) |
| `average_loss` | Average loss | mean(net_pnl where net_pnl < 0) |
| `average_risk_reward` | Average risk/reward | average_win / abs(average_loss) |
| `expectancy` | Expectancy | win_rate * average_win - loss_rate * abs(average_loss) |
| `expectancy_return` | Expectancy return | mean(return_fraction) |
| `profit_factor` | Profit factor | gross_profit / abs(gross_loss) |
| `total_trades` | Total trades | count(closed trades) |
| `max_consecutive_wins` | Max consecutive wins | max run of net_pnl > 0 |
| `max_consecutive_losses` | Max consecutive losses | max run of net_pnl < 0 |
| `average_holding_bars` | Average holding (bars) | mean(hold_bars) |
| `average_holding_days` | Average holding (days) | mean((exit_time - entry_time) / 1 day) |
| `largest_win` | Largest win | max(net_pnl) |
| `largest_loss` | Largest loss | min(net_pnl) |
| `median_trade_return` | Median trade return | median(return_fraction) |
| `trade_frequency_per_day` | Trades per day | total_trades / period_days |
| `trade_frequency_per_week` | Trades per week | total_trades / period_days * 7 |
| `trade_frequency_per_month` | Trades per month | total_trades / period_days * 30 |
| `gross_profit` | Gross profit | sum(net_pnl where net_pnl > 0) |
| `gross_loss` | Gross loss | sum(net_pnl where net_pnl < 0) |
| `total_return` | Net return | final_equity / initial_cash - 1 |
| `annualized_return` | Annualized return | total_return * 365 / period_days |
| `cagr` | CAGR | (final_equity / initial_cash)^(365 / period_days) - 1 |
| `daily_return_mean` | Daily return mean | mean(daily_return) |
| `daily_return_stdev` | Daily return σ | stdev(daily_return) |
| `weekly_return_mean` | Weekly return mean | mean(weekly_return) |
| `weekly_return_stdev` | Weekly return σ | stdev(weekly_return) |
| `monthly_return_mean` | Monthly return mean | mean(monthly_return) |
| `monthly_return_stdev` | Monthly return σ | stdev(monthly_return) |
| `best_month` | Best month | max(monthly_return) |
| `worst_month` | Worst month | min(monthly_return) |
| `best_year` | Best year | max(yearly_return) |
| `worst_year` | Worst year | min(yearly_return) |
| `positive_month_share` | Positive months | count(monthly_return > 0) / count(months) |
| `positive_year_share` | Positive years | count(yearly_return > 0) / count(years) |
| `return_consistency` | Return consistency | stdev(monthly_return) |
| `max_drawdown` | Max drawdown | max((peak_equity - equity) / peak_equity) |
| `average_drawdown` | Average drawdown | mean(drawdown) |
| `max_drawdown_duration_bars` | Max drawdown duration (bars) | longest run of drawdown > 0 in strategy bars |
| `max_drawdown_duration_days` | Max drawdown duration (days) | longest run of dates with drawdown > 0 |
| `max_drawdown_recovery_days` | Recovery time | days from the max-drawdown trough to the prior peak |
| `volatility_annualized` | Volatility | stdev(daily_return) * sqrt(periods_per_year) |
| `downside_deviation_annualized` | Downside deviation | sqrt(mean(min(daily_return, 0)^2)) * sqrt(periods_per_year) |
| `var_95_daily` | VaR 95 | percentile(-daily_return, 95%) |
| `cvar_95_daily` | CVaR 95 | mean(-daily_return where daily_return <= -var_95_daily) |
| `var_99_daily` | VaR 99 | percentile(-daily_return, 99%) |
| `cvar_99_daily` | CVaR 99 | mean(-daily_return where daily_return <= -var_99_daily) |
| `largest_daily_loss` | Largest daily loss | min(daily_return) |
| `largest_monthly_loss` | Largest monthly loss | min(monthly_return) |
| `configured_risk_per_trade` | Configured risk per trade | published per_trade_risk |
| `largest_loss_fraction_of_initial_cash` | Largest loss / initial cash | abs(min(net_pnl)) / initial_cash |
| `max_exposure_observed` | Max exposure observed | max(abs(position_value) / equity) |
| `configured_max_exposure` | Configured max exposure | published max_exposure |
| `configured_leverage` | Configured leverage | published leverage |
| `max_leverage_observed` | Max leverage observed | max(abs(position_value) / equity) |
| `sharpe_ratio` | Sharpe | mean(daily_return) / stdev(daily_return) * sqrt(periods_per_year) |
| `sortino_ratio` | Sortino | mean(daily_return) / downside_deviation * sqrt(periods_per_year) |
| `calmar_ratio` | Calmar | cagr / abs(max_drawdown) |
| `return_to_max_drawdown` | Return / max drawdown | total_return / abs(max_drawdown) |
| `return_to_volatility` | Return / volatility | annualized_return / volatility_annualized |
| `recovery_factor` | Recovery factor | net_pnl / max_drawdown_currency |
| `ulcer_index` | Ulcer Index | sqrt(mean(drawdown^2)) |
| `benchmark_return` | Benchmark return | last_close / first_close - 1 |
| `excess_return` | Excess return | total_return - benchmark_return |
| `alpha_annualized` | Alpha | ols_intercept(strategy_daily, benchmark_daily) * periods_per_year |
| `beta` | Beta | cov(strategy_daily, benchmark_daily) / var(benchmark_daily) |
| `correlation` | Correlation | corr(strategy_daily, benchmark_daily) |
| `information_ratio` | Information ratio | mean(active_return) / stdev(active_return) * sqrt(periods_per_year) |
| `upside_capture` | Upside capture | mean(strategy_daily where benchmark_daily > 0) / mean(benchmark_daily where benchmark_daily > 0) |
| `downside_capture` | Downside capture | mean(strategy_daily where benchmark_daily < 0) / mean(benchmark_daily where benchmark_daily < 0) |
| `commission` | Commission | sum(commission) |
| `execution_fees` | Execution fees | sum(execution_fees) |
| `funding_paid` | Funding paid | sum(funding paid) |
| `funding_received` | Funding received | sum(funding received) |
| `net_costs` | Net costs | execution_fees + commission + funding_paid - funding_received |
| `slippage_cost` | Slippage cost | sum(abs(fill_price - reference_price) * quantity) |
| `slippage_bps` | Slippage (bps) | slippage_cost / turnover_notional * 10000 |
| `turnover_total` | Turnover | turnover_notional / mean(equity) |
| `turnover_annualized` | Turnover annualized | turnover_total * 365 / period_days |
| `gross_return` | Gross return | gross_pnl / initial_cash |
| `net_return` | Net return after costs | net_pnl / initial_cash |
| `fill_rate` | Fill rate | fill_count / (fill_count + rejection_count) |
| `order_count` | Order count | fill_count + rejection_count |
| `fill_count` | Fill count | count(fills) |
| `rejection_count` | Rejection count | count(rejections) |
| `cost_drag_bps` | Cost drag (bps) | net_costs / mean(equity) * 10000 |
| `cost_share_of_gross_profit` | Cost share of gross profit | net_costs / gross_profit |
| `observations_trades` | Trade observations | count(return_fraction) |
| `standard_error_trade_return` | Standard error | stdev(return_fraction) / sqrt(n) |
| `confidence_interval_low` | CI low | bootstrap 2.5% quantile of mean(return_fraction), 5000 resamples, seed 0 |
| `confidence_interval_high` | CI high | bootstrap 97.5% quantile of mean(return_fraction), 5000 resamples, seed 0 |
| `t_statistic` | t-statistic | mean(return_fraction) / standard_error |
| `bootstrap_p_value` | Bootstrap p-value | (count(bootstrap means <= 0) + 1) / (5000 + 1), with replacement, seed 0 |
| `skewness` | Skewness | third standardized moment of return_fraction |
| `excess_kurtosis` | Excess kurtosis | fourth standardized moment - 3 |
| `autocorrelation_lag1` | Autocorrelation | corr(daily_return[t], daily_return[t-1]) |
| `outlier_expectancy_delta` | Outlier expectancy delta | expectancy - expectancy without largest abs(return_fraction) |
| `outlier_profit_factor_delta` | Outlier profit-factor delta | profit_factor - profit_factor without largest abs(return_fraction) |
| `monte_carlo_return_p05` | Monte Carlo p05 | 5th percentile of final return over 5000 seeded bootstrap resamples (with replacement) of the trade return series |
| `monte_carlo_return_p50` | Monte Carlo p50 | 50th percentile of final return over 5000 seeded bootstrap resamples (with replacement) of the trade return series |
| `monte_carlo_return_p95` | Monte Carlo p95 | 95th percentile of final return over 5000 seeded bootstrap resamples (with replacement) of the trade return series |
| `monte_carlo_max_drawdown_p95` | Monte Carlo max drawdown p95 | 95th percentile of max drawdown over 5000 seeded bootstrap resamples (with replacement) of the trade return series |
| `long_exposure_avg` | Long exposure | mean(max(position_value, 0) / equity) |
| `short_exposure_avg` | Short exposure | mean(max(-position_value, 0) / equity) |
| `net_exposure_avg` | Net exposure | mean(position_value / equity) |
| `gross_exposure_avg` | Gross exposure | mean(abs(position_value) / equity) |
| `gross_exposure_max` | Max gross exposure | max(abs(position_value) / equity) |
| `time_in_market` | Time in market | count(position_value != 0) / count(equity points) |
| `position_concentration` | Position concentration | mean(abs(position_value) / equity); zero when flat |
| `regime_bull_return` | Bull return | mean(strategy_daily where trailing 20d benchmark return > 2%) |
| `regime_bear_return` | Bear return | mean(strategy_daily where trailing 20d benchmark return < -2%) |
| `regime_sideways_return` | Sideways return | mean(strategy_daily where trailing 20d benchmark return is between -2% and 2%) |
| `regime_high_volatility_return` | High-volatility return | mean(strategy_daily where trailing 20d benchmark volatility >= median) |
| `regime_low_volatility_return` | Low-volatility return | mean(strategy_daily where trailing 20d benchmark volatility < median) |
| `expectancy_r` | Expectancy in R | mean(net_pnl / initial_risk); unavailable when initial risk is not published |
| `spread_cost` | Spread cost | not computed: spread is not published |
| `market_impact_cost` | Market impact cost | not computed: no impact model is published |
| `borrowing_cost` | Borrowing cost | not computed: no borrow model is published |
| `partial_fill_rate` | Partial fill rate | not applicable: partial fills are not modelled |
| `asset_correlation` | Asset correlation | not computed: single instrument |
| `diversification` | Diversification | not applicable: single instrument |
| `capacity` | Capacity | not computed: no capacity model is published |
| `liquidity_regime` | Liquidity regime return | not computed: no liquidity model is published |
| `timeframe_consistency` | Timeframe consistency | not computed: requires linked runs |
| `asset_consistency` | Asset consistency | not applicable: requires multi-instrument runs |
| `trade_return_p05` | Trade return p05 | 5th percentile of return_fraction |
| `trade_return_p50` | Trade return p50 | 50th percentile of return_fraction |
| `trade_return_p95` | Trade return p95 | 95th percentile of return_fraction |
