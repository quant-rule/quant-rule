use super::{FlatEventSeries, FlatReport, FlatSourceCount, coverage, session_coverage};
use crate::calendar::TradingCalendar;
use crate::events::{EventRecord, EventType};
use crate::input::{MarketStateConfig, TimeframeInput};
use crate::run::ModelRun;
use quantrule_data::{Candle, TimestampConvention};

fn signal_event(subtype: u8) -> EventRecord {
    EventRecord {
        event_code: u16::from(subtype),
        event_type: EventType::Signal,
        event_subtype_code: subtype,
        source_code: 5,
        timeframe_secs: 300,
        occurred_bar_index: usize::from(subtype),
        available_bar_index: usize::from(subtype),
        direction_code: 0,
        reference_code: None,
        primary_value: Some(1.0),
        reference_value: None,
    }
}

#[test]
fn close_convention_report_uses_bar_start_for_open_times() {
    let candles = vec![
        Candle::new(0, 1_704_067_500, 100.0, 101.0, 99.0, 100.5, Some(10.0)).expect("candle"),
        Candle::new(1, 1_704_067_800, 100.5, 102.0, 100.0, 101.5, Some(10.0)).expect("candle"),
    ];
    let input = TimeframeInput {
        timeframe_secs: 300,
        candles: &candles,
    };
    let run = ModelRun::compute(&[input], &MarketStateConfig::default());
    let report = FlatReport::compute_with_session_and_convention(
        &run,
        &[300],
        &TradingCalendar::always(),
        TimestampConvention::Close,
    );
    let timeframe = &report.timeframes[0];
    assert_eq!(timeframe.first_open_time, Some(1_704_067_500 - 300));
    assert_eq!(timeframe.last_open_time, Some(1_704_067_800 - 300));
    assert_eq!(
        timeframe.latest.as_ref().expect("latest").open_time,
        1_704_067_800 - 300
    );
}

#[test]
fn close_convention_session_coverage_uses_bar_start() {
    // 2024-01-07 is a Sunday; the weekly window opens at Sunday 22:00 UTC.
    let sunday_2200 = 1_704_664_800;
    let candles =
        vec![Candle::new(0, sunday_2200, 100.0, 101.0, 99.0, 100.0, Some(10.0)).expect("candle")];
    let input = TimeframeInput {
        timeframe_secs: 3_600,
        candles: &candles,
    };
    let run = ModelRun::compute(&[input], &MarketStateConfig::default());
    let calendar =
        TradingCalendar::weekly(0, 22 * 60, 5, 21 * 60, Vec::new()).expect("a weekly calendar");
    let close_report = FlatReport::compute_with_session_and_convention(
        &run,
        &[3_600],
        &calendar,
        TimestampConvention::Close,
    );
    let close_timeframe = &close_report.timeframes[0];
    assert_eq!(close_timeframe.first_open_time, Some(sunday_2200 - 3_600));
    assert_eq!(close_timeframe.session_expected_bars, 0);
    assert_eq!(close_timeframe.session_coverage_share, None);

    let open_report = FlatReport::compute_with_session_and_convention(
        &run,
        &[3_600],
        &calendar,
        TimestampConvention::Open,
    );
    let open_timeframe = &open_report.timeframes[0];
    assert_eq!(open_timeframe.first_open_time, Some(sunday_2200));
    assert_eq!(open_timeframe.session_expected_bars, 1);
    assert_eq!(open_timeframe.session_missing_bars, 0);
    assert_eq!(open_timeframe.session_coverage_share, Some(1.0));
}

#[test]
fn known_v4_signal_subtypes_have_their_own_counts() {
    let events: Vec<EventRecord> = [6_u8, 7, 8, 9, 24].into_iter().map(signal_event).collect();
    let counts = FlatEventSeries::compute(&events, &[]);
    assert_eq!(counts.total, 5);
    assert_eq!(counts.extended_total, 0);
    assert!(counts.extended_by_source.is_empty());
    assert_eq!(counts.by_type, [0, 0, 5]);
    assert_eq!(counts.by_subtype.signal[5], 1, "subtype 6");
    assert_eq!(counts.by_subtype.signal[6], 1, "subtype 7");
    assert_eq!(counts.by_subtype.signal[7], 1, "subtype 8");
    assert_eq!(counts.by_subtype.signal[8], 1, "subtype 9");
    assert_eq!(counts.by_subtype.signal[23], 1, "subtype 24");
    assert_eq!(counts.by_subtype.other, 0);

    let mut with_unknown = events;
    with_unknown.push(signal_event(25));
    let counts = FlatEventSeries::compute(&with_unknown, &[]);
    assert_eq!(counts.by_subtype.other, 1);
    assert_eq!(counts.by_subtype.signal[5], 1);
}

#[test]
fn extended_events_are_counted_separately() {
    let core = vec![signal_event(1)];
    let mut extended = signal_event(1);
    extended.event_code = 151;
    extended.source_code = 58;
    let counts = FlatEventSeries::compute(&core, &[extended]);
    assert_eq!(counts.total, 1);
    assert_eq!(counts.extended_total, 1);
    assert_eq!(counts.extended_by_type, [0, 0, 1]);
    assert_eq!(
        counts.extended_by_source,
        [FlatSourceCount {
            source_code: 58,
            count: 1,
        }]
    );
}

#[test]
fn span_coverage_is_inclusive() {
    assert_eq!(coverage(2, Some(0), Some(3_600), 3_600), (2, 0, Some(1.0)));
    assert_eq!(coverage(1, Some(0), Some(3_600), 3_600), (2, 1, Some(0.5)));
    assert_eq!(coverage(0, None, None, 3_600), (0, 0, None));
}

#[test]
fn session_coverage_excludes_closed_bars() {
    let sunday_2200 = 1_704_664_800;
    let monday_0000 = sunday_2200 + 2 * 3_600;
    let calendar =
        TradingCalendar::weekly(0, 22 * 60, 5, 21 * 60, Vec::new()).expect("a valid calendar");
    assert_eq!(
        session_coverage(3, Some(sunday_2200), Some(monday_0000), 3_600, &calendar),
        (3, 0, Some(1.0))
    );
    assert_eq!(
        session_coverage(2, Some(sunday_2200), Some(monday_0000), 3_600, &calendar),
        (3, 1, Some(2.0 / 3.0))
    );
    let saturday = sunday_2200 + 5 * 86_400 + 14 * 3_600;
    assert_eq!(
        session_coverage(1, Some(saturday), Some(saturday), 3_600, &calendar),
        (0, 0, None)
    );
}

#[test]
fn a_24x7_session_matches_the_span() {
    let calendar = TradingCalendar::always();
    assert_eq!(
        session_coverage(2, Some(0), Some(3_600), 3_600, &calendar),
        (2, 0, Some(1.0))
    );
}
