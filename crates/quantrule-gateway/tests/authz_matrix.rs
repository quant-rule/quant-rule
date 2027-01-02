//! Complete-mediation route classification fixture for the gateway surface.
//!
//! Every public route literal in `src/server/routes.rs` must belong to exactly
//! one authorization class. The public set is checked against the middleware's
//! `OPEN_PATHS`, and every remaining route must be an account route or an
//! explicitly listed profile-scoped route. A new route is unclassified and
//! fails this test until it gets an ownership decision.

use std::collections::BTreeSet;

const ROUTES_SOURCE: &str = include_str!("../src/server/routes.rs");
const MIDDLEWARE_SOURCE: &str = include_str!("../src/auth/middleware.rs");
const HTTP_SOURCE: &str = include_str!("../src/server/http.rs");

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

fn open_paths() -> BTreeSet<String> {
    let start = MIDDLEWARE_SOURCE
        .find("const OPEN_PATHS")
        .expect("OPEN_PATHS");
    let block = &MIDDLEWARE_SOURCE[start..];
    let end = block.find("];").expect("OPEN_PATHS end");
    let block = &block[..end];
    let mut paths = BTreeSet::new();
    let mut rest = block;
    while let Some(start) = rest.find('"') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('"') else {
            break;
        };
        let raw = &rest[..end];
        let normalized = if let Some(rest) = raw.strip_prefix("/api/v1") {
            if rest.is_empty() || rest.starts_with('/') {
                rest.to_owned()
            } else {
                raw.to_owned()
            }
        } else {
            raw.to_owned()
        };
        if normalized.starts_with('/') {
            paths.insert(normalized);
        }
        rest = &rest[end + 1..];
    }
    paths
}

fn public_routes() -> BTreeSet<String> {
    [
        "/health",
        "/ready",
        "/version",
        "/auth/status",
        "/auth/request",
        "/auth/verify",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn account_routes() -> BTreeSet<String> {
    [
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

fn profile_routes() -> BTreeSet<String> {
    [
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
        "/runs/{id}/email/preview",
        "/runs/{id}/email",
        "/research/runs/{id}/email/preview",
        "/research/runs/{id}/email",
        "/simulation/runs/{id}/email/preview",
        "/simulation/runs/{id}/email",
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
        "/signals",
        "/signals/{id}",
        "/signals/{id}/bytes",
        "/inspect/events",
        "/inspect/{*rest}",
        "/model",
        "/model/{*rest}",
        "/simulation",
        "/simulation/{*rest}",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}

fn unclassified(routes: &BTreeSet<String>) -> Vec<String> {
    let public = public_routes();
    let account = account_routes();
    let profile = profile_routes();
    routes
        .iter()
        .filter(|route| {
            !public.contains(*route) && !account.contains(*route) && !profile.contains(*route)
        })
        .cloned()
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
    let profile = profile_routes();
    assert!(public.is_disjoint(&account));
    assert!(public.is_disjoint(&profile));
    assert!(account.is_disjoint(&profile));
    let missing: Vec<_> = public
        .iter()
        .chain(account.iter())
        .chain(profile.iter())
        .filter(|route| !routes.contains(*route))
        .collect();
    assert!(
        missing.is_empty(),
        "classified routes absent from router: {missing:?}"
    );
    let unclassified = unclassified(&routes);
    assert!(
        unclassified.is_empty(),
        "unclassified gateway routes: {unclassified:?}"
    );
}

#[test]
fn public_routes_match_middleware_open_paths_and_new_routes_are_unclassified() {
    let public = public_routes();
    assert_eq!(open_paths(), public);
    let mut routes = route_literals();
    assert!(!routes.contains("/unclassified-route"));
    routes.insert("/unclassified-route".to_owned());
    assert_eq!(
        unclassified(&routes),
        vec!["/unclassified-route".to_owned()]
    );
}

#[test]
fn profile_scoped_routes_are_not_public_or_account_only() {
    let public = public_routes();
    let account = account_routes();
    for route in profile_routes() {
        assert!(!public.contains(&route), "public profile route {route}");
        assert!(!account.contains(&route), "account profile route {route}");
    }
    assert!(
        HTTP_SOURCE.contains("get_owned"),
        "profile ownership check disappeared from the gateway boundary"
    );
}
