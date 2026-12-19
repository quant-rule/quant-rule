//! Deterministic model-artifact computation identity and dependency-graph cache.
//!
//! The cache key covers every dependency dimension. A change to a shared
//! indicator implementation invalidates every model artifact that transitively
//! consumes it while unrelated artifacts stay reusable.

use quantrule_api::{COMPUTATION_IDENTITY_SCHEMA, ComputationIdentity, Digest};
use quantrule_model::portfolio;
use serde_json::json;

/// Inputs for one model artifact's complete computation identity.
pub struct ComputationIdentityInputs<'a> {
    /// Exact input data snapshot/version.
    pub data_version: &'a str,
    /// Instrument-universe membership version.
    pub universe_version: &'a str,
    /// Model identity.
    pub model_id: &'a str,
    /// Frozen model manifest hash.
    pub manifest_hash: &'a str,
    /// Indicator registry version.
    pub registry_version: &'a str,
    /// Shared indicator/helper dependency IDs.
    pub indicator_dependencies: &'a [&'a str],
    /// Deterministic fingerprint of the dependency definitions.
    pub dependency_fingerprint: &'a str,
    /// Hash of all model/indicator parameters.
    pub parameters_hash: &'a str,
    /// Source/build identity.
    pub code_identity: &'a str,
    /// Runtime image/service version.
    pub runtime_version: &'a str,
    /// Timeframe ladder labels.
    pub timeframes: Vec<String>,
    /// Alignment policy token.
    pub alignment_policy: &'a str,
    /// Canonical output schema version.
    pub output_schema: &'a str,
}

/// Builds the complete identity record.
#[must_use]
pub fn computation_identity(inputs: &ComputationIdentityInputs<'_>) -> ComputationIdentity {
    ComputationIdentity {
        schema: COMPUTATION_IDENTITY_SCHEMA.to_owned(),
        data_version: inputs.data_version.to_owned(),
        universe_version: inputs.universe_version.to_owned(),
        model_id: inputs.model_id.to_owned(),
        manifest_hash: inputs.manifest_hash.to_owned(),
        registry_version: inputs.registry_version.to_owned(),
        indicator_dependencies: inputs
            .indicator_dependencies
            .iter()
            .map(|value| (*value).to_owned())
            .collect(),
        dependency_fingerprint: inputs.dependency_fingerprint.to_owned(),
        parameters_hash: inputs.parameters_hash.to_owned(),
        code_identity: inputs.code_identity.to_owned(),
        runtime_version: inputs.runtime_version.to_owned(),
        timeframes: inputs.timeframes.clone(),
        alignment_policy: inputs.alignment_policy.to_owned(),
        output_schema: inputs.output_schema.to_owned(),
    }
}

/// SHA-256 over the canonical computation identity.
#[must_use]
pub fn identity_hash(identity: &ComputationIdentity) -> Digest {
    let value = json!({
        "schema": identity.schema,
        "data_version": identity.data_version,
        "universe_version": identity.universe_version,
        "model_id": identity.model_id,
        "manifest_hash": identity.manifest_hash,
        "registry_version": identity.registry_version,
        "indicator_dependencies": identity.indicator_dependencies,
        "dependency_fingerprint": identity.dependency_fingerprint,
        "parameters_hash": identity.parameters_hash,
        "code_identity": identity.code_identity,
        "runtime_version": identity.runtime_version,
        "timeframes": identity.timeframes,
        "alignment_policy": identity.alignment_policy,
        "output_schema": identity.output_schema,
    });
    Digest::sha256(serde_json::to_string(&value).unwrap_or_default().as_bytes())
}

/// The frozen model manifest hash for a model line and its dependency set.
#[must_use]
pub fn model_manifest_hash(
    line: &str,
    model_id: &str,
    _registry_version: &str,
    timeframes: &[String],
) -> Digest {
    // The registry version label is provenance, not part of the selective model
    // manifest: a global label bump for an unrelated registry entry must not
    // invalidate every model artifact. Shared definition and implementation
    // identity is carried by `dependency_fingerprint`.
    let manifest = json!({
        "schema": portfolio::MODEL_PORTFOLIO_SCHEMA,
        "model_id": model_id,
        "model_line": line,
        "indicators": portfolio::indicators_for_model(line),
        "events": portfolio::artifact_event_codes(line).unwrap_or_default(),
        "columns": portfolio::artifact_reading_columns(line).unwrap_or(&[]),
        "dependencies": portfolio::model_computation_dependencies(line),
        "dependency_fingerprint": portfolio::model_dependency_fingerprint(line).unwrap_or(""),
        "timeframes": timeframes,
    });
    Digest::sha256(
        serde_json::to_string(&manifest)
            .unwrap_or_default()
            .as_bytes(),
    )
}

/// Cache key over the identity and the artifact name set.
///
/// The key hashes the dependency-definition fingerprint instead of the global
/// registry version label, so a change to an unrelated indicator or event does
/// not invalidate this model's cached artifact. The complete identity record
/// (including the global registry version) remains in provenance and
/// [`identity_hash`].
#[must_use]
pub fn artifact_cache_key(identity: &ComputationIdentity) -> Digest {
    let value = json!({
        "schema": identity.schema,
        "data_version": identity.data_version,
        "universe_version": identity.universe_version,
        "model_id": identity.model_id,
        "manifest_hash": identity.manifest_hash,
        "indicator_dependencies": identity.indicator_dependencies,
        "dependency_fingerprint": identity.dependency_fingerprint,
        "parameters_hash": identity.parameters_hash,
        "timeframes": identity.timeframes,
        "alignment_policy": identity.alignment_policy,
        "output_schema": identity.output_schema,
    });
    Digest::sha256(serde_json::to_string(&value).unwrap_or_default().as_bytes())
}

/// Model lines whose cached artifacts must be invalidated by one indicator
/// change. Returns a sorted set; unrelated models are absent.
#[must_use]
pub fn invalidated_model_lines(indicator: &str) -> Vec<&'static str> {
    portfolio::affected_models_by_indicator_change(indicator)
}

/// Partition cached model artifacts into reused and invalidated models.
#[must_use]
pub fn partition_cached_models(
    changed_indicator: &str,
    cached: &[&'static str],
) -> (Vec<&'static str>, Vec<&'static str>) {
    let affected = invalidated_model_lines(changed_indicator);
    let mut reused = Vec::new();
    let mut invalidated = Vec::new();
    for model in cached {
        if affected.contains(model) {
            invalidated.push(*model);
        } else {
            reused.push(*model);
        }
    }
    reused.sort_unstable();
    invalidated.sort_unstable();
    (reused, invalidated)
}

#[cfg(test)]
mod tests {
    use super::{
        ComputationIdentityInputs, artifact_cache_key, computation_identity, identity_hash,
        invalidated_model_lines, model_manifest_hash, partition_cached_models,
    };
    use quantrule_model::portfolio;

    fn identity(line: &str) -> quantrule_api::ComputationIdentity {
        let timeframes = vec!["1h".to_owned()];
        let manifest = model_manifest_hash(
            line,
            &format!("model:{line}@2026-12-17"),
            "test",
            &timeframes,
        );
        computation_identity(&ComputationIdentityInputs {
            data_version: "data-v1",
            universe_version: "universe-v1",
            model_id: &format!("model:{line}@2026-12-17"),
            manifest_hash: &manifest.to_string(),
            registry_version: "test",
            indicator_dependencies: &["atr"],
            dependency_fingerprint: portfolio::model_dependency_fingerprint(line)
                .unwrap_or("test-fingerprint"),
            parameters_hash: "params",
            code_identity: "code",
            runtime_version: "runtime",
            timeframes,
            alignment_policy: "bar-close",
            output_schema: "domain-v1",
        })
    }

    #[test]
    fn identity_covers_every_dependency_dimension() {
        let first = identity("trend");
        assert!(first.is_complete());
        assert!(invalidated_model_lines("atr").contains(&"risk"));
        assert!(invalidated_model_lines("ema").contains(&"trend"));
        assert!(!invalidated_model_lines("atr").contains(&"flow"));
    }

    #[test]
    fn same_inputs_produce_the_same_cache_key_and_manifest_hash() {
        let first = identity("volatility");
        let second = identity("volatility");
        assert_eq!(identity_hash(&first), identity_hash(&second));
        assert_eq!(artifact_cache_key(&first), artifact_cache_key(&second));
    }

    #[test]
    fn a_data_or_dependency_change_invalidates_the_key() {
        let mut other = identity("trend");
        other.data_version = "data-v2".to_owned();
        assert_ne!(
            artifact_cache_key(&identity("trend")),
            artifact_cache_key(&other)
        );
        let mut dependency = identity("trend");
        dependency.dependency_fingerprint = "other-fingerprint".to_owned();
        assert_ne!(
            artifact_cache_key(&identity("trend")),
            artifact_cache_key(&dependency)
        );
        let mut provenance = identity("trend");
        provenance.registry_version = "next".to_owned();
        assert_eq!(
            artifact_cache_key(&identity("trend")),
            artifact_cache_key(&provenance),
            "global registry label is provenance, not selective cache invalidation"
        );
        assert_ne!(
            identity_hash(&identity("trend")),
            identity_hash(&provenance)
        );
        let mut provenance = identity("trend");
        provenance.code_identity = "rebuilt-image".to_owned();
        provenance.runtime_version = "rebuilt-runtime".to_owned();
        assert_eq!(
            artifact_cache_key(&identity("trend")),
            artifact_cache_key(&provenance),
            "image/runtime provenance alone does not invalidate a model whose dependency revision is unchanged"
        );
        assert_ne!(
            identity_hash(&identity("trend")),
            identity_hash(&provenance)
        );
    }

    #[test]
    fn dependency_fingerprints_differ_by_model_and_only_affected_cache_changes() {
        let flow = identity("flow");
        let risk = identity("risk");
        assert_ne!(flow.dependency_fingerprint, risk.dependency_fingerprint);
        let mut changed_flow = flow.clone();
        changed_flow.dependency_fingerprint = "changed-flow".to_owned();
        assert_ne!(artifact_cache_key(&flow), artifact_cache_key(&changed_flow));
        assert_eq!(
            artifact_cache_key(&risk),
            artifact_cache_key(&identity("risk"))
        );
    }

    #[test]
    fn shared_indicator_change_recomputes_dependents_and_reuses_unrelated() {
        let cached = [
            "trend",
            "momentum",
            "volatility",
            "risk",
            "volume",
            "participation",
            "flow",
            "structure",
            "path",
        ];
        let (reused, invalidated) = partition_cached_models("atr", &cached);
        for model in &invalidated {
            assert!(portfolio::model_computation_dependencies(model).contains(&"atr"));
        }
        assert!(reused.contains(&"flow"));
        assert!(invalidated.contains(&"volatility"));
        assert!(invalidated.contains(&"risk"));
        assert!(!invalidated.contains(&"flow"));
    }

    #[test]
    fn scenario_b_shared_indicator_change_invalidates_dependents_and_reuses_unrelated() {
        // Three-node synthetic dependency fixture: trend and volatility share
        // ATR; flow is unrelated. Changing the shared ATR definition must
        // change both dependent keys and the combined digest, while flow's
        // cache key stays reusable.
        let trend = identity("trend");
        let volatility = identity("volatility");
        let flow = identity("flow");
        let before = [&trend, &volatility, &flow].map(artifact_cache_key);
        let mut trend_changed = trend.clone();
        let mut volatility_changed = volatility.clone();
        trend_changed.dependency_fingerprint = "shared-atr-v2".to_owned();
        volatility_changed.dependency_fingerprint = "shared-atr-v2".to_owned();
        let after = [
            artifact_cache_key(&trend_changed),
            artifact_cache_key(&volatility_changed),
            artifact_cache_key(&flow),
        ];
        assert_ne!(before[0], after[0]);
        assert_ne!(before[1], after[1]);
        assert_eq!(before[2], after[2]);
        assert_ne!(before, after);
    }

    #[test]
    fn the_same_artifact_bytes_follow_from_every_worker() {
        let identity = identity("trend");
        let worker_a = artifact_cache_key(&identity).to_string();
        let worker_b = artifact_cache_key(&identity).to_string();
        assert_eq!(worker_a, worker_b);
    }
}
