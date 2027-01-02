//! Complete-mediation route classification fixture for the gateway surface.
//!
//! Every route literal and registered method in `src/server/routes.rs` must
//! belong to exactly one authorization class. The public set is checked against
//! the middleware's `OPEN_PATHS`, and every remaining route must be an account
//! route or an explicitly listed profile-scoped route. A new route or method is
//! unclassified until it gets an ownership decision.

mod common;

use std::collections::BTreeSet;

use common::route_matrix::{
    account_routes, open_paths, parse_routes, profile_routes, public_routes, unclassified,
};

const HTTP_SOURCE: &str = include_str!("../src/server/http.rs");

#[test]
fn every_gateway_route_has_exactly_one_authorization_class() {
    let table = parse_routes();
    let routes = table.paths();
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
    for (path, methods) in &table.methods {
        assert!(
            !methods.is_empty(),
            "gateway route {path} has no registered method"
        );
    }
}

#[test]
fn public_routes_match_middleware_open_paths_and_new_routes_are_unclassified() {
    let public = public_routes();
    assert_eq!(open_paths(), public);
    let mut routes = parse_routes().paths();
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

#[test]
fn registered_methods_are_extracted_for_single_and_chained_routes() {
    let table = parse_routes();
    let get_only: BTreeSet<String> = BTreeSet::from(["GET".to_owned()]);
    assert_eq!(
        table.methods.get("/health"),
        Some(&get_only),
        "single-method route extraction drifted"
    );
    let token_methods: BTreeSet<String> = BTreeSet::from(["GET".to_owned(), "POST".to_owned()]);
    assert_eq!(
        table.methods.get("/auth/tokens"),
        Some(&token_methods),
        "chained route method extraction drifted"
    );
    let any_methods = table
        .methods
        .get("/runs")
        .expect("the /runs route is registered");
    for method in ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"] {
        assert!(
            any_methods.contains(method),
            "any-route extraction missed {method}"
        );
    }
}
