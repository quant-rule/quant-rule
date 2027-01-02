//! Complete-mediation route classification fixture for the gateway surface.
//!
//! Every route literal and registered method in `src/server/routes.rs` must
//! belong to exactly one authorization class. The public set is checked against
//! the middleware's `OPEN_PATHS`; public and account methods are classified
//! explicitly, while every profile-scoped route/method pair is exercised by the
//! exhaustive cross-user matrix. A new route, public method, or account method
//! is unclassified until it gets an ownership decision.

mod common;

use std::collections::BTreeSet;

use common::route_matrix::{
    account_method_allowed, account_routes, open_paths, parse_routes, profile_routes,
    public_method_allowed, public_routes, unclassified, unclassified_route_methods,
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
        for method in methods {
            if public.contains(path) {
                assert!(
                    public_method_allowed(path, method),
                    "unclassified public method {method} {path}"
                );
            }
            if account.contains(path) {
                assert!(
                    account_method_allowed(path, method),
                    "unclassified account method {method} {path}"
                );
            }
        }
    }
    let unclassified_methods = unclassified_route_methods(&table);
    assert!(
        unclassified_methods.is_empty(),
        "unclassified gateway route methods: {unclassified_methods:?}"
    );
}

#[test]
fn new_methods_on_existing_public_or_account_routes_are_unclassified() {
    let mut table = parse_routes();
    table
        .methods
        .entry("/health".to_owned())
        .or_default()
        .insert("POST".to_owned());
    table
        .methods
        .entry("/account".to_owned())
        .or_default()
        .insert("DELETE".to_owned());
    let unclassified = unclassified_route_methods(&table);
    assert!(
        unclassified.contains(&"POST /health".to_owned()),
        "{unclassified:?}"
    );
    assert!(
        unclassified.contains(&"DELETE /account".to_owned()),
        "{unclassified:?}"
    );
    let mut profile = parse_routes();
    profile
        .methods
        .entry("/signals/{id}".to_owned())
        .or_default()
        .insert("DELETE".to_owned());
    assert!(
        unclassified_route_methods(&profile).is_empty(),
        "profile-route methods stay profile-scoped and are covered by the cross-user matrix"
    );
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
