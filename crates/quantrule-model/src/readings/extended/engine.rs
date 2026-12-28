//! Computation engine for the extended-reading aggregate.

use quantrule_data::{Candle, TimestampConvention};

use crate::scope::ComputeScope;

use super::super::{PivotScale, ReadingSeries, Readings, momentum, risk, volatility};
use super::anatomy::{AnatomyReadings, anatomy_series};
use super::band::{BandReadings, band_series};
use super::domain_extra::DomainExtraReadings;
use super::fibonacci::{FibonacciReadings, fibonacci_series};
use super::flow::{FlowSeries, flow_series};
use super::participation::participation_series;
use super::profile::ProfileSeries;
use super::structure::{StructureReadings, structure_series};
use super::vwap::vwap_series;
use super::{
    ExtendedConfig, ExtendedReadings, bollinger, chaikin_volatility, ichimoku, supertrend,
};

impl ExtendedReadings {
    /// An all-null batch of the given length.
    #[must_use]
    pub fn empty(len: usize) -> Self {
        let null = || ReadingSeries::new(vec![None; len]);
        Self {
            vwap: null(),
            vwap_distance_atr: null(),
            vwap_slope: null(),
            vwap_band_upper: null(),
            vwap_band_lower: null(),
            poc: null(),
            vah: null(),
            val: null(),
            poc_distance_atr: null(),
            va_position: null(),
            profile_skew: null(),
            profile_concentration: null(),
            poc_migration: null(),
            profile_hvn_nearest: null(),
            profile_lvn_nearest: null(),
            profile_hvn_count: null(),
            profile_lvn_count: null(),
            session_profile_poc: null(),
            session_profile_vah: null(),
            session_profile_val: null(),
            session_profile_va_position: null(),
            session_profile_poc_distance_atr: null(),
            session_profile_poc_migration: null(),
            session_profile_ready: null(),
            composite_poc: null(),
            composite_vah: null(),
            composite_val: null(),
            composite_va_position: null(),
            composite_poc_distance_atr: null(),
            naked_poc_above: null(),
            naked_poc_below: null(),
            naked_poc_above_distance_atr: null(),
            naked_poc_below_distance_atr: null(),
            naked_poc_count: null(),
            profile_session_ids: vec![None; len],
            balance_price: null(),
            balance_price_displacement_atr: null(),
            balance_price_reclaim_signal: null(),
            balance_price_migration_atr: null(),
            balance_price_compression_atr: null(),
            abs_balance_price_displacement_atr: null(),
            balance_price_upper_stretch_atr: null(),
            balance_price_poc_relation: null(),
            rvol_fast: null(),
            rvol_slow: null(),
            rvol_ratio: null(),
            volume_oscillator: null(),
            climax_flag: null(),
            climax_direction: null(),
            climax_strength: null(),
            absorption_flag: null(),
            absorption_direction: null(),
            absorption_strength: null(),
            obv: null(),
            obv_ma: null(),
            obv_slope: null(),
            cmf: null(),
            cmf_slope: null(),
            mfi: null(),
            ad_line: null(),
            ad_ma: null(),
            atr_ratio: null(),
            atr_slope: null(),
            vol_regime: null(),
            range_expansion: null(),
            mar_fast: null(),
            mar_slow: null(),
            mar_ratio: null(),
            keltner_upper: null(),
            keltner_lower: null(),
            keltner_position: null(),
            donchian_upper: null(),
            donchian_lower: null(),
            donchian_position: null(),
            structure_state: null(),
            lower_high_count: null(),
            lower_low_count: null(),
            higher_high_count: null(),
            higher_low_count: null(),
            fib_direction: null(),
            fib_low: null(),
            fib_high: null(),
            fib_236: null(),
            fib_382: null(),
            fib_500: null(),
            fib_618: null(),
            fib_786: null(),
            fib_position: null(),
            fib_nearest_ratio: null(),
            fib_nearest_atr: null(),
            fib_leg_state: null(),
            fib_leg_age_bars: null(),
            fib_origin: null(),
            fib_1272: null(),
            fib_1618: null(),
            fib_2618: null(),
            fib_nearest_extension_ratio: null(),
            fib_nearest_extension_atr: null(),
            fib_secondary_direction: null(),
            fib_secondary_low: null(),
            fib_secondary_high: null(),
            fib_secondary_236: null(),
            fib_secondary_382: null(),
            fib_secondary_500: null(),
            fib_secondary_618: null(),
            fib_secondary_786: null(),
            fib_secondary_position: null(),
            fib_secondary_nearest_ratio: null(),
            fib_confluence_price: null(),
            fib_confluence_count: null(),
            fib_confluence_distance_atr: null(),
            band_upper: null(),
            band_lower: null(),
            band_center: null(),
            band_touches: null(),
            band_age: null(),
            band_width_atr: null(),
            band_position: null(),
            last_pivot_high: null(),
            last_pivot_low: null(),
            level_touches: null(),
            level_age: null(),
            aroon_up: null(),
            aroon_down: null(),
            aroon_osc: null(),
            body_ratio: null(),
            upper_wick_ratio: null(),
            lower_wick_ratio: null(),
            close_position: null(),
            pattern_code: null(),
            pattern_direction: null(),
            gap_atr: null(),
            gap_filled: null(),
            path_efficiency: null(),
            direction_changes: null(),
            bars_since_high: null(),
            bars_since_low: null(),
            drawdown_atr: null(),
            range_position: null(),
            roc: null(),
            momentum_atr: null(),
            momentum_atr_slope: null(),
            upside_share: null(),
            volatility_asymmetry: null(),
            downside_risk: null(),
            risk_regime: null(),
            supertrend: null(),
            supertrend_direction: null(),
            ichimoku_tenkan: null(),
            ichimoku_kijun: null(),
            ichimoku_cloud_upper: null(),
            ichimoku_cloud_lower: null(),
            bollinger_middle: null(),
            bollinger_upper: null(),
            bollinger_lower: null(),
            bollinger_bandwidth: null(),
            chaikin_volatility: null(),
            stochastic_k: null(),
            stochastic_d: null(),
            cci: null(),
            tsi: null(),
            force_index: null(),
            chaikin_oscillator: null(),
            historical_extreme_range_ratio: null(),
            adverse_close_streak: null(),
            anchored_vwap: null(),
            rvol_time_of_day: null(),
            close_location_volume_pressure: null(),
            price_impact_proxy: null(),
            volume_per_range: null(),
            confirmed_pivot_rejection: null(),
            equal_highs_lows_flag: null(),
            equal_highs_lows_level: null(),
            measured_move_target: null(),
            measured_move_target_state: null(),
            chart_pattern_code: null(),
            chart_pattern_direction: null(),
            high_activity_limited_progress_flag: null(),
            high_activity_limited_progress_direction: null(),
            run_length: null(),
            pullback_depth: null(),
            bar_overlap_ratio: null(),
            range_compression_ratio: null(),
            choppiness_index: null(),
            naked_poc_tests: Vec::new(),
            fib_leg_ids: vec![None; len],
            fib_leg_directions: vec![None; len],
            fib_leg_origins: vec![None; len],
        }
    }

    /// Computes the extended readings over the candles with the major pivot
    /// scale.
    ///
    /// `readings.atr14` supplies the ATR for the distance outputs. A missing
    /// ATR makes the distance `None`; the VWAP and profile still publish.
    #[must_use]
    pub fn compute(candles: &[Candle], readings: &Readings, config: &ExtendedConfig) -> Self {
        Self::compute_with_scale(candles, readings, config, PivotScale::Major)
    }

    /// Computes the extended readings with an explicit structure pivot scale.
    ///
    /// The structure readings read confirmed pivots of `structure_scale`; the
    /// default [`ExtendedReadings::compute`] keeps the major scale. A candidate
    /// or a future pivot never affects an earlier bar.
    #[must_use]
    pub fn compute_with_scale(
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        structure_scale: PivotScale,
    ) -> Self {
        Self::compute_with_scope(
            candles,
            readings,
            config,
            structure_scale,
            &ComputeScope::all(),
        )
    }

    pub(crate) fn compute_with_scope(
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        structure_scale: PivotScale,
        scope: &ComputeScope,
    ) -> Self {
        Self::compute_with_scope_convention(
            candles,
            readings,
            config,
            structure_scale,
            scope,
            0,
            TimestampConvention::Open,
        )
    }

    pub(crate) fn compute_with_scope_convention(
        candles: &[Candle],
        readings: &Readings,
        config: &ExtendedConfig,
        structure_scale: PivotScale,
        scope: &ComputeScope,
        timeframe_secs: u64,
        convention: TimestampConvention,
    ) -> Self {
        let len = candles.len();
        let need_vwap =
            scope.needs_any_indicator(&["vwap", "absorption", "high_activity_limited_progress"]);
        let (vwap, mad) = if need_vwap {
            vwap_series(candles, config.vwap_window)
        } else {
            (vec![None; len], vec![None; len])
        };
        let mut distance = vec![None; len];
        let mut slope = vec![None; len];
        let mut upper = vec![None; len];
        let mut lower = vec![None; len];
        if need_vwap {
            for (bar, value) in vwap.iter().enumerate() {
                let Some(center) = value else { continue };
                // Only the ATR distance needs ATR. The bands and the slope are
                // VWAP/MAD only and must publish when ATR is disabled.
                if let Some(atr) = readings.atr14.get(bar).filter(|atr| *atr > 0.0) {
                    distance[bar] = Some((candles[bar].close() - center) / atr);
                }
                if let Some(deviation) = mad[bar] {
                    upper[bar] = Some(center + config.vwap_band_mad * deviation);
                    lower[bar] = Some(center - config.vwap_band_mad * deviation);
                }
                if bar >= config.vwap_window {
                    let prior = bar - config.vwap_window;
                    if let Some(previous) = vwap[prior] {
                        slope[bar] = Some(center - previous);
                    }
                }
            }
        }

        let profile = if scope.needs_any_indicator(&[
            "volume_profile",
            "balance_price",
            "absorption",
            "high_activity_limited_progress",
        ]) {
            ProfileSeries::compute_with_convention(
                candles,
                readings,
                config,
                timeframe_secs,
                convention,
            )
        } else {
            ProfileSeries::empty(len)
        };
        let (
            rvol_fast,
            rvol_slow,
            rvol_ratio,
            volume_oscillator,
            climax_flag,
            climax_direction,
            climax_strength,
            absorption_flag,
            absorption_direction,
            absorption_strength,
        ) = if scope.needs_any_indicator(&[
            "rvol",
            "volume_climax",
            "absorption",
            "volume_oscillator",
        ]) {
            participation_series(candles, readings, config, &vwap, &profile.poc, scope)
        } else {
            (
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
                vec![None; len],
            )
        };
        let flow = if scope.needs_any_indicator(&["obv", "cmf", "mfi", "ad_line"]) {
            flow_series(candles, config)
        } else {
            FlowSeries::empty(len)
        };
        let structure = if scope.needs_any_indicator(&[
            "atr_term",
            "range_expansion",
            "mar",
            "keltner",
            "donchian",
            "swing_structure",
            "bos_choch",
            "level_strength",
            "aroon",
        ]) {
            structure_series(candles, readings, config, structure_scale, scope)
        } else {
            StructureReadings::empty(len)
        };
        let fibonacci = if scope.needs_indicator("fibonacci") {
            fibonacci_series(candles, readings, config)
        } else {
            FibonacciReadings::empty(len)
        };
        let band = if scope.needs_indicator("horizontal_band") {
            band_series(candles, readings, config)
        } else {
            BandReadings::empty(len)
        };
        let anatomy = if scope.needs_any_indicator(&[
            "candle_anatomy",
            "candle_pattern",
            "gap",
            "path_efficiency",
            "direction_changes",
            "bars_since_extreme",
            "drawdown_atr",
            "range_position",
        ]) {
            anatomy_series(candles, readings, config, scope)
        } else {
            AnatomyReadings::empty(len)
        };
        let momentum = if scope.needs_indicator("momentum") {
            momentum::momentum(candles, readings)
        } else {
            momentum::MomentumSeries::empty(len)
        };
        let asymmetry = if scope.needs_indicator("volatility_asymmetry") {
            volatility::volatility_asymmetry(candles)
        } else {
            volatility::VolatilityAsymmetrySeries::empty(len)
        };
        let risk = if scope.needs_indicator("downside_risk") {
            risk::downside_risk(candles, readings)
        } else {
            risk::RiskSeries::empty(len)
        };
        let supertrend = if config.premise_wave1 && scope.needs_indicator("supertrend") {
            supertrend::supertrend(candles, readings)
        } else {
            supertrend::SupertrendSeries::empty(len)
        };
        let ichimoku = if config.premise_wave1 && scope.needs_indicator("ichimoku") {
            ichimoku::ichimoku(candles)
        } else {
            ichimoku::IchimokuSeries::empty(len)
        };
        let bollinger = if config.premise_wave1 && scope.needs_indicator("bollinger_bands") {
            bollinger::bollinger(candles)
        } else {
            bollinger::BollingerSeries::empty(len)
        };
        let chaikin_volatility =
            if config.premise_wave1 && scope.needs_indicator("chaikin_volatility") {
                chaikin_volatility::chaikin_volatility(candles)
            } else {
                vec![None; len]
            };
        let domain_extra = if config.premise_wave1
            && scope.needs_any_indicator(&[
                "stochastic",
                "cci",
                "tsi",
                "force_index",
                "chaikin_oscillator",
                "historical_extreme_range_ratio",
                "adverse_close_streak",
                "anchored_vwap",
                "rvol_time_of_day",
                "close_location_volume_pressure",
                "price_impact_proxy",
                "volume_per_range",
                "confirmed_pivot_rejection",
                "equal_highs_lows",
                "measured_move_targets",
                "chart_pattern",
                "high_activity_limited_progress",
                "run_length",
                "pullback_depth",
                "bar_overlap_ratio",
                "range_compression_ratio",
                "choppiness_index",
            ]) {
            DomainExtraReadings::compute(candles, readings, config, scope)
        } else {
            DomainExtraReadings::empty(len)
        };
        Self {
            vwap: ReadingSeries::new(vwap),
            vwap_distance_atr: ReadingSeries::new(distance),
            vwap_slope: ReadingSeries::new(slope),
            vwap_band_upper: ReadingSeries::new(upper),
            vwap_band_lower: ReadingSeries::new(lower),
            poc: ReadingSeries::new(profile.poc.clone()),
            vah: ReadingSeries::new(profile.vah.clone()),
            val: ReadingSeries::new(profile.val.clone()),
            poc_distance_atr: ReadingSeries::new(profile.poc_distance_atr),
            va_position: ReadingSeries::new(profile.va_position),
            profile_skew: ReadingSeries::new(profile.skew),
            profile_concentration: ReadingSeries::new(profile.concentration),
            poc_migration: ReadingSeries::new(profile.poc_migration),
            profile_hvn_nearest: ReadingSeries::new(profile.hvn_nearest),
            profile_lvn_nearest: ReadingSeries::new(profile.lvn_nearest),
            profile_hvn_count: ReadingSeries::new(profile.hvn_count),
            profile_lvn_count: ReadingSeries::new(profile.lvn_count),
            session_profile_poc: ReadingSeries::new(profile.session_profile_poc),
            session_profile_vah: ReadingSeries::new(profile.session_profile_vah),
            session_profile_val: ReadingSeries::new(profile.session_profile_val),
            session_profile_va_position: ReadingSeries::new(profile.session_profile_va_position),
            session_profile_poc_distance_atr: ReadingSeries::new(
                profile.session_profile_poc_distance_atr,
            ),
            session_profile_poc_migration: ReadingSeries::new(
                profile.session_profile_poc_migration,
            ),
            session_profile_ready: ReadingSeries::new(profile.session_profile_ready),
            composite_poc: ReadingSeries::new(profile.composite_poc),
            composite_vah: ReadingSeries::new(profile.composite_vah),
            composite_val: ReadingSeries::new(profile.composite_val),
            composite_va_position: ReadingSeries::new(profile.composite_va_position),
            composite_poc_distance_atr: ReadingSeries::new(profile.composite_poc_distance_atr),
            naked_poc_above: ReadingSeries::new(profile.naked_poc_above),
            naked_poc_below: ReadingSeries::new(profile.naked_poc_below),
            naked_poc_above_distance_atr: ReadingSeries::new(profile.naked_poc_above_distance_atr),
            naked_poc_below_distance_atr: ReadingSeries::new(profile.naked_poc_below_distance_atr),
            naked_poc_count: ReadingSeries::new(profile.naked_poc_count),
            profile_session_ids: profile.session_ids,
            balance_price: ReadingSeries::new(profile.balance_price),
            balance_price_displacement_atr: ReadingSeries::new(
                profile.balance_price_displacement_atr,
            ),
            balance_price_reclaim_signal: ReadingSeries::new(profile.balance_price_reclaim_signal),
            balance_price_migration_atr: ReadingSeries::new(profile.balance_price_migration_atr),
            balance_price_compression_atr: ReadingSeries::new(
                profile.balance_price_compression_atr,
            ),
            abs_balance_price_displacement_atr: ReadingSeries::new(
                profile.abs_balance_price_displacement_atr,
            ),
            balance_price_upper_stretch_atr: ReadingSeries::new(
                profile.balance_price_upper_stretch_atr,
            ),
            balance_price_poc_relation: ReadingSeries::new(profile.balance_price_poc_relation),
            rvol_fast: ReadingSeries::new(rvol_fast),
            rvol_slow: ReadingSeries::new(rvol_slow),
            rvol_ratio: ReadingSeries::new(rvol_ratio),
            volume_oscillator: ReadingSeries::new(volume_oscillator),
            climax_flag: ReadingSeries::new(climax_flag),
            climax_direction: ReadingSeries::new(climax_direction),
            climax_strength: ReadingSeries::new(climax_strength),
            absorption_flag: ReadingSeries::new(absorption_flag),
            absorption_direction: ReadingSeries::new(absorption_direction),
            absorption_strength: ReadingSeries::new(absorption_strength),
            obv: ReadingSeries::new(flow.obv),
            obv_ma: ReadingSeries::new(flow.obv_ma),
            obv_slope: ReadingSeries::new(flow.obv_slope),
            cmf: ReadingSeries::new(flow.cmf),
            cmf_slope: ReadingSeries::new(flow.cmf_slope),
            mfi: ReadingSeries::new(flow.mfi),
            ad_line: ReadingSeries::new(flow.ad_line),
            ad_ma: ReadingSeries::new(flow.ad_ma),
            atr_ratio: ReadingSeries::new(structure.atr_ratio),
            atr_slope: ReadingSeries::new(structure.atr_slope),
            vol_regime: ReadingSeries::new(structure.vol_regime),
            range_expansion: ReadingSeries::new(structure.range_expansion),
            mar_fast: ReadingSeries::new(structure.mar_fast),
            mar_slow: ReadingSeries::new(structure.mar_slow),
            mar_ratio: ReadingSeries::new(structure.mar_ratio),
            keltner_upper: ReadingSeries::new(structure.keltner_upper),
            keltner_lower: ReadingSeries::new(structure.keltner_lower),
            keltner_position: ReadingSeries::new(structure.keltner_position),
            donchian_upper: ReadingSeries::new(structure.donchian_upper),
            donchian_lower: ReadingSeries::new(structure.donchian_lower),
            donchian_position: ReadingSeries::new(structure.donchian_position),
            structure_state: ReadingSeries::new(structure.structure_state),
            lower_high_count: ReadingSeries::new(structure.lower_high_count),
            lower_low_count: ReadingSeries::new(structure.lower_low_count),
            higher_high_count: ReadingSeries::new(structure.higher_high_count),
            higher_low_count: ReadingSeries::new(structure.higher_low_count),
            fib_direction: ReadingSeries::new(fibonacci.direction),
            fib_low: ReadingSeries::new(fibonacci.low),
            fib_high: ReadingSeries::new(fibonacci.high),
            fib_236: ReadingSeries::new(fibonacci.level_236),
            fib_382: ReadingSeries::new(fibonacci.level_382),
            fib_500: ReadingSeries::new(fibonacci.level_500),
            fib_618: ReadingSeries::new(fibonacci.level_618),
            fib_786: ReadingSeries::new(fibonacci.level_786),
            fib_position: ReadingSeries::new(fibonacci.position),
            fib_nearest_ratio: ReadingSeries::new(fibonacci.nearest_ratio),
            fib_nearest_atr: ReadingSeries::new(fibonacci.nearest_atr),
            fib_leg_state: ReadingSeries::new(fibonacci.leg_state),
            fib_leg_age_bars: ReadingSeries::new(fibonacci.leg_age_bars),
            fib_origin: ReadingSeries::new(fibonacci.origin),
            fib_1272: ReadingSeries::new(fibonacci.level_1272),
            fib_1618: ReadingSeries::new(fibonacci.level_1618),
            fib_2618: ReadingSeries::new(fibonacci.level_2618),
            fib_nearest_extension_ratio: ReadingSeries::new(fibonacci.nearest_extension_ratio),
            fib_nearest_extension_atr: ReadingSeries::new(fibonacci.nearest_extension_atr),
            fib_secondary_direction: ReadingSeries::new(fibonacci.secondary_direction),
            fib_secondary_low: ReadingSeries::new(fibonacci.secondary_low),
            fib_secondary_high: ReadingSeries::new(fibonacci.secondary_high),
            fib_secondary_236: ReadingSeries::new(fibonacci.secondary_236),
            fib_secondary_382: ReadingSeries::new(fibonacci.secondary_382),
            fib_secondary_500: ReadingSeries::new(fibonacci.secondary_500),
            fib_secondary_618: ReadingSeries::new(fibonacci.secondary_618),
            fib_secondary_786: ReadingSeries::new(fibonacci.secondary_786),
            fib_secondary_position: ReadingSeries::new(fibonacci.secondary_position),
            fib_secondary_nearest_ratio: ReadingSeries::new(fibonacci.secondary_nearest_ratio),
            fib_confluence_price: ReadingSeries::new(fibonacci.confluence_price),
            fib_confluence_count: ReadingSeries::new(fibonacci.confluence_count),
            fib_confluence_distance_atr: ReadingSeries::new(fibonacci.confluence_distance_atr),
            band_upper: ReadingSeries::new(band.upper),
            band_lower: ReadingSeries::new(band.lower),
            band_center: ReadingSeries::new(band.center),
            band_touches: ReadingSeries::new(band.touches),
            band_age: ReadingSeries::new(band.age),
            band_width_atr: ReadingSeries::new(band.width_atr),
            band_position: ReadingSeries::new(band.position),
            last_pivot_high: ReadingSeries::new(structure.last_pivot_high),
            last_pivot_low: ReadingSeries::new(structure.last_pivot_low),
            level_touches: ReadingSeries::new(structure.level_touches),
            level_age: ReadingSeries::new(structure.level_age),
            aroon_up: ReadingSeries::new(structure.aroon_up),
            aroon_down: ReadingSeries::new(structure.aroon_down),
            aroon_osc: ReadingSeries::new(structure.aroon_osc),
            body_ratio: ReadingSeries::new(anatomy.body_ratio),
            upper_wick_ratio: ReadingSeries::new(anatomy.upper_wick_ratio),
            lower_wick_ratio: ReadingSeries::new(anatomy.lower_wick_ratio),
            close_position: ReadingSeries::new(anatomy.close_position),
            pattern_code: ReadingSeries::new(anatomy.pattern_code),
            pattern_direction: ReadingSeries::new(anatomy.pattern_direction),
            gap_atr: ReadingSeries::new(anatomy.gap_atr),
            gap_filled: ReadingSeries::new(anatomy.gap_filled),
            path_efficiency: ReadingSeries::new(anatomy.path_efficiency),
            direction_changes: ReadingSeries::new(anatomy.direction_changes),
            bars_since_high: ReadingSeries::new(anatomy.bars_since_high),
            bars_since_low: ReadingSeries::new(anatomy.bars_since_low),
            drawdown_atr: ReadingSeries::new(anatomy.drawdown_atr),
            range_position: ReadingSeries::new(anatomy.range_position),
            roc: momentum.roc,
            momentum_atr: momentum.momentum_atr,
            momentum_atr_slope: momentum.momentum_atr_slope,
            upside_share: asymmetry.upside_share,
            volatility_asymmetry: asymmetry.volatility_asymmetry,
            downside_risk: risk.downside_risk,
            risk_regime: risk.risk_regime,
            supertrend: ReadingSeries::new(supertrend.line),
            supertrend_direction: ReadingSeries::new(supertrend.direction),
            ichimoku_tenkan: ReadingSeries::new(ichimoku.tenkan),
            ichimoku_kijun: ReadingSeries::new(ichimoku.kijun),
            ichimoku_cloud_upper: ReadingSeries::new(ichimoku.cloud_upper),
            ichimoku_cloud_lower: ReadingSeries::new(ichimoku.cloud_lower),
            bollinger_middle: ReadingSeries::new(bollinger.middle),
            bollinger_upper: ReadingSeries::new(bollinger.upper),
            bollinger_lower: ReadingSeries::new(bollinger.lower),
            bollinger_bandwidth: ReadingSeries::new(bollinger.bandwidth),
            chaikin_volatility: ReadingSeries::new(chaikin_volatility),
            stochastic_k: ReadingSeries::new(domain_extra.stochastic_k),
            stochastic_d: ReadingSeries::new(domain_extra.stochastic_d),
            cci: ReadingSeries::new(domain_extra.cci),
            tsi: ReadingSeries::new(domain_extra.tsi),
            force_index: ReadingSeries::new(domain_extra.force_index),
            chaikin_oscillator: ReadingSeries::new(domain_extra.chaikin_oscillator),
            historical_extreme_range_ratio: ReadingSeries::new(
                domain_extra.historical_extreme_range_ratio,
            ),
            adverse_close_streak: ReadingSeries::new(domain_extra.adverse_close_streak),
            anchored_vwap: ReadingSeries::new(domain_extra.anchored_vwap),
            rvol_time_of_day: ReadingSeries::new(domain_extra.rvol_time_of_day),
            close_location_volume_pressure: ReadingSeries::new(
                domain_extra.close_location_volume_pressure,
            ),
            price_impact_proxy: ReadingSeries::new(domain_extra.price_impact_proxy),
            volume_per_range: ReadingSeries::new(domain_extra.volume_per_range),
            confirmed_pivot_rejection: ReadingSeries::new(domain_extra.confirmed_pivot_rejection),
            equal_highs_lows_flag: ReadingSeries::new(domain_extra.equal_highs_lows_flag),
            equal_highs_lows_level: ReadingSeries::new(domain_extra.equal_highs_lows_level),
            measured_move_target: ReadingSeries::new(domain_extra.measured_move_target),
            measured_move_target_state: ReadingSeries::new(domain_extra.measured_move_target_state),
            chart_pattern_code: ReadingSeries::new(domain_extra.chart_pattern_code),
            chart_pattern_direction: ReadingSeries::new(domain_extra.chart_pattern_direction),
            high_activity_limited_progress_flag: ReadingSeries::new(
                domain_extra.high_activity_limited_progress_flag,
            ),
            high_activity_limited_progress_direction: ReadingSeries::new(
                domain_extra.high_activity_limited_progress_direction,
            ),
            run_length: ReadingSeries::new(domain_extra.run_length),
            pullback_depth: ReadingSeries::new(domain_extra.pullback_depth),
            bar_overlap_ratio: ReadingSeries::new(domain_extra.bar_overlap_ratio),
            range_compression_ratio: ReadingSeries::new(domain_extra.range_compression_ratio),
            choppiness_index: ReadingSeries::new(domain_extra.choppiness_index),
            naked_poc_tests: profile.naked_poc_tests.clone(),
            fib_leg_ids: fibonacci.leg_ids,
            fib_leg_directions: fibonacci.leg_directions,
            fib_leg_origins: fibonacci.leg_origins,
        }
    }
}
