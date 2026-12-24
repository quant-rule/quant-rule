use super::*;

fn candle(absolute: u64, window: Option<u64>, close: f64) -> Candle {
    Candle {
        absolute_bar: absolute,
        window_bar: window,
        time: format!("2020-01-01T00:0{absolute}:00Z"),
        open: close,
        high: close + 1.0,
        low: close - 1.0,
        close,
        volume: 10.0,
        ema_fast: Some(close - 0.2),
        ema_mid: Some(close),
        ema_slow: Some(close + 0.2),
        panel: Some(50.0),
        context: window.is_none(),
        markable: window.is_some(),
    }
}

fn spec() -> ChartSpec {
    ChartSpec {
        sim_id: "sim_fixture".to_owned(),
        chart: 0,
        timeframe_secs: 300,
        window_bars: 2,
        candles: 2,
        context_bars: 1,
        origin: "all".to_owned(),
        marking_start_bar: 1,
        marking_end_bar: 2,
        context_start_bar: Some(0),
        context_end_bar: Some(0),
        marking_offset: 1,
        window_bar_offset: 0,
    }
}

fn data() -> ChartData {
    ChartData {
        candles: vec![
            candle(0, None, 99.0),
            candle(1, Some(0), 100.0),
            candle(2, Some(1), 101.0),
        ],
        panel_code: 2,
        events: vec![EventMarker {
            candle_index: 1,
            event_code: 149,
            event_type: 1,
            direction_code: 1,
        }],
        levels: vec![LevelLine {
            candle_index: 1,
            price: 99.0,
            kind_code: -1,
            scale_code: 1,
            reference_code: 7,
        }],
        marks: vec![MarkMarker {
            window_bar: 1,
            action: "entry".to_owned(),
            quality: "good".to_owned(),
            side: "long".to_owned(),
            origin: "human".to_owned(),
        }],
    }
}

#[test]
fn the_same_spec_renders_the_same_bytes() {
    let first = render(&spec(), &data());
    let second = render(&spec(), &data());
    assert_eq!(first, second);
    assert!(first.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(first.contains("data-bar=\"0\" data-absolute-bar=\"1\" data-time=\"2020-01-01T00:01:00Z\" data-context=\"false\" data-markable=\"true\""));
    assert!(first.contains("data-bar=\"0\" data-absolute-bar=\"0\" data-time=\"2020-01-01T00:00:00Z\" data-context=\"true\" data-markable=\"false\""));
    assert!(first.contains(">#1</text>"));
}

#[test]
fn the_order_of_events_levels_and_marks_does_not_change_a_byte() {
    let mut reversed = data();
    reversed.events.reverse();
    reversed.levels.reverse();
    reversed.marks.reverse();
    assert_eq!(render(&spec(), &data()), render(&spec(), &reversed));
}

#[test]
fn the_canonical_svg_embeds_the_dark_style() {
    let text = render(&spec(), &data());
    assert!(text.contains("<style>"));
    assert!(text.contains(".background{fill:#0f0f0f}"));
    assert!(text.contains(".title{fill:#f2f2f0"));
    assert!(text.contains(".axis{fill:#a3a3a0"));
    assert!(!text.contains("#f7f7f4"));
}

#[test]
fn the_rendered_chart_matches_the_golden_fixture() {
    assert_eq!(
        render(&spec(), &data()),
        include_str!("../../tests/fixtures/chart.golden.svg")
    );
}

#[test]
fn out_of_viewport_marks_are_not_drawn() {
    let mut zoomed = spec();
    zoomed.window_bar_offset = 2;
    let mut viewport = data();
    viewport.marks = vec![
        MarkMarker {
            window_bar: 1,
            action: "entry".to_owned(),
            quality: "good".to_owned(),
            side: "long".to_owned(),
            origin: "human".to_owned(),
        },
        MarkMarker {
            window_bar: 4,
            action: "exit".to_owned(),
            quality: "good".to_owned(),
            side: "long".to_owned(),
            origin: "human".to_owned(),
        },
    ];
    let text = render(&zoomed, &viewport);
    assert!(
        !text.contains("<g class=\"mark"),
        "marks outside the two-candle viewport must not be drawn"
    );
    assert!(text.contains("marks: 0"), "{text}");
}

#[test]
fn an_empty_slice_still_renders_a_title() {
    let empty = ChartData {
        candles: Vec::new(),
        panel_code: 2,
        events: Vec::new(),
        levels: Vec::new(),
        marks: Vec::new(),
    };
    let text = render(&spec(), &empty);
    assert!(text.contains("no candles in this window"));
    assert!(text.ends_with("</svg>\n"));
}

#[test]
fn a_single_candle_with_zero_volume_and_equal_high_low_renders() {
    let mut one = data();
    one.candles = vec![Candle {
        absolute_bar: 7,
        window_bar: Some(0),
        time: "2020-01-01T00:00:00Z".to_owned(),
        open: 100.0,
        high: 100.0,
        low: 100.0,
        close: 100.0,
        volume: 0.0,
        ema_fast: None,
        ema_mid: None,
        ema_slow: None,
        panel: None,
        context: false,
        markable: true,
    }];
    let mut one_spec = spec();
    one_spec.candles = 1;
    one_spec.window_bars = 1;
    one_spec.marking_offset = 0;
    one_spec.context_start_bar = None;
    one_spec.context_end_bar = None;
    let text = render(&one_spec, &one);
    assert!(text.contains("data-bar=\"0\" data-absolute-bar=\"7\""));
    assert!(text.contains("V 0"));
}

#[test]
fn a_missing_value_is_never_printed_as_zero() {
    let mut one = data();
    one.candles = vec![Candle {
        absolute_bar: 7,
        window_bar: Some(0),
        time: "2020-01-01T00:00:00Z".to_owned(),
        open: 100.0,
        high: 101.0,
        low: 99.0,
        close: 100.0,
        volume: 1.0,
        ema_fast: None,
        ema_mid: None,
        ema_slow: None,
        panel: None,
        context: false,
        markable: true,
    }];
    let mut one_spec = spec();
    one_spec.candles = 1;
    one_spec.window_bars = 1;
    one_spec.marking_offset = 0;
    let text = render(&one_spec, &one);
    assert!(!text.contains("class=\"ema fast\""));
    assert!(!text.contains("class=\"panel-line\""));
    assert!(text.contains("panel 2"));
}
