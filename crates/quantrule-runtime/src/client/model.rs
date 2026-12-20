//! The model client seam.
//!
//! The backtest worker reaches the model only through this module. The worker
//! asks for a content-addressed bundle reference and never receives a reading
//! series; the concrete transport is the parent's `HttpServiceClient`, and
//! `MemoryModel` is the fake a worker test uses without a socket.

use std::collections::BTreeMap;

use quantrule_api::{Digest, ProfileId};
use quantrule_service_api::ModelBundleManifest;

use crate::adapters::BoxFuture;
use crate::client::{
    ClientError, HttpServiceClient, MODEL_COMPUTE_TIMEOUT, Service, ServiceRequest,
    upstream_message,
};

/// The model bundle the backtest worker consumes.
///
/// A successful response names every artifact with its byte count and SHA-256.
/// The worker materializes the referenced objects from the object store and
/// never recomputes the model.
pub trait ModelClient: Send + Sync {
    /// Compute or reuse one model bundle for a profile's dataset, config, and
    /// optional selected model identity override.
    fn bundle_for_model(
        &self,
        profile: ProfileId,
        data_version: Digest,
        config_id: String,
        model_id: Option<String>,
    ) -> BoxFuture<Result<ModelBundleManifest, ClientError>>;

    /// Compute or reuse one model bundle for a profile's dataset and config.
    fn bundle(
        &self,
        profile: ProfileId,
        data_version: Digest,
        config_id: String,
    ) -> BoxFuture<Result<ModelBundleManifest, ClientError>> {
        self.bundle_for_model(profile, data_version, config_id, None)
    }
}

/// The body of one internal model-bundle request.
#[derive(serde::Serialize)]
struct BundleRequest<'a> {
    data_version: &'a Digest,
    config_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_id: Option<&'a str>,
}

/// Build the internal model-bundle request the service expects.
fn bundle_request(
    profile: &ProfileId,
    data_version: &Digest,
    config_id: &str,
    model_id: Option<&str>,
) -> Result<ServiceRequest, ClientError> {
    let request = BundleRequest {
        data_version,
        config_id,
        model_id,
    };
    let body = serde_json::to_vec(&request).map_err(|error| ClientError::InvalidResponse {
        service: Service::Model,
        message: error.to_string(),
    })?;
    Ok(ServiceRequest::post("/internal/v1/model/bundle", body)
        .with_header(quantrule_api::PROFILE_HEADER, profile.as_str()))
}

impl ModelClient for HttpServiceClient {
    fn bundle_for_model(
        &self,
        profile: ProfileId,
        data_version: Digest,
        config_id: String,
        model_id: Option<String>,
    ) -> BoxFuture<Result<ModelBundleManifest, ClientError>> {
        let client = self.clone();
        Box::pin(async move {
            let request = bundle_request(&profile, &data_version, &config_id, model_id.as_deref())?;
            let response = client
                .send_with_deadline(Service::Model, request, MODEL_COMPUTE_TIMEOUT)
                .await?;
            match response.status {
                200 => serde_json::from_slice(&response.body).map_err(|error| {
                    ClientError::InvalidResponse {
                        service: Service::Model,
                        message: error.to_string(),
                    }
                }),
                status => Err(ClientError::Status {
                    service: Service::Model,
                    status,
                    message: upstream_message(&response.body),
                }),
            }
        })
    }
}

type Bundles =
    std::sync::Arc<std::sync::Mutex<BTreeMap<(String, String, String), Vec<ModelBundleManifest>>>>;

/// An in-memory model service, for worker tests.
#[derive(Debug, Clone, Default)]
pub struct MemoryModel {
    bundles: Bundles,
    calls: std::sync::Arc<std::sync::Mutex<usize>>,
}

impl MemoryModel {
    /// An empty model service.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register one bundle manifest for a profile.
    pub fn add_bundle(&self, profile: &ProfileId, manifest: ModelBundleManifest) {
        let key = (
            profile.as_str().to_owned(),
            manifest.data_version.to_string(),
            manifest.config_id.clone(),
        );
        self.bundles
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(key)
            .or_default()
            .push(manifest);
    }

    /// How many bundle requests this fake has answered.
    #[must_use]
    pub fn calls(&self) -> usize {
        *self
            .calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl ModelClient for MemoryModel {
    fn bundle_for_model(
        &self,
        profile: ProfileId,
        data_version: Digest,
        config_id: String,
        model_id: Option<String>,
    ) -> BoxFuture<Result<ModelBundleManifest, ClientError>> {
        let bundles = std::sync::Arc::clone(&self.bundles);
        let calls = std::sync::Arc::clone(&self.calls);
        Box::pin(async move {
            *calls.lock().map_err(|_| ClientError::InvalidResponse {
                service: Service::Model,
                message: "the model call lock is poisoned".to_owned(),
            })? += 1;
            let guard = bundles.lock().map_err(|_| ClientError::InvalidResponse {
                service: Service::Model,
                message: "the model lock is poisoned".to_owned(),
            })?;
            let found = guard
                .get(&(
                    profile.as_str().to_owned(),
                    data_version.to_string(),
                    config_id,
                ))
                .and_then(|manifests| {
                    manifests
                        .iter()
                        .find(|manifest| {
                            model_id
                                .as_deref()
                                .is_none_or(|model_id| manifest.model_version == model_id)
                        })
                        .cloned()
                });
            found.ok_or(ClientError::Status {
                service: Service::Model,
                status: 404,
                message: "the model bundle is unknown".to_owned(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::ArtifactRef;
    use quantrule_service_api::MODEL_BUNDLE_SCHEMA;

    fn manifest(data_version: &Digest) -> ModelBundleManifest {
        ModelBundleManifest {
            schema: MODEL_BUNDLE_SCHEMA.to_owned(),
            data_version: data_version.clone(),
            config_id: "cfg_1".to_owned(),
            config_hash: Digest::sha256(b"config"),
            model_version: "model:price-core@2026-12-12".to_owned(),
            ladder: vec!["1m".to_owned()],
            manifest_key: "model/bundle/manifest.json".to_owned(),
            artifacts: vec![ArtifactRef {
                name: "readings.csv".to_owned(),
                bytes: 1,
                sha256: Digest::sha256(b"x"),
            }],
        }
    }

    #[test]
    fn the_bundle_request_names_the_internal_route_and_both_references() {
        let profile = ProfileId::parse("default").expect("profile");
        let version = Digest::sha256(b"data");
        let request =
            bundle_request(&profile, &version, "cfg_1", None).expect("the bundle request builds");
        assert_eq!(request.method, crate::client::Method::Post);
        assert_eq!(request.path, "/internal/v1/model/bundle");
        assert_eq!(
            request
                .headers
                .get(quantrule_api::PROFILE_HEADER)
                .map(String::as_str),
            Some("default")
        );
        let body: serde_json::Value = serde_json::from_slice(&request.body).expect("body");
        assert_eq!(body["data_version"], version.to_string());
        assert_eq!(body["config_id"], "cfg_1");
        assert!(body.get("model_id").is_none());

        let selected = bundle_request(&profile, &version, "cfg_1", Some("model:trend@2026-12-17"))
            .expect("the selected bundle request builds");
        let body: serde_json::Value =
            serde_json::from_slice(&selected.body).expect("selected body");
        assert_eq!(body["model_id"], "model:trend@2026-12-17");
        assert_eq!(body.as_object().map(serde_json::Map::len), Some(3));
    }

    #[tokio::test(start_paused = true)]
    async fn a_stalled_bundle_body_times_out() {
        let client = crate::client::http::stalled_body_client(Service::Model);
        let profile = ProfileId::parse("default").expect("profile");
        let started = tokio::time::Instant::now();
        let result = tokio::time::timeout(
            crate::client::MODEL_COMPUTE_TIMEOUT + crate::client::REQUEST_TIMEOUT,
            client.bundle(profile, Digest::sha256(b"data"), "cfg_1".to_owned()),
        )
        .await;
        let error = result
            .expect("the outer timeout must not fire")
            .expect_err("a stalled bundle body is not a bundle");
        assert!(matches!(
            error,
            ClientError::Timeout {
                service: Service::Model
            }
        ));
        assert!(started.elapsed() >= crate::client::MODEL_COMPUTE_TIMEOUT);
    }

    #[tokio::test]
    async fn a_registered_bundle_is_returned_for_its_profile() {
        let model = MemoryModel::new();
        let profile = ProfileId::parse("default").expect("profile");
        let version = Digest::sha256(b"data");
        model.add_bundle(&profile, manifest(&version));
        let found = model
            .bundle(profile.clone(), version.clone(), "cfg_1".to_owned())
            .await
            .expect("bundle");
        assert_eq!(found, manifest(&version));
        let missing = model
            .bundle(profile, version, "cfg_2".to_owned())
            .await
            .expect_err("unknown config");
        assert_eq!(
            missing,
            ClientError::Status {
                service: Service::Model,
                status: 404,
                message: "the model bundle is unknown".to_owned(),
            }
        );
    }
}

#[cfg(test)]
mod poison_tests {
    use super::*;

    #[tokio::test]
    async fn a_poisoned_model_lock_returns_a_typed_error_and_recovers() {
        let model = MemoryModel::new();
        let calls = std::sync::Arc::clone(&model.calls);
        let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _guard = calls.lock().expect("lock for poison");
            panic!("poison the model call lock");
        }));
        assert!(poisoned.is_err());
        assert_eq!(model.calls(), 0);
        let bundles = std::sync::Arc::clone(&model.bundles);
        let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _guard = bundles.lock().expect("lock for poison");
            panic!("poison the model bundle lock");
        }));
        assert!(poisoned.is_err());
        let profile = ProfileId::parse("default").expect("profile");
        let error = model
            .bundle_for_model(profile, Digest::sha256(b"data"), "cfg".to_owned(), None)
            .await
            .expect_err("a poisoned model lock must fail closed");
        assert!(matches!(error, ClientError::InvalidResponse { .. }));
    }
}
