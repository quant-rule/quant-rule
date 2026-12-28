//! Multi-session golden regression for the new volume-profile columns.

use quantrule_data::Candle;
use quantrule_model::readings::{ExtendedConfig, ExtendedReadings, Readings, ReadingsConfig};

const HEADER: &str = "bar,timestamp,poc,vah,val,poc_distance_atr,va_position,profile_skew,profile_concentration,poc_migration,profile_hvn_nearest,profile_lvn_nearest,profile_hvn_count,profile_lvn_count,session_profile_poc,session_profile_vah,session_profile_val,session_profile_va_position,session_profile_poc_distance_atr,session_profile_poc_migration,session_profile_ready,composite_poc,composite_vah,composite_val,composite_va_position,composite_poc_distance_atr,naked_poc_above,naked_poc_below,naked_poc_above_distance_atr,naked_poc_below_distance_atr,naked_poc_count";

fn config() -> ExtendedConfig {
    ExtendedConfig {
        profile_bins: 4,
        profile_composite_sessions: 3,
        profile_naked_poc_retention: 10,
        ..ExtendedConfig::DEFAULT
    }
}

fn candles() -> Vec<Candle> {
    let mut candles = Vec::new();
    for session in 0..12_usize {
        let base = 100.0 + session as f64 * 10.0;
        for offset in 0..8_usize {
            let index = candles.len() as u64;
            let timestamp = session as i64 * 86_400 + (8 + offset as i64) * 3_600;
            candles.push(
                Candle::new(
                    index,
                    timestamp,
                    base + 1.0,
                    base + 2.0,
                    base,
                    base + 1.0,
                    Some(10.0),
                )
                .expect("valid candle"),
            );
        }
    }
    candles
}

fn optional(value: Option<f64>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

fn render(candles: &[Candle], extended: &ExtendedReadings) -> String {
    let mut text = format!("{HEADER}\n");
    for (bar, candle) in candles.iter().enumerate() {
        let row = [
            bar.to_string(),
            candle.timestamp().to_string(),
            optional(extended.poc.get(bar)),
            optional(extended.vah.get(bar)),
            optional(extended.val.get(bar)),
            optional(extended.poc_distance_atr.get(bar)),
            optional(extended.va_position.get(bar)),
            optional(extended.profile_skew.get(bar)),
            optional(extended.profile_concentration.get(bar)),
            optional(extended.poc_migration.get(bar)),
            optional(extended.profile_hvn_nearest.get(bar)),
            optional(extended.profile_lvn_nearest.get(bar)),
            optional(extended.profile_hvn_count.get(bar)),
            optional(extended.profile_lvn_count.get(bar)),
            optional(extended.session_profile_poc.get(bar)),
            optional(extended.session_profile_vah.get(bar)),
            optional(extended.session_profile_val.get(bar)),
            optional(extended.session_profile_va_position.get(bar)),
            optional(extended.session_profile_poc_distance_atr.get(bar)),
            optional(extended.session_profile_poc_migration.get(bar)),
            optional(extended.session_profile_ready.get(bar)),
            optional(extended.composite_poc.get(bar)),
            optional(extended.composite_vah.get(bar)),
            optional(extended.composite_val.get(bar)),
            optional(extended.composite_va_position.get(bar)),
            optional(extended.composite_poc_distance_atr.get(bar)),
            optional(extended.naked_poc_above.get(bar)),
            optional(extended.naked_poc_below.get(bar)),
            optional(extended.naked_poc_above_distance_atr.get(bar)),
            optional(extended.naked_poc_below_distance_atr.get(bar)),
            optional(extended.naked_poc_count.get(bar)),
        ];
        text.push_str(&row.join(","));
        text.push('\n');
    }
    text
}

fn compute(candles: &[Candle]) -> ExtendedReadings {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    ExtendedReadings::compute(candles, &readings, &config())
}

#[test]
fn multi_session_volume_profile_matches_the_golden_fixture() {
    let candles = candles();
    let expected = include_str!("fixtures/profile_session_golden.csv");
    assert_eq!(render(&candles, &compute(&candles)), expected);
}

#[test]
#[ignore = "regenerates the profile session fixture deliberately"]
fn regenerate_profile_session_fixture() {
    let candles = candles();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/profile_session_golden.csv"
    );
    std::fs::write(path, render(&candles, &compute(&candles))).expect("the fixture is writable");
}
