//! Per-model computation closure.
//!
//! A domain model artifact is bounded to its registry-owned indicators, their
//! transitive active-indicator inputs, and its owned event codes. The scope is
//! used by the scoped model run to skip unrelated readings and detectors so a
//! domain artifact computes only its bound dependency closure. The full run is
//! the default and leaves every legacy artifact unchanged.

use std::collections::BTreeSet;

use crate::portfolio;

/// The indicators and events a model computation must produce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComputeScope {
    full: bool,
    owned_indicators: BTreeSet<&'static str>,
    indicators: BTreeSet<&'static str>,
    events: BTreeSet<u16>,
}

impl ComputeScope {
    /// The whole-model scope, preserving the legacy full computation.
    #[must_use]
    pub fn all() -> Self {
        Self {
            full: true,
            owned_indicators: BTreeSet::new(),
            indicators: BTreeSet::new(),
            events: BTreeSet::new(),
        }
    }

    /// The bound closure for one candidate domain-model line.
    ///
    /// Returns `None` when the line is not one of the sixteen candidate domain
    /// models, so legacy model lines keep the full computation.
    #[must_use]
    pub fn for_model(line: &str) -> Option<Self> {
        portfolio::candidate_model(line)?;
        let owned_indicators = portfolio::artifact_indicators_for_model(line)
            .into_iter()
            .collect();
        let indicators = portfolio::model_indicator_closure(line)
            .into_iter()
            .collect();
        let events = portfolio::artifact_event_codes(line)
            .unwrap_or_default()
            .into_iter()
            .collect();
        Some(Self {
            full: false,
            owned_indicators,
            indicators,
            events,
        })
    }

    /// Whether this scope is the full whole-model computation.
    #[must_use]
    pub const fn is_full(&self) -> bool {
        self.full
    }

    /// Whether this bound scope computes the ELPM line or its indicator.
    ///
    /// The legacy full scope keeps its exact computation and never computes
    /// ELPM, even when a v5 configuration carries ELPM settings.
    #[must_use]
    pub fn needs_elpm(&self) -> bool {
        !self.full && self.needs_indicator("anchored_price_activity")
    }

    /// Whether an indicator is inside the bound closure.
    #[must_use]
    pub fn needs_indicator(&self, indicator: &str) -> bool {
        self.full || self.indicators.contains(indicator)
    }

    /// Whether the model owns an indicator (not only consumes it as an input).
    #[must_use]
    pub fn owns_indicator(&self, indicator: &str) -> bool {
        self.full || self.owned_indicators.contains(indicator)
    }

    /// Whether the model owns any of the listed indicators.
    #[must_use]
    pub fn owns_any_indicator(&self, indicators: &[&str]) -> bool {
        self.full
            || indicators
                .iter()
                .any(|indicator| self.owned_indicators.contains(indicator))
    }

    /// Whether any of the listed indicators is inside the closure.
    #[must_use]
    pub fn needs_any_indicator(&self, indicators: &[&str]) -> bool {
        self.full
            || indicators
                .iter()
                .any(|indicator| self.indicators.contains(indicator))
    }

    /// Whether an event code is owned by the model.
    #[must_use]
    pub fn needs_event(&self, code: u16) -> bool {
        self.full || self.events.contains(&code)
    }

    /// Whether any of the listed event codes is owned by the model.
    #[must_use]
    pub fn needs_any_event(&self, codes: &[u16]) -> bool {
        self.full || codes.iter().any(|code| self.events.contains(code))
    }

    /// Whether the model owns an event code outside the supplied handled list.
    #[must_use]
    pub fn needs_any_event_except(&self, handled: &[u16]) -> bool {
        self.full || self.events.iter().any(|code| !handled.contains(code))
    }

    /// Whether any owned event has the registry event type code.
    #[must_use]
    pub fn owns_event_type(&self, event_type: u8) -> bool {
        self.full
            || self
                .events
                .iter()
                .any(|code| portfolio::event_type_for_code(*code) == Some(event_type))
    }
}

#[cfg(test)]
mod tests {
    use super::ComputeScope;
    use crate::portfolio;

    #[test]
    fn a_model_scope_covers_its_owned_indicators_and_closure() {
        let scope = ComputeScope::for_model("trend").expect("trend scope");
        assert!(!scope.is_full());
        assert!(scope.needs_indicator("ema"));
        assert!(scope.needs_indicator("macd"));
        assert!(scope.needs_indicator("atr"));
        assert!(!scope.needs_indicator("obv"));
        assert!(scope.needs_event(portfolio::events_for_model("trend")[0]));
        assert!(scope.owns_event_type(3));
        assert!(!scope.owns_event_type(2));
        assert!(ComputeScope::for_model("price-core").is_none());
    }

    #[test]
    fn a_scope_includes_event_level_dependencies_and_excludes_absorption() {
        let volume = ComputeScope::for_model("volume").expect("volume scope");
        assert!(volume.needs_indicator("rvol"));
        assert!(volume.needs_event(crate::events::codes::SIGNAL_PROFILE_VA_BREAKOUT));
        assert!(!volume.owns_indicator("rvol"));
        let participation = ComputeScope::for_model("participation").expect("participation scope");
        assert!(participation.needs_indicator("volume_profile"));
        assert!(!participation.needs_indicator("absorption"));
        assert!(!participation.needs_event(crate::events::codes::LEVEL_ABSORPTION_TEST));
    }
}
