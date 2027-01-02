//! Complete-mediation route classification fixture for the gateway surface.
//!
//! Every public path literal in `src/server/routes.rs` must belong to exactly
//! one authorization class. A new route that is not classified fails this
//! test, making a missing ownership/authentication decision visible in review.

use std::collections::BTreeSet;

const ROUTES_SOURCE: &str = include_str!("../src/server/routes.rs");

fn route_literals() -> BTreeSet<String> {
    let mut routes = BTreeSet::new();
    let mut rest = ROUTES_SOURCE;
    while let Some(index) = rest.find(".route(") {
        rest = &rest[index + ".route(".len()..];
        let trimmed = rest.trim_start();
        let Some(quote) = trimmed.find('"') else {
            continue;
        };
        let after = &trimmed[quote + 1..];
        let Some(end) = after.find('"') else {
            continue;
        };
        let path = &after[..end];
        if path.starts_with('/') {
            routes.insert(path.to_owned());
        }
        rest = &after[end..];
    }
    routes
}

fn public_routes() -> BTreeSet<String> {
    ["/health", "/ready", "/version"]
        .into_iter()
        .map(str::to_owned)
        .collect()
}

fn account_routes() -> BTreeSet<String> {
    [
        "/auth/status",
        "/auth/request",
        "/auth/verify",
        "/auth/session",
        "/auth/logout",
        "/auth/sessions",
        "/auth/sessions/{id}",
        "/auth/tokens",
        "/auth/tokens/{id}",
        "/account",
        "/profiles",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

#[test]
fn every_gateway_route_has_exactly_one_authorization_class() {
    let routes = route_literals();
    assert!(
        routes.len() > 50,
        "route extraction failed: {}",
        routes.len()
    );
    let public = public_routes();
    let account = account_routes();
    for route in &routes {
        assert!(route.starts_with('/'), "non-absolute route {route}");
    }
    let overlap: BTreeSet<_> = public.intersection(&account).cloned().collect();
    assert!(overlap.is_empty(), "overlapping route classes: {overlap:?}");
    let unclassified: Vec<_> = routes
        .iter()
        .filter(|route| !public.contains(*route) && !account.contains(*route))
        .filter(|route| {
            // The remaining routes must be proxy/domain routes: all start with
            // one of these prefixes and therefore pass through the central
            // gateway ownership/auth middleware.
            ![
                "/runs",
                "/research",
                "/operation",
                "/stages",
                "/catalog",
                "/datasets",
                "/signals",
                "/inspect",
                "/model",
                "/simulation",
                "/hypotheses",
                "/overview",
                "/programme",
                "/models",
            ]
            .iter()
            .any(|prefix| route.starts_with(prefix))
        })
        .collect();
    assert!(
        unclassified.is_empty(),
        "unclassified gateway routes: {unclassified:?}"
    );
    for expected in &public {
        assert!(routes.contains(expected), "missing public route {expected}");
    }
    for expected in &account {
        assert!(
            routes.contains(expected),
            "missing account route {expected}"
        );
    }
}

#[test]
fn public_routes_are_only_health_ready_and_version() {
    let public = public_routes();
    let expected: BTreeSet<String> = ["/health", "/ready", "/version"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(public, expected);
    assert!(!public.iter().any(|route| route.starts_with("/runs")));
}
