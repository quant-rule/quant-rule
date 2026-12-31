//! The registered event identities and their strategy roles.
//!
//! The tables are generated at build time from `docs/registry/indicators.json`.
//! The strategy engines use them to reject an unregistered event identity and to
//! keep a diagnostic event out of a decision. The registry remains the one
//! definition; this module is only the compiled lookup.
//!
//! `EVENTS` is sorted by stable code. `KEYS` is sorted by
//! `(event_type, subtype, source, code)`, so a source alias lookup and an
//! ambiguity check are both a binary search plus a short scan.

/// The role of a registered event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventRole {
    /// A signal event may enter a strategy rule.
    Signal,
    /// A context event may filter a strategy rule.
    Context,
    /// A diagnostic event is never readable by a strategy.
    Diagnostic,
}

/// One immutable validation claim compiled from `docs/registry/validation.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimMeta {
    /// Stable `CLM-<digits>` identity.
    pub claim_id: &'static str,
    /// Indicator or event id the claim is about.
    pub subject: &'static str,
    /// `indicator` or `event`.
    pub kind: &'static str,
    /// Claim type from the immutable definition.
    pub claim_type: &'static str,
    /// Whether the latest state is accepted A/B with a passing predictive status.
    pub eligible: bool,
    /// Latest trust grade.
    pub trust_grade: Option<&'static str>,
    /// Latest acceptance status.
    pub acceptance_status: &'static str,
    /// Latest predictive status.
    pub predictive_status: &'static str,
    /// Reading column for an indicator claim.
    pub source_column: Option<&'static str>,
    /// Measurement unit, when declared.
    pub units: Option<&'static str>,
    /// Declared timeframes.
    pub timeframes: &'static [&'static str],
    /// Forward horizon in bars, when declared.
    pub horizon_bars: Option<i64>,
    /// Model identity the claim was registered against.
    pub model_version: &'static str,
    /// Source version the claim was registered against.
    pub source_version: &'static str,
    /// Hash of the immutable claim definition.
    pub definition_sha256: &'static str,
    /// Stable owning candidate domain-model line for the claim subject.
    pub owner_model: &'static str,
}

/// One claim's four-dimensional relationship classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimRelationship {
    /// Claim identity.
    pub claim_id: &'static str,
    /// Subject indicator/event identifier.
    pub subject: &'static str,
    /// Owning domain-model line.
    pub model_owner: &'static str,
    /// Broad underlying market phenomenon.
    pub primitive_family: &'static str,
    /// `allowed` or `explicit_evidence_required`.
    pub composition_policy: &'static str,
    /// Related claim IDs.
    pub related_claims: &'static [&'static str],
    /// Shared computational dependency IDs.
    pub computation_dependencies: &'static [&'static str],
    /// Semantically overlapping claims/constructs.
    pub semantic_overlap: &'static [&'static str],
    /// Evidence dependence references.
    pub evidence_dependence: &'static [&'static str],
    /// Source indicators.
    pub source_indicators: &'static [&'static str],
}

/// Looks up one claim's relationship classification.
#[must_use]
pub fn claim_relationship(claim_id: &str) -> Option<&'static ClaimRelationship> {
    RELATIONSHIPS
        .binary_search_by_key(&claim_id, |row| row.claim_id)
        .ok()
        .map(|index| &RELATIONSHIPS[index])
}

/// Whether two claims require pre-registered composition evidence.
#[must_use]
pub fn claims_require_composition_evidence(left: &str, right: &str) -> bool {
    let Some(left_relationship) = claim_relationship(left) else {
        return false;
    };
    let Some(right_relationship) = claim_relationship(right) else {
        return false;
    };
    let related = left_relationship.related_claims.contains(&right)
        || right_relationship.related_claims.contains(&left);
    let explicitly_overlaps = left_relationship
        .semantic_overlap
        .contains(&right_relationship.subject)
        || right_relationship
            .semantic_overlap
            .contains(&left_relationship.subject);
    related || explicitly_overlaps
}

/// One registered event identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventIdentity {
    /// The stable event code.
    pub event_code: u16,
    /// The event type code: 1 level, 2 divergence, 3 signal.
    pub event_type: u8,
    /// The registered subtype code.
    pub subtype: u8,
    /// The registered source code.
    pub source: u16,
    /// The registered role.
    pub role: EventRole,
}

include!(concat!(env!("OUT_DIR"), "/strategy_registry.rs"));

/// Whether one candidate model line owns at least one accepted eligible claim.
#[must_use]
pub fn has_eligible_claim_for_model(line: &str) -> bool {
    CLAIMS
        .iter()
        .any(|claim| claim.owner_model == line && claim.eligible)
}

/// Looks up one immutable claim by its stable identity.
#[must_use]
pub fn claim(claim_id: &str) -> Option<&'static ClaimMeta> {
    let index = CLAIMS
        .binary_search_by_key(&claim_id, |claim| claim.claim_id)
        .ok()?;
    Some(&CLAIMS[index])
}

/// The registered claim id for a stable event code.
#[must_use]
pub fn event_id(code: u16) -> Option<&'static str> {
    ID_BY_CODE
        .binary_search_by_key(&code, |row| row.0)
        .ok()
        .map(|index| ID_BY_CODE[index].1)
}

/// The source columns the projection may carry for typed measurements.
#[must_use]
pub fn measurement_columns() -> &'static [&'static str] {
    MEASUREMENT_COLUMNS
}

/// The index of one projected measurement column when the single-series model
/// can publish it.
///
/// A registry-advertised panel-only column has no projection on the
/// single-series timeframe model, so it is rejected here rather than silently
/// projected as a missing value.
#[must_use]
pub fn measurement_column_index(name: &str) -> Option<usize> {
    if !quantrule_model::timeframe::TimeframeModel::supports_reading_column(name) {
        return None;
    }
    MEASUREMENT_COLUMNS
        .binary_search_by_key(&name, |column| *column)
        .ok()
}

/// The registered compression-range event identity.
///
/// The compression-bracket engine reads the range from this event and no other.
pub const COMPRESSION_RANGE_EVENT: (u8, u8, u16) = (3, 8, 5);

/// The stable code of the registered compression-range event.
pub const COMPRESSION_RANGE_CODE: u16 = 18;

/// Looks up one registered event by its stable code.
#[must_use]
pub fn lookup_code(event_code: u16) -> Option<EventIdentity> {
    let index = EVENTS.binary_search_by_key(&event_code, |row| row.0).ok()?;
    let (event_code, event_type, subtype, source, role) = EVENTS[index];
    Some(EventIdentity {
        event_code,
        event_type,
        subtype,
        source,
        role,
    })
}

/// Looks up one registered event by its registry identifier.
#[must_use]
pub fn lookup_id(id: &str) -> Option<EventIdentity> {
    let index = IDS.binary_search_by_key(&id, |(name, _)| *name).ok()?;
    lookup_code(IDS[index].1)
}

/// Looks up one registered identity by its exact type/subtype/source/code key.
#[must_use]
pub fn lookup_key(
    event_type: u8,
    subtype: u8,
    source: u16,
    event_code: u16,
) -> Option<EventIdentity> {
    let key = (event_type, subtype, source, event_code);
    let index = KEYS
        .binary_search_by_key(&key, |row| (row.0, row.1, row.2, row.3))
        .ok()?;
    let mut identity = lookup_code(KEYS[index].3)?;
    identity.source = source;
    Some(identity)
}

/// Looks up the first registered identity for a type/subtype/source key.
///
/// A key can name more than one event code. Callers that must accept exactly one
/// event use [`identities`] and reject an ambiguous result.
#[must_use]
pub fn lookup(event_type: u8, subtype: u8, source: u16) -> Option<EventIdentity> {
    let key = (event_type, subtype, source);
    let start = KEYS.partition_point(|row| (row.0, row.1, row.2) < key);
    let row = KEYS.get(start)?;
    if (row.0, row.1, row.2) != key {
        return None;
    }
    lookup_key(row.0, row.1, row.2, row.3)
}

/// Every registered identity for one type/subtype/source key, in code order.
#[must_use]
pub fn identities(event_type: u8, subtype: u8, source: u16) -> Vec<EventIdentity> {
    let key = (event_type, subtype, source);
    let start = KEYS.partition_point(|row| (row.0, row.1, row.2) < key);
    let mut found = Vec::new();
    for row in &KEYS[start..] {
        if (row.0, row.1, row.2) != key {
            break;
        }
        if let Some(identity) = lookup_key(row.0, row.1, row.2, row.3) {
            found.push(identity);
        }
    }
    found
}

/// Whether an event identity is registered.
#[must_use]
pub fn is_registered(event_type: u8, subtype: u8, source: u16) -> bool {
    lookup(event_type, subtype, source).is_some()
}

/// Whether a role may enter a strategy decision.
#[must_use]
pub const fn is_strategy_role(role: EventRole) -> bool {
    matches!(role, EventRole::Signal | EventRole::Context)
}

#[cfg(test)]
mod tests {
    use super::{
        COMPRESSION_RANGE_EVENT, EventRole, identities, is_strategy_role, lookup, lookup_code,
        lookup_key,
    };
    use quantrule_model::events::codes::FAMILIES;

    #[test]
    fn the_compression_range_event_is_registered_as_a_signal() {
        let identity = lookup(
            COMPRESSION_RANGE_EVENT.0,
            COMPRESSION_RANGE_EVENT.1,
            COMPRESSION_RANGE_EVENT.2,
        )
        .expect("the compression range event is registered");
        assert_eq!(identity.event_code, 18);
        assert_eq!(identity.role, EventRole::Signal);
        assert!(is_strategy_role(identity.role));
    }

    #[test]
    fn a_diagnostic_identity_is_not_strategy_readable() {
        let identity = lookup(3, 21, 41).expect("the diagnostic identity is registered");
        assert_eq!(identity.role, EventRole::Diagnostic);
        assert!(!is_strategy_role(identity.role));
    }

    #[test]
    fn every_active_model_family_source_has_a_strategy_identity() {
        // These are registered for history and no longer publish, so they have
        // no strategy identity and cannot appear in a strategy pack.
        const RETIRED: [u16; 4] = [76, 78, 79, 143];
        for (code, event_type, subtype, sources) in FAMILIES {
            if RETIRED.contains(code) {
                continue;
            }
            for source in *sources {
                assert!(
                    lookup(*event_type, *subtype, *source).is_some(),
                    "event code {code} source {source} is not registered for strategies"
                );
            }
        }
    }

    #[test]
    fn every_compiled_claim_has_a_candidate_owner_model() {
        for claim in super::CLAIMS {
            assert!(
                !claim.owner_model.is_empty(),
                "claim {} has no owner model",
                claim.claim_id
            );
            assert!(
                quantrule_model::portfolio::candidate_model(claim.owner_model).is_some(),
                "claim {} names unknown model {}",
                claim.claim_id,
                claim.owner_model
            );
        }
    }

    #[test]
    fn every_compiled_claim_has_a_relationship_classification() {
        for claim in super::CLAIMS {
            let relationship = super::claim_relationship(claim.claim_id)
                .unwrap_or_else(|| panic!("claim {} has no relationship", claim.claim_id));
            assert_eq!(relationship.model_owner, claim.owner_model);
            assert!(!relationship.primitive_family.is_empty());
            assert!(matches!(
                relationship.composition_policy,
                "allowed" | "explicit_evidence_required"
            ));
            assert!(
                !relationship.source_indicators.is_empty(),
                "claim {} has no source indicator",
                claim.claim_id
            );
        }
        let liquidity_pressure = super::RELATIONSHIPS
            .iter()
            .find(|row| row.subject == "close_location_volume_pressure")
            .expect("liquidity pressure relationship");
        let impact = super::RELATIONSHIPS
            .iter()
            .find(|row| row.subject == "price_impact_proxy")
            .expect("price impact relationship");
        assert!(super::claims_require_composition_evidence(
            liquidity_pressure.claim_id,
            impact.claim_id
        ));
    }

    #[test]
    fn a_registered_source_alias_resolves_the_same_event_code() {
        let identity = lookup(1, 1, 7).expect("level.test source 7 is registered");
        assert_eq!(identity.event_code, 1);
        assert_eq!(identity.source, 7);
        assert!(lookup_key(1, 1, 7, 1).is_some());
        assert!(lookup_key(1, 1, 7, 2).is_none());
    }

    #[test]
    fn a_triple_can_hold_several_distinct_event_codes() {
        let found = identities(3, 11, 6);
        let codes: Vec<u16> = found.iter().map(|identity| identity.event_code).collect();
        assert_eq!(codes, vec![43, 44, 45]);
        assert_eq!(lookup_code(43).expect("code 43").role, EventRole::Signal);
        assert_eq!(lookup_code(44).expect("code 44").role, EventRole::Context);
        assert_eq!(lookup_code(45).expect("code 45").role, EventRole::Signal);
    }

    #[test]
    fn a_candle_context_triple_holds_four_distinct_event_codes() {
        let found = identities(3, 10, 37);
        let codes: Vec<u16> = found.iter().map(|identity| identity.event_code).collect();
        assert_eq!(codes, vec![106, 107, 108, 109]);
        for identity in found {
            assert_eq!(identity.role, EventRole::Context);
        }
    }

    const PANEL_ONLY_COLUMNS: [&str; 5] = [
        "breadth",
        "cross_asset_spread",
        "dispersion",
        "leadership_rotation",
        "relative_strength_slope",
    ];

    fn projection_candles() -> Vec<quantrule_data::Candle> {
        let start = 1_704_067_200_i64;
        (0..160_usize)
            .map(|index| {
                let base = 100.0 + ((index * 37) % 17) as f64 * 0.13 + index as f64 * 0.01;
                let open = base;
                let close = base + if index % 2 == 0 { 0.4 } else { -0.3 };
                let high = open.max(close) + 0.5 + (index % 5) as f64 * 0.05;
                let low = open.min(close) - 0.5 - (index % 3) as f64 * 0.04;
                quantrule_data::Candle::new(
                    index as u64,
                    start + index as i64 * 3_600,
                    open,
                    high,
                    low,
                    close,
                    Some(10.0 + (index % 7) as f64),
                )
                .expect("the projection candle is valid")
            })
            .collect()
    }

    fn expected_reading(
        model: &quantrule_model::timeframe::TimeframeModel,
        column: &str,
        bar: usize,
    ) -> Option<f64> {
        let extended = model.extended();
        let session = model.session_readings();
        match column {
            "adverse_close_streak" => extended.adverse_close_streak.get(bar),
            "anchored_vwap" => extended.anchored_vwap.get(bar),
            "atr" => model.readings().atr14.get(bar),
            "bar_overlap_ratio" => extended.bar_overlap_ratio.get(bar),
            "bollinger_bandwidth" => extended.bollinger_bandwidth.get(bar),
            "calendar_seasonality_baseline" => session.calendar_seasonality_baseline.get(bar),
            "cci" => extended.cci.get(bar),
            "chaikin_oscillator" => extended.chaikin_oscillator.get(bar),
            "chaikin_volatility" => extended.chaikin_volatility.get(bar),
            "chart_pattern_code" => extended.chart_pattern_code.get(bar),
            "choppiness_index" => extended.choppiness_index.get(bar),
            "close_location_volume_pressure" => extended.close_location_volume_pressure.get(bar),
            "confirmed_pivot_rejection" => extended.confirmed_pivot_rejection.get(bar),
            "context_code" => model
                .context()
                .get(bar)
                .and_then(|context| context.context_code)
                .map(f64::from),
            "downside_risk" => extended.downside_risk.get(bar),
            "drawdown_atr" => extended.drawdown_atr.get(bar),
            "ema_stack" => model
                .states_at(bar)
                .and_then(|states| states.ema_stack)
                .map(f64::from),
            "equal_highs_lows_flag" => extended.equal_highs_lows_flag.get(bar),
            "extended_atr_ratio" => extended.atr_ratio.get(bar),
            "fib_direction" => extended.fib_direction.get(bar),
            "force_index" => extended.force_index.get(bar),
            "high_activity_limited_progress_flag" => {
                extended.high_activity_limited_progress_flag.get(bar)
            }
            "historical_extreme_range_ratio" => extended.historical_extreme_range_ratio.get(bar),
            "ichimoku_kijun" => extended.ichimoku_kijun.get(bar),
            "liquidation_pressure_abs_imbalance" => {
                quantrule_model::elpm_pressure::LiquidationPressureReadings::from_output(
                    model.elpm_at(bar),
                )
                .abs_imbalance
            }
            "liquidation_pressure_imbalance" => {
                quantrule_model::elpm_pressure::LiquidationPressureReadings::from_output(
                    model.elpm_at(bar),
                )
                .imbalance
            }
            "liquidation_pressure_long_share" => {
                quantrule_model::elpm_pressure::LiquidationPressureReadings::from_output(
                    model.elpm_at(bar),
                )
                .long_share
            }
            "liquidation_pressure_short_share" => {
                quantrule_model::elpm_pressure::LiquidationPressureReadings::from_output(
                    model.elpm_at(bar),
                )
                .short_share
            }
            "measured_move_target" => extended.measured_move_target.get(bar),
            "momentum_atr" => extended.momentum_atr.get(bar),
            "opening_range_extension" => session.opening_range_extension.get(bar),
            "price_impact_proxy" => extended.price_impact_proxy.get(bar),
            "progress" => model.progression().get(bar).and_then(|bar| bar.progress),
            "progression_stage_code" => model
                .progression()
                .get(bar)
                .and_then(|bar| bar.stage_code)
                .map(f64::from),
            "pullback_depth" => extended.pullback_depth.get(bar),
            "range_compression_ratio" => extended.range_compression_ratio.get(bar),
            "range_expansion" => extended.range_expansion.get(bar),
            "risk_regime" => extended.risk_regime.get(bar),
            "run_length" => extended.run_length.get(bar),
            "rvol_fast" => extended.rvol_fast.get(bar),
            "rvol_time_of_day" => extended.rvol_time_of_day.get(bar),
            "session_opening_gap" => session.session_opening_gap.get(bar),
            "session_overlap" => session.session_overlap.get(bar),
            "stochastic_k" => extended.stochastic_k.get(bar),
            "supertrend" => extended.supertrend.get(bar),
            "time_of_day_baseline" => session.time_of_day_baseline.get(bar),
            "tsi" => extended.tsi.get(bar),
            "volatility_asymmetry" => extended.volatility_asymmetry.get(bar),
            "volume_per_range" => extended.volume_per_range.get(bar),
            other => panic!("test mapping missing for supported column {other}"),
        }
    }

    #[test]
    fn every_measurement_column_projects_or_fails_closed() {
        use quantrule_model::input::{MarketStateConfig, TimeframeInput};
        use quantrule_model::timeframe::TimeframeModel;

        let candles = projection_candles();
        let model = TimeframeModel::compute(
            &TimeframeInput {
                timeframe_secs: 3_600,
                candles: &candles,
            },
            &MarketStateConfig::default(),
        )
        .expect("the projection fixture produces a model");
        let mut supported = 0_usize;
        for column in super::measurement_columns() {
            let index = super::measurement_column_index(column);
            if PANEL_ONLY_COLUMNS.contains(column) {
                assert!(
                    !TimeframeModel::supports_reading_column(column),
                    "panel-only column {column} claims a single-series projection"
                );
                assert!(
                    index.is_none(),
                    "panel-only column {column} must fail closed"
                );
                for bar in 0..candles.len() {
                    assert_eq!(
                        model.reading_column(column, bar),
                        None,
                        "{column} bar {bar}"
                    );
                }
                continue;
            }
            assert!(
                TimeframeModel::supports_reading_column(column),
                "measurement column {column} has no projection"
            );
            assert!(
                index.is_some(),
                "supported measurement column {column} must resolve its index"
            );
            for bar in 0..candles.len() {
                assert_eq!(
                    model.reading_column(column, bar),
                    expected_reading(&model, column, bar),
                    "projection mismatch for {column} at bar {bar}"
                );
            }
            supported += 1;
        }
        assert_eq!(
            supported + PANEL_ONLY_COLUMNS.len(),
            super::measurement_columns().len(),
            "every advertised measurement column must be classified"
        );
        assert!(!TimeframeModel::supports_reading_column(
            "not_a_measurement"
        ));
        assert!(super::measurement_column_index("not_a_measurement").is_none());
        for column in PANEL_ONLY_COLUMNS {
            assert!(super::measurement_column_index(column).is_none());
        }
    }
}
