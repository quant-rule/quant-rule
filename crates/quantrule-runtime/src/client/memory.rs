//! A recording in-memory service client.
//!
//! It is the fake the client tests use: a gateway route or a worker hop is
//! exercised without a socket, and the recorded call is the assertion.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::adapters::BoxFuture;

use super::{ClientError, Service, ServiceClient, ServiceRequest, ServiceResponse};

/// An in-memory client that records calls and replays configured responses.
#[derive(Debug, Clone, Default)]
pub struct MemoryClient {
    responses: Arc<Mutex<BTreeMap<(Service, String), ServiceResponse>>>,
    calls: Arc<Mutex<Vec<(Service, ServiceRequest)>>>,
}

impl MemoryClient {
    /// An empty client.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Configure the response for one service and path.
    pub fn respond(&self, service: Service, path: impl Into<String>, response: ServiceResponse) {
        self.responses
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert((service, path.into()), response);
    }

    /// The calls this client has seen, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<(Service, ServiceRequest)> {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl ServiceClient for MemoryClient {
    fn send(
        &self,
        service: Service,
        request: ServiceRequest,
    ) -> BoxFuture<Result<ServiceResponse, ClientError>> {
        let responses = Arc::clone(&self.responses);
        let calls = Arc::clone(&self.calls);
        Box::pin(async move {
            calls
                .lock()
                .map_err(|_| ClientError::InvalidResponse {
                    service,
                    message: "the memory call lock is poisoned".to_owned(),
                })?
                .push((service, request.clone()));
            let responses = responses.lock().map_err(|_| ClientError::InvalidResponse {
                service,
                message: "the memory response lock is poisoned".to_owned(),
            })?;
            responses
                .get(&(service, request.path))
                .cloned()
                .ok_or(ClientError::Unconfigured { service })
        })
    }
}

#[cfg(test)]
mod poison_tests {
    use super::*;

    #[tokio::test]
    async fn a_poisoned_memory_client_lock_returns_a_typed_error_and_recovers() {
        let client = MemoryClient::new();
        let responses = std::sync::Arc::clone(&client.responses);
        let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _guard = responses.lock().expect("lock for poison");
            panic!("poison the memory response lock");
        }));
        assert!(poisoned.is_err());
        let error = client
            .send(Service::Data, ServiceRequest::get("/x"))
            .await
            .expect_err("a poisoned response lock must fail closed");
        assert!(matches!(error, ClientError::InvalidResponse { .. }));
        client.respond(
            Service::Data,
            "/x",
            ServiceResponse::json(200, b"{}".to_vec()),
        );
        assert_eq!(client.calls().len(), 1);
    }
}
