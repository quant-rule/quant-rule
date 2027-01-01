# Indicator Verification Matrix

- Date: 2026-11-06 (UTC)
- Status: Generated from `docs/registry/verification.json`
- Claim type: evidence map; no edge claim

`✅` row-level or tool gate; `◐` family-level evidence; `R` generated regression lock; `—` not applicable.

| # | Indicator | Code | Area | L/D/S | Registry | Construct test | Predictive | F | C | D | G | E | A | N | P | M | Status |
|---:|---|---:|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | `ema` | 1 | Base | 0/0/2 | ✅ | per_row_base::ema_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 2 | `rsi` | 2 | Base | 0/4/2 | ✅ | per_row_base::rsi_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 3 | `atr` | 3 | Base | 0/0/0 | ✅ | per_row_base::atr_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 4 | `rvol` | 4 | 3 Participation | 0/2/3 | ✅ | per_row_extended_indicators::rvol_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 5 | `macd` | 5 | Base | 0/0/3 | ✅ | per_row_base_remaining_indicators::macd_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 6 | `pivots` | 6 | 6 Structure | 3/0/0 | ✅ | per_row_base::pivots_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 7 | `context` | 7 | Base | 0/0/4 | ✅ | context_golden::the_context_matches_the_golden_fixture | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 8 | `progression` | 8 | Base | 0/0/0 | ✅ | progression::tests::the_series_length_matches_the_readings_length | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 9 | `adx` | 9 | Base | 0/0/1 | ✅ | per_row_base_remaining_indicators::adx_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 10 | `dmi` | 10 | Base | 0/0/1 | ✅ | per_row_base_remaining_indicators::dmi_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 11 | `vwap` | 11 | 1 Volume-weighted price | 3/4/3 | ✅ | per_row_extended_indicators::vwap_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 12 | `volume_profile` | 12 | 2 Volume by price | 10/2/6 | ✅ | per_row_extended_indicators::volume_profile_row_contract, profile_fibonacci_extended::volume_profile_spreads_volume_across_the_bar_range, profile_fibonacci_extended::session_composite_and_naked_poc_readings_develop_and_bound, volume_profile_fibonacci_contract::volume_profile_hvn_lvn_include_a_qualifying_poc, profile_session_golden::multi_session_volume_profile_matches_the_golden_fixture, volume_profile_fibonacci_remediation::profile_poc_equal_bin_tie_chooses_lowest_bin, volume_profile_fibonacci_remediation::value_area_tie_expands_lower_side, volume_profile_fibonacci_remediation::partial_session_starts_from_first_observed_session_bar, volume_profile_fibonacci_remediation::insufficient_composite_sessions_publish_null_until_third_session, volume_profile_fibonacci_remediation::naked_poc_retention_evicts_oldest_completed_session, events::extended::tests::profile_fib_extended::profile_band_rearm_uses_the_previous_bar_atr | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 13 | `volume_climax` | 13 | 3 Participation | 0/2/2 | ✅ | per_row_extended_indicators::volume_climax_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 14 | `absorption` | 14 | 3 Participation | 1/0/2 | ✅ | per_row_extended_indicators::absorption_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 15 | `volume_oscillator` | 15 | 3 Participation | 0/0/1 | ✅ | per_row_extended_indicators::volume_oscillator_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 16 | `obv` | 16 | 4 Volume-price flow | 0/4/2 | ✅ | per_row_extended_indicators::obv_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 17 | `cmf` | 17 | 4 Volume-price flow | 0/4/2 | ✅ | per_row_extended_indicators::cmf_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 18 | `mfi` | 18 | 4 Volume-price flow | 0/4/2 | ✅ | per_row_extended_indicators::mfi_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 19 | `ad_line` | 19 | 4 Volume-price flow | 0/2/1 | ✅ | per_row_extended_indicators::ad_line_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 20 | `atr_term` | 20 | 5 Volatility structure | 0/2/3 | ✅ | per_row_extended_indicators::atr_term_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 21 | `range_expansion` | 21 | 5 Volatility structure | 0/0/2 | ✅ | per_row_extended_indicators::range_expansion_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 22 | `mar` | 22 | 5 Volatility structure | 0/0/1 | ✅ | per_row_extended_indicators::mar_row_contract | not_applicable | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 23 | `keltner` | 23 | 5 Volatility structure | 1/0/2 | ✅ | per_row_extended_indicators::keltner_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 24 | `donchian` | 24 | 6 Structure | 1/0/2 | ✅ | per_row_extended_indicators::donchian_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 25 | `swing_structure` | 25 | 6 Structure | 0/0/1 | ✅ | per_row_extended_indicators::swing_structure_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 26 | `level_strength` | 26 | 6 Structure | 1/0/1 | ✅ | per_row_extended_indicators::level_strength_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 27 | `aroon` | 27 | 6 Structure | 0/0/2 | ✅ | per_row_extended_indicators::aroon_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 28 | `bos_choch` | 28 | 6 Structure | 2/0/0 | ✅ | per_row_extended_indicators::bos_choch_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 29 | `candle_anatomy` | 29 | 7 Candle anatomy and gaps | 1/0/4 | ✅ | per_row_extended_indicators::candle_anatomy_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 30 | `candle_pattern` | 30 | 7 Candle anatomy and gaps | 0/0/7 | ✅ | per_row_extended_indicators::candle_pattern_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 31 | `gap` | 31 | 7 Candle anatomy and gaps | 2/0/2 | ✅ | per_row_extended_indicators::gap_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 32 | `path_efficiency` | 32 | 8 Path and duration | 0/0/1 | ✅ | per_row_extended_indicators::path_efficiency_row_contract | not_applicable | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 33 | `direction_changes` | 33 | 8 Path and duration | 0/0/1 | ✅ | per_row_extended_indicators::direction_changes_row_contract | not_applicable | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 34 | `bars_since_extreme` | 34 | 8 Path and duration | 0/0/2 | ✅ | per_row_extended_indicators::bars_since_extreme_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 35 | `drawdown_atr` | 35 | 8 Path and duration | 0/0/2 | ✅ | per_row_extended_indicators::drawdown_atr_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 36 | `range_position` | 36 | 8 Path and duration | 0/0/1 | ✅ | per_row_extended_indicators::range_position_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 37 | `relative_strength` | 37 | 9 Cross-asset | 0/2/1 | ✅ | per_row_panel_indicators::relative_strength_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 38 | `lead_lag` | 38 | 9 Cross-asset | 0/2/1 | ✅ | per_row_panel_indicators::lead_lag_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 39 | `breadth` | 39 | 9 Cross-asset | 0/2/1 | ✅ | per_row_panel_indicators::breadth_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 40 | `co_movement` | 40 | 9 Cross-asset | 0/0/1 | ✅ | per_row_panel_indicators::co_movement_row_contract | not_applicable | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 41 | `dispersion` | 41 | 9 Cross-asset | 0/0/1 | ✅ | per_row_panel_indicators::dispersion_row_contract | not_applicable | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 42 | `session` | 42 | 10 Calendar and session | 1/0/2 | ✅ | per_row_session_indicators::session_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 43 | `opening_range` | 43 | 10 Calendar and session | 1/0/4 | ✅ | per_row_session_indicators::opening_range_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 44 | `overnight_intraday` | 44 | 10 Calendar and session | 0/0/2 | ✅ | per_row_session_indicators::overnight_intraday_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 45 | `session_range` | 45 | 10 Calendar and session | 0/0/2 | ✅ | per_row_session_indicators::session_range_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 46 | `calendar_bucket` | 46 | 10 Calendar and session | 0/0/0 | ✅ | per_row_session_indicators::calendar_bucket_row_contract | not_applicable | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 47 | `pivot_sequence` | 47 | 6 Structure | 0/0/2 | ✅ | per_row_extended_indicators::pivot_sequence_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 48 | `fibonacci` | 48 | 6 Structure | 5/0/1 | ✅ | per_row_extended_indicators::fibonacci_row_contract, readings::extended::tests::fibonacci_reads_the_confirmed_major_leg, readings::extended::fibonacci::tests::retracement_and_extension_formulas_match_up_and_down_legs, readings::extended::fibonacci::tests::confluence_is_single_linkage_with_exact_tolerance_mean_and_minimum_two, profile_fibonacci_extended::fibonacci_publishes_extensions_secondary_leg_and_confluence, volume_profile_fibonacci_contract::fibonacci_levels_confluence_and_invalidation_follow_the_contract, volume_profile_fibonacci_remediation::session_and_fibonacci_events_are_causal_and_deterministic, events::extended::tests::profile_fib_extended::fibonacci_band_rearm_uses_the_previous_bar_atr, events::extended::tests::profile_fib_extended::fibonacci_episode_window_expires_while_atr_is_missing | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 49 | `horizontal_band` | 49 | 6 Structure | 1/0/0 | ✅ | per_row_extended_indicators::horizontal_band_row_contract, readings::extended::tests::horizontal_band_selects_the_largest_nearest_cluster, readings::extended::band::tests::horizontal_band_largest_cluster_wins, readings::extended::band::tests::horizontal_band_ties_go_to_nearest_close, readings::extended::band::tests::horizontal_band_equal_centers_go_to_lower | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 50 | `momentum` | 50 | — | 0/0/3 | ✅ | per_row_extended_indicators::momentum_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 51 | `volatility_asymmetry` | 51 | — | 0/0/2 | ✅ | per_row_extended_indicators::volatility_asymmetry_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ◐ | partial (family) |
| 52 | `downside_risk` | 52 | — | 0/0/3 | ✅ | per_row_extended_indicators::downside_risk_row_contract | not_applicable | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 53 | `supertrend` | 53 | Base | 0/0/1 | ✅ | per_row_extended_indicators::supertrend_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 54 | `ichimoku` | 54 | Base | 0/0/1 | ✅ | per_row_extended_indicators::ichimoku_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 55 | `bollinger_bands` | 55 | 5 Volatility structure | 0/0/1 | ✅ | per_row_extended_indicators::bollinger_bands_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 56 | `chaikin_volatility` | 56 | 5 Volatility structure | 0/0/0 | ✅ | per_row_extended_indicators::chaikin_volatility_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 57 | `stochastic` | 57 | — | 0/0/1 | ✅ | per_row_extended_indicators::stochastic_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 58 | `cci` | 58 | — | 0/0/1 | ✅ | per_row_extended_indicators::cci_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 59 | `tsi` | 59 | — | 0/0/1 | ✅ | per_row_extended_indicators::tsi_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 60 | `historical_extreme_range_ratio` | 60 | — | 0/0/0 | ✅ | per_row_extended_indicators::historical_extreme_range_ratio_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 61 | `adverse_close_streak` | 61 | — | 0/0/0 | ✅ | per_row_extended_indicators::adverse_close_streak_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 62 | `anchored_vwap` | 62 | — | 0/0/1 | ✅ | per_row_extended_indicators::anchored_vwap_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 63 | `rvol_time_of_day` | 63 | — | 0/0/0 | ✅ | per_row_extended_indicators::rvol_time_of_day_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 64 | `high_activity_limited_progress` | 64 | — | 1/0/3 | ✅ | per_row_extended_indicators::high_activity_limited_progress_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 65 | `force_index` | 65 | — | 0/0/1 | ✅ | per_row_extended_indicators::force_index_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 66 | `chaikin_oscillator` | 66 | — | 0/0/0 | ✅ | per_row_extended_indicators::chaikin_oscillator_row_contract, readings::extended::oscillators::tests::chaikin_oscillator_is_null_at_and_after_a_zero_range_bar, readings::extended::oscillators::tests::chaikin_oscillator_is_never_seeded_from_a_zero_range_first_bar, readings::extended::oscillators::tests::chaikin_oscillator_uses_shared_missing_volume_null_semantics, per_row_extended_indicators::chaikin_oscillator_zero_range_bars_publish_null | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 67 | `close_location_volume_pressure` | 67 | 12 Liquidity | 0/0/0 | ✅ | per_row_extended_indicators::close_location_volume_pressure_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 68 | `price_impact_proxy` | 68 | 12 Liquidity | 0/0/0 | ✅ | per_row_extended_indicators::price_impact_proxy_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 69 | `volume_per_range` | 69 | 12 Liquidity | 0/0/0 | ✅ | per_row_extended_indicators::volume_per_range_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 70 | `confirmed_pivot_rejection` | 70 | 12 Liquidity | 0/0/2 | ✅ | per_row_extended_indicators::confirmed_pivot_rejection_row_contract, readings::extended::tests::pivot_rejection::confirmed_pivot_rejection_evaluates_the_latest_high_after_a_later_low, readings::extended::tests::pivot_rejection::confirmed_pivot_rejection_evaluates_the_latest_low_after_a_later_high, readings::extended::tests::pivot_rejection::confirmed_pivot_rejection_high_wins_same_bar_tie, readings::extended::tests::pivot_rejection::confirmed_pivot_rejection_is_causal_and_deterministic | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 71 | `chart_pattern` | 71 | — | 0/0/1 | ✅ | per_row_extended_indicators::chart_pattern_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 72 | `equal_highs_lows` | 72 | — | 1/0/0 | ✅ | per_row_extended_indicators::equal_highs_lows_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 73 | `measured_move_targets` | 73 | — | 1/0/1 | ✅ | per_row_extended_indicators::measured_move_targets_row_contract, events::extended::tests::audit::measured_move_target_identity_is_the_numeric_target_price | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 74 | `run_length` | 74 | — | 0/0/0 | ✅ | per_row_extended_indicators::run_length_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 75 | `pullback_depth` | 75 | — | 0/0/0 | ✅ | per_row_extended_indicators::pullback_depth_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 76 | `bar_overlap_ratio` | 76 | — | 0/0/0 | ✅ | per_row_extended_indicators::bar_overlap_ratio_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 77 | `range_compression_ratio` | 77 | — | 0/0/0 | ✅ | per_row_extended_indicators::range_compression_ratio_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 78 | `choppiness_index` | 78 | — | 0/0/0 | ✅ | per_row_extended_indicators::choppiness_index_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 79 | `relative_strength_slope` | 79 | — | 0/0/0 | ✅ | per_row_panel_indicators::relative_strength_slope_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 80 | `leadership_rotation` | 80 | — | 0/0/1 | ✅ | per_row_panel_indicators::leadership_rotation_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 81 | `cross_asset_spread` | 81 | — | 0/0/0 | ✅ | per_row_panel_indicators::cross_asset_spread_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 82 | `time_of_day_baseline` | 82 | — | 0/0/0 | ✅ | per_row_extended_indicators::time_of_day_baseline_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 83 | `session_opening_gap` | 83 | — | 0/0/0 | ✅ | per_row_extended_indicators::session_opening_gap_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 84 | `session_overlap` | 84 | — | 0/0/0 | ✅ | per_row_extended_indicators::session_overlap_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 85 | `opening_range_extension` | 85 | — | 0/0/1 | ✅ | per_row_extended_indicators::opening_range_extension_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 86 | `calendar_seasonality_baseline` | 86 | — | 0/0/0 | ✅ | per_row_extended_indicators::calendar_seasonality_baseline_row_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 87 | `anchored_price_activity` | 87 | 12 Liquidity | 0/0/1 | ✅ | elpm_activity_golden::anchored_price_activity_row_contract, elpm_pressure::anchored_price_activity_pressure_readings_contract | pending | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |
| 88 | `balance_price` | 88 | 2 Volume by price | 1/0/0 | ✅ | per_row_extended_indicators::balance_price_row_contract | not_applicable | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | — | — | ✅ | partial (family) |

## Area totals

| Area | Indicators | L | D | S | Total |
|---|---:|---:|---:|---:|---:|
| Base | 10 | 0 | 4 | 15 | 19 |
| 1 Volume-weighted price | 1 | 3 | 4 | 3 | 10 |
| 2 Volume by price | 2 | 11 | 2 | 6 | 19 |
| 3 Participation | 4 | 1 | 4 | 8 | 13 |
| 4 Volume-price flow | 4 | 0 | 14 | 7 | 21 |
| 5 Volatility structure | 6 | 1 | 2 | 9 | 12 |
| 6 Structure | 9 | 13 | 0 | 9 | 22 |
| 7 Candle anatomy and gaps | 3 | 3 | 0 | 13 | 16 |
| 8 Path and duration | 5 | 0 | 0 | 7 | 7 |
| 9 Cross-asset | 5 | 0 | 6 | 5 | 11 |
| 10 Calendar and session | 5 | 2 | 0 | 10 | 12 |
| 12 Liquidity | 5 | 0 | 0 | 3 | 3 |
| **Total** | **88** | **37** | **36** | **115** | **188** |
