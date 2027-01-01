//! Row-level contracts for the extended indicator readings.
//!
//! Each test names one indicator and compares every published column against the
//! checked-in extended readings fixture, then checks prefix causality,
//! determinism, and empty/single/short safety. The fixture is a regression lock
//! generated from the implementation, not an independent oracle.
use quantrule_data::Candle;
use quantrule_model::events::codes;
use quantrule_model::events::extended::{ExtendedEventConfig, ExtendedEventSeries};
use quantrule_model::readings::{
    ExtendedConfig, ExtendedReadings, ReadingSeries, Readings, ReadingsConfig,
};
const CANDLES_FIXTURE: &str = include_str!("fixtures/readings_golden.csv");
const READINGS_FIXTURE: &str = include_str!("fixtures/extended_readings_golden.csv");
const CANDLES_HEADER: &str = "bar,timestamp,open,high,low,close,volume,ema20,ema50,ema200,rsi14,atr14,rvol20,minor_candidate_high,minor_candidate_low,minor_pivot_high,minor_pivot_low,minor_pivot_occurred_at,major_candidate_high,major_candidate_low,major_pivot_high,major_pivot_low,major_pivot_occurred_at";
const CUTOFF: usize = 200;
type Columns = Vec<(&'static str, ReadingSeries)>;
macro_rules! columns {
    ($extended:expr; $($name:ident),+ $(,)?) => {
        vec![$( (stringify!($name), $extended.$name.clone()) ),+]
    };
}
struct Fixture {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}
impl Fixture {
    fn column(&self, name: &str) -> usize {
        self.header
            .iter()
            .position(|column| column == name)
            .unwrap_or_else(|| panic!("the fixture has no column {name}"))
    }
}
fn number(field: &str) -> Option<f64> {
    if field.is_empty() {
        None
    } else {
        Some(field.parse().expect("a fixture number"))
    }
}
fn load_candles() -> Vec<Candle> {
    let mut lines = CANDLES_FIXTURE.lines();
    assert_eq!(lines.next(), Some(CANDLES_HEADER));
    lines
        .map(|line| {
            let fields: Vec<&str> = line.split(',').collect();
            assert_eq!(fields.len(), 23);
            Candle::new(
                fields[0].parse().expect("bar"),
                fields[1].parse().expect("timestamp"),
                number(fields[2]).expect("open"),
                number(fields[3]).expect("high"),
                number(fields[4]).expect("low"),
                number(fields[5]).expect("close"),
                number(fields[6]),
            )
            .expect("valid fixture candle")
        })
        .collect()
}
fn load_fixture(text: &str) -> Fixture {
    let mut lines = text.lines();
    let header = lines
        .next()
        .expect("the fixture header")
        .split(',')
        .map(str::to_string)
        .collect();
    let rows = lines
        .map(|line| line.split(',').map(str::to_string).collect())
        .collect();
    Fixture { header, rows }
}
fn compute(candles: &[Candle]) -> ExtendedReadings {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    ExtendedReadings::compute(candles, &readings, &ExtendedConfig::DEFAULT)
}
fn assert_column(series: &ReadingSeries, fixture: &Fixture, column: usize, label: &str) {
    assert_eq!(series.len(), fixture.rows.len(), "{label} length changed");
    for (bar, row) in fixture.rows.iter().enumerate() {
        assert_eq!(
            series.get(bar).map(f64::to_bits),
            number(&row[column]).map(f64::to_bits),
            "{label} changed at bar {bar}"
        );
    }
}
fn assert_series_bits(actual: &ReadingSeries, expected: &ReadingSeries, label: &str, bar: usize) {
    assert_eq!(
        actual.get(bar).map(f64::to_bits),
        expected.get(bar).map(f64::to_bits),
        "{label} changed at bar {bar}"
    );
}
fn assert_extended_indicator(id: &str, columns: impl Fn(&ExtendedReadings) -> Columns) {
    let candles = load_candles();
    let fixture = load_fixture(READINGS_FIXTURE);
    assert_eq!(fixture.rows.len(), candles.len());
    let full = compute(&candles);
    let full_columns = columns(&full);
    for (name, series) in &full_columns {
        let column = fixture.column(name);
        assert_column(series, &fixture, column, &format!("{id}.{name}"));
    }
    let again = columns(&compute(&candles));
    for ((name, series), (again_name, again_series)) in full_columns.iter().zip(&again) {
        assert_eq!(name, again_name);
        for bar in 0..series.len() {
            assert_series_bits(again_series, series, &format!("{id}.{name}"), bar);
        }
    }
    let prefix = columns(&compute(&candles[..CUTOFF]));
    for ((name, series), (prefix_name, prefix_series)) in full_columns.iter().zip(&prefix) {
        assert_eq!(name, prefix_name);
        for bar in 0..CUTOFF {
            assert_series_bits(prefix_series, series, &format!("{id}.{name} prefix"), bar);
        }
    }
    let empty = columns(&compute(&[]));
    let single = columns(&compute(&candles[..1]));
    let short = columns(&compute(&candles[..10]));
    for (((name, series), (_, empty_series)), ((_, single_series), (_, short_series))) in
        full_columns
            .iter()
            .zip(&empty)
            .zip(single.iter().zip(&short))
    {
        assert_eq!(empty_series.len(), 0, "{id}.{name} is not empty");
        assert_eq!(single_series.len(), 1, "{id}.{name} single length");
        assert_eq!(short_series.len(), 10, "{id}.{name} short length");
        assert_eq!(series.len(), candles.len(), "{id}.{name} full length");
    }
}
#[test]
fn vwap_row_contract() {
    assert_extended_indicator("vwap", |extended| {
        vec![
            ("vwap", extended.vwap.clone()),
            ("vwap_distance_atr", extended.vwap_distance_atr.clone()),
            ("vwap_slope", extended.vwap_slope.clone()),
            ("vwap_band_upper", extended.vwap_band_upper.clone()),
            ("vwap_band_lower", extended.vwap_band_lower.clone()),
        ]
    });
}
#[test]
fn volume_profile_row_contract() {
    assert_extended_indicator("volume_profile", |extended| {
        columns![
            extended;
            poc, vah, val, poc_distance_atr, va_position, profile_skew,
            profile_concentration, poc_migration, profile_hvn_nearest, profile_lvn_nearest,
            profile_hvn_count, profile_lvn_count, session_profile_poc, session_profile_vah,
            session_profile_val, session_profile_va_position, session_profile_poc_distance_atr,
            session_profile_poc_migration, session_profile_ready, composite_poc, composite_vah,
            composite_val, composite_va_position, composite_poc_distance_atr, naked_poc_above,
            naked_poc_below, naked_poc_above_distance_atr, naked_poc_below_distance_atr,
            naked_poc_count,
        ]
    });
}
#[test]
fn balance_price_row_contract() {
    assert_extended_indicator("balance_price", |extended| {
        vec![
            ("balance_price", extended.balance_price.clone()),
            (
                "balance_price_displacement_atr",
                extended.balance_price_displacement_atr.clone(),
            ),
            (
                "balance_price_reclaim_signal",
                extended.balance_price_reclaim_signal.clone(),
            ),
            (
                "balance_price_migration_atr",
                extended.balance_price_migration_atr.clone(),
            ),
            (
                "balance_price_compression_atr",
                extended.balance_price_compression_atr.clone(),
            ),
            (
                "abs_balance_price_displacement_atr",
                extended.abs_balance_price_displacement_atr.clone(),
            ),
            (
                "balance_price_upper_stretch_atr",
                extended.balance_price_upper_stretch_atr.clone(),
            ),
            (
                "balance_price_poc_relation",
                extended.balance_price_poc_relation.clone(),
            ),
        ]
    });
}
#[test]
fn rvol_row_contract() {
    assert_extended_indicator("rvol", |extended| {
        vec![
            ("rvol_fast", extended.rvol_fast.clone()),
            ("rvol_slow", extended.rvol_slow.clone()),
            ("rvol_ratio", extended.rvol_ratio.clone()),
        ]
    });
}
#[test]
fn volume_climax_row_contract() {
    assert_extended_indicator("volume_climax", |extended| {
        vec![
            ("climax_flag", extended.climax_flag.clone()),
            ("climax_direction", extended.climax_direction.clone()),
            ("climax_strength", extended.climax_strength.clone()),
        ]
    });
}
#[test]
fn absorption_row_contract() {
    assert_extended_indicator("absorption", |extended| {
        vec![
            ("absorption_flag", extended.absorption_flag.clone()),
            (
                "absorption_direction",
                extended.absorption_direction.clone(),
            ),
            ("absorption_strength", extended.absorption_strength.clone()),
        ]
    });
}
#[test]
fn volume_oscillator_row_contract() {
    assert_extended_indicator("volume_oscillator", |extended| {
        vec![("volume_oscillator", extended.volume_oscillator.clone())]
    });
}
#[test]
fn obv_row_contract() {
    assert_extended_indicator("obv", |extended| {
        vec![
            ("obv", extended.obv.clone()),
            ("obv_ma", extended.obv_ma.clone()),
            ("obv_slope", extended.obv_slope.clone()),
        ]
    });
}
#[test]
fn cmf_row_contract() {
    assert_extended_indicator("cmf", |extended| {
        vec![
            ("cmf", extended.cmf.clone()),
            ("cmf_slope", extended.cmf_slope.clone()),
        ]
    });
}
#[test]
fn mfi_row_contract() {
    assert_extended_indicator("mfi", |extended| vec![("mfi", extended.mfi.clone())]);
}
#[test]
fn ad_line_row_contract() {
    assert_extended_indicator("ad_line", |extended| {
        vec![
            ("ad_line", extended.ad_line.clone()),
            ("ad_ma", extended.ad_ma.clone()),
        ]
    });
}
#[test]
fn atr_term_row_contract() {
    assert_extended_indicator("atr_term", |extended| {
        vec![
            ("atr_ratio", extended.atr_ratio.clone()),
            ("atr_slope", extended.atr_slope.clone()),
            ("vol_regime", extended.vol_regime.clone()),
        ]
    });
}
#[test]
fn range_expansion_row_contract() {
    assert_extended_indicator("range_expansion", |extended| {
        vec![("range_expansion", extended.range_expansion.clone())]
    });
}
#[test]
fn mar_row_contract() {
    assert_extended_indicator("mar", |extended| {
        vec![
            ("mar_fast", extended.mar_fast.clone()),
            ("mar_slow", extended.mar_slow.clone()),
            ("mar_ratio", extended.mar_ratio.clone()),
        ]
    });
}
#[test]
fn keltner_row_contract() {
    assert_extended_indicator("keltner", |extended| {
        vec![
            ("keltner_upper", extended.keltner_upper.clone()),
            ("keltner_lower", extended.keltner_lower.clone()),
            ("keltner_position", extended.keltner_position.clone()),
        ]
    });
}
#[test]
fn donchian_row_contract() {
    assert_extended_indicator("donchian", |extended| {
        vec![
            ("donchian_upper", extended.donchian_upper.clone()),
            ("donchian_lower", extended.donchian_lower.clone()),
            ("donchian_position", extended.donchian_position.clone()),
        ]
    });
}
#[test]
fn swing_structure_row_contract() {
    assert_extended_indicator("swing_structure", |extended| {
        vec![
            ("structure_state", extended.structure_state.clone()),
            ("last_pivot_high", extended.last_pivot_high.clone()),
            ("last_pivot_low", extended.last_pivot_low.clone()),
        ]
    });
}
#[test]
fn level_strength_row_contract() {
    assert_extended_indicator("level_strength", |extended| {
        vec![
            ("level_touches", extended.level_touches.clone()),
            ("level_age", extended.level_age.clone()),
        ]
    });
}
#[test]
fn aroon_row_contract() {
    assert_extended_indicator("aroon", |extended| {
        vec![
            ("aroon_up", extended.aroon_up.clone()),
            ("aroon_down", extended.aroon_down.clone()),
            ("aroon_osc", extended.aroon_osc.clone()),
        ]
    });
}
#[test]
fn bos_choch_row_contract() {
    // BOS and CHOCH are event-only rows; the fixture proves they are reachable
    // and the prefix check proves they never reach an earlier bar.
    let candles = load_candles();
    let full = extended_events(&candles);
    assert!(
        full.iter()
            .any(|event| event.event_code == codes::LEVEL_BOS),
        "the fixture has no break of structure"
    );
    assert!(
        full.iter()
            .any(|event| event.event_code == codes::LEVEL_CHOCH),
        "the fixture has no change of character"
    );
    assert_eq!(
        full,
        extended_events(&candles),
        "bos_choch is not deterministic"
    );
    for cutoff in [61, 131, 201] {
        let prefix = extended_events(&candles[..cutoff]);
        let expected: Vec<_> = full
            .iter()
            .filter(|event| {
                matches!(event.event_code, codes::LEVEL_BOS | codes::LEVEL_CHOCH)
                    && event.available_bar_index < cutoff
            })
            .copied()
            .collect();
        let actual: Vec<_> = prefix
            .into_iter()
            .filter(|event| matches!(event.event_code, codes::LEVEL_BOS | codes::LEVEL_CHOCH))
            .collect();
        assert_eq!(actual, expected, "bos_choch changed at prefix {cutoff}");
    }
    assert!(extended_events(&[]).is_empty());
    assert!(
        extended_events(&candles[..1])
            .iter()
            .all(|event| !matches!(event.event_code, codes::LEVEL_BOS | codes::LEVEL_CHOCH))
    );
}
fn extended_events(candles: &[Candle]) -> Vec<quantrule_model::events::EventRecord> {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    let extended = ExtendedReadings::compute(candles, &readings, &ExtendedConfig::DEFAULT);
    ExtendedEventSeries::compute(
        candles,
        &readings,
        &extended,
        &ExtendedEventConfig::new(std::num::NonZeroU64::new(300).expect("a non-zero timeframe")),
    )
    .events()
    .to_vec()
}
#[test]
fn candle_anatomy_row_contract() {
    assert_extended_indicator("candle_anatomy", |extended| {
        vec![
            ("body_ratio", extended.body_ratio.clone()),
            ("upper_wick_ratio", extended.upper_wick_ratio.clone()),
            ("lower_wick_ratio", extended.lower_wick_ratio.clone()),
            ("close_position", extended.close_position.clone()),
        ]
    });
}
#[test]
fn candle_pattern_row_contract() {
    assert_extended_indicator("candle_pattern", |extended| {
        vec![
            ("pattern_code", extended.pattern_code.clone()),
            ("pattern_direction", extended.pattern_direction.clone()),
        ]
    });
}
#[test]
fn gap_row_contract() {
    assert_extended_indicator("gap", |extended| {
        vec![
            ("gap_atr", extended.gap_atr.clone()),
            ("gap_filled", extended.gap_filled.clone()),
        ]
    });
}
#[test]
fn path_efficiency_row_contract() {
    assert_extended_indicator("path_efficiency", |extended| {
        vec![("path_efficiency", extended.path_efficiency.clone())]
    });
}
#[test]
fn direction_changes_row_contract() {
    assert_extended_indicator("direction_changes", |extended| {
        vec![("direction_changes", extended.direction_changes.clone())]
    });
}
#[test]
fn bars_since_extreme_row_contract() {
    assert_extended_indicator("bars_since_extreme", |extended| {
        vec![
            ("bars_since_high", extended.bars_since_high.clone()),
            ("bars_since_low", extended.bars_since_low.clone()),
        ]
    });
}
#[test]
fn drawdown_atr_row_contract() {
    assert_extended_indicator("drawdown_atr", |extended| {
        vec![("drawdown_atr", extended.drawdown_atr.clone())]
    });
}
#[test]
fn range_position_row_contract() {
    assert_extended_indicator("range_position", |extended| {
        vec![("range_position", extended.range_position.clone())]
    });
}
#[test]
fn pivot_sequence_availability_starts_at_two_confirmed_pivots() {
    let candles = load_candles();
    let extended = compute(&candles);
    assert!(extended.lower_high_count.get(28).is_none());
    assert!(extended.lower_high_count.get(29).is_some());
}
#[test]
fn fibonacci_availability_starts_at_both_confirmed_anchors() {
    let candles = load_candles();
    let extended = compute(&candles);
    assert!(extended.fib_direction.get(19).is_none());
    assert!(extended.fib_direction.get(20).is_some());
}
#[test]
fn horizontal_band_availability_starts_at_two_confirmed_levels() {
    let candles = load_candles();
    let extended = compute(&candles);
    assert!(extended.band_upper.get(36).is_none());
    assert!(extended.band_upper.get(37).is_some());
}
#[test]
fn pivot_sequence_row_contract() {
    assert_extended_indicator("pivot_sequence", |extended| {
        vec![
            ("lower_high_count", extended.lower_high_count.clone()),
            ("lower_low_count", extended.lower_low_count.clone()),
            ("higher_high_count", extended.higher_high_count.clone()),
            ("higher_low_count", extended.higher_low_count.clone()),
        ]
    });
}
#[test]
fn fibonacci_row_contract() {
    assert_extended_indicator("fibonacci", |extended| {
        columns![
            extended;
            fib_direction, fib_low, fib_high, fib_236, fib_382, fib_500, fib_618, fib_786,
            fib_position, fib_nearest_ratio, fib_nearest_atr, fib_leg_state, fib_leg_age_bars,
            fib_origin, fib_1272, fib_1618, fib_2618, fib_nearest_extension_ratio,
            fib_nearest_extension_atr, fib_secondary_direction, fib_secondary_low,
            fib_secondary_high, fib_secondary_236, fib_secondary_382, fib_secondary_500,
            fib_secondary_618, fib_secondary_786, fib_secondary_position,
            fib_secondary_nearest_ratio, fib_confluence_price, fib_confluence_count,
            fib_confluence_distance_atr,
        ]
    });
}
#[test]
fn horizontal_band_row_contract() {
    assert_extended_indicator("horizontal_band", |extended| {
        vec![
            ("band_upper", extended.band_upper.clone()),
            ("band_lower", extended.band_lower.clone()),
            ("band_center", extended.band_center.clone()),
            ("band_touches", extended.band_touches.clone()),
            ("band_age", extended.band_age.clone()),
            ("band_width_atr", extended.band_width_atr.clone()),
            ("band_position", extended.band_position.clone()),
        ]
    });
}
#[test]
fn momentum_row_contract() {
    assert_extended_indicator("momentum", |readings| {
        vec![
            ("roc", readings.roc.clone()),
            ("momentum_atr", readings.momentum_atr.clone()),
            ("momentum_atr_slope", readings.momentum_atr_slope.clone()),
        ]
    });
}
#[test]
fn volatility_asymmetry_row_contract() {
    assert_extended_indicator("volatility_asymmetry", |readings| {
        vec![
            ("upside_share", readings.upside_share.clone()),
            (
                "volatility_asymmetry",
                readings.volatility_asymmetry.clone(),
            ),
        ]
    });
}
#[test]
fn downside_risk_row_contract() {
    assert_extended_indicator("downside_risk", |readings| {
        vec![
            ("downside_risk", readings.downside_risk.clone()),
            ("risk_regime", readings.risk_regime.clone()),
        ]
    });
}
#[test]
fn supertrend_row_contract() {
    assert_extended_indicator("supertrend", |readings| {
        vec![
            ("supertrend", readings.supertrend.clone()),
            (
                "supertrend_direction",
                readings.supertrend_direction.clone(),
            ),
        ]
    });
}
#[test]
fn ichimoku_row_contract() {
    assert_extended_indicator("ichimoku", |readings| {
        vec![
            ("ichimoku_tenkan", readings.ichimoku_tenkan.clone()),
            ("ichimoku_kijun", readings.ichimoku_kijun.clone()),
            (
                "ichimoku_cloud_upper",
                readings.ichimoku_cloud_upper.clone(),
            ),
            (
                "ichimoku_cloud_lower",
                readings.ichimoku_cloud_lower.clone(),
            ),
        ]
    });
}
#[test]
fn bollinger_bands_row_contract() {
    assert_extended_indicator("bollinger_bands", |readings| {
        vec![
            ("bollinger_middle", readings.bollinger_middle.clone()),
            ("bollinger_upper", readings.bollinger_upper.clone()),
            ("bollinger_lower", readings.bollinger_lower.clone()),
            ("bollinger_bandwidth", readings.bollinger_bandwidth.clone()),
        ]
    });
}
#[test]
fn chaikin_volatility_row_contract() {
    assert_extended_indicator("chaikin_volatility", |readings| {
        vec![("chaikin_volatility", readings.chaikin_volatility.clone())]
    });
}
fn compute_domain(
    candles: &[Candle],
) -> (ExtendedReadings, quantrule_model::sessions::SessionReadings) {
    let readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    let extended = ExtendedReadings::compute(candles, &readings, &ExtendedConfig::DEFAULT);
    let sessions = quantrule_model::sessions::SessionReadings::compute(
        candles,
        &readings,
        &quantrule_model::sessions::SessionConfig::utc(),
    );
    (extended, sessions)
}
fn assert_domain_indicator(
    id: &str,
    columns: impl Fn(&ExtendedReadings, &quantrule_model::sessions::SessionReadings) -> Columns,
) {
    let candles = load_candles();
    let fixture = load_fixture(include_str!("fixtures/extended_domain_readings_golden.csv"));
    assert_eq!(fixture.rows.len(), candles.len(), "{id} fixture length");
    let (extended, sessions) = compute_domain(&candles);
    let full = columns(&extended, &sessions);
    for (name, series) in &full {
        let column = fixture.column(name);
        assert_column(series, &fixture, column, &format!("{id}.{name}"));
    }
    let (again_extended, again_sessions) = compute_domain(&candles);
    let again = columns(&again_extended, &again_sessions);
    for ((name, series), (_, again_series)) in full.iter().zip(&again) {
        for bar in 0..series.len() {
            assert_series_bits(again_series, series, &format!("{id}.{name}"), bar);
        }
    }
    let (prefix_extended, prefix_sessions) = compute_domain(&candles[..CUTOFF]);
    let prefix = columns(&prefix_extended, &prefix_sessions);
    for ((name, series), (_, prefix_series)) in full.iter().zip(&prefix) {
        for bar in 0..CUTOFF {
            assert_series_bits(prefix_series, series, &format!("{id}.{name} prefix"), bar);
        }
    }
    let (empty_extended, empty_sessions) = compute_domain(&[]);
    let single = compute_domain(&candles[..1]);
    let short = compute_domain(&candles[..10]);
    let empty = columns(&empty_extended, &empty_sessions);
    let single_cols = columns(&single.0, &single.1);
    let short_cols = columns(&short.0, &short.1);
    for (((name, series), (_, empty_series)), ((_, single_series), (_, short_series))) in full
        .iter()
        .zip(&empty)
        .zip(single_cols.iter().zip(&short_cols))
    {
        assert_eq!(empty_series.len(), 0, "{id}.{name} empty");
        assert_eq!(single_series.len(), 1, "{id}.{name} single");
        assert_eq!(short_series.len(), 10, "{id}.{name} short");
        assert_eq!(series.len(), candles.len(), "{id}.{name} full");
    }
}
#[test]
#[ignore = "regenerates the domain readings fixture deliberately"]
fn regenerate_domain_readings_fixture() {
    const HEADER: &str = "bar,stochastic_k,stochastic_d,cci,tsi,historical_extreme_range_ratio,adverse_close_streak,anchored_vwap,rvol_time_of_day,high_activity_limited_progress_flag,high_activity_limited_progress_direction,force_index,chaikin_oscillator,close_location_volume_pressure,price_impact_proxy,volume_per_range,confirmed_pivot_rejection,chart_pattern_code,chart_pattern_direction,equal_highs_lows_flag,equal_highs_lows_level,measured_move_target,measured_move_target_state,run_length,pullback_depth,bar_overlap_ratio,range_compression_ratio,choppiness_index,time_of_day_baseline,session_opening_gap,session_overlap,opening_range_extension,calendar_seasonality_baseline";
    let candles = load_candles();
    let (extended, sessions) = compute_domain(&candles);
    let optional = |value: Option<f64>| value.map(|value| value.to_string()).unwrap_or_default();
    let mut csv = String::from(HEADER);
    csv.push('\n');
    for bar in 0..candles.len() {
        let values = [
            bar.to_string(),
            optional(extended.stochastic_k.get(bar)),
            optional(extended.stochastic_d.get(bar)),
            optional(extended.cci.get(bar)),
            optional(extended.tsi.get(bar)),
            optional(extended.historical_extreme_range_ratio.get(bar)),
            optional(extended.adverse_close_streak.get(bar)),
            optional(extended.anchored_vwap.get(bar)),
            optional(extended.rvol_time_of_day.get(bar)),
            optional(extended.high_activity_limited_progress_flag.get(bar)),
            optional(extended.high_activity_limited_progress_direction.get(bar)),
            optional(extended.force_index.get(bar)),
            optional(extended.chaikin_oscillator.get(bar)),
            optional(extended.close_location_volume_pressure.get(bar)),
            optional(extended.price_impact_proxy.get(bar)),
            optional(extended.volume_per_range.get(bar)),
            optional(extended.confirmed_pivot_rejection.get(bar)),
            optional(extended.chart_pattern_code.get(bar)),
            optional(extended.chart_pattern_direction.get(bar)),
            optional(extended.equal_highs_lows_flag.get(bar)),
            optional(extended.equal_highs_lows_level.get(bar)),
            optional(extended.measured_move_target.get(bar)),
            optional(extended.measured_move_target_state.get(bar)),
            optional(extended.run_length.get(bar)),
            optional(extended.pullback_depth.get(bar)),
            optional(extended.bar_overlap_ratio.get(bar)),
            optional(extended.range_compression_ratio.get(bar)),
            optional(extended.choppiness_index.get(bar)),
            optional(sessions.time_of_day_baseline.get(bar)),
            optional(sessions.session_opening_gap.get(bar)),
            optional(sessions.session_overlap.get(bar)),
            optional(sessions.opening_range_extension.get(bar)),
            optional(sessions.calendar_seasonality_baseline.get(bar)),
        ];
        csv.push_str(&values.join(","));
        csv.push('\n');
    }
    std::fs::write(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/extended_domain_readings_golden.csv"
        ),
        csv,
    )
    .expect("the domain readings fixture is writable");
}
#[test]
fn stochastic_row_contract() {
    assert_domain_indicator("stochastic", |e, _| {
        vec![
            ("stochastic_k", e.stochastic_k.clone()),
            ("stochastic_d", e.stochastic_d.clone()),
        ]
    });
}
#[test]
fn cci_row_contract() {
    assert_domain_indicator("cci", |e, _| vec![("cci", e.cci.clone())]);
}
#[test]
fn tsi_row_contract() {
    assert_domain_indicator("tsi", |e, _| vec![("tsi", e.tsi.clone())]);
}
#[test]
fn historical_extreme_range_ratio_row_contract() {
    assert_domain_indicator("historical_extreme_range_ratio", |e, _| {
        vec![(
            "historical_extreme_range_ratio",
            e.historical_extreme_range_ratio.clone(),
        )]
    });
}
#[test]
fn adverse_close_streak_row_contract() {
    assert_domain_indicator("adverse_close_streak", |e, _| {
        vec![("adverse_close_streak", e.adverse_close_streak.clone())]
    });
}
#[test]
fn anchored_vwap_row_contract() {
    assert_domain_indicator("anchored_vwap", |e, _| {
        vec![("anchored_vwap", e.anchored_vwap.clone())]
    });
}
#[test]
fn rvol_time_of_day_row_contract() {
    assert_domain_indicator("rvol_time_of_day", |e, _| {
        vec![("rvol_time_of_day", e.rvol_time_of_day.clone())]
    });
}
#[test]
fn high_activity_limited_progress_row_contract() {
    assert_domain_indicator("high_activity_limited_progress", |e, _| {
        vec![
            (
                "high_activity_limited_progress_flag",
                e.high_activity_limited_progress_flag.clone(),
            ),
            (
                "high_activity_limited_progress_direction",
                e.high_activity_limited_progress_direction.clone(),
            ),
        ]
    });
}
#[test]
fn force_index_row_contract() {
    assert_domain_indicator("force_index", |e, _| {
        vec![("force_index", e.force_index.clone())]
    });
}
#[test]
fn chaikin_oscillator_row_contract() {
    assert_domain_indicator("chaikin_oscillator", |e, _| {
        vec![("chaikin_oscillator", e.chaikin_oscillator.clone())]
    });
}

#[test]
fn chaikin_oscillator_zero_range_bars_publish_null() {
    let bar = |index: u64, high: f64, low: f64, close: f64, volume: Option<f64>| {
        Candle::new(index, index as i64 * 60, close, high, low, close, volume)
            .expect("valid chaikin bar")
    };
    let ranged = |index: u64| {
        let base = 100.0 + index as f64 * 0.1;
        bar(index, base + 1.0, base - 1.0, base, Some(10.0))
    };
    let mut candles: Vec<Candle> = (0..12).map(ranged).collect();
    candles.push(bar(12, 101.2, 101.2, 101.2, Some(10.0)));
    candles.extend((13..20).map(ranged));
    let mid = compute(&candles);
    assert!(mid.chaikin_oscillator.get(11).is_some());
    assert!(
        mid.chaikin_oscillator.values()[12..]
            .iter()
            .all(Option::is_none)
    );
    assert!(
        mid.chaikin_oscillator
            .values()
            .iter()
            .flatten()
            .all(|value| value.is_finite())
    );

    let mut first = vec![bar(0, 100.0, 100.0, 100.0, Some(10.0))];
    first.extend((1..20).map(ranged));
    assert!(
        compute(&first)
            .chaikin_oscillator
            .values()
            .iter()
            .all(Option::is_none)
    );
}
#[test]
fn close_location_volume_pressure_row_contract() {
    assert_domain_indicator("close_location_volume_pressure", |e, _| {
        vec![(
            "close_location_volume_pressure",
            e.close_location_volume_pressure.clone(),
        )]
    });
}
#[test]
fn price_impact_proxy_row_contract() {
    assert_domain_indicator("price_impact_proxy", |e, _| {
        vec![("price_impact_proxy", e.price_impact_proxy.clone())]
    });
}
#[test]
fn volume_per_range_row_contract() {
    assert_domain_indicator("volume_per_range", |e, _| {
        vec![("volume_per_range", e.volume_per_range.clone())]
    });
}
#[test]
fn confirmed_pivot_rejection_row_contract() {
    assert_domain_indicator("confirmed_pivot_rejection", |e, _| {
        vec![(
            "confirmed_pivot_rejection",
            e.confirmed_pivot_rejection.clone(),
        )]
    });
}
#[test]
fn chart_pattern_row_contract() {
    assert_domain_indicator("chart_pattern", |e, _| {
        vec![
            ("chart_pattern_code", e.chart_pattern_code.clone()),
            ("chart_pattern_direction", e.chart_pattern_direction.clone()),
        ]
    });
}
#[test]
fn equal_highs_lows_row_contract() {
    assert_domain_indicator("equal_highs_lows", |e, _| {
        vec![
            ("equal_highs_lows_flag", e.equal_highs_lows_flag.clone()),
            ("equal_highs_lows_level", e.equal_highs_lows_level.clone()),
        ]
    });
}
#[test]
fn measured_move_targets_row_contract() {
    assert_domain_indicator("measured_move_targets", |e, _| {
        vec![
            ("measured_move_target", e.measured_move_target.clone()),
            (
                "measured_move_target_state",
                e.measured_move_target_state.clone(),
            ),
        ]
    });
}
#[test]
fn run_length_row_contract() {
    assert_domain_indicator("run_length", |e, _| {
        vec![("run_length", e.run_length.clone())]
    });
}
#[test]
fn pullback_depth_row_contract() {
    assert_domain_indicator("pullback_depth", |e, _| {
        vec![("pullback_depth", e.pullback_depth.clone())]
    });
}
#[test]
fn bar_overlap_ratio_row_contract() {
    assert_domain_indicator("bar_overlap_ratio", |e, _| {
        vec![("bar_overlap_ratio", e.bar_overlap_ratio.clone())]
    });
}
#[test]
fn range_compression_ratio_row_contract() {
    assert_domain_indicator("range_compression_ratio", |e, _| {
        vec![("range_compression_ratio", e.range_compression_ratio.clone())]
    });
}
#[test]
fn choppiness_index_row_contract() {
    assert_domain_indicator("choppiness_index", |e, _| {
        vec![("choppiness_index", e.choppiness_index.clone())]
    });
}
#[test]
fn choppiness_index_starts_at_registry_availability() {
    let candles = load_candles();
    let (extended, _) = compute_domain(&candles);
    for bar in 0..13 {
        assert!(
            extended.choppiness_index.get(bar).is_none(),
            "choppiness_index must be unavailable at bar {bar}"
        );
    }
    for bar in 13..=19 {
        assert!(
            extended.choppiness_index.get(bar).is_some(),
            "choppiness_index must be available at bar {bar}"
        );
    }
}
#[test]
fn time_of_day_baseline_row_contract() {
    assert_domain_indicator("time_of_day_baseline", |_, s| {
        vec![("time_of_day_baseline", s.time_of_day_baseline.clone())]
    });
}
#[test]
fn session_opening_gap_row_contract() {
    assert_domain_indicator("session_opening_gap", |_, s| {
        vec![("session_opening_gap", s.session_opening_gap.clone())]
    });
}
#[test]
fn session_overlap_row_contract() {
    assert_domain_indicator("session_overlap", |_, s| {
        vec![("session_overlap", s.session_overlap.clone())]
    });
}
#[test]
fn opening_range_extension_row_contract() {
    assert_domain_indicator("opening_range_extension", |_, s| {
        vec![("opening_range_extension", s.opening_range_extension.clone())]
    });
}
#[test]
fn opening_range_extension_waits_for_the_opening_range() {
    use quantrule_model::readings::ReadingSeries;
    use quantrule_model::sessions::{SessionConfig, SessionReadings};
    let base = 1_704_067_200_i64;
    let candles = vec![
        Candle::new(0, base, 100.0, 101.0, 99.0, 100.0, Some(10.0)).expect("candle"),
        Candle::new(1, base + 3_600, 100.0, 102.0, 100.0, 101.0, Some(10.0)).expect("candle"),
        Candle::new(2, base + 7_200, 103.0, 106.0, 102.0, 105.0, Some(10.0)).expect("candle"),
        Candle::new(3, base + 10_800, 105.0, 106.0, 104.0, 105.0, Some(10.0)).expect("candle"),
    ];
    let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
    readings.atr14 = ReadingSeries::new(vec![Some(1.0); candles.len()]);
    let sessions = SessionReadings::compute(&candles, &readings, &SessionConfig::utc());
    assert_eq!(sessions.session_age.get(0), Some(0.0));
    assert_eq!(sessions.opening_range_extension.get(0), None);
    assert_eq!(sessions.session_age.get(1), Some(1.0));
    assert_eq!(sessions.opening_range_extension.get(1), None);
    assert_eq!(sessions.session_age.get(2), Some(2.0));
    let extension = sessions
        .opening_range_extension
        .get(2)
        .expect("the extension at the documented availability bar");
    assert!((extension - 3.0).abs() < 1e-12, "extension = {extension}");
}
#[test]
fn calendar_seasonality_baseline_row_contract() {
    assert_domain_indicator("calendar_seasonality_baseline", |_, s| {
        vec![(
            "calendar_seasonality_baseline",
            s.calendar_seasonality_baseline.clone(),
        )]
    });
}
