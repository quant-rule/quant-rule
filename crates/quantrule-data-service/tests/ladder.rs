//! The derived-ladder route over the in-memory stores.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{
    body_bytes, minutes, read_dataset, state_with_catalog, state_with_catalog_and_objects, upload,
};
use quantrule_api::PROFILE_HEADER;
use quantrule_data_service::router;
use quantrule_runtime::adapters::ObjectStore;
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::test]
async fn a_five_minute_ladder_is_built_and_reused() {
    let (state, objects) = state_with_catalog_and_objects().await;
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post("/catalog/datasets?name=candles.csv")
                .header(PROFILE_HEADER, "default")
                .body(Body::from(minutes(12)))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CREATED);
    let record = read_dataset(&body_bytes(response).await);
    let version = record.summary.data_version.to_string();

    let expected = b"1704067200,100,105,99,104.5,50\n1704067500,105,110,104,109.5,50";
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/datasets/{version}/ladder/5m"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let etag = response
        .headers()
        .get("etag")
        .and_then(|value| value.to_str().ok())
        .expect("etag")
        .to_owned();
    assert_eq!(body_bytes(response).await, expected);

    let key = format!(
        "ladder/v1/{}/full/5m/ladder.csv",
        record.summary.data_version.as_hex()
    );
    assert_eq!(objects.get(&key).await.expect("cached"), expected);
    assert!(
        objects
            .exists(&format!(
                "ladder/v1/{}/full/5m/manifest.json",
                record.summary.data_version.as_hex()
            ))
            .await
            .expect("manifest"),
        "the ladder cache manifest is missing"
    );
    assert!(
        !objects
            .exists(&format!(
                "ladder/{}/full/5m",
                record.summary.data_version.as_hex()
            ))
            .await
            .expect("legacy"),
        "the old unverified cache key was reused"
    );

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/datasets/{version}/ladder/5m"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await, expected);

    let response = router(state)
        .oneshot(
            Request::get(format!("/datasets/{version}/ladder/5m"))
                .header(PROFILE_HEADER, "default")
                .header("if-none-match", etag)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
    assert!(body_bytes(response).await.is_empty());
}

#[tokio::test]
async fn a_corrupt_ladder_cache_is_recomputed_and_replaced() {
    let (state, objects) = state_with_catalog_and_objects().await;
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post("/catalog/datasets?name=candles.csv")
                .header(PROFILE_HEADER, "default")
                .body(Body::from(minutes(12)))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CREATED);
    let record = read_dataset(&body_bytes(response).await);
    let version = record.summary.data_version.to_string();
    let expected = b"1704067200,100,105,99,104.5,50\n1704067500,105,110,104,109.5,50";

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/datasets/{version}/ladder/5m"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await, expected);

    let key = format!(
        "ladder/v1/{}/full/5m/ladder.csv",
        record.summary.data_version.as_hex()
    );
    objects
        .put(&key, b"corrupt".to_vec())
        .await
        .expect("corrupt cache");
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/datasets/{version}/ladder/5m"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        body_bytes(response).await,
        expected,
        "a corrupt ladder cache was served"
    );
    assert_eq!(
        objects.get(&key).await.expect("recomputed cache"),
        expected,
        "the corrupt cache was not replaced"
    );
}

#[tokio::test]
async fn the_m1_ladder_is_the_candle_stream() {
    let state = state_with_catalog().await;
    let response = router(Arc::clone(&state))
        .oneshot(upload("candles.csv"))
        .await
        .expect("response");
    let record = read_dataset(&body_bytes(response).await);
    let version = record.summary.data_version.to_string();

    let response = router(state)
        .oneshot(
            Request::get(format!("/datasets/{version}/ladder/1m"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        body_bytes(response).await,
        b"1704067200,100,101,99,100.5,10\n1704067260,100.5,101.5,100,101,12"
    );
}

#[tokio::test]
async fn a_timeframe_without_a_complete_bar_is_refused() {
    let state = state_with_catalog().await;
    let response = router(Arc::clone(&state))
        .oneshot(upload("candles.csv"))
        .await
        .expect("response");
    let record = read_dataset(&body_bytes(response).await);
    let version = record.summary.data_version.to_string();

    let response = router(state)
        .oneshot(
            Request::get(format!("/datasets/{version}/ladder/1h"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("dataset.invalid"), "{text}");
}

#[tokio::test]
async fn an_unknown_timeframe_is_refused() {
    let state = state_with_catalog().await;
    let response = router(Arc::clone(&state))
        .oneshot(upload("candles.csv"))
        .await
        .expect("response");
    let record = read_dataset(&body_bytes(response).await);
    let version = record.summary.data_version.to_string();

    let response = router(state)
        .oneshot(
            Request::get(format!("/datasets/{version}/ladder/7m"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at an empty, disposable Postgres"]
async fn a_small_pool_concurrent_ladder_cache_miss_completes() {
    use quantrule_data_service::postgres::PgDatasetCatalog;
    use quantrule_data_service::{DataServices, DataState};
    use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in};
    use quantrule_runtime::{Config, HealthRegistry};

    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply_migrations_in(
        database.pool(),
        "catalog",
        &quantrule_data_service::migrations::available(),
    )
    .await
    .expect("the catalog migrations");
    let profile = format!("ladder-pool-{}", std::process::id());
    sqlx::query("DELETE FROM catalog.datasets WHERE profile_id = $1")
        .bind(&profile)
        .execute(database.pool())
        .await
        .expect("the prior rows");
    let objects = common::MemoryObjects::default();
    let state = Arc::new(DataState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        DataServices {
            catalog: Some(Arc::new(PgDatasetCatalog::new(database.pool().clone()))),
            objects: Some(Arc::new(objects)),
            ..DataServices::default()
        },
    ));
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post("/catalog/datasets?name=candles.csv")
                .header(PROFILE_HEADER, &profile)
                .body(Body::from(minutes(12)))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CREATED);
    let record = read_dataset(&body_bytes(response).await);
    let version = record.summary.data_version.to_string();
    let barrier = Arc::new(tokio::sync::Barrier::new(8));
    let mut tasks = Vec::new();
    for _ in 0..8 {
        let state = Arc::clone(&state);
        let barrier = Arc::clone(&barrier);
        let profile = profile.clone();
        let version = version.clone();
        tasks.push(tokio::spawn(async move {
            barrier.wait().await;
            let response = tokio::time::timeout(
                std::time::Duration::from_secs(10),
                router(state).oneshot(
                    Request::get(format!("/datasets/{version}/ladder/5m"))
                        .header(PROFILE_HEADER, &profile)
                        .body(Body::empty())
                        .expect("request"),
                ),
            )
            .await
            .expect("the small pool stalled")
            .expect("response");
            assert_eq!(response.status(), StatusCode::OK);
        }));
    }
    for task in tasks {
        task.await.expect("the ladder request");
    }
    sqlx::query("DELETE FROM catalog.datasets WHERE profile_id = $1")
        .bind(&profile)
        .execute(database.pool())
        .await
        .expect("the cleanup");
}
