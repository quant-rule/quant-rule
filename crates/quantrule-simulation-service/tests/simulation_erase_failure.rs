//! Fail-closed simulation erase response when a mark mirror cannot be deleted.

mod common;
mod simulation_support;

use std::sync::Arc;

use axum::http::StatusCode;
use common::{MemoryObjects, MemoryStore, json, request, store_bundle};
use simulation_support::create;

#[tokio::test]
async fn an_erase_whose_mirror_delete_fails_is_not_reported_as_success() {
    use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, StoreError};
    use quantrule_runtime::{Config, HealthRegistry};
    use quantrule_simulation_service::{SimulationServices, SimulationState};

    struct FailingDelete(MemoryObjects);

    impl ObjectStore for FailingDelete {
        fn backend(&self) -> Backend {
            self.0.backend()
        }

        fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
            self.0.put(key, bytes)
        }

        fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
            self.0.get(key)
        }

        fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
            self.0.exists(key)
        }

        fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
            let key = key.to_owned();
            Box::pin(async move { Err(StoreError(format!("the object store refused {key}"))) })
        }
    }

    let store = Arc::new(MemoryStore::default());
    let backing = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&backing, 40).await;
    let service = Arc::new(SimulationState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        SimulationServices {
            store: Some(store),
            objects: Some(Arc::new(FailingDelete((*backing).clone()))),
        },
    ));
    let id = create(Arc::clone(&service), "default", &fixture).await;
    let (status, _) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/archive"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = request(
        Arc::clone(&service),
        "DELETE",
        &format!("/simulation/runs/{id}?confirm={id}"),
        "default",
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::SERVICE_UNAVAILABLE,
        "{}",
        String::from_utf8_lossy(&body)
    );
    assert_eq!(json(&body)["error"]["code"], "service.unavailable");
}
