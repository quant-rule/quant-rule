//! Scoped session artifact test: the registered opening-range extension event
//! must survive the scoped event filter used by domain artifacts.

use quantrule_data::Candle;
use quantrule_model::events::codes;
use quantrule_model::input::{MarketStateConfig, TimeframeInput};
use quantrule_model::run::ModelRun;
use quantrule_model::scope::ComputeScope;

fn series(days: usize) -> Vec<Candle> {
    let start: i64 = 1705276800;
    let mut candles = Vec::new();
    let mut previous: f64 = 100.0;
    for index in 0..days * 24 {
        let close = 100.0 + index as f64 * 0.5;
        let open = previous;
        let high = open.max(close) + 0.5;
        let low = open.min(close) - 0.5;
        candles.push(
            Candle::new(
                index as u64,
                start + index as i64 * 3_600,
                open,
                high,
                low,
                close,
                Some(10.0),
            )
            .expect("valid session candle"),
        );
        previous = close;
    }
    candles
}

#[test]
fn the_price_core_contract_lists_every_coupled_session_signal() {
    const PRICE_CORE: &str = include_str!("../../../docs/model/2027-01-04/price-core.md");
    for (name, code) in [
        ("signal.opening_range_breakout", "133"),
        ("signal.opening_range_fade", "134"),
        ("signal.opening_range_extension", "178"),
    ] {
        assert!(
            PRICE_CORE.contains(name) && PRICE_CORE.contains(code),
            "the price-core contract omits coupled session signal {name} ({code})"
        );
    }
    let coupled = PRICE_CORE
        .split("are coupled `signal`")
        .next()
        .expect("the coupled session statement");
    for name in [
        "signal.opening_range_breakout",
        "signal.opening_range_fade",
        "signal.opening_range_extension",
    ] {
        assert!(
            coupled.contains(name),
            "the coupled session statement omits {name}"
        );
    }
}

#[test]
fn the_scoped_session_model_publishes_the_registered_extension_event() {
    let candles = series(3);
    let input = TimeframeInput {
        timeframe_secs: 3_600,
        candles: &candles,
    };
    let scope = ComputeScope::for_model("session").expect("session scope");
    let run = ModelRun::compute_scoped(&[input], &MarketStateConfig::default(), &scope);
    let timeframe = run.timeframe(3_600).expect("hourly model");
    assert!(
        timeframe
            .all_events()
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_OPENING_RANGE_EXTENSION),
        "scoped session events: {:?}",
        timeframe
            .all_events()
            .iter()
            .map(|event| event.event_code)
            .collect::<Vec<_>>()
    );
    assert!(timeframe.all_events().iter().all(|event| {
        matches!(
            event.event_code,
            codes::SIGNAL_OPENING_RANGE_BREAKOUT
                | codes::SIGNAL_OPENING_RANGE_FADE
                | codes::SIGNAL_OPENING_RANGE_EXTENSION
        )
    }));
}
