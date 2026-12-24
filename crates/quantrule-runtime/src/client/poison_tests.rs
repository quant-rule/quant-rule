use super::*;

#[tokio::test]
async fn a_poisoned_data_client_lock_returns_a_typed_error() {
    let client = MemoryDataClient::default();
    let configs = std::sync::Arc::clone(&client.configs);
    let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _guard = configs.lock().expect("lock for poison");
        panic!("poison the data client lock");
    }));
    assert!(poisoned.is_err());
    let profile = ProfileId::parse("default").expect("profile");
    let error = client
        .config_bundle(profile, "cfg".to_owned())
        .await
        .expect_err("a poisoned data lock must fail closed");
    assert!(matches!(error, ClientError::InvalidResponse { .. }));
}
