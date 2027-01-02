//! Sign-in, ownership, legacy claim, and profile-scoping cases.

use std::sync::Arc;

use crate::common::router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use quantrule_api::{ProfileId, Registration};
use quantrule_gateway::profile::{MemoryProfiles, ProfileRecord};
use tower::ServiceExt;

use super::support::{
    FailingProfiles, FailingRuns, fixture, fixture_with_store, fixture_with_store_and_runs,
    profiles, request_code, verify,
};

#[tokio::test]
async fn a_user_can_sign_in_and_only_sees_their_own_profiles() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["session_token"]
        .as_str()
        .expect("cli token")
        .to_owned();
    let response_profiles = body["profiles"].as_array().expect("profiles");
    assert_eq!(response_profiles.len(), 1);
    assert_eq!(response_profiles[0]["name"], "alice");

    let (status, list) = profiles(&fixture.state, &token).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.len(), 1);

    let bob_code = request_code(&fixture.state, &fixture.mailer, "bob@quantrule.test").await;
    let (status, bob) = verify(&fixture.state, "bob@quantrule.test", &bob_code).await;
    assert_eq!(status, StatusCode::OK, "{bob}");
    let bob_token = bob["session_token"].as_str().expect("bob token");
    assert_ne!(token, bob_token);

    let alice_profile = list[0].profile_id.as_str().to_owned();
    let response = router(Arc::clone(&fixture.state))
        .oneshot(
            Request::get("/api/v1/catalog/datasets")
                .header(header::AUTHORIZATION, format!("Bearer {bob_token}"))
                .header("x-quantrule-profile", &alice_profile)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn every_profile_scoped_route_family_refuses_another_users_profile() {
    let fixture = fixture(None).await;
    let alice_code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (_, alice) = verify(&fixture.state, "alice@quantrule.test", &alice_code).await;
    let alice_token = alice["session_token"]
        .as_str()
        .expect("alice token")
        .to_owned();
    let alice_profile = alice["profiles"]
        .as_array()
        .and_then(|profiles| profiles.first())
        .and_then(|profile| profile["profile_id"].as_str())
        .expect("alice profile")
        .to_owned();
    let bob_code = request_code(&fixture.state, &fixture.mailer, "bob@quantrule.test").await;
    let (_, bob) = verify(&fixture.state, "bob@quantrule.test", &bob_code).await;
    let bob_token = bob["session_token"].as_str().expect("bob token").to_owned();
    assert_ne!(alice_token, bob_token);

    let digest = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let any_routes = [
        "/runs",
        "/runs/{id}",
        "/runs/{id}/annotations",
        "/runs/{id}/archive",
        "/runs/{id}/cancel",
        "/runs/{id}/digest",
        "/runs/{id}/report",
        "/runs/{id}/report.pdf",
        "/runs/{id}/analysis",
        "/runs/{id}/charts",
        "/runs/{id}/charts/{chart}",
        "/runs/{id}/charts.zip",
        "/runs/{id}/trades",
        "/runs/{id}/equity",
        "/runs/{id}/compare",
        "/runs/{id}/lineage",
        "/runs/{id}/artifacts/{*name}",
        "/hypotheses",
        "/hypotheses/{*rest}",
        "/overview",
        "/programme",
        "/models",
        "/models/{*rest}",
        "/research",
        "/research/{*rest}",
        "/operations",
        "/operations/{*rest}",
        "/stages",
        "/stages/{*rest}",
        "/catalog",
        "/catalog/{*rest}",
        "/datasets/{*rest}",
        "/inspect/{*rest}",
        "/model",
        "/model/{*rest}",
        "/simulation",
        "/simulation/{*rest}",
    ];
    let expand = |path: &str| {
        path.replace("{id}", digest)
            .replace("{chart}", "equity")
            .replace("{*name}", "results.json")
            .replace("{*rest}", "datasets")
    };
    let mut routes: Vec<(String, String)> = Vec::new();
    for template in any_routes {
        for method in ["GET", "POST", "PATCH", "DELETE"] {
            routes.push((method.to_owned(), expand(template)));
        }
    }
    for template in [
        "/runs/{id}/email/preview",
        "/research/runs/{id}/email/preview",
        "/simulation/runs/{id}/email/preview",
        "/signals/{id}",
        "/signals/{id}/bytes",
        "/inspect/events",
    ] {
        routes.push(("GET".to_owned(), expand(template)));
    }
    for template in [
        "/runs/{id}/email",
        "/research/runs/{id}/email",
        "/simulation/runs/{id}/email",
    ] {
        routes.push((
            "POST".to_owned(),
            expand(template).replace(digest, "MODEL-2026-12-04-01"),
        ));
    }
    routes.push(("GET".to_owned(), "/signals".to_owned()));
    routes.push(("POST".to_owned(), "/signals".to_owned()));
    routes.push(("GET".to_owned(), format!("/signals/{digest}")));
    routes.push(("GET".to_owned(), format!("/signals/{digest}/bytes")));
    for (method, path) in routes {
        let request = Request::builder()
            .method(method.as_str())
            .uri(&path)
            .header(header::AUTHORIZATION, format!("Bearer {bob_token}"))
            .header("x-quantrule-profile", &alice_profile)
            .body(Body::empty())
            .expect("request");
        let response = router(Arc::clone(&fixture.state))
            .oneshot(request)
            .await
            .expect("response");
        assert_eq!(
            response.status(),
            StatusCode::NOT_FOUND,
            "bob was not refused on {method} {path}"
        );
    }
}

#[tokio::test]
async fn the_configured_legacy_owner_claims_the_unowned_profile() {
    let fixture = fixture(Some("legacy@quantrule.test")).await;
    fixture
        .profiles
        .create(ProfileRecord {
            profile_id: ProfileId::parse("default").expect("profile"),
            name: "Default".to_owned(),
            created_at: "2026-11-13T00:00:00Z".to_owned(),
            owner_user_id: None,
        })
        .await
        .expect("create default");
    let code = request_code(&fixture.state, &fixture.mailer, "legacy@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "legacy@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let response_profiles = body["profiles"].as_array().expect("profiles");
    assert!(
        response_profiles
            .iter()
            .any(|profile| profile["profile_id"] == "default"),
        "{body}"
    );
    let token = body["session_token"].as_str().expect("token");
    let (status, list) = profiles(&fixture.state, token).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        list.iter()
            .any(|profile| profile.profile_id.as_str() == "default")
    );
}

#[tokio::test]
async fn the_legacy_claim_keeps_the_profile_identity() {
    let fixture = fixture(Some("legacy@quantrule.test")).await;
    let before = ProfileRecord {
        profile_id: ProfileId::parse("default").expect("profile"),
        name: "Default".to_owned(),
        created_at: "2026-11-13T00:00:00Z".to_owned(),
        owner_user_id: None,
    };
    fixture
        .profiles
        .create(before.clone())
        .await
        .expect("create default");
    let code = request_code(&fixture.state, &fixture.mailer, "legacy@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "legacy@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let after = fixture
        .profiles
        .get(before.profile_id.clone())
        .await
        .expect("read default")
        .expect("default");
    assert_eq!(after.profile_id, before.profile_id);
    assert_eq!(after.name, before.name);
    assert_eq!(after.created_at, before.created_at);
    assert!(after.owner_user_id.is_some());
}

#[tokio::test]
async fn a_profile_create_failure_fails_the_sign_in() {
    let fixture = fixture_with_store(
        None,
        Registration::Open,
        None,
        "http://localhost:8081",
        60,
        Arc::new(FailingProfiles),
    )
    .await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
}

#[tokio::test]
async fn a_profile_count_failure_does_not_burn_the_sign_in() {
    let fixture = fixture_with_store_and_runs(
        None,
        Registration::Open,
        None,
        "http://localhost:8081",
        60,
        Arc::new(MemoryProfiles::default()),
        Some(Arc::new(FailingRuns)),
    )
    .await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["session_token"].is_string());
    let profiles = body["profiles"].as_array().expect("profiles");
    assert_eq!(profiles.len(), 1);
    assert_eq!(profiles[0]["name"], "alice");
    assert!(
        profiles[0].get("datasets").is_none(),
        "the sign-in response carries a light profile"
    );
}
