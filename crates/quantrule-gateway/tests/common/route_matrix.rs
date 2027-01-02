//! Test-only extraction of the gateway route table and authorization classes.
//!
//! The router source is parsed instead of keeping a second hand-written list:
//! every `.route` literal and every registered method must receive exactly one
//! class. Public and account methods are classified explicitly so a new method
//! on an existing public/account route fails; every profile-scoped route method
//! is covered by the exhaustive cross-user matrix.

use std::collections::{BTreeMap, BTreeSet};

const ROUTES_SOURCE: &str = include_str!("../../src/server/routes.rs");
const MIDDLEWARE_SOURCE: &str = include_str!("../../src/auth/middleware.rs");

const ROUTER_METHODS: [&str; 8] = [
    "get", "post", "put", "patch", "delete", "head", "options", "any",
];
const ALL_METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];

/// The parsed router table: every route literal and its registered methods.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteTable {
    pub methods: BTreeMap<String, BTreeSet<String>>,
}

impl RouteTable {
    pub fn paths(&self) -> BTreeSet<String> {
        self.methods.keys().cloned().collect()
    }

    pub fn routes_with_methods(&self) -> BTreeSet<(String, String)> {
        self.methods
            .iter()
            .flat_map(|(path, methods)| {
                methods
                    .iter()
                    .map(|method| (method.clone(), path.clone()))
                    .collect::<Vec<_>>()
            })
            .collect()
    }
}

fn route_expressions(source: &str) -> Vec<&str> {
    let mut expressions = Vec::new();
    let mut rest = source;
    while let Some(index) = rest.find(".route(") {
        rest = &rest[index + ".route(".len()..];
        let bytes = rest.as_bytes();
        let mut depth = 1_usize;
        let mut in_string = false;
        let mut escaped = false;
        let mut end = None;
        for (position, byte) in bytes.iter().enumerate() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if *byte == b'\\' {
                    escaped = true;
                } else if *byte == b'"' {
                    in_string = false;
                }
                continue;
            }
            match byte {
                b'"' => in_string = true,
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(position);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            break;
        };
        expressions.push(&rest[..end]);
        rest = &rest[end + 1..];
    }
    expressions
}

fn quoted_path(expression: &str) -> Option<String> {
    let start = expression.find('"')?;
    let after = &expression[start + 1..];
    let end = after.find('"')?;
    let path = &after[..end];
    path.starts_with('/').then(|| path.to_owned())
}

fn route_methods(expression: &str) -> BTreeSet<String> {
    let mut methods = BTreeSet::new();
    let bytes = expression.as_bytes();
    let mut index = 0_usize;
    let mut in_string = false;
    let mut escaped = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        if byte == b'"' {
            in_string = true;
            index += 1;
            continue;
        }
        if byte.is_ascii_alphabetic() || byte == b'_' {
            let start = index;
            index += 1;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
            {
                index += 1;
            }
            let token = &expression[start..index];
            let previous = if start == 0 {
                None
            } else {
                Some(bytes[start - 1])
            };
            let next_is_call = bytes.get(index) == Some(&b'(');
            if ROUTER_METHODS.contains(&token)
                && next_is_call
                && !matches!(previous, Some(b':') | Some(b'_') | Some(b'-'))
            {
                if token == "any" {
                    for method in ALL_METHODS {
                        methods.insert(method.to_owned());
                    }
                } else {
                    methods.insert(token.to_ascii_uppercase());
                }
            }
            continue;
        }
        index += 1;
    }
    methods
}

/// Parse the router source into path-to-method entries.
pub fn parse_routes() -> RouteTable {
    let mut table = RouteTable::default();
    for expression in route_expressions(ROUTES_SOURCE) {
        let Some(path) = quoted_path(expression) else {
            continue;
        };
        let methods = route_methods(expression);
        assert!(!methods.is_empty(), "route {path} has no recognized method");
        let entry = table.methods.entry(path).or_default();
        entry.extend(methods);
    }
    assert!(
        table.methods.len() > 50,
        "route extraction failed: {}",
        table.methods.len()
    );
    table
}

/// Extract the middleware's unauthenticated open-path set.
pub fn open_paths() -> BTreeSet<String> {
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

pub fn public_routes() -> BTreeSet<String> {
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

pub fn account_routes() -> BTreeSet<String> {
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

pub fn profile_routes() -> BTreeSet<String> {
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

pub fn unclassified(routes: &BTreeSet<String>) -> Vec<String> {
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

/// Methods allowed for a public path. Public paths are open to middleware, so
/// an added method must be classified here or it fails the authorization tests.
pub fn public_method_allowed(path: &str, method: &str) -> bool {
    let expected: &[&str] = match path {
        "/health" | "/ready" | "/version" | "/auth/status" => &["GET"],
        "/auth/request" | "/auth/verify" => &["POST"],
        _ => &[],
    };
    expected.contains(&method)
}

/// Methods allowed for an authenticated account path.
pub fn account_method_allowed(path: &str, method: &str) -> bool {
    let expected: &[&str] = match path {
        "/auth/session" | "/auth/sessions" => &["GET"],
        "/auth/logout" => &["POST"],
        "/auth/sessions/{id}" | "/auth/tokens/{id}" => &["DELETE"],
        "/auth/tokens" | "/profiles" => &["GET", "POST"],
        "/account" => &["GET", "PATCH"],
        _ => &[],
    };
    expected.contains(&method)
}

/// Every registered `(method, path)` that has no public/account/profile class.
pub fn unclassified_route_methods(table: &RouteTable) -> Vec<String> {
    let public = public_routes();
    let account = account_routes();
    let profile = profile_routes();
    let mut unclassified = Vec::new();
    for (path, methods) in &table.methods {
        for method in methods {
            let classified = if public.contains(path) {
                public_method_allowed(path, method)
            } else if account.contains(path) {
                account_method_allowed(path, method)
            } else {
                profile.contains(path)
            };
            if !classified {
                unclassified.push(format!("{method} {path}"));
            }
        }
    }
    unclassified.sort();
    unclassified
}

/// Expand a virtual path template into one concrete request path.
pub fn expand_profile_path(template: &str) -> String {
    template
        .replace(
            "{id}",
            "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        )
        .replace("{chart}", "equity")
        .replace("{*name}", "results.json")
        .replace("{*rest}", "datasets")
}

/// Every registered profile-scoped method/path template pair.
pub fn profile_routes_with_methods() -> Vec<(String, String)> {
    let table = parse_routes();
    let profile = profile_routes();
    table
        .routes_with_methods()
        .into_iter()
        .filter(|(_, path)| profile.contains(path))
        .collect()
}
