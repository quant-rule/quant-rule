//! Event row evidence maps.

pub fn row_event_tests(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "signal.momentum_zero_cross" => Some(&[
            "events::extended::families::tests::momentum_zero_cross_row_contract",
            "events::extended::families::tests::price_core_events_are_causal_and_deterministic",
            "events::extended::families::tests::price_core_events_publish_registered_records",
        ]),
        "signal.momentum_threshold" => Some(&[
            "events::extended::families::tests::momentum_threshold_row_contract",
            "events::extended::families::tests::price_core_events_are_causal_and_deterministic",
            "events::extended::families::tests::price_core_events_publish_registered_records",
        ]),
        "signal.momentum_slope_flip" => Some(&[
            "events::extended::families::tests::momentum_slope_flip_row_contract",
            "events::extended::families::tests::price_core_events_are_causal_and_deterministic",
            "events::extended::families::tests::price_core_events_publish_registered_records",
        ]),
        "signal.volatility_asymmetry_high" => Some(&[
            "events::extended::families::tests::volatility_asymmetry_high_row_contract",
            "events::extended::families::tests::price_core_events_are_causal_and_deterministic",
            "events::extended::families::tests::price_core_events_publish_registered_records",
        ]),
        "signal.volatility_asymmetry_low" => Some(&[
            "events::extended::families::tests::volatility_asymmetry_low_row_contract",
            "events::extended::families::tests::price_core_events_are_causal_and_deterministic",
            "events::extended::families::tests::price_core_events_publish_registered_records",
        ]),
        "signal.risk_expansion" => Some(&[
            "events::extended::families::tests::risk_expansion_row_contract",
            "events::extended::families::tests::price_core_events_are_causal_and_deterministic",
            "events::extended::families::tests::price_core_events_publish_registered_records",
        ]),
        "signal.risk_contraction" => Some(&[
            "events::extended::families::tests::risk_contraction_row_contract",
            "events::extended::families::tests::price_core_events_are_causal_and_deterministic",
            "events::extended::families::tests::price_core_events_publish_registered_records",
        ]),
        "signal.risk_regime_change" => Some(&[
            "events::extended::families::tests::risk_regime_change_row_contract",
            "events::extended::families::tests::price_core_events_are_causal_and_deterministic",
            "events::extended::families::tests::price_core_events_publish_registered_records",
        ]),
        "divergence.ad_regular_bullish" => {
            Some(&["events::extended::row_tests::divergence_ad_regular_bullish_row_contract"])
        }
        "divergence.atr_bearish" => {
            Some(&["events::extended::row_tests::divergence_atr_bearish_row_contract"])
        }
        "divergence.breadth_regular_bearish" => {
            Some(&["events::panel::row_tests::divergence_breadth_regular_bearish_row_contract"])
        }
        "divergence.breadth_regular_bullish" => {
            Some(&["events::panel::row_tests::divergence_breadth_regular_bullish_row_contract"])
        }
        "divergence.cmf_hidden_bullish" => {
            Some(&["events::extended::row_tests::divergence_cmf_hidden_bullish_row_contract"])
        }
        "divergence.lead_lag_bearish" => {
            Some(&["events::panel::row_tests::divergence_lead_lag_bearish_row_contract"])
        }
        "divergence.lead_lag_bullish" => {
            Some(&["events::panel::row_tests::divergence_lead_lag_bullish_row_contract"])
        }
        "divergence.mfi_hidden_bullish" => {
            Some(&["events::extended::row_tests::divergence_mfi_hidden_bullish_row_contract"])
        }
        "divergence.mfi_regular_bearish" => {
            Some(&["events::extended::row_tests::divergence_mfi_regular_bearish_row_contract"])
        }
        "divergence.mfi_regular_bullish" => {
            Some(&["events::extended::row_tests::divergence_mfi_regular_bullish_row_contract"])
        }
        "divergence.obv_hidden_bearish" => {
            Some(&["events::extended::row_tests::divergence_obv_hidden_bearish_row_contract"])
        }
        "divergence.obv_regular_bullish" => {
            Some(&["events::extended::row_tests::divergence_obv_regular_bullish_row_contract"])
        }
        "divergence.rs_regular_bearish" => {
            Some(&["events::panel::row_tests::divergence_rs_regular_bearish_row_contract"])
        }
        "divergence.rs_regular_bullish" => {
            Some(&["events::panel::row_tests::divergence_rs_regular_bullish_row_contract"])
        }
        "divergence.rsi_hidden_bearish" => {
            Some(&["per_row_base_events::divergence_rsi_hidden_bearish_row_contract"])
        }
        "divergence.rsi_hidden_bullish" => {
            Some(&["per_row_base_events::divergence_rsi_hidden_bullish_row_contract"])
        }
        "divergence.rsi_regular_bearish" => {
            Some(&["per_row_base_events::divergence_rsi_regular_bearish_row_contract"])
        }
        "divergence.rsi_regular_bullish" => {
            Some(&["per_row_base_events::divergence_rsi_regular_bullish_row_contract"])
        }
        "divergence.vwap_hidden_bullish" => {
            Some(&["events::extended::row_tests::divergence_vwap_hidden_bullish_row_contract"])
        }
        "divergence.vwap_regular_bullish" => {
            Some(&["events::extended::row_tests::divergence_vwap_regular_bullish_row_contract"])
        }
        "level.absorption_test" => {
            Some(&["events::extended::row_tests::level_absorption_test_row_contract"])
        }
        "level.balance_price_test" => Some(&[
            "per_row_balance_price_event::level_balance_price_test_row_contract",
            "per_row_balance_price_event::level_balance_price_test_tolerance_edge_contract",
        ]),
        "signal.liquidation_pressure_imbalance" => {
            Some(&["elpm_pressure::liquidation_pressure_imbalance_event_golden_contract"])
        }
        "level.band_test" => {
            Some(&["per_row_extended_session_events::level_band_test_row_contract"])
        }
        "level.break" => Some(&["per_row_base_events::level_break_row_contract"]),
        "level.cross" => Some(&["per_row_base_events::level_cross_row_contract"]),
        "level.fib_test" => Some(&["per_row_extended_session_events::level_fib_test_row_contract"]),
        "level.test" => Some(&["per_row_base_events::level_test_row_contract"]),
        "level.wick_test" => {
            Some(&["events::extended::row_signal_tests::level_wick_test_row_contract"])
        }
        "signal.absorption_break" => {
            Some(&["events::extended::row_tests::signal_absorption_break_row_contract"])
        }
        "signal.absorption_rejection" => {
            Some(&["events::extended::row_tests::signal_absorption_rejection_row_contract"])
        }
        "signal.atr_compression" => {
            Some(&["events::extended::row_signal_tests::signal_atr_compression_row_contract"])
        }
        "signal.atr_expansion" => {
            Some(&["events::extended::row_signal_tests::signal_atr_expansion_row_contract"])
        }
        "signal.atr_regime" => {
            Some(&["events::extended::row_signal_tests::signal_atr_regime_row_contract"])
        }
        "signal.bollinger_breakout" => Some(&[
            "events::extended::trend_volatility::tests::bollinger_breakout_emits_both_directions",
            "events::extended::tests::appending_future_bars_does_not_change_past_events",
            "events::extended::tests::repeated_computation_is_identical",
        ]),
        "signal.breadth_cross" => {
            Some(&["events::panel::row_tests::signal_breadth_cross_row_contract"])
        }
        "signal.candle_marubozu" => {
            Some(&["events::extended::row_signal_tests::signal_candle_marubozu_row_contract"])
        }
        "signal.candle_momentum" => {
            Some(&["events::extended::row_signal_tests::signal_candle_momentum_row_contract"])
        }
        "signal.candle_rejection" => {
            Some(&["events::extended::row_signal_tests::signal_candle_rejection_row_contract"])
        }
        "signal.climax_continuation" => {
            Some(&["events::extended::row_tests::signal_climax_continuation_row_contract"])
        }
        "signal.climax_reversal" => {
            Some(&["events::extended::row_tests::signal_climax_reversal_row_contract"])
        }
        "signal.co_movement_cross" => {
            Some(&["events::panel::row_tests::signal_co_movement_cross_row_contract"])
        }
        "signal.compression_breakout" => {
            Some(&["per_row_event_compression::signal_compression_breakout_row_contract"])
        }
        "signal.compression_range" => {
            Some(&["per_row_event_compression::signal_compression_range_row_contract"])
        }
        "signal.compression_range_onset" => {
            Some(&["per_row_event_compression::signal_compression_range_onset_row_contract"])
        }
        "signal.breakout_retest_hold" => Some(&[
            "per_row_event_compression::signal_breakout_retest_hold_row_contract",
            "retest_events_golden::signal_breakout_retest_hold_golden",
        ]),
        "signal.di_cross" => Some(&["per_row_base_events::di_cross_row_contract"]),
        "signal.dispersion_cross" => {
            Some(&["events::panel::row_tests::signal_dispersion_cross_row_contract"])
        }
        "signal.ema_pair_cross" => Some(&["per_row_base_events::ema_pair_cross_row_contract"]),
        "signal.ema_stack_change" => Some(&["per_row_base_events::ema_stack_change_row_contract"]),
        "signal.gap_continuation" => {
            Some(&["events::extended::row_signal_tests::signal_gap_continuation_row_contract"])
        }
        "signal.gap_fade" => {
            Some(&["events::extended::row_signal_tests::signal_gap_fade_row_contract"])
        }
        "signal.ichimoku_cloud_break" => Some(&[
            "events::extended::trend_volatility::tests::ichimoku_cloud_break_uses_prior_close_and_boundary",
            "events::extended::tests::appending_future_bars_does_not_change_past_events",
            "events::extended::tests::repeated_computation_is_identical",
        ]),
        "signal.lead_lag_cross" => {
            Some(&["events::panel::row_tests::signal_lead_lag_cross_row_contract"])
        }
        "signal.lower_high_sequence" => {
            Some(&["per_row_extended_session_events::signal_lower_high_sequence_row_contract"])
        }
        "signal.lower_low_sequence" => {
            Some(&["per_row_extended_session_events::signal_lower_low_sequence_row_contract"])
        }
        "signal.macd_histogram_slope_flip" => {
            Some(&["per_row_base_events::macd_histogram_slope_flip_row_contract"])
        }
        "signal.macd_line_signal_cross" => {
            Some(&["per_row_base_events::macd_line_signal_cross_row_contract"])
        }
        "signal.macd_zero_cross" => Some(&["per_row_base_events::macd_zero_cross_row_contract"]),
        "signal.opening_range_breakout" => {
            Some(&["events::session::row_tests::signal_opening_range_breakout_row_contract"])
        }
        "signal.opening_range_sweep" => {
            Some(&["events::session::row_tests::signal_opening_range_sweep_row_contract"])
        }
        "signal.opening_range_sweep_control" => {
            Some(&["events::session::row_tests::signal_opening_range_sweep_control_row_contract"])
        }
        "signal.overnight_continuation" => {
            Some(&["events::session::row_tests::signal_overnight_continuation_row_contract"])
        }
        "signal.overnight_fade" => {
            Some(&["events::session::row_tests::signal_overnight_fade_row_contract"])
        }
        "signal.pattern_hammer" => {
            Some(&["events::extended::row_signal_tests::signal_pattern_hammer_row_contract"])
        }
        "signal.pattern_star" => {
            Some(&["events::extended::row_signal_tests::signal_pattern_star_row_contract"])
        }
        "signal.pattern_three_crows" => {
            Some(&["events::extended::row_signal_tests::signal_pattern_three_crows_row_contract"])
        }
        "signal.pattern_three_soldiers" => Some(&[
            "events::extended::row_signal_tests::signal_pattern_three_soldiers_row_contract",
        ]),
        "signal.profile_concentration" => {
            Some(&["events::extended::row_tests::signal_profile_concentration_row_contract"])
        }
        "signal.relative_strength_cross" => {
            Some(&["events::panel::row_tests::signal_relative_strength_cross_row_contract"])
        }
        "signal.rsi_threshold" => Some(&["per_row_base_events::rsi_threshold_row_contract"]),
        "signal.rsi_zone_change" => Some(&["per_row_base_events::rsi_zone_change_row_contract"]),
        "signal.session_range_contraction" => {
            Some(&["events::session::row_tests::signal_session_range_contraction_row_contract"])
        }
        "signal.supertrend_flip" => Some(&[
            "events::extended::trend_volatility::tests::supertrend_flip_direction_reverses",
            "events::extended::tests::appending_future_bars_does_not_change_past_events",
            "events::extended::tests::repeated_computation_is_identical",
        ]),
        "signal.trend_continuation" => {
            Some(&["per_row_base_events::trend_continuation_row_contract"])
        }
        "level.vwap_test" => {
            Some(&["per_row_extended_session_events::level_vwap_test_row_contract"])
        }
        "level.vwap_cross" => {
            Some(&["per_row_extended_session_events::level_vwap_cross_row_contract"])
        }
        "level.vwap_break" => {
            Some(&["per_row_extended_session_events::level_vwap_break_row_contract"])
        }
        "divergence.vwap_regular_bearish" => {
            Some(&["per_row_extended_session_events::divergence_vwap_regular_bearish_row_contract"])
        }
        "divergence.vwap_hidden_bearish" => {
            Some(&["per_row_extended_session_events::divergence_vwap_hidden_bearish_row_contract"])
        }
        "signal.vwap_reclaim" => {
            Some(&["per_row_extended_session_events::signal_vwap_reclaim_row_contract"])
        }
        "signal.vwap_rejection" => {
            Some(&["per_row_extended_session_events::signal_vwap_rejection_row_contract"])
        }
        "signal.vwap_slope" => {
            Some(&["per_row_extended_session_events::signal_vwap_slope_row_contract"])
        }
        "level.profile_poc_test" => {
            Some(&["per_row_extended_session_events::level_profile_poc_test_row_contract"])
        }
        "level.profile_vah_test" => {
            Some(&["per_row_extended_session_events::level_profile_vah_test_row_contract"])
        }
        "level.profile_val_test" => {
            Some(&["per_row_extended_session_events::level_profile_val_test_row_contract"])
        }
        "level.profile_va_break" => {
            Some(&["per_row_extended_session_events::level_profile_va_break_row_contract"])
        }
        "level.profile_va_reentry" => {
            Some(&["per_row_extended_session_events::level_profile_va_reentry_row_contract"])
        }
        "divergence.profile_poc_bullish" => {
            Some(&["per_row_extended_session_events::divergence_profile_poc_bullish_row_contract"])
        }
        "divergence.profile_poc_bearish" => {
            Some(&["per_row_extended_session_events::divergence_profile_poc_bearish_row_contract"])
        }
        "signal.profile_va_breakout" => {
            Some(&["per_row_extended_session_events::signal_profile_va_breakout_row_contract"])
        }
        "signal.profile_poc_cross" => {
            Some(&["per_row_extended_session_events::signal_profile_poc_cross_row_contract"])
        }
        "signal.profile_skew" => {
            Some(&["per_row_extended_session_events::signal_profile_skew_row_contract"])
        }
        "divergence.rvol_bullish" => {
            Some(&["per_row_extended_session_events::divergence_rvol_bullish_row_contract"])
        }
        "divergence.rvol_bearish" => {
            Some(&["per_row_extended_session_events::divergence_rvol_bearish_row_contract"])
        }
        "signal.rvol_expansion" => {
            Some(&["per_row_extended_session_events::signal_rvol_expansion_row_contract"])
        }
        "signal.rvol_contraction" => {
            Some(&["per_row_extended_session_events::signal_rvol_contraction_row_contract"])
        }
        "signal.rvol_ratio" => {
            Some(&["per_row_extended_session_events::signal_rvol_ratio_row_contract"])
        }
        "divergence.climax_bullish" => {
            Some(&["per_row_extended_session_events::divergence_climax_bullish_row_contract"])
        }
        "divergence.climax_bearish" => {
            Some(&["per_row_extended_session_events::divergence_climax_bearish_row_contract"])
        }
        "signal.volume_oscillator_cross" => {
            Some(&["per_row_extended_session_events::signal_volume_oscillator_cross_row_contract"])
        }
        "divergence.obv_regular_bearish" => {
            Some(&["per_row_extended_session_events::divergence_obv_regular_bearish_row_contract"])
        }
        "divergence.obv_hidden_bullish" => {
            Some(&["per_row_extended_session_events::divergence_obv_hidden_bullish_row_contract"])
        }
        "signal.obv_cross" => {
            Some(&["per_row_extended_session_events::signal_obv_cross_row_contract"])
        }
        "signal.obv_slope" => {
            Some(&["per_row_extended_session_events::signal_obv_slope_row_contract"])
        }
        "divergence.cmf_regular_bullish" => {
            Some(&["per_row_extended_session_events::divergence_cmf_regular_bullish_row_contract"])
        }
        "divergence.cmf_regular_bearish" => {
            Some(&["per_row_extended_session_events::divergence_cmf_regular_bearish_row_contract"])
        }
        "divergence.cmf_hidden_bearish" => {
            Some(&["per_row_extended_session_events::divergence_cmf_hidden_bearish_row_contract"])
        }
        "signal.cmf_cross" => {
            Some(&["per_row_extended_session_events::signal_cmf_cross_row_contract"])
        }
        "signal.cmf_threshold" => {
            Some(&["per_row_extended_session_events::signal_cmf_threshold_row_contract"])
        }
        "divergence.mfi_hidden_bearish" => {
            Some(&["per_row_extended_session_events::divergence_mfi_hidden_bearish_row_contract"])
        }
        "signal.mfi_threshold" => {
            Some(&["per_row_extended_session_events::signal_mfi_threshold_row_contract"])
        }
        "signal.mfi_zone" => {
            Some(&["per_row_extended_session_events::signal_mfi_zone_row_contract"])
        }
        "divergence.ad_regular_bearish" => {
            Some(&["per_row_extended_session_events::divergence_ad_regular_bearish_row_contract"])
        }
        "signal.ad_cross" => {
            Some(&["per_row_extended_session_events::signal_ad_cross_row_contract"])
        }
        "level.keltner_test" => {
            Some(&["per_row_extended_session_events::level_keltner_test_row_contract"])
        }
        "level.donchian_test" => {
            Some(&["per_row_extended_session_events::level_donchian_test_row_contract"])
        }
        "level.strength_test" => {
            Some(&["per_row_extended_session_events::level_strength_test_row_contract"])
        }
        "level.gap_fill" => Some(&["per_row_extended_session_events::level_gap_fill_row_contract"]),
        "level.gap_test" => Some(&["per_row_extended_session_events::level_gap_test_row_contract"]),
        "divergence.atr_bullish" => {
            Some(&["per_row_extended_session_events::divergence_atr_bullish_row_contract"])
        }
        "signal.range_expansion" => {
            Some(&["per_row_extended_session_events::signal_range_expansion_row_contract"])
        }
        "signal.range_contraction" => {
            Some(&["per_row_extended_session_events::signal_range_contraction_row_contract"])
        }
        "signal.mar_regime" => {
            Some(&["per_row_extended_session_events::signal_mar_regime_row_contract"])
        }
        "signal.keltner_breakout" => {
            Some(&["per_row_extended_session_events::signal_keltner_breakout_row_contract"])
        }
        "signal.keltner_position" => {
            Some(&["per_row_extended_session_events::signal_keltner_position_row_contract"])
        }
        "signal.donchian_breakout" => {
            Some(&["per_row_extended_session_events::signal_donchian_breakout_row_contract"])
        }
        "signal.donchian_position" => {
            Some(&["per_row_extended_session_events::signal_donchian_position_row_contract"])
        }
        "signal.structure_change" => {
            Some(&["per_row_extended_session_events::signal_structure_change_row_contract"])
        }
        "signal.strength_change" => {
            Some(&["per_row_extended_session_events::signal_strength_change_row_contract"])
        }
        "signal.aroon_cross" => {
            Some(&["per_row_extended_session_events::signal_aroon_cross_row_contract"])
        }
        "signal.aroon_osc" => {
            Some(&["per_row_extended_session_events::signal_aroon_osc_row_contract"])
        }
        "signal.candle_doji" => {
            Some(&["per_row_extended_session_events::signal_candle_doji_row_contract"])
        }
        "signal.pattern_engulfing" => {
            Some(&["per_row_extended_session_events::signal_pattern_engulfing_row_contract"])
        }
        "signal.pattern_inside" => {
            Some(&["per_row_extended_session_events::signal_pattern_inside_row_contract"])
        }
        "signal.pattern_outside" => {
            Some(&["per_row_extended_session_events::signal_pattern_outside_row_contract"])
        }
        "signal.path_efficiency" => {
            Some(&["per_row_extended_session_events::signal_path_efficiency_row_contract"])
        }
        "signal.direction_changes" => {
            Some(&["per_row_extended_session_events::signal_direction_changes_row_contract"])
        }
        "signal.extreme_new" => {
            Some(&["per_row_extended_session_events::signal_extreme_new_row_contract"])
        }
        "signal.extreme_stale" => {
            Some(&["per_row_extended_session_events::signal_extreme_stale_row_contract"])
        }
        "signal.drawdown_threshold" => {
            Some(&["per_row_extended_session_events::signal_drawdown_threshold_row_contract"])
        }
        "signal.drawdown_recovery" => {
            Some(&["per_row_extended_session_events::signal_drawdown_recovery_row_contract"])
        }
        "signal.range_position" => {
            Some(&["per_row_extended_session_events::signal_range_position_row_contract"])
        }
        "signal.session_open" => {
            Some(&["per_row_extended_session_events::signal_session_open_row_contract"])
        }
        "signal.session_close" => {
            Some(&["per_row_extended_session_events::signal_session_close_row_contract"])
        }
        "signal.opening_range_fade" => {
            Some(&["per_row_extended_session_events::signal_opening_range_fade_row_contract"])
        }
        "signal.session_range_expansion" => {
            Some(&["per_row_extended_session_events::signal_session_range_expansion_row_contract"])
        }
        "level.bos" => Some(&["per_row_extended_session_events::level_bos_row_contract"]),
        "level.choch" => Some(&["per_row_extended_session_events::level_choch_row_contract"]),
        "level.session_vwap_test" => {
            Some(&["per_row_extended_session_events::level_session_vwap_test_row_contract"])
        }
        "level.opening_range_test" => {
            Some(&["per_row_extended_session_events::level_opening_range_test_row_contract"])
        }
        "signal.stochastic_cross" => {
            Some(&["per_row_extended_session_events::signal_stochastic_cross_row_contract"])
        }
        "signal.cci_threshold" => {
            Some(&["per_row_extended_session_events::signal_cci_threshold_row_contract"])
        }
        "signal.tsi_cross" => {
            Some(&["per_row_extended_session_events::signal_tsi_cross_row_contract"])
        }
        "signal.anchored_vwap_reclaim" => {
            Some(&["per_row_extended_session_events::signal_anchored_vwap_reclaim_row_contract"])
        }
        "signal.high_activity_limited_progress" => Some(&[
            "per_row_extended_session_events::signal_high_activity_limited_progress_row_contract",
        ]),
        "signal.high_activity_resolution_break" => Some(&[
            "per_row_extended_session_events::signal_high_activity_resolution_break_row_contract",
        ]),
        "signal.high_activity_resolution_rejection" => Some(&[
            "per_row_extended_session_events::signal_high_activity_resolution_rejection_row_contract",
        ]),
        "level.high_activity_limited_progress_test" => Some(&[
            "events::extended::domain_events::tests::level_high_activity_limited_progress_test_row_contract",
        ]),
        "signal.force_index_cross" => {
            Some(&["per_row_extended_session_events::signal_force_index_cross_row_contract"])
        }
        "signal.confirmed_pivot_rejection_high" => Some(&[
            "per_row_extended_session_events::signal_confirmed_pivot_rejection_high_row_contract",
        ]),
        "signal.confirmed_pivot_rejection_low" => Some(&[
            "per_row_extended_session_events::signal_confirmed_pivot_rejection_low_row_contract",
        ]),
        "signal.chart_pattern_breakout" => {
            Some(&["per_row_extended_session_events::signal_chart_pattern_breakout_row_contract"])
        }
        "level.equal_highs_lows_test" => {
            Some(&["per_row_extended_session_events::level_equal_highs_lows_test_row_contract"])
        }
        "signal.measured_move_target_hit" => {
            Some(&["per_row_extended_session_events::signal_measured_move_target_hit_row_contract"])
        }
        "level.measured_move_target_test" => {
            Some(&["per_row_extended_session_events::level_measured_move_target_test_row_contract"])
        }
        "signal.leadership_rotation" => {
            Some(&["events::panel::row_tests::signal_leadership_rotation_row_contract"])
        }
        "signal.opening_range_extension" => {
            Some(&["per_row_extended_session_events::signal_opening_range_extension_row_contract"])
        }
        "signal.profile_va_acceptance" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_va_acceptance_row_contract",
            "events::extended::tests::profile_fib_extended::profile_acceptance_events_require_two_consecutive_closes",
            "events::extended::tests::profile_fib_extended::profile_acceptance_requires_an_available_inside_close",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::every_batch_respects_availability_and_order",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.profile_hvn_test" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_hvn_test_row_contract",
            "events::extended::tests::profile_fib_extended::profile_node_and_session_tests_rearm_only_after_leaving",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::every_batch_respects_availability_and_order",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.profile_lvn_test" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_lvn_test_row_contract",
            "events::extended::tests::profile_fib_extended::profile_node_and_session_tests_rearm_only_after_leaving",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::every_batch_respects_availability_and_order",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.profile_session_poc_test" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_session_poc_test_row_contract",
            "events::extended::tests::profile_fib_extended::profile_node_and_session_tests_rearm_only_after_leaving",
            "events::extended::tests::profile_fib_extended::profile_session_poc_test_rearms_at_new_session",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::every_batch_respects_availability_and_order",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.profile_session_va_break" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_session_va_break_row_contract",
            "events::extended::tests::profile_fib_extended::profile_session_va_break_does_not_cross_session_boundary",
            "events::extended::tests::profile_fib_extended::profile_session_va_break_requires_inside_prior_close",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::every_batch_respects_availability_and_order",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "signal.profile_session_va_acceptance" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_session_va_acceptance_row_contract",
            "events::extended::tests::profile_fib_extended::profile_session_va_acceptance_has_no_inside_close_requirement",
            "events::extended::tests::profile_fib_extended::profile_session_va_acceptance_emits_once_per_streak_and_rearms",
            "events::extended::tests::profile_fib_extended::profile_session_va_acceptance_does_not_span_sessions",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::every_batch_respects_availability_and_order",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.profile_naked_poc_test" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_naked_poc_test_row_contract",
            "volume_profile_fibonacci_remediation::naked_poc_exact_tolerance_boundary_touches_once",
            "volume_profile_fibonacci_remediation::naked_poc_gap_through_without_range_intersection_does_not_touch",
            "volume_profile_fibonacci_remediation::multiple_naked_pocs_touched_same_bar_emit_deterministically",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.fib_extension_test" => Some(&[
            "events::extended::tests::profile_fib_extended::fib_extension_test_row_contract",
            "events::extended::tests::profile_fib_extended::fib_extension_confluence_and_invalidation_events_construct",
            "events::extended::tests::profile_fib_extended::fibonacci_leg_supersession_resets_open_episodes_and_rearms",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "signal.fib_reaction" => Some(&[
            "events::extended::tests::profile_fib_extended::fib_reaction_row_contract",
            "events::extended::tests::profile_fib_extended::fib_reaction_and_break_events_construct_with_confirmation_bar",
            "events::extended::tests::profile_fib_extended::fibonacci_reaction_is_available_on_the_last_window_bar",
            "events::extended::tests::profile_fib_extended::fibonacci_invalidation_cancels_open_reaction_episodes",
            "events::extended::tests::profile_fib_extended::fibonacci_leg_supersession_resets_open_episodes_and_rearms",
            "events::extended::tests::profile_fib_extended::fibonacci_reaction_is_not_emitted_after_the_window",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.fib_break" => Some(&[
            "events::extended::tests::profile_fib_extended::fib_break_row_contract",
            "events::extended::tests::profile_fib_extended::fib_reaction_and_break_events_construct_with_confirmation_bar",
            "events::extended::tests::profile_fib_extended::fibonacci_break_is_suppressed_after_invalidation",
            "events::extended::tests::profile_fib_extended::fibonacci_leg_supersession_resets_open_episodes_and_rearms",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.fib_invalidation" => Some(&[
            "events::extended::tests::profile_fib_extended::fib_invalidation_row_contract",
            "events::extended::tests::profile_fib_extended::fibonacci_invalidation_is_recorded_once_per_leg_identity",
            "events::extended::tests::profile_fib_extended::fibonacci_invalidation_then_new_leg_emits_once_per_leg",
            "events::extended::tests::profile_fib_extended::fibonacci_supersession_is_not_an_invalidation_event",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        "level.fib_confluence_test" => Some(&[
            "events::extended::tests::profile_fib_extended::fib_confluence_test_row_contract",
            "events::extended::tests::profile_fib_extended::fibonacci_confluence_test_is_neutral_and_rearms_after_leaving",
            "readings::extended::fibonacci::tests::confluence_is_single_linkage_with_exact_tolerance_mean_and_minimum_two",
            "event_validation::appending_bars_does_not_change_past_events",
            "event_validation::repeated_model_runs_publish_the_same_events",
            "event_validation::one_occurrence_is_recorded_once",
            "event_validation::extended_and_session_events_match_their_fixtures",
        ]),
        _ => None,
    }
}

pub fn row_event_golden(ident: &str) -> bool {
    matches!(
        ident,
        "divergence.ad_regular_bullish"
            | "divergence.atr_bearish"
            | "divergence.breadth_regular_bearish"
            | "divergence.breadth_regular_bullish"
            | "divergence.cmf_hidden_bullish"
            | "divergence.lead_lag_bearish"
            | "divergence.lead_lag_bullish"
            | "divergence.mfi_hidden_bullish"
            | "divergence.mfi_regular_bearish"
            | "divergence.mfi_regular_bullish"
            | "divergence.obv_hidden_bearish"
            | "divergence.obv_regular_bullish"
            | "divergence.rs_regular_bearish"
            | "divergence.rs_regular_bullish"
            | "divergence.rsi_hidden_bearish"
            | "divergence.rsi_hidden_bullish"
            | "divergence.rsi_regular_bearish"
            | "divergence.rsi_regular_bullish"
            | "divergence.vwap_hidden_bullish"
            | "divergence.vwap_regular_bullish"
            | "level.absorption_test"
            | "level.balance_price_test"
            | "level.band_test"
            | "signal.liquidation_pressure_imbalance"
            | "level.break"
            | "level.cross"
            | "level.fib_test"
            | "level.test"
            | "level.wick_test"
            | "signal.absorption_break"
            | "signal.absorption_rejection"
            | "signal.breakout_retest_hold"
            | "signal.bollinger_breakout"
            | "signal.ichimoku_cloud_break"
            | "signal.supertrend_flip"
            | "signal.atr_compression"
            | "signal.atr_expansion"
            | "signal.atr_regime"
            | "signal.breadth_cross"
            | "signal.candle_marubozu"
            | "signal.candle_momentum"
            | "signal.candle_rejection"
            | "signal.climax_continuation"
            | "signal.climax_reversal"
            | "signal.co_movement_cross"
            | "signal.compression_breakout"
            | "signal.compression_range"
            | "signal.compression_range_onset"
            | "signal.di_cross"
            | "signal.dispersion_cross"
            | "signal.ema_pair_cross"
            | "signal.ema_stack_change"
            | "signal.gap_continuation"
            | "signal.gap_fade"
            | "signal.lead_lag_cross"
            | "signal.lower_high_sequence"
            | "signal.lower_low_sequence"
            | "signal.macd_histogram_slope_flip"
            | "signal.macd_line_signal_cross"
            | "signal.macd_zero_cross"
            | "signal.momentum_slope_flip"
            | "signal.momentum_threshold"
            | "signal.momentum_zero_cross"
            | "signal.opening_range_breakout"
            | "signal.opening_range_sweep"
            | "signal.opening_range_sweep_control"
            | "signal.overnight_continuation"
            | "signal.overnight_fade"
            | "signal.pattern_hammer"
            | "signal.pattern_star"
            | "signal.pattern_three_crows"
            | "signal.pattern_three_soldiers"
            | "signal.profile_concentration"
            | "signal.relative_strength_cross"
            | "signal.risk_contraction"
            | "signal.risk_expansion"
            | "signal.risk_regime_change"
            | "signal.rsi_threshold"
            | "signal.rsi_zone_change"
            | "signal.session_range_contraction"
            | "signal.trend_continuation"
            | "signal.volatility_asymmetry_high"
            | "signal.volatility_asymmetry_low"
            | "level.vwap_test"
            | "level.vwap_cross"
            | "level.vwap_break"
            | "divergence.vwap_regular_bearish"
            | "divergence.vwap_hidden_bearish"
            | "signal.vwap_reclaim"
            | "signal.vwap_rejection"
            | "signal.vwap_slope"
            | "level.profile_poc_test"
            | "level.profile_vah_test"
            | "level.profile_val_test"
            | "level.profile_va_break"
            | "level.profile_va_reentry"
            | "divergence.profile_poc_bullish"
            | "divergence.profile_poc_bearish"
            | "signal.profile_va_breakout"
            | "signal.profile_poc_cross"
            | "signal.profile_skew"
            | "divergence.rvol_bullish"
            | "divergence.rvol_bearish"
            | "signal.rvol_expansion"
            | "signal.rvol_contraction"
            | "signal.rvol_ratio"
            | "divergence.climax_bullish"
            | "divergence.climax_bearish"
            | "signal.volume_oscillator_cross"
            | "divergence.obv_regular_bearish"
            | "divergence.obv_hidden_bullish"
            | "signal.obv_cross"
            | "signal.obv_slope"
            | "divergence.cmf_regular_bullish"
            | "divergence.cmf_regular_bearish"
            | "divergence.cmf_hidden_bearish"
            | "signal.cmf_cross"
            | "signal.cmf_threshold"
            | "divergence.mfi_hidden_bearish"
            | "signal.mfi_threshold"
            | "signal.mfi_zone"
            | "divergence.ad_regular_bearish"
            | "signal.ad_cross"
            | "level.keltner_test"
            | "level.donchian_test"
            | "level.strength_test"
            | "level.gap_fill"
            | "level.gap_test"
            | "divergence.atr_bullish"
            | "signal.range_expansion"
            | "signal.range_contraction"
            | "signal.mar_regime"
            | "signal.keltner_breakout"
            | "signal.keltner_position"
            | "signal.donchian_breakout"
            | "signal.donchian_position"
            | "signal.structure_change"
            | "signal.strength_change"
            | "signal.aroon_cross"
            | "signal.aroon_osc"
            | "signal.candle_doji"
            | "signal.pattern_engulfing"
            | "signal.pattern_inside"
            | "signal.pattern_outside"
            | "signal.path_efficiency"
            | "signal.direction_changes"
            | "signal.extreme_new"
            | "signal.extreme_stale"
            | "signal.drawdown_threshold"
            | "signal.drawdown_recovery"
            | "signal.range_position"
            | "signal.session_open"
            | "signal.session_close"
            | "signal.opening_range_fade"
            | "signal.session_range_expansion"
            | "level.bos"
            | "level.choch"
            | "level.session_vwap_test"
            | "level.opening_range_test"
            | "signal.stochastic_cross"
            | "signal.cci_threshold"
            | "signal.tsi_cross"
            | "signal.anchored_vwap_reclaim"
            | "signal.high_activity_limited_progress"
            | "signal.high_activity_resolution_break"
            | "signal.high_activity_resolution_rejection"
            | "level.high_activity_limited_progress_test"
            | "signal.force_index_cross"
            | "signal.confirmed_pivot_rejection_high"
            | "signal.confirmed_pivot_rejection_low"
            | "signal.chart_pattern_breakout"
            | "level.equal_highs_lows_test"
            | "signal.measured_move_target_hit"
            | "level.measured_move_target_test"
            | "signal.leadership_rotation"
            | "signal.opening_range_extension"
            | "signal.profile_va_acceptance"
            | "level.profile_hvn_test"
            | "level.profile_lvn_test"
            | "level.profile_session_poc_test"
            | "level.profile_session_va_break"
            | "signal.profile_session_va_acceptance"
            | "level.profile_naked_poc_test"
            | "level.fib_extension_test"
            | "signal.fib_reaction"
            | "level.fib_break"
            | "level.fib_invalidation"
            | "level.fib_confluence_test"
    )
}

pub fn row_event_precedence(ident: &str) -> Option<&'static str> {
    match ident {
        "level.break" => Some("per_row_base_events::level_break_row_contract"),
        "level.cross" => Some("per_row_base_events::level_cross_row_contract"),
        "level.test" => Some("per_row_base_events::level_test_row_contract"),
        _ => super::audit_event_precedence(ident),
    }
}

pub fn indicator_formula_extra(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "fibonacci" => Some(&[
            "readings::extended::tests::fibonacci_reads_the_confirmed_major_leg",
            "readings::extended::fibonacci::tests::retracement_and_extension_formulas_match_up_and_down_legs",
            "readings::extended::fibonacci::tests::confluence_is_single_linkage_with_exact_tolerance_mean_and_minimum_two",
            "profile_fibonacci_extended::fibonacci_publishes_extensions_secondary_leg_and_confluence",
            "volume_profile_fibonacci_contract::fibonacci_levels_confluence_and_invalidation_follow_the_contract",
            "volume_profile_fibonacci_remediation::session_and_fibonacci_events_are_causal_and_deterministic",
            "events::extended::tests::profile_fib_extended::fibonacci_band_rearm_uses_the_previous_bar_atr",
            "events::extended::tests::profile_fib_extended::fibonacci_episode_window_expires_while_atr_is_missing",
        ]),
        "volume_profile" => Some(&[
            "profile_fibonacci_extended::volume_profile_spreads_volume_across_the_bar_range",
            "profile_fibonacci_extended::session_composite_and_naked_poc_readings_develop_and_bound",
            "volume_profile_fibonacci_contract::volume_profile_hvn_lvn_include_a_qualifying_poc",
            "profile_session_golden::multi_session_volume_profile_matches_the_golden_fixture",
            "volume_profile_fibonacci_remediation::profile_poc_equal_bin_tie_chooses_lowest_bin",
            "volume_profile_fibonacci_remediation::value_area_tie_expands_lower_side",
            "volume_profile_fibonacci_remediation::partial_session_starts_from_first_observed_session_bar",
            "volume_profile_fibonacci_remediation::insufficient_composite_sessions_publish_null_until_third_session",
            "volume_profile_fibonacci_remediation::naked_poc_retention_evicts_oldest_completed_session",
            "events::extended::tests::profile_fib_extended::profile_band_rearm_uses_the_previous_bar_atr",
        ]),
        "horizontal_band" => Some(&[
            "readings::extended::tests::horizontal_band_selects_the_largest_nearest_cluster",
            "readings::extended::band::tests::horizontal_band_largest_cluster_wins",
            "readings::extended::band::tests::horizontal_band_ties_go_to_nearest_close",
            "readings::extended::band::tests::horizontal_band_equal_centers_go_to_lower",
        ]),
        _ => super::audit_indicator_formula(ident),
    }
}

pub fn indicator_edge_extra(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "fibonacci" => Some(&[
            "readings::extended::tests::fibonacci_levels_publish_without_atr_but_distance_is_null",
            "readings::extended::tests::fibonacci_nulls_a_zero_span_leg",
            "volume_profile_fibonacci_contract::fibonacci_missing_atr_suppresses_atr_outputs_and_events_but_not_invalidation",
            "volume_profile_fibonacci_contract::fibonacci_short_series_and_missing_pivots_publish_no_levels",
            "events::extended::tests::profile_fib_extended::fibonacci_leg_supersession_resets_open_episodes_and_rearms",
            "events::extended::tests::profile_fib_extended::fibonacci_supersession_is_not_an_invalidation_event",
            "events::extended::tests::profile_fib_extended::fibonacci_invalidation_then_new_leg_emits_once_per_leg",
        ]),
        "volume_profile" => Some(&[
            "volume_profile_fibonacci_contract::volume_profile_edge_cases_are_null_or_deterministic",
            "volume_profile_fibonacci_contract::profile_handles_continuous_24h_bars_and_out_of_session_boundaries",
            "volume_profile_fibonacci_remediation::profile_poc_equal_bin_tie_chooses_lowest_bin",
            "volume_profile_fibonacci_remediation::value_area_tie_expands_lower_side",
            "volume_profile_fibonacci_remediation::naked_poc_exact_tolerance_boundary_touches_once",
            "volume_profile_fibonacci_remediation::naked_poc_gap_through_without_range_intersection_does_not_touch",
            "volume_profile_fibonacci_remediation::multiple_naked_pocs_touched_same_bar_emit_deterministically",
            "volume_profile_fibonacci_remediation::partial_session_starts_from_first_observed_session_bar",
            "volume_profile_fibonacci_remediation::naked_poc_retention_evicts_oldest_completed_session",
        ]),
        "horizontal_band" => Some(&[
            "readings::extended::tests::horizontal_band_is_null_without_two_levels_or_atr",
            "readings::extended::band::tests::horizontal_band_requires_two_levels",
            "readings::extended::band::tests::horizontal_band_equal_levels_form_a_zero_width_cluster",
        ]),
        _ => super::audit_indicator_edge(ident),
    }
}

pub fn indicator_availability(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "fibonacci" => Some(&[
            "per_row_extended_indicators::fibonacci_availability_starts_at_both_confirmed_anchors",
        ]),
        "horizontal_band" => Some(&[
            "per_row_extended_indicators::horizontal_band_availability_starts_at_two_confirmed_levels",
        ]),
        "pivot_sequence" => Some(&[
            "per_row_extended_indicators::pivot_sequence_availability_starts_at_two_confirmed_pivots",
        ]),
        _ => None,
    }
}

pub fn event_formula_extra(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "level.break" => {
            Some(&["events::level::tests::a_break_requires_the_previous_close_to_cross_the_level"])
        }
        "level.cross" => Some(&[
            "events::level::tests::a_cross_compares_the_previous_close_with_the_current_level",
        ]),
        "level.fib_test" => Some(&[
            "events::extended::tests::a_fibonacci_level_inside_the_bar_range_is_tested",
            "events::extended::tests::every_tested_fibonacci_level_emits_an_event",
        ]),
        "level.test" => {
            Some(&["events::level::tests::a_test_is_a_bar_range_intersection_not_a_close_distance"])
        }
        "signal.climax_continuation" => Some(&[
            "events::extended::tests::a_climax_continuation_direction_follows_the_close_position",
        ]),
        "signal.compression_breakout" => Some(&[
            "events::compression::tests::the_trigger_bar_does_not_have_to_carry_the_coiling_code",
            "events::compression::tests::a_coiling_window_followed_by_a_breakout_emits_one_event",
        ]),
        _ => super::audit_or_profile_event_formula(ident),
    }
}

pub fn event_edge_extra(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "level.fib_test" => Some(&[
            "events::extended::tests::a_fibonacci_level_outside_the_bar_range_is_not_tested",
        ]),
        _ => None,
    }
}

pub fn event_golden_override(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "signal.breakout_retest_hold" => {
            Some(&["retest_events_golden::the_retest_events_match_the_golden_fixture"])
        }
        "signal.profile_va_acceptance"
        | "level.profile_hvn_test"
        | "level.profile_lvn_test"
        | "level.profile_session_poc_test"
        | "level.profile_session_va_break"
        | "signal.profile_session_va_acceptance"
        | "level.profile_naked_poc_test"
        | "level.fib_extension_test"
        | "signal.fib_reaction"
        | "level.fib_break"
        | "level.fib_invalidation"
        | "level.fib_confluence_test" => {
            Some(&["event_validation::extended_and_session_events_match_their_fixtures"])
        }
        _ => None,
    }
}

pub fn event_availability_override(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "signal.lower_high_sequence" | "signal.lower_low_sequence" => Some(&[
            "event_validation::sequence_events_record_the_pivot_occurrence_and_availability",
        ]),
        _ => None,
    }
}
