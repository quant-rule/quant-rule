use super::*;
use crate::bundle::Bar;
use crate::marks::{Mark, MarkAction, MarkQuality, Side};

fn bar(index: u64, close: f64) -> Bar {
    Bar {
        atr: Some(1.0),
        ema_stack: Some(1),
        rsi_zone: Some(0),
        rsi: Some(55.0),
        atr_ratio: Some(1.1),
        adx: Some(25.0),
        close_position: Some(0.6),
        upper_wick: Some(0.2),
        lower_wick: Some(0.3),
        body_ratio: Some(0.5),
        ..Bar::from_prices(
            index,
            1_514_764_800 + index as i64 * 900,
            close,
            close + 0.5,
            close - 0.5,
            close,
        )
    }
}

fn bars(count: usize) -> Vec<Bar> {
    (0..count)
        .map(|index| bar(index as u64, 100.0 + index as f64 * 0.5))
        .collect()
}

fn bundle(bars: Vec<Bar>) -> Bundle {
    Bundle::new(900, bars, Vec::new())
}

fn mark(chart: &str, time: &str, side: Side) -> Mark {
    Mark {
        chart: chart.to_owned(),
        bar: 0,
        marked_time_utc: time.to_owned(),
        action: MarkAction::Entry,
        quality: MarkQuality::Good,
        side,
        note: String::new(),
    }
}

fn at(seconds: i64) -> String {
    crate::bundle::utc_from_seconds(seconds)
}

#[test]
fn the_forward_path_is_signed_by_the_side() {
    let bars = bars(12);
    let long = forward_path(&bars, 2, Side::Long, 5).expect("long");
    let short = forward_path(&bars, 2, Side::Short, 5).expect("short");
    assert!(long.return_50 > 0.0);
    assert!(short.return_50 < 0.0);
    assert!(long.mfe_50 > 0.0);
    assert!(long.mae_50 >= 0.0);
    assert!(short.mae_50 > 0.0);
}

#[test]
fn a_missing_atr_has_no_path() {
    let mut bars = bars(12);
    bars[2].atr = None;
    assert!(forward_path(&bars, 2, Side::Long, 5).is_none());
}

#[test]
fn a_single_bar_has_no_forward_path() {
    assert!(forward_path(&bars(1), 0, Side::Long, 5).is_none());
}

#[test]
fn the_horizon_is_capped_by_the_sample() {
    let bars = bars(4);
    let path = forward_path(&bars, 2, Side::Long, 50).expect("path");
    assert!((path.return_50 - 0.5 / 101.0).abs() < 1e-12);
}

#[test]
fn the_nearest_bar_ties_to_the_earlier_bar() {
    let bars = bars(4);
    let moment = bars[1].timestamp + 450;
    assert_eq!(nearest_bar(&bars, moment, 450), Some(1));
}

#[test]
fn a_far_moment_has_no_bar() {
    let bars = bars(4);
    assert_eq!(nearest_bar(&bars, 0, 450), None);
    assert_eq!(nearest_bar(&[], 0, 450), None);
}

#[test]
fn atr_buckets_split_at_one() {
    assert_eq!(atr_bucket(None), "unknown");
    assert_eq!(atr_bucket(Some(0.99)), "lt1");
    assert_eq!(atr_bucket(Some(1.0)), "ge1");
}

#[test]
fn label_marks_labels_entries_and_skips_exits() {
    let bars = bars(80);
    let mut exit = mark("chart", &at(bars[10].timestamp), Side::Long);
    exit.action = MarkAction::Exit;
    let marks = [mark("chart", &at(bars[10].timestamp), Side::Long), exit];
    let (rows, unmatched) = label_marks(&bundle(bars), &marks, 50);
    assert_eq!(rows.len(), 1);
    assert_eq!(unmatched, 0);
    assert_eq!(rows[0].quality, MarkQuality::Good);
    assert_eq!(rows[0].ema_stack, "bull");
    assert_eq!(rows[0].ema_stack_code, Some(1));
    assert_eq!(rows[0].rsi_zone, "middle");
    assert_eq!(rows[0].rsi_zone_code, Some(0));
    assert_eq!(rows[0].atr_bucket, "ge1");
    assert_eq!(rows[0].atr_bucket_code, Some(1));
}

#[test]
fn a_mark_outside_the_max_distance_is_unmatched() {
    let bars = bars(80);
    let marks = [mark("chart", &at(0), Side::Long)];
    let (rows, unmatched) = label_marks(&bundle(bars), &marks, 50);
    assert!(rows.is_empty());
    assert_eq!(unmatched, 1);
}

#[test]
fn the_cell_table_is_sorted_and_grouped() {
    let bars = bars(20);
    let marks = [
        mark("chart", &at(bars[2].timestamp), Side::Long),
        mark("chart", &at(bars[3].timestamp), Side::Long),
        mark("chart", &at(bars[4].timestamp), Side::Short),
    ];
    let (rows, _) = label_marks(&bundle(bars), &marks, 10);
    let cells = cell_table(&rows);
    assert_eq!(cells.len(), 2);
    assert_eq!(cells[0].side, Side::Long);
    assert_eq!(cells[0].n, 2);
    assert_eq!(cells[1].side, Side::Short);
}

#[test]
fn the_best_cell_obeys_the_minimum() {
    let cells = vec![
        Cell {
            side: Side::Long,
            ema_stack: "bull".to_owned(),
            ema_stack_code: Some(1),
            atr_bucket: "ge1".to_owned(),
            atr_bucket_code: Some(1),
            n: 2,
            mean_return: 0.02,
            hit_rate: 1.0,
            mean_mfe: 2.0,
            mean_mae: 0.5,
        },
        Cell {
            side: Side::Short,
            ema_stack: "bear".to_owned(),
            ema_stack_code: Some(-1),
            atr_bucket: "lt1".to_owned(),
            atr_bucket_code: Some(0),
            n: 3,
            mean_return: -0.01,
            hit_rate: 0.0,
            mean_mfe: 1.0,
            mean_mae: 1.0,
        },
    ];
    assert!(best_cell(&cells, 3).is_some_and(|cell| cell.side == Side::Short));
    assert_eq!(best_cell(&cells, 4), None);
}

#[test]
fn the_best_cell_skips_missing_context_cells() {
    let missing = Cell {
        side: Side::Long,
        ema_stack: "—".to_owned(),
        ema_stack_code: None,
        atr_bucket: "unknown".to_owned(),
        atr_bucket_code: None,
        n: 100,
        mean_return: 1.0,
        hit_rate: 1.0,
        mean_mfe: 5.0,
        mean_mae: 0.1,
    };
    let complete = Cell {
        side: Side::Long,
        ema_stack: "bull".to_owned(),
        ema_stack_code: Some(1),
        atr_bucket: "ge1".to_owned(),
        atr_bucket_code: Some(1),
        n: 30,
        mean_return: 0.01,
        hit_rate: 0.6,
        mean_mfe: 1.0,
        mean_mae: 0.5,
    };
    let chosen = best_cell(&[missing.clone(), complete.clone()], 30).expect("a complete candidate");
    assert_eq!(chosen.ema_stack, complete.ema_stack);
    assert_eq!(chosen.atr_bucket, complete.atr_bucket);
    assert_eq!(best_cell(&[missing], 30), None);
}

#[test]
fn a_missing_context_cell_is_not_a_meta_candidate() {
    let mut bars = bars(80);
    for bar in &mut bars {
        bar.ema_stack = None;
        bar.atr_ratio = None;
    }
    let marks: Vec<Mark> = (0..76)
        .map(|index| mark("chart", &at(bars[index].timestamp), Side::Long))
        .collect();
    let bundle = bundle(bars.clone());
    let config = Config {
        label_from: 0,
        label_to: i64::MAX,
        check_from: bars[0].timestamp,
        check_to: bars[79].timestamp,
        horizon: 1,
        min_cell: 30,
    };
    let result = build(&bundle, &marks, &config).expect("build");
    assert_eq!(result.cells.len(), 1);
    assert_eq!(result.cells[0].ema_stack_code, None);
    assert_eq!(result.cells[0].atr_bucket_code, None);
    assert_eq!(result.cells[0].n, 76);
    assert_eq!(result.candidate, None);
    assert_eq!(result.check, None);
}

#[test]
fn the_best_cell_ties_keep_the_table_order() {
    let first = Cell {
        side: Side::Long,
        ema_stack: "bear".to_owned(),
        ema_stack_code: Some(-1),
        atr_bucket: "ge1".to_owned(),
        atr_bucket_code: Some(1),
        n: 30,
        mean_return: 0.02,
        hit_rate: 1.0,
        mean_mfe: 2.0,
        mean_mae: 0.5,
    };
    let second = Cell {
        side: Side::Long,
        ema_stack: "bull".to_owned(),
        ema_stack_code: Some(1),
        atr_bucket: "lt1".to_owned(),
        atr_bucket_code: Some(0),
        n: 31,
        mean_return: 0.02,
        hit_rate: 0.5,
        mean_mfe: 1.0,
        mean_mae: 1.0,
    };
    let chosen = best_cell(&[first.clone(), second], 30).expect("a candidate");
    assert_eq!(chosen.ema_stack, first.ema_stack);
}

#[test]
fn the_check_filters_by_the_cell_context() {
    let bars = bars(80);
    let cell = Cell {
        side: Side::Long,
        ema_stack: "bull".to_owned(),
        ema_stack_code: Some(1),
        atr_bucket: "ge1".to_owned(),
        atr_bucket_code: Some(1),
        n: 30,
        mean_return: 0.01,
        hit_rate: 0.6,
        mean_mfe: 2.0,
        mean_mae: 0.5,
    };
    let from = bars[0].timestamp;
    let to = bars[20].timestamp;
    let (filtered, control) = check_rows(&bars, &cell, from, to, 10);
    assert_eq!(filtered.len(), 21);
    assert_eq!(control.len(), 21);
}

#[test]
fn an_unmarked_check_set_is_underpowered() {
    let bars = bars(80);
    let cell = Cell {
        side: Side::Long,
        ema_stack: "bear".to_owned(),
        ema_stack_code: Some(-1),
        atr_bucket: "lt1".to_owned(),
        atr_bucket_code: Some(0),
        n: 30,
        mean_return: 0.01,
        hit_rate: 0.6,
        mean_mfe: 2.0,
        mean_mae: 0.5,
    };
    let check = evaluate(&bars, &cell, bars[0].timestamp, bars[70].timestamp).expect("check");
    assert_eq!(check.filtered.n, 0);
    assert_eq!(check.filtered.mean_net, None);
    assert!(check.underpowered);
    assert_eq!(check.verdict, Verdict::Underpowered);
}

#[test]
fn reordering_the_marks_keeps_the_tables() {
    let bars = bars(80);
    let marks = [
        mark("chart", &at(bars[2].timestamp), Side::Long),
        mark("chart", &at(bars[3].timestamp), Side::Short),
        mark("chart", &at(bars[4].timestamp), Side::Long),
    ];
    let mut reversed = marks.to_vec();
    reversed.reverse();
    let config = Config {
        label_from: 0,
        label_to: i64::MAX,
        check_from: bars[0].timestamp,
        check_to: bars[70].timestamp,
        horizon: 10,
        min_cell: 1,
    };
    let first = build(&bundle(bars.clone()), &marks, &config).expect("first");
    let second = build(&bundle(bars), &reversed, &config).expect("second");
    assert_eq!(first.cells, second.cells);
    assert_eq!(first.candidate, second.candidate);
    assert_eq!(first.check, second.check);
    let mut first_rows = first.rows;
    let mut second_rows = second.rows;
    first_rows.sort_by_key(|row| (row.bar, row.side));
    second_rows.sort_by_key(|row| (row.bar, row.side));
    assert_eq!(first_rows, second_rows);
}

#[test]
fn no_marks_means_no_candidate() {
    let config = Config::new(0, i64::MAX, 0, i64::MAX, 50);
    let result = build(&bundle(bars(80)), &[], &config).expect("build");
    assert!(result.rows.is_empty());
    assert_eq!(result.unmatched, 0);
    assert!(result.cells.is_empty());
    assert_eq!(result.candidate, None);
    assert_eq!(result.check, None);
}

#[test]
fn the_half_year_bucket_is_utc() {
    assert_eq!(crate::bundle::half_year(1_514_764_800), "2018H1");
    assert_eq!(crate::bundle::half_year(1_530_403_200), "2018H2");
    assert_eq!(crate::bundle::half_year(0), "1970H1");
}

#[test]
fn a_non_finite_bar_is_refused() {
    let mut bars = bars(10);
    bars[0].close = f64::NAN;
    let config = Config::new(0, i64::MAX, 0, i64::MAX, 5);
    assert_eq!(
        build(&bundle(bars), &[], &config),
        Err(MetaError::NotFinite)
    );
}

fn timed_bar(index: u64, timestamp: i64) -> Bar {
    Bar {
        atr: Some(1.0),
        ..Bar::from_prices(index, timestamp, 100.0, 100.5, 99.5, 100.0)
    }
}

#[test]
fn nearest_tolerance_is_half_the_bundle_timeframe() {
    let base = 1_514_764_800;
    let bars60 = vec![timed_bar(0, base), timed_bar(1, base + 10_000)];
    let entry = mark("chart", &at(base + 450), Side::Long);
    let (rows, unmatched) = label_marks(&Bundle::new(60, bars60, Vec::new()), &[entry], 1);
    assert!(rows.is_empty(), "a 60s bundle must reject a 450s offset");
    assert_eq!(unmatched, 1);

    let bars3600 = vec![timed_bar(0, base), timed_bar(1, base + 10_000)];
    let accepted = mark("chart", &at(base + 1_800), Side::Long);
    let (rows, unmatched) = label_marks(
        &Bundle::new(3_600, bars3600.clone(), Vec::new()),
        &[accepted],
        1,
    );
    assert_eq!(rows.len(), 1, "a 3600s bundle accepts a 1800s offset");
    assert_eq!(unmatched, 0);
    let rejected = mark("chart", &at(base + 1_801), Side::Long);
    let (rows, unmatched) = label_marks(&Bundle::new(3_600, bars3600, Vec::new()), &[rejected], 1);
    assert!(rows.is_empty(), "a 3600s bundle rejects a 1801s offset");
    assert_eq!(unmatched, 1);
}

#[test]
fn a_zero_meta_horizon_is_refused() {
    let config = Config::new(0, i64::MAX, 0, i64::MAX, 0);
    assert!(matches!(config.validate(), Err(MetaError::InvalidSpec(_))));
    assert!(matches!(
        build(&bundle(bars(80)), &[], &config),
        Err(MetaError::InvalidSpec(_))
    ));
}

#[test]
fn an_extreme_meta_horizon_is_refused_without_panicking() {
    let bars = bars(80);
    assert!(forward_path(&bars, 0, Side::Long, usize::MAX).is_none());
    assert!(forward_path(&bars, 0, Side::Long, MAX_META_HORIZON_BARS + 1).is_none());
    let marks = [mark("chart", &at(bars[10].timestamp), Side::Long)];
    let (rows, unmatched) = label_marks(&bundle(bars.clone()), &marks, usize::MAX);
    assert!(rows.is_empty());
    assert_eq!(unmatched, 1);

    let config = Config::new(0, i64::MAX, 0, i64::MAX, usize::MAX);
    assert!(matches!(config.validate(), Err(MetaError::InvalidSpec(_))));
    assert!(matches!(
        build(&bundle(bars), &marks, &config),
        Err(MetaError::InvalidSpec(_))
    ));
    assert!(
        Config::new(0, i64::MAX, 0, i64::MAX, MAX_META_HORIZON_BARS)
            .validate()
            .is_ok()
    );
}
