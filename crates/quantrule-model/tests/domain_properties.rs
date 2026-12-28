//! Deterministic property checks for the domain-model readings and events.
//!
//! These tests exercise the whole domain reading surface, causal prefixes,
//! finite-value invariants, event ordering, and determinism without a
//! randomized framework. They are cited as property evidence for every active
//! indicator and event in `docs/registry/verification.json`.

use quantrule_data::Candle;
use quantrule_model::events::extended::{ExtendedEventConfig, ExtendedEventSeries};
use quantrule_model::panel::{PanelConfig, PanelInstrument, PanelReadings};
use quantrule_model::readings::{ExtendedConfig, ExtendedReadings, ReadingSeries, Readings};
use quantrule_model::sessions::{SessionConfig, SessionReadings};
use std::num::NonZeroU64;

fn candles(len: usize) -> Vec<Candle> {
    (0..len)
        .map(|index| {
            let i = index as f64;
            let base = 100.0 + i * 0.07 + (i * 0.31).sin() * 2.0 + (i * 0.11).cos() * 0.7;
            let open = base - 0.15;
            let close = base + 0.2 * ((index % 5) as f64 - 2.0) * 0.1;
            let high = open.max(close) + 0.65 + 0.15 * ((index % 3) as f64);
            let low = open.min(close) - 0.55 - 0.1 * ((index % 4) as f64);
            let volume = if index % 17 == 0 {
                0.0
            } else {
                10.0 + 3.0 * ((index % 7) as f64)
            };
            Candle::new(
                index as u64,
                index as i64 * 3_600,
                open,
                high,
                low,
                close,
                Some(volume),
            )
            .expect("property candle is valid")
        })
        .collect()
}

fn base_pairs(v: &Readings) -> Vec<(&'static str, &ReadingSeries)> {
    vec![
        ("ema20", &v.ema20),
        ("ema50", &v.ema50),
        ("ema200", &v.ema200),
        ("rsi14", &v.rsi14),
        ("atr14", &v.atr14),
        ("rvol20", &v.rvol20),
    ]
}

fn extended_pairs(v: &ExtendedReadings) -> Vec<(&'static str, &ReadingSeries)> {
    vec![
        ("vwap", &v.vwap),
        ("vwap_distance_atr", &v.vwap_distance_atr),
        ("vwap_slope", &v.vwap_slope),
        ("vwap_band_upper", &v.vwap_band_upper),
        ("vwap_band_lower", &v.vwap_band_lower),
        ("poc", &v.poc),
        ("vah", &v.vah),
        ("val", &v.val),
        ("poc_distance_atr", &v.poc_distance_atr),
        ("va_position", &v.va_position),
        ("profile_skew", &v.profile_skew),
        ("profile_concentration", &v.profile_concentration),
        ("poc_migration", &v.poc_migration),
        ("profile_hvn_nearest", &v.profile_hvn_nearest),
        ("profile_lvn_nearest", &v.profile_lvn_nearest),
        ("profile_hvn_count", &v.profile_hvn_count),
        ("profile_lvn_count", &v.profile_lvn_count),
        ("session_profile_poc", &v.session_profile_poc),
        ("session_profile_vah", &v.session_profile_vah),
        ("session_profile_val", &v.session_profile_val),
        (
            "session_profile_va_position",
            &v.session_profile_va_position,
        ),
        (
            "session_profile_poc_distance_atr",
            &v.session_profile_poc_distance_atr,
        ),
        (
            "session_profile_poc_migration",
            &v.session_profile_poc_migration,
        ),
        ("session_profile_ready", &v.session_profile_ready),
        ("composite_poc", &v.composite_poc),
        ("composite_vah", &v.composite_vah),
        ("composite_val", &v.composite_val),
        ("composite_va_position", &v.composite_va_position),
        ("composite_poc_distance_atr", &v.composite_poc_distance_atr),
        ("naked_poc_above", &v.naked_poc_above),
        ("naked_poc_below", &v.naked_poc_below),
        (
            "naked_poc_above_distance_atr",
            &v.naked_poc_above_distance_atr,
        ),
        (
            "naked_poc_below_distance_atr",
            &v.naked_poc_below_distance_atr,
        ),
        ("naked_poc_count", &v.naked_poc_count),
        ("balance_price", &v.balance_price),
        (
            "balance_price_displacement_atr",
            &v.balance_price_displacement_atr,
        ),
        (
            "balance_price_reclaim_signal",
            &v.balance_price_reclaim_signal,
        ),
        (
            "balance_price_migration_atr",
            &v.balance_price_migration_atr,
        ),
        (
            "balance_price_compression_atr",
            &v.balance_price_compression_atr,
        ),
        (
            "abs_balance_price_displacement_atr",
            &v.abs_balance_price_displacement_atr,
        ),
        (
            "balance_price_upper_stretch_atr",
            &v.balance_price_upper_stretch_atr,
        ),
        ("balance_price_poc_relation", &v.balance_price_poc_relation),
        ("rvol_fast", &v.rvol_fast),
        ("rvol_slow", &v.rvol_slow),
        ("rvol_ratio", &v.rvol_ratio),
        ("volume_oscillator", &v.volume_oscillator),
        ("climax_flag", &v.climax_flag),
        ("climax_direction", &v.climax_direction),
        ("climax_strength", &v.climax_strength),
        ("absorption_flag", &v.absorption_flag),
        ("absorption_direction", &v.absorption_direction),
        ("absorption_strength", &v.absorption_strength),
        ("obv", &v.obv),
        ("obv_ma", &v.obv_ma),
        ("obv_slope", &v.obv_slope),
        ("cmf", &v.cmf),
        ("cmf_slope", &v.cmf_slope),
        ("mfi", &v.mfi),
        ("ad_line", &v.ad_line),
        ("ad_ma", &v.ad_ma),
        ("atr_ratio", &v.atr_ratio),
        ("atr_slope", &v.atr_slope),
        ("vol_regime", &v.vol_regime),
        ("range_expansion", &v.range_expansion),
        ("mar_fast", &v.mar_fast),
        ("mar_slow", &v.mar_slow),
        ("mar_ratio", &v.mar_ratio),
        ("keltner_upper", &v.keltner_upper),
        ("keltner_lower", &v.keltner_lower),
        ("keltner_position", &v.keltner_position),
        ("donchian_upper", &v.donchian_upper),
        ("donchian_lower", &v.donchian_lower),
        ("donchian_position", &v.donchian_position),
        ("structure_state", &v.structure_state),
        ("lower_high_count", &v.lower_high_count),
        ("lower_low_count", &v.lower_low_count),
        ("higher_high_count", &v.higher_high_count),
        ("higher_low_count", &v.higher_low_count),
        ("fib_direction", &v.fib_direction),
        ("fib_low", &v.fib_low),
        ("fib_high", &v.fib_high),
        ("fib_236", &v.fib_236),
        ("fib_382", &v.fib_382),
        ("fib_500", &v.fib_500),
        ("fib_618", &v.fib_618),
        ("fib_786", &v.fib_786),
        ("fib_position", &v.fib_position),
        ("fib_nearest_ratio", &v.fib_nearest_ratio),
        ("fib_nearest_atr", &v.fib_nearest_atr),
        ("fib_leg_state", &v.fib_leg_state),
        ("fib_leg_age_bars", &v.fib_leg_age_bars),
        ("fib_origin", &v.fib_origin),
        ("fib_1272", &v.fib_1272),
        ("fib_1618", &v.fib_1618),
        ("fib_2618", &v.fib_2618),
        (
            "fib_nearest_extension_ratio",
            &v.fib_nearest_extension_ratio,
        ),
        ("fib_nearest_extension_atr", &v.fib_nearest_extension_atr),
        ("fib_secondary_direction", &v.fib_secondary_direction),
        ("fib_secondary_low", &v.fib_secondary_low),
        ("fib_secondary_high", &v.fib_secondary_high),
        ("fib_secondary_236", &v.fib_secondary_236),
        ("fib_secondary_382", &v.fib_secondary_382),
        ("fib_secondary_500", &v.fib_secondary_500),
        ("fib_secondary_618", &v.fib_secondary_618),
        ("fib_secondary_786", &v.fib_secondary_786),
        ("fib_secondary_position", &v.fib_secondary_position),
        (
            "fib_secondary_nearest_ratio",
            &v.fib_secondary_nearest_ratio,
        ),
        ("fib_confluence_price", &v.fib_confluence_price),
        ("fib_confluence_count", &v.fib_confluence_count),
        (
            "fib_confluence_distance_atr",
            &v.fib_confluence_distance_atr,
        ),
        ("band_upper", &v.band_upper),
        ("band_lower", &v.band_lower),
        ("band_center", &v.band_center),
        ("band_touches", &v.band_touches),
        ("band_age", &v.band_age),
        ("band_width_atr", &v.band_width_atr),
        ("band_position", &v.band_position),
        ("last_pivot_high", &v.last_pivot_high),
        ("last_pivot_low", &v.last_pivot_low),
        ("level_touches", &v.level_touches),
        ("level_age", &v.level_age),
        ("aroon_up", &v.aroon_up),
        ("aroon_down", &v.aroon_down),
        ("aroon_osc", &v.aroon_osc),
        ("body_ratio", &v.body_ratio),
        ("upper_wick_ratio", &v.upper_wick_ratio),
        ("lower_wick_ratio", &v.lower_wick_ratio),
        ("close_position", &v.close_position),
        ("pattern_code", &v.pattern_code),
        ("pattern_direction", &v.pattern_direction),
        ("gap_atr", &v.gap_atr),
        ("gap_filled", &v.gap_filled),
        ("path_efficiency", &v.path_efficiency),
        ("direction_changes", &v.direction_changes),
        ("bars_since_high", &v.bars_since_high),
        ("bars_since_low", &v.bars_since_low),
        ("drawdown_atr", &v.drawdown_atr),
        ("range_position", &v.range_position),
        ("roc", &v.roc),
        ("momentum_atr", &v.momentum_atr),
        ("momentum_atr_slope", &v.momentum_atr_slope),
        ("upside_share", &v.upside_share),
        ("volatility_asymmetry", &v.volatility_asymmetry),
        ("downside_risk", &v.downside_risk),
        ("risk_regime", &v.risk_regime),
        ("supertrend", &v.supertrend),
        ("supertrend_direction", &v.supertrend_direction),
        ("ichimoku_tenkan", &v.ichimoku_tenkan),
        ("ichimoku_kijun", &v.ichimoku_kijun),
        ("ichimoku_cloud_upper", &v.ichimoku_cloud_upper),
        ("ichimoku_cloud_lower", &v.ichimoku_cloud_lower),
        ("bollinger_middle", &v.bollinger_middle),
        ("bollinger_upper", &v.bollinger_upper),
        ("bollinger_lower", &v.bollinger_lower),
        ("bollinger_bandwidth", &v.bollinger_bandwidth),
        ("chaikin_volatility", &v.chaikin_volatility),
        ("stochastic_k", &v.stochastic_k),
        ("stochastic_d", &v.stochastic_d),
        ("cci", &v.cci),
        ("tsi", &v.tsi),
        ("force_index", &v.force_index),
        ("chaikin_oscillator", &v.chaikin_oscillator),
        (
            "historical_extreme_range_ratio",
            &v.historical_extreme_range_ratio,
        ),
        ("adverse_close_streak", &v.adverse_close_streak),
        ("anchored_vwap", &v.anchored_vwap),
        ("rvol_time_of_day", &v.rvol_time_of_day),
        (
            "close_location_volume_pressure",
            &v.close_location_volume_pressure,
        ),
        ("price_impact_proxy", &v.price_impact_proxy),
        ("volume_per_range", &v.volume_per_range),
        ("confirmed_pivot_rejection", &v.confirmed_pivot_rejection),
        ("equal_highs_lows_flag", &v.equal_highs_lows_flag),
        ("equal_highs_lows_level", &v.equal_highs_lows_level),
        ("measured_move_target", &v.measured_move_target),
        ("measured_move_target_state", &v.measured_move_target_state),
        ("chart_pattern_code", &v.chart_pattern_code),
        ("chart_pattern_direction", &v.chart_pattern_direction),
        (
            "high_activity_limited_progress_flag",
            &v.high_activity_limited_progress_flag,
        ),
        (
            "high_activity_limited_progress_direction",
            &v.high_activity_limited_progress_direction,
        ),
        ("run_length", &v.run_length),
        ("pullback_depth", &v.pullback_depth),
        ("bar_overlap_ratio", &v.bar_overlap_ratio),
        ("range_compression_ratio", &v.range_compression_ratio),
        ("choppiness_index", &v.choppiness_index),
    ]
}

fn session_pairs(v: &SessionReadings) -> Vec<(&'static str, &ReadingSeries)> {
    vec![
        ("session_code", &v.session_code),
        ("session_age", &v.session_age),
        ("opening_range_high", &v.opening_range_high),
        ("opening_range_low", &v.opening_range_low),
        ("opening_range_atr", &v.opening_range_atr),
        ("session_range_atr", &v.session_range_atr),
        ("session_vwap", &v.session_vwap),
        ("overnight_return", &v.overnight_return),
        ("intraday_return", &v.intraday_return),
        ("calendar_bucket", &v.calendar_bucket),
        ("time_of_day_baseline", &v.time_of_day_baseline),
        ("session_opening_gap", &v.session_opening_gap),
        ("session_overlap", &v.session_overlap),
        ("opening_range_extension", &v.opening_range_extension),
        (
            "calendar_seasonality_baseline",
            &v.calendar_seasonality_baseline,
        ),
    ]
}

fn panel_pairs(
    v: &quantrule_model::panel::PanelInstrumentReadings,
) -> Vec<(&'static str, &[Option<f64>])> {
    vec![
        ("relative_strength", v.relative_strength.as_slice()),
        ("leader_return", v.leader_return.as_slice()),
        ("lead_lag", v.lead_lag.as_slice()),
        ("breadth", v.breadth.as_slice()),
        ("co_movement", v.co_movement.as_slice()),
        ("dispersion", v.dispersion.as_slice()),
        (
            "relative_strength_slope",
            v.relative_strength_slope.as_slice(),
        ),
        ("leadership_rotation", v.leadership_rotation.as_slice()),
        ("cross_asset_spread", v.cross_asset_spread.as_slice()),
    ]
}

fn assert_finite_and_len(pairs: &[(&str, &ReadingSeries)], len: usize) {
    for (name, series) in pairs {
        assert_eq!(series.values().len(), len, "{name} length for {len}");
        for value in series.values().iter().flatten() {
            assert!(value.is_finite(), "{name} is not finite: {value}");
        }
    }
}

#[test]
fn domain_readings_preserve_length_and_finiteness() {
    for len in [0usize, 1, 2, 9, 25, 60, 120] {
        let input = candles(len);
        let readings = Readings::compute(&input);
        let extended = ExtendedReadings::compute(&input, &readings, &ExtendedConfig::DEFAULT);
        let sessions = SessionReadings::compute(&input, &readings, &SessionConfig::utc());
        assert_finite_and_len(&base_pairs(&readings), len);
        assert_finite_and_len(&extended_pairs(&extended), len);
        assert_finite_and_len(&session_pairs(&sessions), len);
    }
    let input = candles(120);
    let btc = PanelInstrument {
        name: "BTCUSDT",
        candles: &input,
    };
    let eth_candles: Vec<Candle> = input
        .iter()
        .map(|candle| {
            let close = candle.close() * 1.01 + 0.1;
            Candle::new(
                candle.timestamp() as u64,
                candle.timestamp(),
                close,
                close + 1.0,
                close - 1.0,
                close,
                Some(10.0),
            )
            .expect("panel candle")
        })
        .collect();
    let eth = PanelInstrument {
        name: "ETHUSD",
        candles: &eth_candles,
    };
    let panel = PanelReadings::compute(&[btc, eth], &PanelConfig::DEFAULT);
    for readings in panel.instruments.values() {
        for (name, series) in panel_pairs(readings) {
            assert_eq!(series.len(), panel.timestamps.len(), "{name} panel length");
            for value in series.iter().flatten() {
                assert!(
                    value.is_finite(),
                    "{name} panel value is not finite: {value}"
                );
            }
        }
    }
}

#[test]
fn domain_readings_are_causal_and_deterministic() {
    let full_candles = candles(120);
    let full_readings = Readings::compute(&full_candles);
    let full_extended =
        ExtendedReadings::compute(&full_candles, &full_readings, &ExtendedConfig::DEFAULT);
    let full_sessions =
        SessionReadings::compute(&full_candles, &full_readings, &SessionConfig::utc());
    assert_eq!(
        full_extended,
        ExtendedReadings::compute(&full_candles, &full_readings, &ExtendedConfig::DEFAULT)
    );
    assert_eq!(
        full_sessions,
        SessionReadings::compute(&full_candles, &full_readings, &SessionConfig::utc())
    );
    for cutoff in [0usize, 1, 5, 20, 45, 80, 120] {
        let prefix_candles = &full_candles[..cutoff];
        let prefix_readings = Readings::compute(prefix_candles);
        let prefix_extended =
            ExtendedReadings::compute(prefix_candles, &prefix_readings, &ExtendedConfig::DEFAULT);
        let prefix_sessions =
            SessionReadings::compute(prefix_candles, &prefix_readings, &SessionConfig::utc());
        for ((name, full), (_, prefix)) in base_pairs(&full_readings)
            .into_iter()
            .zip(base_pairs(&prefix_readings))
        {
            assert_eq!(
                prefix.values(),
                &full.values()[..cutoff],
                "base {name} cutoff {cutoff}"
            );
        }
        for ((name, full), (_, prefix)) in extended_pairs(&full_extended)
            .into_iter()
            .zip(extended_pairs(&prefix_extended))
        {
            assert_eq!(
                prefix.values(),
                &full.values()[..cutoff],
                "extended {name} cutoff {cutoff}"
            );
        }
        for ((name, full), (_, prefix)) in session_pairs(&full_sessions)
            .into_iter()
            .zip(session_pairs(&prefix_sessions))
        {
            assert_eq!(
                prefix.values(),
                &full.values()[..cutoff],
                "session {name} cutoff {cutoff}"
            );
        }
    }
}

#[test]
fn domain_events_are_causal_ordered_and_deterministic() {
    let full_candles = candles(160);
    let full_readings = Readings::compute(&full_candles);
    let full_extended =
        ExtendedReadings::compute(&full_candles, &full_readings, &ExtendedConfig::DEFAULT);
    let timeframe = NonZeroU64::new(3_600).expect("positive timeframe");
    let config = ExtendedEventConfig::new(timeframe);
    let full = ExtendedEventSeries::compute(&full_candles, &full_readings, &full_extended, &config);
    assert_eq!(
        full.events(),
        ExtendedEventSeries::compute(&full_candles, &full_readings, &full_extended, &config)
            .events()
    );
    for event in full.events() {
        assert!(event.available_bar_index >= event.occurred_bar_index);
        assert!(event.available_bar_index < full_candles.len());
        assert!(event.occurred_bar_index < full_candles.len());
        assert!(event.primary_value.is_none_or(f64::is_finite));
        assert!(event.reference_value.is_none_or(f64::is_finite));
    }
    let ordered: Vec<_> = full
        .events()
        .iter()
        .map(|event| (event.available_bar_index, event.occurred_bar_index))
        .collect();
    let mut sorted = ordered.clone();
    sorted.sort();
    assert_eq!(ordered, sorted, "events must be ordered by availability");
    for cutoff in [0usize, 1, 5, 20, 45, 80, 120, 160] {
        let prefix_candles = &full_candles[..cutoff];
        let prefix_readings = Readings::compute(prefix_candles);
        let prefix_extended =
            ExtendedReadings::compute(prefix_candles, &prefix_readings, &ExtendedConfig::DEFAULT);
        let prefix = ExtendedEventSeries::compute(
            prefix_candles,
            &prefix_readings,
            &prefix_extended,
            &config,
        );
        let expected: Vec<_> = full
            .events()
            .iter()
            .filter(|event| event.available_bar_index < cutoff)
            .copied()
            .collect();
        assert_eq!(
            prefix.events(),
            expected.as_slice(),
            "event prefix cutoff {cutoff}"
        );
    }
}

#[test]
fn domain_events_handle_edge_cases() {
    let timeframe = NonZeroU64::new(3_600).expect("positive timeframe");
    let config = ExtendedEventConfig::new(timeframe);
    for input in [
        Vec::new(),
        candles(1),
        candles(9),
        vec![Candle::new(0, 0, 100.0, 100.0, 100.0, 100.0, Some(0.0)).expect("flat candle")],
    ] {
        let readings = Readings::compute(&input);
        let extended = ExtendedReadings::compute(&input, &readings, &ExtendedConfig::DEFAULT);
        let events = ExtendedEventSeries::compute(&input, &readings, &extended, &config);
        for event in events.events() {
            assert!(event.available_bar_index >= event.occurred_bar_index);
            assert!(event.available_bar_index < input.len().max(1));
        }
        let session = SessionReadings::compute(&input, &readings, &SessionConfig::utc());
        assert_finite_and_len(&session_pairs(&session), input.len());
    }
}
