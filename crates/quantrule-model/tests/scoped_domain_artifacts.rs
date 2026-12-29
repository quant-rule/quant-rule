//! Scoped domain-model event ownership and event-level dependency tests.
//!
//! A scoped computation must publish exactly the owned event codes, must equal
//! the full computation filtered to those codes, and must compute the inputs
//! declared by its owned events even when the owning indicator does not list
//! them.

use quantrule_data::Candle;
use quantrule_model::events::codes;
use quantrule_model::input::{MarketStateConfig, TimeframeInput};
use quantrule_model::portfolio;
use quantrule_model::run::ModelRun;
use quantrule_model::scope::ComputeScope;
use quantrule_model::timeframe::TimeframeModel;

const TIMEFRAME_SECS: u64 = 3_600;

fn candle(index: usize, open: f64, high: f64, low: f64, close: f64, volume: f64) -> Candle {
    Candle::new(
        index as u64,
        index as i64 * TIMEFRAME_SECS as i64,
        open,
        high,
        low,
        close,
        Some(volume),
    )
    .expect("the test candle is valid")
}

fn breakout_candles(len: usize) -> Vec<Candle> {
    (0..len)
        .map(|index| {
            if index + 1 == len {
                candle(index, 100.0, 110.0, 100.0, 109.0, 1_000.0)
            } else {
                let close = 100.0 + (index % 2) as f64 * 0.1;
                candle(index, 100.0, close + 0.2, close - 0.2, close, 10.0)
            }
        })
        .collect()
}

fn absorption_candles(len: usize) -> Vec<Candle> {
    (0..len)
        .map(|index| {
            if index + 2 == len {
                candle(index, 100.0, 100.1, 99.9, 100.0, 200.0)
            } else if index + 1 == len {
                candle(index, 100.0, 100.05, 99.95, 100.0, 10.0)
            } else {
                candle(index, 100.0, 100.5, 99.5, 100.0, 10.0)
            }
        })
        .collect()
}

fn run(candles: &[Candle], scope: Option<&ComputeScope>) -> ModelRun {
    let input = TimeframeInput {
        timeframe_secs: TIMEFRAME_SECS,
        candles,
    };
    let config = MarketStateConfig::default();
    match scope {
        Some(scope) => ModelRun::compute_scoped(&[input], &config, scope),
        None => ModelRun::compute(&[input], &config),
    }
}

fn event_codes(run: &ModelRun) -> Vec<u16> {
    run.timeframe(TIMEFRAME_SECS)
        .expect("the timeframe is present")
        .all_events()
        .iter()
        .map(|event| event.event_code)
        .collect()
}

fn assert_scoped_matches_filtered_full(line: &str, candles: &[Candle]) -> Vec<u16> {
    let full = run(candles, None);
    let scope = ComputeScope::for_model(line).expect("domain scope");
    let scoped = run(candles, Some(&scope));
    let owned = portfolio::artifact_event_codes(line).expect("owned event codes");
    let full_codes: Vec<u16> = event_codes(&full)
        .into_iter()
        .filter(|code| owned.contains(code))
        .collect();
    let scoped_codes = event_codes(&scoped);
    assert_eq!(scoped_codes, full_codes, "{line} scoped events differ");
    assert!(
        scoped_codes.iter().all(|code| owned.contains(code)),
        "{line} published an unowned event: {scoped_codes:?}"
    );
    scoped_codes
}

#[test]
fn scoped_volume_publishes_the_rvol_dependent_va_breakout() {
    let candles = breakout_candles(120);
    let codes = assert_scoped_matches_filtered_full("volume", &candles);
    assert!(
        codes.contains(&codes::SIGNAL_PROFILE_VA_BREAKOUT),
        "scoped volume must publish event 37: {codes:?}"
    );
}

fn wick_test_candles() -> Vec<Candle> {
    let mut candles = Vec::new();
    for index in 0..31_usize {
        let (open, high, low, close) = match index {
            5 => (100.0, 101.0, 99.5, 100.0),
            25 => (99.5, 101.0, 99.4, 99.5),
            _ => (100.0, 100.5, 99.5, 100.0),
        };
        candles.push(candle(index, open, high, low, close, 10.0));
    }
    candles
}

#[test]
fn scoped_price_action_publishes_the_wick_test_level_event() {
    let candles = wick_test_candles();
    let full = run(&candles, None);
    assert!(
        event_codes(&full).contains(&codes::LEVEL_WICK_TEST),
        "the fixture must trigger event 81 in the full model"
    );
    let scoped = assert_scoped_matches_filtered_full("price-action", &candles);
    assert!(
        scoped.contains(&codes::LEVEL_WICK_TEST),
        "scoped price-action must publish event 81: {scoped:?}"
    );
    let owned = portfolio::artifact_event_codes("price-action").expect("price-action events");
    assert!(owned.contains(&codes::LEVEL_WICK_TEST));
}

#[test]
fn scoped_participation_honors_extended_absorption_level_tolerance() {
    let mut candles = Vec::new();
    for index in 0..32_usize {
        if index == 30 {
            candles.push(candle(30, 100.5, 100.6, 100.4, 100.5, 40.0));
        } else {
            candles.push(candle(index, 100.0, 101.0, 99.0, 100.0, 10.0));
        }
    }
    let scope = ComputeScope::for_model("participation").expect("participation scope");
    let mut wide_config = MarketStateConfig::default();
    let mut extended = wide_config.extended();
    extended.absorption_level_atr = 0.25;
    wide_config.set_extended(extended);
    let wide = ModelRun::compute_scoped(
        &[TimeframeInput {
            timeframe_secs: TIMEFRAME_SECS,
            candles: &candles,
        }],
        &wide_config,
        &scope,
    );
    let wide_codes: Vec<u16> = wide
        .timeframe(TIMEFRAME_SECS)
        .expect("wide timeframe")
        .all_events()
        .iter()
        .map(|event| event.event_code)
        .collect();
    assert!(
        wide_codes.contains(&codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST),
        "the configured 0.25 ATR tolerance must reach the scoped detector: {wide_codes:?}"
    );

    let mut narrow_config = MarketStateConfig::default();
    let mut extended = narrow_config.extended();
    extended.absorption_level_atr = 0.2;
    narrow_config.set_extended(extended);
    let narrow = ModelRun::compute_scoped(
        &[TimeframeInput {
            timeframe_secs: TIMEFRAME_SECS,
            candles: &candles,
        }],
        &narrow_config,
        &scope,
    );
    let narrow_codes: Vec<u16> = narrow
        .timeframe(TIMEFRAME_SECS)
        .expect("narrow timeframe")
        .all_events()
        .iter()
        .map(|event| event.event_code)
        .collect();
    assert!(
        !narrow_codes.contains(&codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST),
        "the configured 0.20 ATR tolerance must reach the scoped detector: {narrow_codes:?}"
    );
}

#[test]
fn scoped_participation_honors_extended_response_window() {
    let candles = absorption_candles(32);
    let scope = ComputeScope::for_model("participation").expect("participation scope");
    let mut quick_config = MarketStateConfig::default();
    let mut extended = quick_config.extended();
    extended.high_activity_response_bars = 1;
    quick_config.set_extended(extended);
    let quick = ModelRun::compute_scoped(
        &[TimeframeInput {
            timeframe_secs: TIMEFRAME_SECS,
            candles: &candles,
        }],
        &quick_config,
        &scope,
    );
    let quick_codes: Vec<u16> = quick
        .timeframe(TIMEFRAME_SECS)
        .expect("quick timeframe")
        .all_events()
        .iter()
        .map(|event| event.event_code)
        .collect();
    assert!(
        quick_codes.contains(&codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_REJECTION)
            || quick_codes.contains(&codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_BREAK),
        "the configured response window must reach the scoped detector: {quick_codes:?}"
    );
}

#[test]
fn scoped_participation_excludes_legacy_absorption_events() {
    let candles = absorption_candles(32);
    let full_codes = event_codes(&run(&candles, None));
    assert!(
        full_codes.contains(&codes::LEVEL_ABSORPTION_TEST),
        "the fixture must trigger the legacy full-run absorption event: {full_codes:?}"
    );
    let scoped_codes = assert_scoped_matches_filtered_full("participation", &candles);
    for legacy in [
        codes::LEVEL_ABSORPTION_TEST,
        codes::SIGNAL_ABSORPTION_BREAK,
        codes::SIGNAL_ABSORPTION_REJECTION,
    ] {
        assert!(
            !scoped_codes.contains(&legacy),
            "scoped participation published legacy absorption {legacy}: {scoped_codes:?}"
        );
    }
}

#[test]
fn scoped_participation_computes_profile_dependency_for_high_activity_test() {
    let candles = absorption_candles(100);
    let observation = candles.len() - 2;
    let scoped_codes = assert_scoped_matches_filtered_full("participation", &candles);
    let scope = ComputeScope::for_model("participation").expect("participation scope");
    let scoped = run(&candles, Some(&scope));
    let timeframe = scoped.timeframe(TIMEFRAME_SECS).expect("scoped timeframe");
    assert!(
        timeframe.extended().poc.get(observation).is_some(),
        "the scoped computation must compute the profile dependency for event 169"
    );
    assert!(
        scoped_codes.contains(&codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST),
        "the near-level high-activity observation must publish event 169: {scoped_codes:?}"
    );
}

fn golden_candles() -> Vec<Candle> {
    let mut lines = include_str!("fixtures/readings_golden.csv").lines();
    lines.next().expect("fixture header");
    lines
        .filter(|line| !line.is_empty())
        .map(|line| {
            let fields: Vec<&str> = line.split(',').collect();
            let number =
                |index: usize| -> f64 { fields[index].parse::<f64>().expect("fixture number") };
            Candle::new(
                fields[0].parse::<u64>().expect("bar"),
                fields[1].parse::<i64>().expect("timestamp"),
                number(2),
                number(3),
                number(4),
                number(5),
                Some(number(6)),
            )
            .expect("fixture candle")
        })
        .collect()
}

#[test]
fn extended_configuration_reaches_the_fibonacci_reaction_window() {
    let candles = golden_candles();
    let input = TimeframeInput {
        timeframe_secs: 300,
        candles: &candles,
    };
    let default =
        TimeframeModel::compute(&input, &MarketStateConfig::default()).expect("default model");
    let default_reactions: Vec<(usize, usize)> = default
        .all_events()
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_FIB_REACTION)
        .map(|event| (event.occurred_bar_index, event.available_bar_index))
        .collect();
    assert!(
        default_reactions
            .iter()
            .any(|(occurred, available)| available - occurred > 1),
        "the fixture needs a multi-bar reaction for the window assertion"
    );

    let mut one_bar_config = MarketStateConfig::default();
    let mut extended = one_bar_config.extended();
    extended.fib_reaction_bars = 1;
    one_bar_config.set_extended(extended);
    let one_bar = TimeframeModel::compute(&input, &one_bar_config).expect("one-bar reaction model");
    let one_bar_reactions: Vec<(usize, usize)> = one_bar
        .all_events()
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_FIB_REACTION)
        .map(|event| (event.occurred_bar_index, event.available_bar_index))
        .collect();
    assert!(
        one_bar_reactions
            .iter()
            .all(|(occurred, available)| available - occurred == 1),
        "configured reaction window did not reach the detector: {one_bar_reactions:?}"
    );
    assert!(
        default_reactions.len() > one_bar_reactions.len(),
        "narrowing the window must drop the multi-bar reactions"
    );
}
