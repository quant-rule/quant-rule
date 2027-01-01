//! Static evidence maps for the verification manifest.
//!
//! Each map names the test that proves one construct. The data is
//! reviewed evidence, not a heuristic: an entry is added only when the
//! named test exists and covers the row.

mod events;
pub use events::{
    event_availability_override, event_edge_extra, event_formula_extra, event_golden_override,
    indicator_availability, indicator_edge_extra, indicator_formula_extra, row_event_golden,
    row_event_precedence, row_event_tests,
};

/// Additional per-class indicator evidence appended after the row contract.
pub fn indicator_class_extra(ident: &str, class: &str) -> Option<&'static [&'static str]> {
    match (ident, class) {
        ("volume_profile", "causality") => Some(&[
            "domain_properties::domain_readings_are_causal_and_deterministic",
            "extended_readings_golden::appending_bars_does_not_change_past_readings",
        ]),
        ("volume_profile", "determinism") => Some(&[
            "domain_properties::domain_readings_are_causal_and_deterministic",
            "extended_readings_golden::repeated_computation_is_identical",
        ]),
        ("volume_profile", "golden") => Some(&[
            "extended_readings_golden::the_extended_readings_match_the_golden_fixture",
            "profile_session_golden::multi_session_volume_profile_matches_the_golden_fixture",
        ]),
        ("fibonacci", "causality") => Some(&[
            "domain_properties::domain_readings_are_causal_and_deterministic",
            "extended_readings_golden::appending_bars_does_not_change_past_readings",
        ]),
        ("fibonacci", "determinism") => Some(&[
            "domain_properties::domain_readings_are_causal_and_deterministic",
            "extended_readings_golden::repeated_computation_is_identical",
        ]),
        ("fibonacci", "golden") => {
            Some(&["extended_readings_golden::the_extended_readings_match_the_golden_fixture"])
        }
        _ => None,
    }
}

/// Additional event evidence for the profile/Fibonacci ATR semantics fix.
pub(super) fn profile_fibonacci_event_formula(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "level.fib_test" | "level.fib_extension_test" | "level.fib_confluence_test" => Some(&[
            "events::extended::tests::profile_fib_extended::fibonacci_band_rearm_uses_the_previous_bar_atr",
        ]),
        "level.profile_poc_test" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_band_rearm_uses_the_previous_bar_atr",
        ]),
        "level.profile_vah_test"
        | "level.profile_val_test"
        | "level.profile_hvn_test"
        | "level.profile_lvn_test"
        | "level.profile_session_poc_test" => Some(&[
            "events::extended::tests::profile_fib_extended::profile_node_and_session_tests_rearm_only_after_leaving",
        ]),
        "signal.fib_reaction" | "level.fib_break" => Some(&[
            "events::extended::tests::profile_fib_extended::fibonacci_episode_window_expires_while_atr_is_missing",
        ]),
        "level.vwap_cross" => {
            Some(&["events::extended::tests::audit::vwap_cross_equality_is_not_a_cross"])
        }
        "signal.obv_slope" | "signal.profile_skew" | "signal.vwap_slope" => Some(&[
            "events::extended::tests::audit::sign_change_events_publish_neutral_direction_on_zero",
        ]),
        "signal.cmf_cross" => Some(&[
            "events::extended::tests::audit::cmf_cross_direction_follows_the_cross_not_the_candle_body",
        ]),
        "signal.measured_move_target_hit" | "level.measured_move_target_test" => Some(&[
            "events::extended::tests::audit::measured_move_target_identity_is_the_numeric_target_price",
        ]),
        "level.profile_va_reentry" => Some(&[
            "events::extended::tests::audit::profile_va_reentry_requires_close_inside_the_value_area",
        ]),
        "signal.ichimoku_cloud_break" => Some(&[
            "events::extended::tests::audit::ichimoku_cloud_break_publishes_boundary_as_primary_and_close_as_reference",
        ]),
        "signal.bollinger_breakout" => Some(&[
            "events::extended::tests::audit::bollinger_breakout_publishes_band_as_primary_and_close_as_reference",
        ]),
        _ => None,
    }
}

/// Indicator formula evidence added by the 2026-12-30 fresh audit remediation.
pub(super) fn audit_indicator_formula(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "measured_move_targets" => Some(&[
            "events::extended::tests::audit::measured_move_target_identity_is_the_numeric_target_price",
        ]),
        "chaikin_oscillator" => Some(&[
            "readings::extended::oscillators::tests::chaikin_oscillator_is_null_at_and_after_a_zero_range_bar",
            "readings::extended::oscillators::tests::chaikin_oscillator_is_never_seeded_from_a_zero_range_first_bar",
            "readings::extended::oscillators::tests::chaikin_oscillator_uses_shared_missing_volume_null_semantics",
            "per_row_extended_indicators::chaikin_oscillator_zero_range_bars_publish_null",
        ]),
        "confirmed_pivot_rejection" => Some(&[
            "readings::extended::tests::pivot_rejection::confirmed_pivot_rejection_evaluates_the_latest_high_after_a_later_low",
            "readings::extended::tests::pivot_rejection::confirmed_pivot_rejection_evaluates_the_latest_low_after_a_later_high",
            "readings::extended::tests::pivot_rejection::confirmed_pivot_rejection_high_wins_same_bar_tie",
            "readings::extended::tests::pivot_rejection::confirmed_pivot_rejection_is_causal_and_deterministic",
        ]),
        _ => None,
    }
}

/// Additional edge evidence for the 2027-01-07 model corrections.
pub(super) fn audit_indicator_edge(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "chaikin_oscillator" => Some(&[
            "readings::extended::oscillators::tests::chaikin_oscillator_is_null_at_and_after_a_zero_range_bar",
            "readings::extended::oscillators::tests::chaikin_oscillator_is_never_seeded_from_a_zero_range_first_bar",
            "readings::extended::oscillators::tests::chaikin_oscillator_uses_shared_missing_volume_null_semantics",
            "per_row_extended_indicators::chaikin_oscillator_zero_range_bars_publish_null",
        ]),
        _ => None,
    }
}

/// Event formula evidence for the 2027-01-07 rejection corrections, falling
/// back to the earlier profile/Fibonacci event evidence map.
pub(super) fn audit_or_profile_event_formula(ident: &str) -> Option<&'static [&'static str]> {
    match ident {
        "signal.confirmed_pivot_rejection_high" => Some(&[
            "events::extended::tests::audit::confirmed_pivot_rejection_high_emits_after_a_later_low",
            "events::extended::tests::audit::confirmed_pivot_rejection_high_wins_the_same_bar_tie",
            "events::extended::tests::audit::confirmed_pivot_rejection_events_are_causal_and_deterministic",
        ]),
        "signal.confirmed_pivot_rejection_low" => Some(&[
            "events::extended::tests::audit::confirmed_pivot_rejection_low_emits_after_a_later_high",
            "events::extended::tests::audit::confirmed_pivot_rejection_high_wins_the_same_bar_tie",
            "events::extended::tests::audit::confirmed_pivot_rejection_events_are_causal_and_deterministic",
        ]),
        _ => profile_fibonacci_event_formula(ident),
    }
}

/// Precedence evidence for the 2027-01-07 high-rejection tie rule.
pub(super) fn audit_event_precedence(ident: &str) -> Option<&'static str> {
    match ident {
        "signal.confirmed_pivot_rejection_high" => Some(
            "events::extended::tests::audit::confirmed_pivot_rejection_high_wins_the_same_bar_tie",
        ),
        _ => None,
    }
}

/// Indicator families in the generated matrix.
pub const AREAS: &[(&str, &[&str])] = &[
    (
        "Base",
        &[
            "ema",
            "rsi",
            "atr",
            "macd",
            "context",
            "progression",
            "adx",
            "dmi",
            "supertrend",
            "ichimoku",
        ],
    ),
    ("1 Volume-weighted price", &["vwap"]),
    ("2 Volume by price", &["volume_profile", "balance_price"]),
    (
        "3 Participation",
        &["rvol", "volume_climax", "absorption", "volume_oscillator"],
    ),
    ("4 Volume-price flow", &["obv", "cmf", "mfi", "ad_line"]),
    (
        "5 Volatility structure",
        &[
            "atr_term",
            "range_expansion",
            "mar",
            "keltner",
            "bollinger_bands",
            "chaikin_volatility",
        ],
    ),
    (
        "6 Structure",
        &[
            "pivots",
            "donchian",
            "swing_structure",
            "pivot_sequence",
            "fibonacci",
            "horizontal_band",
            "level_strength",
            "aroon",
            "bos_choch",
        ],
    ),
    (
        "7 Candle anatomy and gaps",
        &["candle_anatomy", "candle_pattern", "gap"],
    ),
    (
        "8 Path and duration",
        &[
            "path_efficiency",
            "direction_changes",
            "bars_since_extreme",
            "drawdown_atr",
            "range_position",
        ],
    ),
    (
        "9 Cross-asset",
        &[
            "relative_strength",
            "lead_lag",
            "breadth",
            "co_movement",
            "dispersion",
        ],
    ),
    (
        "10 Calendar and session",
        &[
            "session",
            "opening_range",
            "overnight_intraday",
            "session_range",
            "calendar_bucket",
        ],
    ),
    (
        "12 Liquidity",
        &[
            "close_location_volume_pressure",
            "price_impact_proxy",
            "volume_per_range",
            "confirmed_pivot_rejection",
            "anchored_price_activity",
        ],
    ),
];

pub const ROW_INDICATOR_CONTRACTS: &[&str] = &[
    "calendar_seasonality_baseline",
    "opening_range_extension",
    "session_overlap",
    "session_opening_gap",
    "time_of_day_baseline",
    "choppiness_index",
    "range_compression_ratio",
    "bar_overlap_ratio",
    "pullback_depth",
    "run_length",
    "measured_move_targets",
    "equal_highs_lows",
    "chart_pattern",
    "confirmed_pivot_rejection",
    "volume_per_range",
    "price_impact_proxy",
    "close_location_volume_pressure",
    "chaikin_oscillator",
    "force_index",
    "high_activity_limited_progress",
    "rvol_time_of_day",
    "anchored_vwap",
    "adverse_close_streak",
    "historical_extreme_range_ratio",
    "tsi",
    "cci",
    "stochastic",
    "absorption",
    "ad_line",
    "aroon",
    "atr_term",
    "bollinger_bands",
    "chaikin_volatility",
    "ichimoku",
    "supertrend",
    "bars_since_extreme",
    "bos_choch",
    "candle_anatomy",
    "candle_pattern",
    "cmf",
    "direction_changes",
    "donchian",
    "drawdown_atr",
    "downside_risk",
    "fibonacci",
    "gap",
    "horizontal_band",
    "keltner",
    "level_strength",
    "mar",
    "momentum",
    "mfi",
    "obv",
    "path_efficiency",
    "pivot_sequence",
    "range_expansion",
    "range_position",
    "rvol",
    "swing_structure",
    "volume_climax",
    "volume_oscillator",
    "volume_profile",
    "balance_price",
    "volatility_asymmetry",
    "vwap",
];

pub const ROW_PANEL_CONTRACTS: &[&str] = &[
    "cross_asset_spread",
    "leadership_rotation",
    "relative_strength_slope",
    "breadth",
    "co_movement",
    "dispersion",
    "lead_lag",
    "relative_strength",
];

pub const ROW_SESSION_CONTRACTS: &[&str] = &[
    "calendar_bucket",
    "opening_range",
    "overnight_intraday",
    "session",
    "session_range",
];

pub fn row_base_contract(ident: &str) -> Option<&'static str> {
    match ident {
        "adx" => Some("per_row_base_remaining_indicators::adx_row_contract"),
        "atr" => Some("per_row_base::atr_row_contract"),
        "dmi" => Some("per_row_base_remaining_indicators::dmi_row_contract"),
        "ema" => Some("per_row_base::ema_row_contract"),
        "macd" => Some("per_row_base_remaining_indicators::macd_row_contract"),
        "pivots" => Some("per_row_base::pivots_row_contract"),
        "rsi" => Some("per_row_base::rsi_row_contract"),
        _ => None,
    }
}

pub fn row_indicator_tests(
    ident: &str,
) -> Option<&'static [(&'static str, &'static [&'static str])]> {
    match ident {
        "adx" => Some(&[
            (
                "formula",
                &["readings::adx::tests::an_uptrend_has_positive_direction_and_strength"],
            ),
            ("causality", &["readings::adx::tests::the_series_is_causal"]),
            (
                "determinism",
                &["readings::adx::tests::the_series_is_deterministic"],
            ),
            (
                "edge",
                &["readings::adx::tests::a_flat_series_is_null_not_zero"],
            ),
        ]),
        "atr" => Some(&[
            ("formula", &["per_row_base::atr_row_contract"]),
            ("causality", &["per_row_base::atr_row_contract"]),
            ("determinism", &["per_row_base::atr_row_contract"]),
            ("golden", &["per_row_base::atr_row_contract"]),
            ("edge", &["per_row_base::atr_row_contract"]),
        ]),
        "context" => Some(&[
            (
                "formula",
                &["context_golden::the_context_matches_the_golden_fixture"],
            ),
            (
                "causality",
                &["context_golden::later_candles_do_not_change_earlier_context"],
            ),
            (
                "determinism",
                &["context_golden::the_context_is_deterministic"],
            ),
            (
                "golden",
                &["context_golden::the_context_matches_the_golden_fixture"],
            ),
            (
                "edge",
                &["context_golden::every_available_ratio_retains_a_value_when_the_code_is_null"],
            ),
        ]),
        "dmi" => Some(&[
            (
                "formula",
                &["events::dmi::tests::a_direction_change_emits_one_cross"],
            ),
            ("causality", &["events::dmi::tests::the_series_is_causal"]),
            ("edge", &["events::dmi::tests::a_flat_series_has_no_event"]),
        ]),
        "ema" => Some(&[
            ("formula", &["per_row_base::ema_row_contract"]),
            ("causality", &["per_row_base::ema_row_contract"]),
            ("determinism", &["per_row_base::ema_row_contract"]),
            ("golden", &["per_row_base::ema_row_contract"]),
            ("edge", &["per_row_base::ema_row_contract"]),
        ]),
        "macd" => Some(&[
            (
                "formula",
                &["readings::macd::tests::the_line_is_the_fast_minus_the_slow_ema"],
            ),
            (
                "causality",
                &["readings::macd::tests::appended_bars_do_not_change_earlier_output"],
            ),
            (
                "determinism",
                &["readings::macd::tests::repeated_runs_are_identical"],
            ),
            (
                "edge",
                &["readings::macd::tests::short_and_invalid_inputs_are_all_null"],
            ),
        ]),
        "progression" => Some(&[
            (
                "formula",
                &["progression::tests::the_series_length_matches_the_readings_length"],
            ),
            (
                "causality",
                &["progression::tests::later_bars_do_not_change_earlier_records"],
            ),
            (
                "determinism",
                &["progression::tests::repeated_runs_are_identical"],
            ),
            (
                "golden",
                &["progression_golden::the_per_bar_fixture_matches_the_computed_series"],
            ),
            (
                "edge",
                &["progression::tests::an_empty_series_has_no_bars_and_no_legs"],
            ),
        ]),
        "rsi" => Some(&[
            ("formula", &["per_row_base::rsi_row_contract"]),
            ("causality", &["per_row_base::rsi_row_contract"]),
            ("determinism", &["per_row_base::rsi_row_contract"]),
            ("golden", &["per_row_base::rsi_row_contract"]),
            ("edge", &["per_row_base::rsi_row_contract"]),
        ]),
        _ => None,
    }
}

pub const EXTENDED_EDGE_TESTS: &[&str] = &[
    "edge_cases::a_flat_series_does_not_divide_by_zero",
    "edge_cases::zero_volume_publishes_no_volume_weighted_readings",
    "edge_cases::missing_volume_publishes_no_volume_weighted_readings",
    "edge_cases::price_impact_proxy_nulls_zero_volume_and_zeroes_zero_range",
    "edge_cases::equal_highs_and_lows_are_handled",
];
pub const EVENT_EDGE_TESTS: &[&str] = &["event_edge_cases::event_batches_are_safe_on_edge_inputs"];

pub const EVENT_FIXTURES: &[&str] = &[
    "crates/quantrule-model/tests/fixtures/extended_events_golden.csv",
    "crates/quantrule-model/tests/fixtures/session_events_golden.csv",
];
