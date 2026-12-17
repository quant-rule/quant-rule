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
    /// `shared`, `overlapping`, `complementary`, or `distinct`.
    pub dependency_classification: &'static str,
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
    let overlapping = left_relationship.dependency_classification == "overlapping"
        || right_relationship.dependency_classification == "overlapping";
    let policy = left_relationship.composition_policy == "explicit_evidence_required"
        || right_relationship.composition_policy == "explicit_evidence_required";
    related
        || (overlapping
            && left_relationship.primitive_family == right_relationship.primitive_family)
        || (policy && left_relationship.primitive_family == right_relationship.primitive_family)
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

/// The index of one projected measurement column, when it exists.
#[must_use]
pub fn measurement_column_index(name: &str) -> Option<usize> {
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
                relationship.dependency_classification,
                "shared" | "overlapping" | "complementary" | "distinct"
            ));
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
}
