use super::*;

fn fixture() -> AnalysisInput {
    AnalysisInput {
        trades: vec![
            Trade {
                net_pnl: 100.0,
                return_fraction: Some(0.01),
                entry_time: 1_700_000_000,
                exit_time: 1_700_086_400,
                hold_bars: 2,
            },
            Trade {
                net_pnl: -50.0,
                return_fraction: Some(-0.005),
                entry_time: 1_700_172_800,
                exit_time: 1_700_259_200,
                hold_bars: 3,
            },
            Trade {
                net_pnl: 200.0,
                return_fraction: Some(0.02),
                entry_time: 1_700_345_600,
                exit_time: 1_700_432_000,
                hold_bars: 4,
            },
            Trade {
                net_pnl: -100.0,
                return_fraction: Some(-0.01),
                entry_time: 1_700_518_400,
                exit_time: 1_700_604_800,
                hold_bars: 5,
            },
        ],
        equity: vec![
            EquityPoint {
                date: 1_699_920_000,
                equity: 10_000.0,
                peak_equity: 10_000.0,
                drawdown: 0.0,
                position_value: 0.0,
            },
            EquityPoint {
                date: 1_700_006_400,
                equity: 10_100.0,
                peak_equity: 10_100.0,
                drawdown: 0.0,
                position_value: 1_000.0,
            },
            EquityPoint {
                date: 1_700_092_800,
                equity: 10_050.0,
                peak_equity: 10_100.0,
                drawdown: 0.004_950_495,
                position_value: 500.0,
            },
        ],
        candles: vec![
            Candle {
                time: 1_699_920_000,
                close: 100.0,
            },
            Candle {
                time: 1_700_006_400,
                close: 101.0,
            },
            Candle {
                time: 1_700_092_800,
                close: 100.5,
            },
        ],
        costs: Costs {
            initial_cash: 10_000.0,
            execution_fees: 5.0,
            commission: 5.0,
            funding_paid: 0.0,
            funding_received: 0.0,
            gross_pnl: 175.0,
            net_pnl: 150.0,
            per_trade_risk: Some(0.01),
            max_exposure: Some(0.5),
            leverage: Some(1.0),
            slippage_cost: Some(2.0),
            turnover_notional: Some(20_000.0),
            max_drawdown_duration_bars: Some(22),
            fill_count: Some(8),
            rejection_count: Some(2),
        },
    }
}

fn metric<'a>(analysis: &'a Analysis, id: &str) -> &'a Metric {
    analysis
        .metrics
        .iter()
        .find(|metric| metric.id == id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

#[test]
fn the_trade_formulas_match_the_worked_example() {
    let analysis = evaluate(&fixture());
    assert!((metric(&analysis, "win_rate").value.unwrap() - 0.5).abs() < 1e-12);
    assert!((metric(&analysis, "average_win").value.unwrap() - 150.0).abs() < 1e-12);
    assert!((metric(&analysis, "average_loss").value.unwrap() + 75.0).abs() < 1e-12);
    assert!((metric(&analysis, "average_risk_reward").value.unwrap() - 2.0).abs() < 1e-12);
    assert!((metric(&analysis, "expectancy").value.unwrap() - 37.5).abs() < 1e-12);
    assert!((metric(&analysis, "profit_factor").value.unwrap() - 2.0).abs() < 1e-12);
}

#[test]
fn a_break_even_trade_is_neither_a_win_nor_a_loss() {
    let mut input = fixture();
    input.trades.push(Trade {
        net_pnl: 0.0,
        return_fraction: Some(0.0),
        entry_time: 1_700_691_200,
        exit_time: 1_700_777_600,
        hold_bars: 1,
    });
    let analysis = evaluate(&input);
    assert_eq!(metric(&analysis, "win_count").value, Some(2.0));
    assert_eq!(metric(&analysis, "loss_count").value, Some(2.0));
    assert_close(
        metric(&analysis, "win_rate").value.unwrap(),
        2.0 / 5.0,
        "win_rate",
    );
    assert_close(
        metric(&analysis, "loss_rate").value.unwrap(),
        2.0 / 5.0,
        "loss_rate",
    );
}

#[test]
fn order_count_includes_rejections_and_fill_rate_uses_all_orders() {
    let mut input = fixture();
    input.costs.fill_count = Some(3);
    input.costs.rejection_count = Some(2);
    let analysis = evaluate(&input);
    let orders = metric(&analysis, "order_count");
    assert_close(orders.value.unwrap(), 5.0, "order_count");
    assert_eq!(orders.source, "derived");
    assert_eq!(orders.observations, Some(5));
    let fills = metric(&analysis, "fill_count");
    assert_close(fills.value.unwrap(), 3.0, "fill_count");
    assert_eq!(fills.source, "published");
    assert_close(
        metric(&analysis, "fill_rate").value.unwrap(),
        3.0 / 5.0,
        "fill_rate",
    );
}

fn assert_close(observed: f64, expected: f64, label: &str) {
    assert!(
        (observed - expected).abs() < 1e-9,
        "{label}: observed {observed}, expected {expected}"
    );
}

#[test]
fn the_return_risk_and_benchmark_formulas_match_the_worked_example() {
    let analysis = evaluate(&fixture());
    let days = analysis.period.days as f64;
    let total = 10_050.0 / 10_000.0 - 1.0;
    assert_close(
        metric(&analysis, "total_return").value.unwrap(),
        total,
        "total_return",
    );
    assert_close(
        metric(&analysis, "annualized_return").value.unwrap(),
        total * 365.0 / days,
        "annualized_return",
    );
    assert_close(
        metric(&analysis, "cagr").value.unwrap(),
        (10_050.0_f64 / 10_000.0).powf(365.0 / days) - 1.0,
        "cagr",
    );
    assert_close(
        metric(&analysis, "benchmark_return").value.unwrap(),
        100.5 / 100.0 - 1.0,
        "benchmark_return",
    );
    let drawdowns = [0.0, 0.0, 0.004_950_495];
    let ulcer = (drawdowns.iter().map(|value| value * value).sum::<f64>() / 3.0).sqrt();
    assert_close(
        metric(&analysis, "ulcer_index").value.unwrap(),
        ulcer,
        "ulcer_index",
    );
    let max_drawdown = metric(&analysis, "max_drawdown").value.unwrap();
    assert_close(
        metric(&analysis, "calmar_ratio").value.unwrap(),
        ((10_050.0_f64 / 10_000.0).powf(365.0 / days) - 1.0) / max_drawdown.abs(),
        "calmar_ratio",
    );
}

#[test]
fn the_same_input_gives_the_same_metrics() {
    let first = evaluate(&fixture());
    let second = evaluate(&fixture());
    assert_eq!(first.metrics, second.metrics);
    assert_eq!(first.checks, second.checks);
    assert_eq!(first.monthly_returns, second.monthly_returns);
}

#[test]
fn daily_equity_annualizes_to_365_periods_per_year() {
    for count in [2_usize, 3, 365] {
        let input = AnalysisInput {
            equity: (0..count)
                .map(|day| EquityPoint {
                    date: 1_700_000_000 + day as i64 * 86_400,
                    equity: 10_000.0 + day as f64,
                    peak_equity: 10_000.0 + day as f64,
                    drawdown: 0.0,
                    position_value: 0.0,
                })
                .collect(),
            ..AnalysisInput::default()
        };
        let analysis = evaluate(&input);
        let periods = analysis.periods_per_year;
        assert!(
            periods.is_some_and(|value| (value - 365.0).abs() < 1e-9),
            "count {count}: {periods:?}"
        );
        if count >= 3 {
            let returns = input
                .equity
                .windows(2)
                .map(|window| window[1].equity / window[0].equity - 1.0)
                .collect::<Vec<_>>();
            let mean = returns.iter().sum::<f64>() / returns.len() as f64;
            let variance = returns
                .iter()
                .map(|value| (value - mean).powi(2))
                .sum::<f64>()
                / (returns.len() - 1) as f64;
            assert_close(
                metric(&analysis, "volatility_annualized")
                    .value
                    .expect("volatility"),
                variance.sqrt() * 365.0_f64.sqrt(),
                "volatility_annualized",
            );
        }
    }
}

#[test]
fn all_loss_monte_carlo_drawdown_is_the_fraction_lost() {
    let (p05, p50, p95, drawdown) = monte_carlo_quantiles(&[-0.5]).expect("paths");
    assert_close(p05, -0.5, "p05");
    assert_close(p50, -0.5, "p50");
    assert_close(p95, -0.5, "p95");
    assert_close(drawdown, 0.5, "drawdown");
}

#[test]
fn monte_carlo_drawdown_is_fractional_peak_to_trough_equity() {
    let quantiles = monte_carlo_quantiles(&[1.0, -0.5]).expect("paths");
    // Four equally likely paths: final returns -0.75, 0, 0, 3 and fractional
    // drawdowns 0.75, 0.5, 0.5, 0. No path can exceed a 100% drawdown.
    assert_close(quantiles.0, -0.75, "p05");
    assert_close(quantiles.1, 0.0, "p50");
    assert_close(quantiles.2, 3.0, "p95");
    assert_close(quantiles.3, 0.75, "drawdown");
}

#[test]
fn an_empty_run_is_unavailable_without_panicking() {
    let analysis = evaluate(&AnalysisInput::default());
    assert!(!analysis.metrics.is_empty());
    assert_eq!(metric(&analysis, "win_rate").status, "unavailable");
    assert_eq!(metric(&analysis, "win_rate").reason, Some("no_trades"));
    assert_eq!(analysis.period.days, 0);
    assert_eq!(analysis.regimes.len(), 0);
}

#[test]
fn a_missing_benchmark_is_a_reason_not_zero() {
    let mut input = fixture();
    input.candles.clear();
    let analysis = evaluate(&input);
    let benchmark = metric(&analysis, "benchmark_return");
    assert_eq!(benchmark.status, "unavailable");
    assert_eq!(benchmark.reason, Some("benchmark_not_published"));
    assert_eq!(benchmark.value, None);
}

#[test]
fn missing_execution_totals_are_unavailable_not_zero() {
    let mut input = fixture();
    input.costs.slippage_cost = None;
    input.costs.turnover_notional = None;
    input.costs.fill_count = None;
    input.costs.rejection_count = None;
    let analysis = evaluate(&input);
    for id in [
        "slippage_cost",
        "slippage_bps",
        "turnover_total",
        "turnover_annualized",
        "fill_rate",
        "order_count",
        "fill_count",
        "rejection_count",
    ] {
        let metric = metric(&analysis, id);
        assert_eq!(metric.status, "unavailable", "{id}");
        assert_eq!(metric.value, None, "{id}");
        assert_eq!(metric.reason, Some("no_execution_summary"), "{id}");
    }
}

#[test]
fn a_non_annualizable_period_does_not_fabricate_an_information_ratio() {
    let mut input = fixture();
    input.equity.reverse();
    let analysis = evaluate(&input);
    let ratio = metric(&analysis, "information_ratio");
    assert_eq!(ratio.status, "unavailable");
    assert_eq!(ratio.reason, Some("insufficient_observations"));
    assert_eq!(ratio.value, None);
}

#[test]
fn monthly_and_yearly_returns_are_published() {
    let analysis = evaluate(&fixture());
    assert_eq!(analysis.monthly_returns.len(), 1);
    assert_eq!(analysis.yearly_returns.len(), 1);
    assert!(analysis.monthly_returns[0].return_fraction.is_some());
    assert!(analysis.yearly_returns[0].return_fraction.is_some());
}

#[test]
fn first_monthly_and_yearly_returns_use_initial_cash() {
    let mut input = fixture();
    input.trades.clear();
    input.candles.clear();
    input.costs.initial_cash = 10_000.0;
    input.equity = vec![
        EquityPoint {
            date: 1_704_067_200,
            equity: 10_500.0,
            peak_equity: 12_000.0,
            drawdown: 0.125,
            position_value: 0.0,
        },
        EquityPoint {
            date: 1_706_659_200,
            equity: 11_000.0,
            peak_equity: 12_000.0,
            drawdown: 1_000.0 / 12_000.0,
            position_value: 0.0,
        },
        EquityPoint {
            date: 1_706_745_600,
            equity: 11_500.0,
            peak_equity: 12_000.0,
            drawdown: 500.0 / 12_000.0,
            position_value: 0.0,
        },
        EquityPoint {
            date: 1_709_164_800,
            equity: 12_100.0,
            peak_equity: 12_100.0,
            drawdown: 0.0,
            position_value: 0.0,
        },
    ];
    let analysis = evaluate(&input);
    assert_eq!(analysis.monthly_returns.len(), 2);
    assert_close(
        analysis.monthly_returns[0].return_fraction.unwrap(),
        0.10,
        "first month return",
    );
    assert_close(
        analysis.monthly_returns[1].return_fraction.unwrap(),
        0.10,
        "second month return",
    );
    assert_eq!(analysis.yearly_returns.len(), 1);
    assert_close(
        analysis.yearly_returns[0].return_fraction.unwrap(),
        0.21,
        "first year return",
    );
    assert_close(
        metric(&analysis, "best_month").value.unwrap(),
        0.10,
        "best_month",
    );
    assert_close(
        metric(&analysis, "worst_month").value.unwrap(),
        0.10,
        "worst_month",
    );
    assert_close(
        metric(&analysis, "best_year").value.unwrap(),
        0.21,
        "best_year",
    );
    assert_close(
        metric(&analysis, "positive_month_share").value.unwrap(),
        1.0,
        "positive_month_share",
    );

    input.costs.initial_cash = 0.0;
    let unavailable = evaluate(&input);
    assert_eq!(unavailable.monthly_returns[0].return_fraction, None);
    assert_close(
        unavailable.monthly_returns[1].return_fraction.unwrap(),
        0.10,
        "second month return without initial cash",
    );
    assert_eq!(unavailable.yearly_returns[0].return_fraction, None);
}

#[test]
fn trade_regime_attribution_uses_the_entry_day_regime_and_skips_warmup() {
    const DAY: i64 = 86_400;
    let base = 20_000 * DAY;
    let closes: Vec<f64> = (0..70usize)
        .map(|index| {
            if index <= 20 {
                100.0
            } else if index <= 40 {
                100.0 + (index - 20) as f64
            } else {
                120.0
            }
        })
        .collect();
    let input = AnalysisInput {
        trades: vec![
            Trade {
                net_pnl: 100.0,
                return_fraction: Some(0.01),
                entry_time: base + 5 * DAY,
                exit_time: base + 6 * DAY,
                hold_bars: 1,
            },
            Trade {
                net_pnl: 200.0,
                return_fraction: Some(0.02),
                entry_time: base + 25 * DAY,
                exit_time: base + 26 * DAY,
                hold_bars: 1,
            },
            Trade {
                net_pnl: -100.0,
                return_fraction: Some(-0.01),
                entry_time: base + 60 * DAY,
                exit_time: base + 61 * DAY,
                hold_bars: 1,
            },
        ],
        equity: (0..70usize)
            .map(|index| EquityPoint {
                date: base + index as i64 * DAY,
                equity: 10_000.0,
                peak_equity: 10_000.0,
                drawdown: 0.0,
                position_value: 0.0,
            })
            .collect(),
        candles: (0..70usize)
            .map(|index| Candle {
                time: base + index as i64 * DAY,
                close: closes[index],
            })
            .collect(),
        costs: Costs {
            initial_cash: 10_000.0,
            ..Costs::default()
        },
    };
    let analysis = evaluate(&input);
    let row = |regime: &str| analysis.regimes.iter().find(|row| row.regime == regime);
    let bull = row("bull").expect("bull regime row");
    assert!(bull.days > 0);
    assert_eq!(bull.trades, 1);
    assert_eq!(bull.win_rate, Some(1.0));
    let sideways = row("sideways").expect("sideways regime row");
    assert!(sideways.days > 0);
    assert_eq!(sideways.trades, 1);
    assert_eq!(sideways.win_rate, Some(0.0));
    assert!(row("bear").is_none());
    let trend_trades: u64 = ["bull", "bear", "sideways"]
        .iter()
        .filter_map(|regime| row(regime))
        .map(|row| row.trades)
        .sum();
    assert_eq!(trend_trades, 2);
    let volatility_trades: u64 = ["high_volatility", "low_volatility"]
        .iter()
        .filter_map(|regime| row(regime))
        .map(|row| row.trades)
        .sum();
    assert_eq!(volatility_trades, 2);
}

#[test]
fn the_analysis_never_returns_a_non_finite_value() {
    let analysis = evaluate(&fixture());
    for metric in &analysis.metrics {
        if let Some(value) = metric.value {
            assert!(value.is_finite(), "{} is not finite", metric.id);
        }
    }
}

#[test]
fn one_trade_no_losses_constant_equity_and_missing_candles_are_explicit() {
    let mut input = fixture();
    input.trades = vec![Trade {
        net_pnl: 25.0,
        return_fraction: Some(0.0025),
        entry_time: 1_700_000_000,
        exit_time: 1_700_086_400,
        hold_bars: 2,
    }];
    input.equity = vec![EquityPoint {
        date: 1_700_000_000,
        equity: 10_000.0,
        peak_equity: 10_000.0,
        drawdown: 0.0,
        position_value: 0.0,
    }];
    input.candles.clear();
    let analysis = evaluate(&input);
    assert_eq!(metric(&analysis, "total_trades").value, Some(1.0));
    assert_eq!(metric(&analysis, "profit_factor").status, "unavailable");
    assert_eq!(metric(&analysis, "profit_factor").reason, Some("no_losses"));
    assert_eq!(
        metric(&analysis, "average_risk_reward").reason,
        Some("no_losses")
    );
    assert_eq!(metric(&analysis, "max_drawdown").value, Some(0.0));
    assert_eq!(
        metric(&analysis, "benchmark_return").reason,
        Some("benchmark_not_published")
    );
    assert_eq!(
        metric(&analysis, "trade_return_p05").reason,
        Some("insufficient_observations")
    );
    for id in [
        "confidence_interval_low",
        "confidence_interval_high",
        "bootstrap_p_value",
    ] {
        assert_eq!(metric(&analysis, id).status, "unavailable", "{id}");
        assert_eq!(
            metric(&analysis, id).reason,
            Some("insufficient_observations"),
            "{id}"
        );
    }
    assert!(
        analysis
            .metrics
            .iter()
            .all(|metric| metric.value.is_none_or(f64::is_finite))
    );
}

#[test]
fn the_trade_statistics_use_the_published_return_fraction() {
    let mut input = fixture();
    input.trades = vec![
        Trade {
            net_pnl: 100.0,
            return_fraction: Some(0.02),
            entry_time: 1_700_000_000,
            exit_time: 1_700_086_400,
            hold_bars: 2,
        },
        Trade {
            net_pnl: -50.0,
            return_fraction: Some(-0.005),
            entry_time: 1_700_172_800,
            exit_time: 1_700_259_200,
            hold_bars: 3,
        },
        Trade {
            net_pnl: 200.0,
            return_fraction: Some(0.03),
            entry_time: 1_700_345_600,
            exit_time: 1_700_432_000,
            hold_bars: 4,
        },
        Trade {
            net_pnl: -100.0,
            return_fraction: Some(-0.02),
            entry_time: 1_700_518_400,
            exit_time: 1_700_604_800,
            hold_bars: 5,
        },
    ];
    let analysis = evaluate(&input);
    assert_close(
        metric(&analysis, "expectancy_return").value.unwrap(),
        0.00625,
        "expectancy_return",
    );
    assert_close(
        metric(&analysis, "trade_return_p05").value.unwrap(),
        -0.01775,
        "trade_return_p05",
    );
    assert_close(
        metric(&analysis, "trade_return_p50").value.unwrap(),
        0.0075,
        "trade_return_p50",
    );
    assert_close(
        metric(&analysis, "trade_return_p95").value.unwrap(),
        0.0285,
        "trade_return_p95",
    );
    assert_close(
        metric(&analysis, "outlier_expectancy_delta").value.unwrap(),
        54.166_666_666_666_67,
        "outlier_expectancy_delta",
    );
    assert_close(
        metric(&analysis, "outlier_profit_factor_delta")
            .value
            .unwrap(),
        1.333_333_333_333_333_3,
        "outlier_profit_factor_delta",
    );
}

#[test]
fn the_analysis_publishes_the_documented_metric_count_and_new_metrics() {
    let analysis = evaluate(&fixture());
    assert_eq!(analysis.metrics.len(), 131);
    assert_eq!(metric(&analysis, "expectancy_r").status, "unavailable");
    assert_eq!(
        metric(&analysis, "expectancy_r").reason,
        Some("initial_risk_not_published")
    );
    assert_eq!(
        metric(&analysis, "liquidity_regime").reason,
        Some("liquidity_model_not_published")
    );
    assert_eq!(
        metric(&analysis, "timeframe_consistency").reason,
        Some("requires_linked_runs")
    );
    assert_eq!(
        metric(&analysis, "asset_consistency").status,
        "not_applicable"
    );
    let p05 = metric(&analysis, "trade_return_p05").value.expect("p05");
    let p50 = metric(&analysis, "trade_return_p50").value.expect("p50");
    let p95 = metric(&analysis, "trade_return_p95").value.expect("p95");
    assert!(p05 <= p50 && p50 <= p95);
}

#[test]
fn explicit_unavailable_reasons_force_unavailable_metrics() {
    let analysis = evaluate(&fixture());
    for id in [
        "var_95_daily",
        "cvar_95_daily",
        "var_99_daily",
        "cvar_99_daily",
    ] {
        let row = metric(&analysis, id);
        assert_eq!(row.status, "unavailable", "{id}");
        assert_eq!(row.value, None, "{id}");
        assert_eq!(row.reason, Some("insufficient_observations"), "{id}");
    }
}

#[test]
fn an_empty_run_publishes_all_metrics_including_observations_trades() {
    let analysis = evaluate(&AnalysisInput::default());
    assert_eq!(analysis.metrics.len(), 131);
    let observations = metric(&analysis, "observations_trades");
    assert_eq!(observations.status, "available");
    assert_eq!(observations.value, Some(0.0));
    assert_eq!(observations.observations, Some(0));
}

#[test]
fn gross_loss_is_signed_and_profit_factor_uses_its_magnitude() {
    let analysis = evaluate(&fixture());
    assert_close(
        metric(&analysis, "gross_loss").value.unwrap(),
        -150.0,
        "gross_loss",
    );
    assert_close(
        metric(&analysis, "profit_factor").value.unwrap(),
        2.0,
        "profit_factor",
    );
}

#[test]
fn cost_share_uses_winning_trade_gross_profit() {
    let mut input = fixture();
    input.costs.gross_pnl = -100.0;
    let analysis = evaluate(&input);
    let share = metric(&analysis, "cost_share_of_gross_profit");
    assert_eq!(share.status, "available");
    assert_close(share.value.unwrap(), 10.0 / 300.0, "cost_share");
}

#[test]
fn an_unrecovered_drawdown_publishes_a_distinct_reason() {
    let mut input = AnalysisInput {
        equity: vec![
            EquityPoint {
                date: 1_699_920_000,
                equity: 10_000.0,
                peak_equity: 10_000.0,
                drawdown: 0.0,
                position_value: 0.0,
            },
            EquityPoint {
                date: 1_700_006_400,
                equity: 9_000.0,
                peak_equity: 10_000.0,
                drawdown: 0.1,
                position_value: 0.0,
            },
        ],
        ..AnalysisInput::default()
    };
    let analysis = evaluate(&input);
    let recovery = metric(&analysis, "max_drawdown_recovery_days");
    assert_eq!(recovery.status, "unavailable");
    assert_eq!(recovery.value, None);
    assert_eq!(recovery.reason, Some("not_recovered"));

    input.equity.push(EquityPoint {
        date: 1_700_092_800,
        equity: 10_001.0,
        peak_equity: 10_001.0,
        drawdown: 0.0,
        position_value: 0.0,
    });
    let recovered = evaluate(&input);
    let recovery = metric(&recovered, "max_drawdown_recovery_days");
    assert_eq!(recovery.status, "available");
    assert_close(recovery.value.unwrap(), 1.0, "recovery days");
}

#[test]
fn an_open_underwater_run_counts_its_last_date_inclusively() {
    const DAY: i64 = 86_400;
    let base = 100 * DAY;
    let point = |day: i64, drawdown: f64| EquityPoint {
        date: base + day * DAY,
        equity: 10_000.0,
        peak_equity: 10_000.0,
        drawdown,
        position_value: 0.0,
    };
    let open = evaluate(&AnalysisInput {
        equity: vec![point(0, 0.0), point(1, 0.1), point(2, 0.2), point(3, 0.15)],
        ..AnalysisInput::default()
    });
    let duration = metric(&open, "max_drawdown_duration_days");
    assert_eq!(duration.status, "available");
    assert_close(duration.value.unwrap(), 3.0, "open underwater duration");

    let recovered = evaluate(&AnalysisInput {
        equity: vec![point(0, 0.0), point(1, 0.1), point(2, 0.2), point(3, 0.0)],
        ..AnalysisInput::default()
    });
    let duration = metric(&recovered, "max_drawdown_duration_days");
    assert_close(duration.value.unwrap(), 2.0, "recovered duration");
}

fn equity_point(date: i64, equity: f64) -> EquityPoint {
    EquityPoint {
        date,
        equity,
        peak_equity: equity,
        drawdown: 0.0,
        position_value: 0.0,
    }
}

#[test]
fn weekly_returns_do_not_span_missing_utc_weeks() {
    const WEEK: i64 = 604_800;
    let base = 10 * WEEK;
    let input = AnalysisInput {
        equity: vec![
            equity_point(base, 10_000.0),
            equity_point(base + WEEK, 11_000.0),
            equity_point(base + 3 * WEEK, 13_200.0),
        ],
        ..AnalysisInput::default()
    };
    let analysis = evaluate(&input);
    let mean = metric(&analysis, "weekly_return_mean");
    assert_eq!(mean.status, "available");
    assert_eq!(mean.observations, Some(1));
    assert_close(mean.value.unwrap(), 0.10, "weekly_return_mean");

    let gap = AnalysisInput {
        equity: vec![
            equity_point(base, 10_000.0),
            equity_point(base + 2 * WEEK, 11_000.0),
        ],
        ..AnalysisInput::default()
    };
    let analysis = evaluate(&gap);
    let mean = metric(&analysis, "weekly_return_mean");
    assert_eq!(mean.status, "unavailable");
    assert_eq!(mean.value, None);
    assert_eq!(mean.reason, Some("no_weekly_returns"));
}

#[test]
fn position_concentration_reports_the_exposure_ratio_and_zero_when_flat() {
    let input = |positions: &[f64]| AnalysisInput {
        equity: positions
            .iter()
            .enumerate()
            .map(|(index, position)| EquityPoint {
                date: 1_700_000_000 + index as i64 * 86_400,
                equity: 10_000.0,
                peak_equity: 10_000.0,
                drawdown: 0.0,
                position_value: *position,
            })
            .collect(),
        ..AnalysisInput::default()
    };
    let low = evaluate(&input(&[1_000.0]));
    assert_close(
        metric(&low, "position_concentration").value.unwrap(),
        0.10,
        "10% concentration",
    );
    let full = evaluate(&input(&[10_000.0]));
    assert_close(
        metric(&full, "position_concentration").value.unwrap(),
        1.0,
        "100% concentration",
    );
    let flat = evaluate(&input(&[0.0]));
    let value = metric(&flat, "position_concentration");
    assert_eq!(value.status, "available");
    assert_close(value.value.unwrap(), 0.0, "flat concentration");

    let empty = evaluate(&AnalysisInput::default());
    let unavailable = metric(&empty, "position_concentration");
    assert_eq!(unavailable.status, "unavailable");
    assert_eq!(unavailable.reason, Some("no_marks"));
}

#[test]
fn monthly_returns_are_sorted_and_bounded_for_reversed_dates() {
    let february = EquityPoint {
        date: 1_706_745_600,
        equity: 11_000.0,
        peak_equity: 11_000.0,
        drawdown: 0.0,
        position_value: 0.0,
    };
    let january = EquityPoint {
        date: 1_704_067_200,
        equity: 10_000.0,
        peak_equity: 10_000.0,
        drawdown: 0.0,
        position_value: 0.0,
    };
    let rows = super::calendar::monthly_returns(&[february, january], 10_000.0);
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].year, rows[0].month), (2024, 1));
    assert_eq!(rows[0].return_fraction, Some(0.0));
    assert_eq!((rows[1].year, rows[1].month), (2024, 2));
    assert_close(rows[1].return_fraction.unwrap(), 0.10, "february return");
}

#[test]
fn weekly_returns_use_monday_utc_boundaries() {
    // Sunday 2023-12-31 and Monday 2024-01-01 are consecutive Monday-based
    // weeks, while the epoch-Thursday boundary collapses them into one week.
    let sunday = EquityPoint {
        date: 1_703_980_800,
        equity: 10_000.0,
        peak_equity: 10_000.0,
        drawdown: 0.0,
        position_value: 0.0,
    };
    let monday = EquityPoint {
        date: 1_704_067_200,
        equity: 11_000.0,
        peak_equity: 11_000.0,
        drawdown: 0.0,
        position_value: 0.0,
    };
    let analysis = evaluate(&AnalysisInput {
        equity: vec![sunday, monday],
        ..AnalysisInput::default()
    });
    let mean = metric(&analysis, "weekly_return_mean");
    assert_eq!(mean.status, "available");
    assert_eq!(mean.observations, Some(1));
    assert_close(mean.value.unwrap(), 0.10, "weekly return across Monday");
}
