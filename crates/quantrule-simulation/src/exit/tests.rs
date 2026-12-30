use super::*;
use crate::bundle::Bar;

fn bundle() -> Bundle {
    let rows = [
        (100.5, 99.5, 100.0, 100.0),
        (102.1, 99.9, 101.0, 100.5),
        (103.0, 101.0, 102.0, 101.0),
        (101.0, 100.0, 100.5, 101.5),
        (102.0, 100.0, 101.0, 101.0),
    ];
    let bars = rows
        .iter()
        .enumerate()
        .map(|(index, (high, low, close, ema))| Bar {
            atr: Some(1.0),
            ema_fast: Some(*ema),
            last_pivot_low: Some(99.5),
            last_pivot_high: Some(103.5),
            ..Bar::from_prices(
                index as u64,
                1_514_764_800 + index as i64 * 900,
                *close,
                *high,
                *low,
                *close,
            )
        })
        .collect();
    Bundle::new(900, bars, Vec::new())
}

fn config() -> ExitConfig {
    ExitConfig {
        run_id: "SIM-T".to_owned(),
        from: 0,
        to: i64::MAX,
        check_from: 0,
        check_to: i64::MAX,
        from_text: "2018-01-01".to_owned(),
        to_text: "2019-12-31".to_owned(),
        check_from_text: "2020-01-01".to_owned(),
        check_to_text: "2022-12-31".to_owned(),
        event_code: 149,
        horizon_bars: 4,
        target_atr: 2.0,
        stop_atr: 1.0,
        partial_atr: 1.0,
        cost_bps: 6.0,
    }
}

#[test]
fn the_fixed_bracket_and_partial_match_the_reference() {
    let results = simulate(&bundle(), 0, Side::Long, &config())
        .expect("simulate")
        .expect("results");
    assert!((results["fixed_2r"].return_pct - (0.02 - 0.0006)).abs() < 1e-12);
    assert!((results["partial_1r"].return_pct - (0.015 - 0.0006)).abs() < 1e-12);
}

#[test]
fn the_time_stop_is_the_last_close() {
    let mut config = config();
    config.cost_bps = 0.0;
    let results = simulate(&bundle(), 0, Side::Long, &config)
        .expect("simulate")
        .expect("results");
    assert!((results["time"].return_pct - 0.01).abs() < 1e-12);
}

#[test]
fn the_non_overlapping_filter_keeps_both_sides() {
    let entries = vec![
        Entry {
            index: 0,
            side: Side::Long,
            source: EntrySource::Event,
        },
        Entry {
            index: 0,
            side: Side::Short,
            source: EntrySource::Event,
        },
        Entry {
            index: 3,
            side: Side::Long,
            source: EntrySource::Event,
        },
    ];
    let selected = non_overlapping(&entries, 5);
    assert_eq!(selected.len(), 2);
    assert_eq!(selected[0].side, Side::Long);
    assert_eq!(selected[1].side, Side::Short);
}

#[test]
fn the_non_overlapping_filter_is_order_invariant() {
    let first = Entry {
        index: 0,
        side: Side::Long,
        source: EntrySource::Event,
    };
    let second = Entry {
        index: 10,
        side: Side::Long,
        source: EntrySource::Event,
    };
    let forward = non_overlapping(&[first, second], 5);
    let reversed = non_overlapping(&[second, first], 5);
    assert_eq!(forward, reversed);
    assert_eq!(forward.len(), 2);
}

#[test]
fn a_missing_atr_is_skipped() {
    let mut bundle = bundle();
    bundle.bars[0].atr = None;
    assert!(
        simulate(&bundle, 0, Side::Long, &config())
            .expect("simulate")
            .is_none()
    );
}

#[test]
fn an_unusable_entry_price_is_rejected() {
    for close in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut bundle = bundle();
        bundle.bars[0].close = close;
        assert_eq!(
            simulate(&bundle, 0, Side::Long, &config()),
            Err(ExitError::InvalidPrices),
            "entry close {close}"
        );
        let entries = [Entry {
            index: 0,
            side: Side::Long,
            source: EntrySource::Event,
        }];
        assert_eq!(
            build_with_entries(&bundle, &config(), None, &entries),
            Err(ExitError::InvalidPrices),
            "entry close {close} through build_with_entries"
        );
        let mut with_event = bundle;
        let event = crate::bundle::Event {
            event_index: 0,
            code: 149,
            available_bar: with_event.bars[0].bar,
            ..crate::bundle::Event::default()
        };
        with_event.events.push(event);
        let built = crate::bundle::Bundle::new(900, with_event.bars, with_event.events);
        assert_eq!(
            build(&built, &config(), None),
            Err(ExitError::InvalidPrices),
            "entry close {close} through build"
        );
    }
}

#[test]
fn the_aggregate_groups_by_side_and_rule() {
    let results = simulate(&bundle(), 0, Side::Long, &config())
        .expect("simulate")
        .expect("results");
    let rows = vec![EntryResult {
        side: Side::Long,
        results,
    }];
    let table = aggregate(&rows, "label");
    assert_eq!(table.len(), 5);
    assert!(table.iter().all(|row| row.n == 1 && row.set == "label"));
    assert!(table.iter().all(|row| {
        row.mean_return.is_finite()
            && row.hit_rate.is_finite()
            && row.mean_captured.is_none_or(f64::is_finite)
    }));
}

#[test]
fn an_extreme_exit_horizon_is_refused_without_panicking() {
    let mut config = config();
    config.horizon_bars = usize::MAX;
    assert!(matches!(config.validate(), Err(ExitError::InvalidSpec(_))));
    assert!(
        simulate(&bundle(), 0, Side::Long, &config)
            .expect("simulate")
            .is_none()
    );
    let entries = [Entry {
        index: 0,
        side: Side::Long,
        source: EntrySource::Event,
    }];
    assert_eq!(non_overlapping(&entries, usize::MAX).len(), 1);
    assert!(matches!(
        build_with_entries(&bundle(), &config, None, &[]),
        Err(ExitError::InvalidSpec(_))
    ));
    assert!(matches!(
        build(&bundle(), &config, None),
        Err(ExitError::InvalidSpec(_))
    ));

    config.horizon_bars = 0;
    assert!(config.validate().is_err());
    config.horizon_bars = MAX_EXIT_HORIZON_BARS + 1;
    assert!(config.validate().is_err());
}

#[test]
fn an_unusable_exit_bracket_is_refused() {
    let base = config();
    let mut invalid = base.clone();
    invalid.target_atr = 0.0;
    assert!(invalid.validate().is_err());
    invalid = base.clone();
    invalid.stop_atr = f64::NAN;
    assert!(invalid.validate().is_err());
    invalid = base.clone();
    invalid.partial_atr = -1.0;
    assert!(invalid.validate().is_err());
    invalid = base;
    invalid.cost_bps = -0.1;
    assert!(invalid.validate().is_err());
}
