//! A deterministic release benchmark for the derived analysis.
//!
//! Run with `cargo run --release -p quantrule-research --example analysis_benchmark`.
//! The input is fixed (10,000 trades, 5,000 equity points, 5,000 candles), so
//! the printed elapsed time is a comparable release measurement, not a test
//! assertion. The example is outside the signal path and reads the clock only
//! to report its own duration.

use std::time::Instant;

use quantrule_research::analysis::{AnalysisInput, Candle, Costs, EquityPoint, Trade, evaluate};

fn main() {
    let trades = (0..10_000)
        .map(|index| {
            let entry = 1_600_000_000 + i64::from(index) * 3_600;
            Trade {
                net_pnl: if index % 3 == 0 { -12.0 } else { 18.0 },
                return_fraction: Some(if index % 3 == 0 { -0.0012 } else { 0.0018 }),
                entry_time: entry,
                exit_time: entry + 3_600,
                hold_bars: 4,
            }
        })
        .collect::<Vec<_>>();
    let equity = (0..5_000)
        .map(|index| {
            let value = 10_000.0 + f64::from(index) * 3.0;
            EquityPoint {
                date: 1_600_000_000 + i64::from(index) * 86_400,
                equity: value,
                peak_equity: value + 100.0,
                drawdown: 100.0 / (value + 100.0),
                position_value: 2_500.0,
            }
        })
        .collect::<Vec<_>>();
    let candles = (0..5_000)
        .map(|index| Candle {
            time: 1_600_000_000 + i64::from(index) * 86_400,
            close: 100.0 + f64::from(index) * 0.05,
        })
        .collect::<Vec<_>>();
    let input = AnalysisInput {
        trades,
        equity,
        candles,
        costs: Costs {
            initial_cash: 10_000.0,
            execution_fees: 250.0,
            commission: 250.0,
            funding_paid: 40.0,
            funding_received: 0.0,
            gross_pnl: 20_000.0,
            net_pnl: 19_460.0,
            per_trade_risk: Some(0.01),
            max_exposure: Some(1.0),
            leverage: Some(1.0),
            slippage_cost: Some(120.0),
            turnover_notional: Some(2_000_000.0),
            max_drawdown_duration_bars: Some(22),
            fill_count: Some(10_000),
            rejection_count: Some(10),
        },
    };
    let started = Instant::now();
    let analysis = evaluate(&input);
    let elapsed = started.elapsed();
    println!(
        "analysis_benchmark trades=10000 equity=5000 candles=5000 elapsed_ms={} metrics={}",
        elapsed.as_millis(),
        analysis.metrics.len()
    );
}
