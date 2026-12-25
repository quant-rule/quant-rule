use super::*;
use crate::bundle::{Bar, Event};

fn event_bar(wick: f64) -> Bar {
    Bar {
        atr: Some(1.0),
        rvol: Some(1.0),
        ema_stack: Some(0),
        rsi_zone: Some(0),
        atr_ratio: Some(1.0),
        close_position: Some(0.5),
        lower_wick: Some(wick),
        upper_wick: Some(wick),
        ..Bar::from_prices(0, 1_577_836_800, 100.0, 101.0, 99.0, 100.0)
    }
}

fn rows() -> Vec<Row> {
    let mut result = Vec::new();
    for index in 0..80_usize {
        let positive = index % 2 == 0;
        result.push(Row {
            event_bar: event_bar(if positive { 0.4 } else { 0.1 }),
            direction: Some(0),
            reference: None,
            confirmation_bar: None,
            entry_index: index * 2,
            entry_time: 1_577_836_800 + index as i64 * 10 * 86_400,
            exit_index: index * 2 + 1,
            entry_open: 100.0,
            exit_close: if positive { 101.0 } else { 99.0 },
        });
    }
    result
}

fn filter() -> SideFilter {
    SideFilter {
        wick_column: Some("lower_wick_ratio".to_owned()),
        wick_min: Some(0.3),
        ..SideFilter::default()
    }
}

#[test]
fn the_non_overlapping_filter_keeps_spaced_events() {
    assert_eq!(non_overlapping(&rows(), 1).len(), 80);
}

#[test]
fn a_filtered_set_beats_the_control() {
    let result = check_side(&rows(), "long", &filter(), 1, 0.0, None).expect("check");
    assert_eq!(result.filtered.n, 40);
    assert!((result.filtered.mean_net.expect("mean") - 0.01).abs() < 1e-12);
    assert_eq!(result.filtered.hit_rate, Some(1.0));
    assert_eq!(result.control.n, 80);
    assert!((result.control.mean_net.expect("mean")).abs() < 1e-12);
    assert_eq!(result.verdict, Verdict::Survives);
}

#[test]
fn no_filter_is_the_control() {
    let result = check_side(&rows(), "long", &SideFilter::default(), 1, 0.0, None).expect("check");
    assert_eq!(result.filtered.n, result.control.n);
    assert_eq!(result.verdict, Verdict::NoPattern);
}

#[test]
fn the_cost_is_subtracted() {
    let result = check_side(&rows(), "long", &filter(), 1, 6.0, None).expect("check");
    assert!((result.filtered.mean_net.expect("mean") - (0.01 - 0.0006)).abs() < 1e-12);
}

#[test]
fn the_direction_and_close_back_filters_apply() {
    let base = event_bar(0.2);
    let confirmation = Bar {
        close: 99.0,
        ..Bar::from_prices(1, base.timestamp + 900, 100.0, 101.0, 98.5, 99.0)
    };
    let row = Row {
        event_bar: base,
        direction: Some(1),
        reference: Some(100.0),
        confirmation_bar: Some(confirmation),
        entry_index: 2,
        entry_time: base.timestamp + 1_800,
        exit_index: 3,
        entry_open: 99.0,
        exit_close: 98.0,
    };
    assert!(passes_direction(
        &row,
        "long",
        &SideFilter {
            direction_only: Some(true),
            ..SideFilter::default()
        }
    ));
    assert!(!passes_direction(
        &row,
        "short",
        &SideFilter {
            direction_only: Some(true),
            ..SideFilter::default()
        }
    ));
    assert!(passes_filter(
        &row,
        "short",
        &SideFilter {
            opposite_direction: Some(true),
            close_back: Some(true),
            ..SideFilter::default()
        }
    ));
}

#[test]
fn the_confirmation_bar_is_the_last_bar_before_entry() {
    let bars: Vec<Bar> = (0..8)
        .map(|index| {
            let close = match index {
                2 => 99.0,
                3 => 101.0,
                _ => 100.0,
            };
            Bar::from_prices(
                index as u64,
                1_577_836_800 + index as i64 * 900,
                100.0,
                101.0,
                98.0,
                close,
            )
        })
        .collect();
    let event = Event {
        event_index: 1,
        code: 149,
        type_code: 3,
        subtype_code: 8,
        source_code: 5,
        occurred_bar: 1,
        available_bar: 1,
        direction: 1,
        reference_code: None,
        primary: None,
        reference: Some(100.0),
        completeness: None,
    };
    let bundle = Bundle::new(900, bars.clone(), vec![event]);
    let rows = event_rows(&bundle, 149, 0, i64::MAX, 2, 2);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].entry_index, 4);
    assert_eq!(rows[0].confirmation_bar.map(|bar| bar.bar), Some(3));
    let filter = SideFilter {
        direction_only: Some(true),
        close_back: Some(true),
        ..SideFilter::default()
    };
    assert!(
        !passes_filter(&rows[0], "long", &filter),
        "the last bar before entry closed above the reference"
    );

    let passing_bars: Vec<Bar> = (0..8)
        .map(|index| {
            let close = match index {
                2 => 101.0,
                3 => 99.0,
                _ => 100.0,
            };
            Bar::from_prices(
                index as u64,
                1_577_836_800 + index as i64 * 900,
                100.0,
                102.0,
                97.0,
                close,
            )
        })
        .collect();
    let passing_bundle = Bundle::new(900, passing_bars, vec![event]);
    let rows = event_rows(&passing_bundle, 149, 0, i64::MAX, 2, 2);
    assert!(
        passes_filter(&rows[0], "long", &filter),
        "the last bar before entry closed below the reference"
    );
}

#[test]
fn a_thin_set_is_underpowered() {
    let result = build(
        &Bundle::new(900, Vec::new(), Vec::new()),
        &CheckConfig {
            run_id: "SIM-T".to_owned(),
            event_code: 149,
            from: 0,
            to: i64::MAX,
            from_text: "2020-01-01".to_owned(),
            to_text: "2022-12-31".to_owned(),
            horizon_bars: 20,
            confirmation_bars: 0,
            cost_bps: 6.0,
            control: Control::Event,
            sides: BTreeMap::from([("long".to_owned(), SideFilter::default())]),
        },
        &Catalog::new(),
    )
    .expect("build");
    assert_eq!(result.candidate_count, 0);
    assert_eq!(result.verdict, Verdict::Underpowered);
    assert_eq!(result.results[0].filtered.n, 0);
}

#[test]
fn an_unbounded_check_horizon_is_refused() {
    let config = CheckConfig {
        run_id: "SIM-T".to_owned(),
        event_code: 149,
        from: 0,
        to: i64::MAX,
        from_text: "2020-01-01".to_owned(),
        to_text: "2022-12-31".to_owned(),
        horizon_bars: MAX_CHECK_HORIZON_BARS + 1,
        confirmation_bars: 0,
        cost_bps: 6.0,
        control: Control::Event,
        sides: BTreeMap::from([("long".to_owned(), SideFilter::default())]),
    };
    assert!(matches!(config.validate(), Err(CheckError::InvalidSpec(_))));
}

#[test]
fn check_build_entry_points_enforce_the_horizon_limits() {
    let mut config = CheckConfig {
        run_id: "SIM-T".to_owned(),
        event_code: 149,
        from: 0,
        to: i64::MAX,
        from_text: "2020-01-01".to_owned(),
        to_text: "2022-12-31".to_owned(),
        horizon_bars: usize::MAX,
        confirmation_bars: 0,
        cost_bps: 6.0,
        control: Control::Event,
        sides: BTreeMap::from([("long".to_owned(), SideFilter::default())]),
    };
    let bundle = Bundle::new(900, Vec::new(), Vec::new());
    let catalog = Catalog::new();
    assert!(matches!(
        build(&bundle, &config, &catalog),
        Err(CheckError::InvalidSpec(_))
    ));
    assert!(matches!(
        build_from_rows(
            &config,
            Rows {
                rows: &[],
                control_rows: None,
                candidate_count: 0,
                data_version: "test",
            },
            &catalog,
            "M1.3",
            "2026-11-10.2",
        ),
        Err(CheckError::InvalidSpec(_))
    ));

    config.horizon_bars = 20;
    config.confirmation_bars = MAX_CONFIRMATION_BARS + 1;
    assert!(matches!(
        build(&bundle, &config, &catalog),
        Err(CheckError::InvalidSpec(_))
    ));
    assert!(matches!(
        build_from_rows(
            &config,
            Rows {
                rows: &[],
                control_rows: None,
                candidate_count: 0,
                data_version: "test",
            },
            &catalog,
            "M1.3",
            "2026-11-10.2",
        ),
        Err(CheckError::InvalidSpec(_))
    ));
}

#[test]
fn the_filter_renders_like_the_reference() {
    let filter = SideFilter {
        direction_only: Some(true),
        rvol_min: Some(1.0),
        ..SideFilter::default()
    };
    assert_eq!(
        render_filter(&filter),
        "{'direction_only': True, 'rvol_min': 1.0}"
    );
}

#[test]
fn missing_positive_half_years_render_as_dash_in_markdown() {
    let config = CheckConfig {
        run_id: "SIM-T".to_owned(),
        event_code: 149,
        from: 0,
        to: i64::MAX,
        from_text: "2020-01-01".to_owned(),
        to_text: "2022-12-31".to_owned(),
        horizon_bars: 20,
        confirmation_bars: 0,
        cost_bps: 6.0,
        control: Control::Event,
        sides: BTreeMap::from([("long".to_owned(), SideFilter::default())]),
    };
    let record = build(
        &Bundle::new(900, Vec::new(), Vec::new()),
        &config,
        &Catalog::new(),
    )
    .expect("build");
    assert_eq!(record.results[0].filtered.positive_half_years, None);
    let text = record.render_markdown();
    let row = text
        .lines()
        .find(|line| line.starts_with("| long |"))
        .expect("side row");
    assert!(row.contains("| — | underpowered |"), "{row}");
}

fn base_check_config() -> CheckConfig {
    CheckConfig {
        run_id: "SIM-T".to_owned(),
        event_code: 149,
        from: 0,
        to: i64::MAX,
        from_text: "2020-01-01".to_owned(),
        to_text: "2022-12-31".to_owned(),
        horizon_bars: 20,
        confirmation_bars: 0,
        cost_bps: 6.0,
        control: Control::Event,
        sides: BTreeMap::from([("long".to_owned(), SideFilter::default())]),
    }
}

#[test]
fn config_validation_refuses_impossible_side_filters() {
    let mut missing_wick_column = base_check_config();
    missing_wick_column.sides = BTreeMap::from([(
        "long".to_owned(),
        SideFilter {
            wick_min: Some(0.3),
            ..SideFilter::default()
        },
    )]);
    assert!(matches!(
        missing_wick_column.validate(),
        Err(CheckError::InvalidSpec(_))
    ));

    let mut close_back_without_confirmation = base_check_config();
    close_back_without_confirmation.sides = BTreeMap::from([(
        "long".to_owned(),
        SideFilter {
            close_back: Some(true),
            ..SideFilter::default()
        },
    )]);
    assert!(matches!(
        close_back_without_confirmation.validate(),
        Err(CheckError::InvalidSpec(_))
    ));

    let bundle = Bundle::new(900, Vec::new(), Vec::new());
    let catalog = Catalog::new();
    assert!(matches!(
        build(&bundle, &missing_wick_column, &catalog),
        Err(CheckError::InvalidSpec(_))
    ));
    assert!(matches!(
        build(&bundle, &close_back_without_confirmation, &catalog),
        Err(CheckError::InvalidSpec(_))
    ));
}

#[test]
fn config_validation_accepts_valid_side_filter_combinations() {
    let mut config = base_check_config();
    config.confirmation_bars = 1;
    config.sides = BTreeMap::from([(
        "long".to_owned(),
        SideFilter {
            wick_column: Some("lower_wick_ratio".to_owned()),
            wick_min: Some(0.3),
            close_back: Some(true),
            ..SideFilter::default()
        },
    )]);
    assert!(config.validate().is_ok());
}

#[test]
fn config_validation_refuses_invalid_sides_filters_and_zero_horizon() {
    let mut zero_horizon = base_check_config();
    zero_horizon.horizon_bars = 0;
    assert!(matches!(
        zero_horizon.validate(),
        Err(CheckError::InvalidSpec(_))
    ));

    let mut negative_cost = base_check_config();
    negative_cost.cost_bps = -1.0;
    assert!(matches!(
        negative_cost.validate(),
        Err(CheckError::InvalidSpec(_))
    ));

    let mut misspelled_side = base_check_config();
    misspelled_side.sides = BTreeMap::from([("lng".to_owned(), SideFilter::default())]);
    assert!(matches!(
        misspelled_side.validate(),
        Err(CheckError::InvalidSpec(_))
    ));

    let mut unknown_bucket = base_check_config();
    unknown_bucket.sides = BTreeMap::from([(
        "long".to_owned(),
        SideFilter {
            atr_bucket: Some("ge2".to_owned()),
            ..SideFilter::default()
        },
    )]);
    assert!(matches!(
        unknown_bucket.validate(),
        Err(CheckError::InvalidSpec(_))
    ));

    let mut contradictory_direction = base_check_config();
    contradictory_direction.sides = BTreeMap::from([(
        "long".to_owned(),
        SideFilter {
            direction_only: Some(true),
            opposite_direction: Some(true),
            ..SideFilter::default()
        },
    )]);
    assert!(matches!(
        contradictory_direction.validate(),
        Err(CheckError::InvalidSpec(_))
    ));

    let bundle = Bundle::new(900, Vec::new(), Vec::new());
    assert!(matches!(
        build(&bundle, &unknown_bucket, &Catalog::new()),
        Err(CheckError::InvalidSpec(_))
    ));
}
