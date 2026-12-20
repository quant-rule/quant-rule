//! Model-portfolio read model built from the embedded registries.
//!
//! The roster joins the active indicator/event ownership, claim grade state,
//! and the accepted baseline ledger into one deterministic projection for both
//! clients. It computes no indicator and never infers statistical independence.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use quantrule_api::{
    MODEL_PORTFOLIO_VIEW_SCHEMA, ModelClaimGrade, ModelPortfolioView, ModelRosterEntry,
};
use serde_json::Value;

const INDICATORS: &str = include_str!("../../../docs/registry/indicators.json");
const VALIDATION: &str = include_str!("../../../docs/registry/validation.json");

const MODELS: [(&str, &str); 16] = [
    ("trend", "trend"),
    ("momentum", "momentum"),
    ("volatility", "volatility"),
    ("risk", "risk"),
    ("volume", "volume"),
    ("participation", "participation"),
    ("flow", "flow"),
    ("liquidity", "liquidity"),
    ("price-action", "price_action"),
    ("structure", "structure"),
    ("progression", "progression"),
    ("path", "path"),
    ("cross-asset", "cross_asset"),
    ("session", "session"),
    ("calendar", "calendar"),
    ("liquidation-pressure", "liquidation_pressure"),
];

fn owner_for_taxonomy(taxonomy: &str) -> Option<&'static str> {
    match taxonomy {
        "trend" => Some("trend"),
        "momentum" => Some("momentum"),
        "volatility" => Some("volatility"),
        "risk" => Some("risk"),
        "volume" => Some("volume"),
        "participation" => Some("participation"),
        "flow" => Some("flow"),
        "liquidity" => Some("liquidity"),
        "price_action" => Some("price-action"),
        "structure" => Some("structure"),
        "progression" => Some("progression"),
        "path" => Some("path"),
        "cross_asset" => Some("cross-asset"),
        "session" => Some("session"),
        "calendar" => Some("calendar"),
        "liquidation_pressure" => Some("liquidation-pressure"),
        _ => None,
    }
}

/// One model's registered indicators, owned events, inputs, and claims.
#[derive(Debug, Clone)]
pub struct ModelCatalogEntry {
    /// Candidate line.
    pub line: String,
    /// Reporting area.
    pub area: String,
    /// Bound active indicator definitions.
    pub indicators: Vec<String>,
    /// Owned active event identifiers.
    pub owned_events: Vec<String>,
    /// Shared inputs consumed by the bound definitions.
    pub computation_inputs: Vec<String>,
    /// Claims owned by the model.
    pub claims: Vec<ModelClaimGrade>,
}

/// The embedded model portfolio catalog.
#[derive(Debug, Clone)]
pub struct ModelCatalog {
    /// Registry version.
    pub registry_version: String,
    /// Models in fixed portfolio order.
    pub models: Vec<ModelCatalogEntry>,
}

impl ModelCatalog {
    /// Build the roster view joining accepted baselines from the evidence store.
    #[must_use]
    pub fn view(&self, baselines: Vec<quantrule_api::BaselineRecord>) -> ModelPortfolioView {
        let models = self
            .models
            .iter()
            .map(|model| {
                let eligible_claims =
                    model.claims.iter().filter(|claim| claim.eligible).count() as u64;
                ModelRosterEntry {
                    line: model.line.clone(),
                    area: model.area.clone(),
                    executable: true,
                    indicators: model.indicators.clone(),
                    owned_events: model.owned_events.clone(),
                    computation_inputs: model.computation_inputs.clone(),
                    claims: model.claims.clone(),
                    eligible_claims,
                    total_claims: model.claims.len() as u64,
                }
            })
            .collect();
        ModelPortfolioView {
            schema: MODEL_PORTFOLIO_VIEW_SCHEMA.to_owned(),
            registry_version: self.registry_version.clone(),
            models,
            baselines,
        }
    }

    /// Find one candidate entry by line.
    #[must_use]
    pub fn model(&self, line: &str) -> Option<&ModelCatalogEntry> {
        self.models.iter().find(|model| model.line == line)
    }
}

/// The process-wide catalog built once from the embedded registries.
///
/// # Errors
///
/// Returns a message when the embedded registry JSON is malformed.
pub fn catalog() -> Result<&'static ModelCatalog, String> {
    static CATALOG: OnceLock<Result<ModelCatalog, String>> = OnceLock::new();
    CATALOG.get_or_init(build).as_ref().map_err(Clone::clone)
}

fn build() -> Result<ModelCatalog, String> {
    let registry: Value =
        serde_json::from_str(INDICATORS).map_err(|error| format!("indicators.json: {error}"))?;
    let validation: Value =
        serde_json::from_str(VALIDATION).map_err(|error| format!("validation.json: {error}"))?;
    let registry_version = registry
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let indicators = registry
        .get("indicators")
        .and_then(Value::as_array)
        .ok_or_else(|| "indicators.json has no indicators array".to_owned())?;
    let events = registry
        .get("events")
        .and_then(Value::as_array)
        .ok_or_else(|| "indicators.json has no events array".to_owned())?;

    let mut indicator_owner: BTreeMap<String, &'static str> = BTreeMap::new();
    let mut indicator_inputs: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut model_indicators: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    let mut model_inputs: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    for indicator in indicators {
        if indicator.get("status").and_then(Value::as_str) != Some("active") {
            continue;
        }
        let Some(id) = indicator.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(taxonomy) = indicator.get("taxonomy").and_then(Value::as_str) else {
            continue;
        };
        let Some(owner) = owner_for_taxonomy(taxonomy) else {
            continue;
        };
        indicator_owner.insert(id.to_owned(), owner);
        model_indicators
            .entry(owner)
            .or_default()
            .insert(id.to_owned());
        let inputs = indicator
            .get("inputs")
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<BTreeSet<_>>()
            })
            .unwrap_or_default();
        for input in &inputs {
            model_inputs.entry(owner).or_default().insert(input.clone());
        }
        indicator_inputs.insert(id.to_owned(), inputs);
    }

    let mut model_events: BTreeMap<&'static str, Vec<(u64, String)>> = BTreeMap::new();
    let mut event_owner: BTreeMap<String, &'static str> = BTreeMap::new();
    for event in events {
        if event.get("status").and_then(Value::as_str) != Some("active") {
            continue;
        }
        let Some(id) = event.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(indicator) = event.get("indicator").and_then(Value::as_str) else {
            continue;
        };
        let Some(owner) = indicator_owner.get(indicator).copied() else {
            continue;
        };
        event_owner.insert(id.to_owned(), owner);
        let code = event.get("code").and_then(Value::as_u64).unwrap_or(0);
        model_events
            .entry(owner)
            .or_default()
            .push((code, id.to_owned()));
    }

    let claims = validation
        .get("claims")
        .and_then(Value::as_array)
        .ok_or_else(|| "validation.json has no claims array".to_owned())?;
    let mut model_claims: BTreeMap<&'static str, Vec<ModelClaimGrade>> = BTreeMap::new();
    for claim in claims {
        let Some(claim_id) = claim.get("claim_id").and_then(Value::as_str) else {
            continue;
        };
        let subject = claim.get("subject").and_then(Value::as_str).unwrap_or("");
        let kind = claim.get("kind").and_then(Value::as_str).unwrap_or("");
        let owner = match kind {
            "indicator" => indicator_owner.get(subject).copied(),
            "event" => event_owner.get(subject).copied(),
            _ => None,
        }
        .unwrap_or("");
        if owner.is_empty() {
            continue;
        }
        let definition = claim.get("definition").and_then(Value::as_object);
        let latest = claim
            .get("history")
            .and_then(Value::as_array)
            .and_then(|history| history.last());
        let field =
            |object: Option<&serde_json::Map<String, Value>>, key: &str| -> Option<String> {
                object
                    .and_then(|object| object.get(key))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            };
        let claim_type = field(definition, "claim_type").unwrap_or_default();
        let metric = field(definition, "metric");
        let trust_grade = latest
            .and_then(|latest| latest.get("trust_grade"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let acceptance_status = latest
            .and_then(|latest| latest.get("acceptance_status"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let predictive_status = latest
            .and_then(|latest| latest.get("predictive_status"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let eligible = matches!(trust_grade.as_deref(), Some("A" | "B"))
            && acceptance_status == "accepted"
            && predictive_status == "pass"
            && !matches!(claim_type.as_str(), "legacy" | "diagnostic");
        let timeframes = definition
            .and_then(|definition| definition.get("timeframes"))
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        model_claims
            .entry(owner)
            .or_default()
            .push(ModelClaimGrade {
                claim_id: claim_id.to_owned(),
                subject: subject.to_owned(),
                kind: kind.to_owned(),
                claim_type,
                metric,
                trust_grade,
                acceptance_status,
                predictive_status,
                eligible,
                model_version: field(definition, "model_version").unwrap_or_default(),
                owner_model: owner.to_owned(),
                timeframes,
            });
    }
    for rows in model_claims.values_mut() {
        rows.sort_by(|left, right| left.claim_id.cmp(&right.claim_id));
    }

    let models = MODELS
        .iter()
        .map(|(line, area)| {
            let mut indicators: Vec<String> = model_indicators
                .get(line)
                .map(|values| values.iter().cloned().collect())
                .unwrap_or_default();
            indicators.sort();
            let mut owned_event_rows = model_events.get(line).cloned().unwrap_or_default();
            owned_event_rows.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.cmp(&right.1)));
            let mut computation_inputs: Vec<String> = model_inputs
                .get(line)
                .map(|values| values.iter().cloned().collect())
                .unwrap_or_default();
            computation_inputs.sort();
            ModelCatalogEntry {
                line: (*line).to_owned(),
                area: (*area).to_owned(),
                indicators,
                owned_events: owned_event_rows.into_iter().map(|(_, id)| id).collect(),
                computation_inputs,
                claims: model_claims.remove(line).unwrap_or_default(),
            }
        })
        .collect();

    Ok(ModelCatalog {
        registry_version,
        models,
    })
}

#[cfg(test)]
mod tests {
    use super::catalog;

    #[test]
    fn the_roster_covers_the_sixteen_candidate_lines_and_all_claims() {
        let catalog = catalog().expect("embedded catalog");
        assert_eq!(catalog.models.len(), 16);
        assert_eq!(
            catalog
                .models
                .iter()
                .map(|model| model.line.as_str())
                .collect::<Vec<_>>(),
            vec![
                "trend",
                "momentum",
                "volatility",
                "risk",
                "volume",
                "participation",
                "flow",
                "liquidity",
                "price-action",
                "structure",
                "progression",
                "path",
                "cross-asset",
                "session",
                "calendar",
                "liquidation-pressure",
            ]
        );
        let total_claims: usize = catalog.models.iter().map(|model| model.claims.len()).sum();
        assert_eq!(total_claims, 448);
        let trend = catalog.model("trend").expect("trend");
        assert!(
            trend
                .indicators
                .iter()
                .any(|indicator| indicator == "supertrend")
        );
        let cross = catalog.model("cross-asset").expect("cross-asset");
        assert!(
            cross
                .indicators
                .iter()
                .any(|indicator| indicator == "cross_asset_spread")
        );
    }
}
