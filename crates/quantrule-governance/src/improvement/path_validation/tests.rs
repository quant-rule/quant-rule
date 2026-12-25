//! Tests for the path-validation primitive arithmetic.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::json;

use super::model::{counts, evaluate, load_bundle, path_hit};
use super::*;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_root(name: &str) -> PathBuf {
    let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "qr-path-validation-{name}-{}-{unique}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("tree");
    path
}

fn write_bundle(root: &Path, bars: &[i64], events: &[i64]) {
    let mut readings = String::from(
        "timeframe_secs,bar,high,low,close,atr,atr_ratio,rsi,adx_regime,adx_slope,di_state,ema_stack,macd_state,ema_fast,ema_mid,ema_slow\n",
    );
    for bar in bars {
        readings.push_str(&format!(
            "900,{bar},102.0,99.5,100.0,1.0,1.0,50.0,0,0,0,0,0,100.0,100.0,100.0\n"
        ));
    }
    fs::write(root.join("readings.csv"), readings).expect("readings");
    let mut event_text = String::from(
        "timeframe_secs,event_index,event_type_code,event_subtype_code,source_code,available_bar_index,direction_code,reference_value,primary_value\n",
    );
    for (index, bar) in events.iter().enumerate() {
        event_text.push_str(&format!("900,{index},1,1,1,{bar},1,100.0,100.0\n"));
    }
    fs::write(root.join("events.csv"), event_text).expect("events");
}

fn options() -> Options {
    Options {
        horizon: 2,
        target_atr: 1.0,
        stop_atr: 1.0,
        random_draws: 10,
        shuffle_draws: 10,
        back_lag: 1,
        seed: 0,
    }
}

#[test]
fn bar_identifiers_map_to_row_indices_with_non_zero_and_gapped_bars() {
    let root = temp_root("mapping");
    let bars: Vec<i64> = (100..=130).filter(|bar| *bar != 110).collect();
    write_bundle(&root, &bars, &[100, 120]);
    let cell = json!({
        "run": root.display().to_string(),
        "instrument": "XAUUSD",
        "config": "cfg"
    });
    let families = vec![json!({
        "id": "fam",
        "event_type": 1,
        "subtype": 1,
        "source": 1,
        "state": "none"
    })];
    let timeframes = BTreeSet::from([900_i64]);
    let bundle = load_bundle(&cell, &families, &options(), &timeframes).expect("bundle");
    let selected = &bundle.selected[&("fam".to_owned(), 900)];
    assert_eq!(
        selected.iter().map(|event| event.bar).collect::<Vec<_>>(),
        vec![100, 120]
    );
    assert_eq!(
        selected.iter().map(|event| event.row).collect::<Vec<_>>(),
        vec![0, 19]
    );
    let rows = evaluate(&[&bundle], &families, &timeframes, &options(), 1.96);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].n, 2);
    assert_eq!(rows[0].hits, 2);
    assert_eq!(rows[0].forward_lag_n, 2);
    assert!(rows[0].shuffle_p.is_some());
    fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn unmapped_event_bar_is_rejected() {
    let root = temp_root("unmapped");
    let bars: Vec<i64> = (100..=130).filter(|bar| *bar != 110).collect();
    write_bundle(&root, &bars, &[110]);
    let cell = json!({
        "run": root.display().to_string(),
        "instrument": "XAUUSD",
        "config": "cfg"
    });
    let families = vec![json!({
        "id": "fam",
        "event_type": 1,
        "subtype": 1,
        "source": 1,
        "state": "none"
    })];
    let timeframes = BTreeSet::from([900_i64]);
    let error = load_bundle(&cell, &families, &options(), &timeframes)
        .err()
        .expect("unmapped event bar must fail");
    assert!(error.contains("not present in readings"), "{error}");
    fs::remove_dir_all(root).expect("cleanup");
}

fn reading(close: f64, high: f64, low: f64) -> Reading {
    Reading {
        bar: 0,
        high,
        low,
        close,
        atr: Some(1.0),
        atr_ratio: Some(1.0),
        rsi: Some(50.0),
        adx_regime: Some(0.0),
        adx_slope: Some(0.0),
        di_state: Some(0.0),
        ema_stack: Some(0.0),
        macd_state: Some(0.0),
        ema_fast: Some(close),
        ema_mid: Some(close),
        ema_slow: Some(close),
    }
}

#[test]
fn stop_wins_the_same_bar_tie() {
    let rows = vec![
        reading(100.0, 100.5, 99.5),
        reading(99.0, 101.5, 98.5),
        reading(100.0, 100.5, 99.5),
    ];
    assert_eq!(path_hit(&rows, 0, 1, 2, 1.0, 1.0), Some(false));
}

#[test]
fn a_target_before_the_stop_is_a_hit() {
    let rows = vec![
        reading(100.0, 100.5, 99.5),
        reading(101.0, 101.5, 99.9),
        reading(100.0, 100.5, 99.5),
    ];
    assert_eq!(path_hit(&rows, 0, 1, 2, 1.0, 1.0), Some(true));
}

#[test]
fn a_short_history_is_unavailable() {
    let rows = vec![reading(100.0, 100.5, 99.5)];
    assert_eq!(path_hit(&rows, 0, 1, 2, 1.0, 1.0), None);
}

#[test]
fn counts_ignore_unavailable_bars() {
    assert_eq!(counts(&[Some(true), None, Some(false)]), (1, 2));
}
