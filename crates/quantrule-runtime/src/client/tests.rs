use super::*;

#[test]
fn path_segments_encode_every_reserved_byte() {
    assert_eq!(encode_path_segment("cfg_1-ok"), "cfg_1-ok");
    assert_eq!(
        encode_path_segment("sha256:abc/../x y"),
        "sha256%3Aabc%2F%2E%2E%2Fx%20y"
    );
}

#[test]
fn reference_identifiers_refuse_paths_and_control_bytes() {
    assert!(validate_reference_id("cfg_1").is_ok());
    assert!(validate_reference_id("sha256:abc").is_ok());
    for invalid in ["", "../cfg", "cfg/1", "cfg\\1", "cfg 1", ".hidden", "a\nb"] {
        assert!(validate_reference_id(invalid).is_err(), "{invalid:?}");
    }
    assert!(validate_reference_id(&"a".repeat(257)).is_err());
}

#[tokio::test]
async fn a_request_reaches_the_named_service() {
    let client = MemoryClient::new();
    client.respond(
        Service::Data,
        "/internal/v1/datasets/sha256:x",
        ServiceResponse::json(200, b"{}".to_vec()),
    );
    let response = client
        .send(
            Service::Data,
            ServiceRequest::get("/internal/v1/datasets/sha256:x"),
        )
        .await
        .expect("response");
    assert_eq!(response.status, 200);
    assert_eq!(response.content_type.as_deref(), Some("application/json"));
    assert_eq!(client.calls().len(), 1);
    assert_eq!(client.calls()[0].0, Service::Data);
    assert_eq!(client.calls()[0].1.method, Method::Get);
}

#[tokio::test]
async fn a_path_on_another_service_is_not_found() {
    let client = MemoryClient::new();
    client.respond(
        Service::Evidence,
        "/runs",
        ServiceResponse::json(200, b"[]".to_vec()),
    );
    let error = client
        .send(Service::Data, ServiceRequest::get("/runs"))
        .await
        .expect_err("no data route");
    assert_eq!(
        error,
        ClientError::Unconfigured {
            service: Service::Data
        }
    );
}

#[test]
fn every_service_has_one_name_and_one_variable() {
    let services = [
        Service::Data,
        Service::Model,
        Service::Evidence,
        Service::Simulation,
        Service::Backtest,
        Service::Strategy,
    ];
    for (index, service) in services.iter().enumerate() {
        assert!(!service.name().is_empty());
        assert!(service.url_variable().starts_with("QR_"));
        assert!(service.url_variable().ends_with("_URL"));
        assert!(
            !services[..index]
                .iter()
                .any(|other| other.name() == service.name())
        );
    }
}

#[test]
fn a_missing_url_names_the_service_and_the_variable() {
    let message = ClientError::Unconfigured {
        service: Service::Model,
    }
    .to_string();
    assert!(message.contains("model"), "{message}");
    assert!(message.contains("QR_MODEL_URL"), "{message}");
}
