//! `quantrule.deploy/v2` validation and placeholder expansion.
//!
//! Validation is deliberately strict: a descriptor that reaches a host has
//! already been checked for one image digest, one public service, private
//! internal binds, unique host ports, and required secrets. The v2 behavior is
//! frozen; v3 rules live in [`super::v3`].

use std::collections::{BTreeMap, BTreeSet};
use std::net::IpAddr;

use crate::descriptor::{CONTRACT, Descriptor, PROFILE, REQUIRED_SERVICES, Service, Tls};
use crate::error::Error;

/// Validate the descriptor without expanding secrets.
///
/// # Errors
///
/// Returns the first violation as [`Error::Invalid`].
pub fn validate(descriptor: &Descriptor) -> Result<(), Error> {
    if descriptor.v != CONTRACT {
        return Err(invalid("v", format!("must be {CONTRACT}")));
    }
    if descriptor.profile != PROFILE {
        return Err(invalid("profile", format!("must be {PROFILE}")));
    }
    validate_image(descriptor)?;
    validate_hosts(descriptor)?;
    validate_services(descriptor)?;
    validate_endpoints(descriptor)?;
    validate_auth(descriptor)?;
    match descriptor.exposure.internal {
        crate::descriptor::InternalExposure::Private => {}
    }
    if descriptor.config_root != "/srv/config" {
        return Err(invalid(
            "config_root",
            "must be /srv/config; the data Compose mount is fixed",
        ));
    }
    if descriptor.secrets_file.trim().is_empty() {
        return Err(invalid("secrets_file", "must not be empty"));
    }
    if !descriptor.hosts.contains_key(&descriptor.infra_host) {
        return Err(invalid(
            "infra_host",
            format!("{} is not a declared host", descriptor.infra_host),
        ));
    }
    let infra_address = host_address(descriptor, &descriptor.infra_host)?;
    if !is_private_ip(infra_address) {
        return Err(invalid(
            "infra_host",
            "the infrastructure host must use a private address",
        ));
    }
    let core = &descriptor.services["data"].host;
    for name in ["evidence", "simulation"] {
        if &descriptor.services[name].host != core {
            return Err(invalid(
                format!("services.{name}.host"),
                "data, evidence, and simulation must share the core host",
            ));
        }
    }
    let compute = &descriptor.services["model"].host;
    if &descriptor.services["backtest"].host != compute {
        return Err(invalid(
            "services.backtest.host",
            "model and backtest must share the compute host",
        ));
    }
    let gateway_host = &descriptor.services["gateway"].host;
    if gateway_host == core || gateway_host == compute || gateway_host == &descriptor.infra_host {
        return Err(invalid(
            "services.gateway.host",
            "the gateway must not share a role host",
        ));
    }
    for name in ["data", "evidence", "simulation", "model", "backtest"] {
        if descriptor.services[name].host == descriptor.infra_host {
            return Err(invalid(
                format!("services.{name}.host"),
                "a service must not run on the infrastructure host",
            ));
        }
    }
    if let Some(value) = descriptor.backtest_concurrency
        && value == 0
    {
        return Err(invalid("backtest_concurrency", "must be at least one"));
    }
    if let Some(value) = descriptor.stage_retention_days
        && value == 0
    {
        return Err(invalid("stage_retention_days", "must be at least one"));
    }
    if let Some(bucket) = &descriptor.endpoints.object_bucket
        && (bucket.trim().is_empty()
            || !bucket
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || ".-_".contains(character)))
    {
        return Err(invalid("endpoints.object_bucket", "must be a bucket name"));
    }
    Ok(())
}

/// Validate the descriptor after expanding its placeholders.
///
/// # Errors
///
/// Returns [`Error::MissingSecret`] for an undefined placeholder and
/// [`Error::Invalid`] for a default or malformed expanded value.
pub fn validate_with_secrets(
    descriptor: &Descriptor,
    secrets: &BTreeMap<String, String>,
) -> Result<(), Error> {
    validate(descriptor)?;
    let database = expand(&descriptor.endpoints.database, secrets)?;
    let queue = expand_queue_url(&descriptor.endpoints.queue, secrets)?;
    let object_store = expand(&descriptor.endpoints.object_store, secrets)?;
    check_default_credentials("endpoints.database", &database)?;
    check_default_credentials("endpoints.queue", &queue)?;
    check_default_credentials("endpoints.object_store", &object_store)?;
    check_endpoint_targets(descriptor, &database, &queue, &object_store)?;
    check_secret_quality(secrets)?;
    if descriptor.auth.gateway_token
        && secrets
            .get("QR_BEARER_TOKEN")
            .is_none_or(|value| value.trim().is_empty())
    {
        return Err(Error::MissingSecret {
            name: "QR_BEARER_TOKEN".to_owned(),
        });
    }
    for key in [
        "QR_POSTGRES_USER",
        "QR_POSTGRES_PASSWORD",
        "QR_POSTGRES_DB",
        "QR_OBJECT_STORE_USER",
        "QR_OBJECT_STORE_PASSWORD",
        "QR_QUEUE_USER",
        "QR_QUEUE_PASSWORD",
        "QR_QUEUE_VHOST",
    ] {
        if secrets.get(key).is_none_or(|value| value.trim().is_empty()) {
            return Err(Error::MissingSecret {
                name: key.to_owned(),
            });
        }
    }
    Ok(())
}

/// Expand `${NAME}` placeholders from a secrets map.
///
/// # Errors
///
/// Returns [`Error::MissingSecret`] when a placeholder has no value and
/// [`Error::Invalid`] when a placeholder is malformed.
pub fn expand(value: &str, secrets: &BTreeMap<String, String>) -> Result<String, Error> {
    expand_value(value, secrets, false)
}

/// Expand a queue endpoint, percent-encoding placeholders in the userinfo.
///
/// The queue URL embeds a username and password before the host. Leaving a
/// reserved character raw in that portion would make the URL name another host
/// or parse as a different password, so the userinfo is encoded like the
/// database role URLs while the host, port, and vhost path stay literal.
///
/// # Errors
///
/// Returns [`Error::MissingSecret`] when a placeholder has no value and
/// [`Error::Invalid`] when a placeholder is malformed.
pub(crate) fn expand_queue_url(
    value: &str,
    secrets: &BTreeMap<String, String>,
) -> Result<String, Error> {
    let Some((scheme, rest)) = value.split_once("://") else {
        return expand(value, secrets);
    };
    let Some(at) = rest.find('@') else {
        return expand(value, secrets);
    };
    let userinfo_end = scheme.len() + 3 + at;
    let mut expanded = expand_value(&value[..userinfo_end], secrets, true)?;
    expanded.push('@');
    expanded.push_str(&expand(&value[userinfo_end + 1..], secrets)?);
    Ok(expanded)
}

/// Percent-encode the characters that would end or split URL userinfo.
///
/// The secret file carries a raw password. A raw `@`, `/`, `%`, `#`, or `:`
/// would make the generated URL mean a different host, user, or broken escape,
/// so it is encoded here rather than left to the operator.
pub(crate) fn encode_userinfo(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        let unreserved = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'.'
                    | b'_'
                    | b'~'
                    | b'!'
                    | b'$'
                    | b'&'
                    | b'\''
                    | b'('
                    | b')'
                    | b'*'
                    | b'+'
                    | b','
                    | b';'
                    | b'='
            );
        if unreserved {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push_str(&format!("{byte:02X}"));
        }
    }
    encoded
}

fn expand_value(
    value: &str,
    secrets: &BTreeMap<String, String>,
    encode: bool,
) -> Result<String, Error> {
    let mut result = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(start) = rest.find("${") {
        result.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err(invalid("endpoints", "unclosed ${ placeholder"));
        };
        let name = &after[..end];
        if name.is_empty()
            || !name
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            return Err(invalid(
                "endpoints",
                format!("invalid placeholder ${{{name}}}"),
            ));
        }
        let Some(replacement) = secrets.get(name) else {
            return Err(Error::MissingSecret {
                name: name.to_owned(),
            });
        };
        if encode {
            result.push_str(&encode_userinfo(replacement));
        } else {
            result.push_str(replacement);
        }
        rest = &after[end + 1..];
    }
    result.push_str(rest);
    Ok(result)
}

/// The private, loopback, link-local, CGNAT, and unique-local check shared with
/// the runtime bind guard.
#[must_use]
pub fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(address) => {
            let octets = address.octets();
            address.is_private()
                || address.is_loopback()
                || address.is_link_local()
                || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        }
        IpAddr::V6(address) => {
            address.is_loopback()
                || address.is_unique_local()
                || address.is_unicast_link_local()
                || address.to_ipv4_mapped().is_some_and(|mapped| {
                    let octets = mapped.octets();
                    mapped.is_private()
                        || mapped.is_loopback()
                        || mapped.is_link_local()
                        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
                })
        }
    }
}

fn validate_image(descriptor: &Descriptor) -> Result<(), Error> {
    if descriptor.image.reference.trim().is_empty()
        || descriptor.image.reference.chars().any(char::is_whitespace)
    {
        return Err(invalid(
            "image.reference",
            "must be a non-empty image reference",
        ));
    }
    let digest = &descriptor.image.digest;
    let Some(hex) = digest.strip_prefix("sha256:") else {
        return Err(invalid("image.digest", "must start with sha256:"));
    };
    if hex.len() != 64 || !hex.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(invalid("image.digest", "must be a 64-character hex digest"));
    }
    if hex.chars().any(|character| character.is_ascii_uppercase()) {
        return Err(invalid("image.digest", "must use lowercase hex"));
    }
    let first = hex.chars().next().unwrap_or('0');
    if hex.chars().all(|character| character == first) {
        return Err(invalid(
            "image.digest",
            "must not be a placeholder made of one repeated character",
        ));
    }
    Ok(())
}

fn validate_hosts(descriptor: &Descriptor) -> Result<(), Error> {
    if descriptor.hosts.is_empty() {
        return Err(invalid("hosts", "must declare at least one host"));
    }
    let mut addresses = BTreeSet::new();
    for (name, host) in &descriptor.hosts {
        if name.trim().is_empty() {
            return Err(invalid("hosts", "a host key is empty"));
        }
        let address = host.address.parse::<IpAddr>().map_err(|_| {
            invalid(
                format!("hosts.{name}.address"),
                format!("{} is not an IP address", host.address),
            )
        })?;
        if address.is_unspecified() {
            return Err(invalid(
                format!("hosts.{name}.address"),
                "must not be 0.0.0.0 or ::",
            ));
        }
        if address.is_ipv6() {
            return Err(invalid(
                format!("hosts.{name}.address"),
                "IPv6 is not supported in deploy/v2; use an IPv4 overlay",
            ));
        }
        if !addresses.insert(address) {
            return Err(invalid(
                format!("hosts.{name}.address"),
                "a second host uses the same address",
            ));
        }
    }
    Ok(())
}

/// Parse a declared host address.
fn host_address(descriptor: &Descriptor, name: &str) -> Result<IpAddr, Error> {
    descriptor.hosts[name]
        .address
        .parse::<IpAddr>()
        .map_err(|_| invalid(format!("hosts.{name}.address"), "host address is not an IP"))
}

fn validate_services(descriptor: &Descriptor) -> Result<(), Error> {
    let names: BTreeSet<&str> = descriptor.services.keys().map(String::as_str).collect();
    for required in REQUIRED_SERVICES {
        if !names.contains(required) {
            return Err(invalid("services", format!("missing {required}")));
        }
    }
    for name in &names {
        if !REQUIRED_SERVICES.contains(name) {
            return Err(invalid("services", format!("unknown service {name}")));
        }
    }
    let mut ports = BTreeSet::new();
    for (name, service) in &descriptor.services {
        validate_service(descriptor, name, service)?;
        if let Some(port) = service.port
            && !ports.insert((service.host.clone(), port))
        {
            return Err(invalid(
                format!("services.{name}.port"),
                "another service on this host already uses the port",
            ));
        }
    }
    Ok(())
}

fn validate_service(descriptor: &Descriptor, name: &str, service: &Service) -> Result<(), Error> {
    if !descriptor.hosts.contains_key(&service.host) {
        return Err(invalid(
            format!("services.{name}.host"),
            format!("{} is not a declared host", service.host),
        ));
    }
    if service.replicas == 0 {
        return Err(invalid(
            format!("services.{name}.replicas"),
            "must be at least one",
        ));
    }
    if service.port == Some(0) {
        return Err(invalid(
            format!("services.{name}.port"),
            "must be between 1 and 65535",
        ));
    }
    let host = &descriptor.hosts[&service.host];
    let address = host
        .address
        .parse::<IpAddr>()
        .map_err(|_| invalid(format!("services.{name}.host"), "host address is not an IP"))?;
    match name {
        "gateway" => {
            if service.port.is_none() {
                return Err(invalid("services.gateway.port", "must be present"));
            }
            if service.replicas != 1 {
                return Err(invalid("services.gateway.replicas", "must be one"));
            }
            let published = matches!(
                descriptor.exposure.gateway,
                crate::descriptor::GatewayExposure::Lan
                    | crate::descriptor::GatewayExposure::Public
            );
            if service.public != published {
                return Err(invalid(
                    "services.gateway.public",
                    "must match exposure.gateway",
                ));
            }
            if descriptor.exposure.gateway != crate::descriptor::GatewayExposure::Public
                && !is_private_ip(address)
            {
                return Err(invalid(
                    "services.gateway.host",
                    "a LAN or private gateway must use a private address",
                ));
            }
        }
        "backtest" => {
            if service.port.is_some() {
                return Err(invalid("services.backtest.port", "must be absent"));
            }
            if service.public {
                return Err(invalid("services.backtest.public", "must be false"));
            }
            if !is_private_ip(address) {
                return Err(invalid(
                    "services.backtest.host",
                    "a backtest host must use a private address",
                ));
            }
        }
        _ => {
            if service.port.is_none() {
                return Err(invalid(format!("services.{name}.port"), "must be present"));
            }
            if service.public {
                return Err(invalid(
                    format!("services.{name}.public"),
                    "must be false; only the gateway is published",
                ));
            }
            if !is_private_ip(address) {
                return Err(invalid(
                    format!("services.{name}.host"),
                    "an internal service must use a private address",
                ));
            }
            if service.replicas != 1 {
                return Err(invalid(format!("services.{name}.replicas"), "must be one"));
            }
        }
    }
    Ok(())
}

fn validate_endpoints(descriptor: &Descriptor) -> Result<(), Error> {
    check_scheme(
        "endpoints.database",
        &descriptor.endpoints.database,
        &["postgres://", "postgresql://"],
    )?;
    check_scheme(
        "endpoints.object_store",
        &descriptor.endpoints.object_store,
        &["https://"],
    )?;
    check_scheme(
        "endpoints.queue",
        &descriptor.endpoints.queue,
        &["amqps://"],
    )?;
    let database = parse_postgres_target("endpoints.database", &descriptor.endpoints.database)?;
    if database.password.is_none() && !database.user.contains("${") {
        return Err(invalid(
            "endpoints.database",
            "userinfo must be user:password",
        ));
    }
    require_verify_full("endpoints.database", database.query)?;
    if let Some(infra) = descriptor.hosts.get(&descriptor.infra_host) {
        check_host_port(
            "endpoints.database",
            database.host,
            database.port,
            &infra.address,
            "5432",
        )?;
    }
    for (field, value) in [
        ("endpoints.database", &descriptor.endpoints.database),
        ("endpoints.object_store", &descriptor.endpoints.object_store),
        ("endpoints.queue", &descriptor.endpoints.queue),
    ] {
        if value.chars().any(char::is_whitespace) {
            return Err(invalid(field, "must not contain whitespace"));
        }
        check_placeholders(field, value)?;
    }
    for (field, value) in [
        (
            "endpoints.database_tls_ca",
            &descriptor.endpoints.database_tls_ca,
        ),
        (
            "endpoints.object_store_tls_ca",
            &descriptor.endpoints.object_store_tls_ca,
        ),
        ("endpoints.queue_tls_ca", &descriptor.endpoints.queue_tls_ca),
    ] {
        if value.trim().is_empty() || !std::path::Path::new(value).is_absolute() {
            return Err(invalid(
                field,
                "must be an absolute path to a PEM CA bundle",
            ));
        }
        if value.chars().any(char::is_whitespace) {
            return Err(invalid(field, "must not contain whitespace"));
        }
        if value.contains("${") {
            return Err(invalid(
                field,
                "must be a literal path; CA files are not placeholders",
            ));
        }
    }
    Ok(())
}

fn validate_auth(descriptor: &Descriptor) -> Result<(), Error> {
    let exposed = matches!(
        descriptor.exposure.gateway,
        crate::descriptor::GatewayExposure::Lan | crate::descriptor::GatewayExposure::Public
    );
    if exposed && !descriptor.auth.gateway_token {
        return Err(invalid(
            "auth.gateway_token",
            "must be true for a LAN or public gateway",
        ));
    }
    if descriptor.exposure.gateway != crate::descriptor::GatewayExposure::Private
        && descriptor.auth.tls != Tls::ReverseProxy
    {
        return Err(invalid(
            "auth.tls",
            "must be reverse-proxy for a LAN or public gateway",
        ));
    }
    Ok(())
}

fn check_scheme(field: &str, value: &str, prefixes: &[&str]) -> Result<(), Error> {
    if prefixes.iter().any(|prefix| value.starts_with(prefix)) {
        Ok(())
    } else {
        Err(invalid(
            field,
            format!("must start with one of {}", prefixes.join(", ")),
        ))
    }
}

fn check_placeholders(field: &str, value: &str) -> Result<(), Error> {
    let mut rest = value;
    while let Some(start) = rest.find("${") {
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err(invalid(field, "unclosed ${ placeholder"));
        };
        let name = &after[..end];
        if name.is_empty()
            || !name
                .chars()
                .all(|character| character.is_ascii_alphanumeric() || character == '_')
        {
            return Err(invalid(field, format!("invalid placeholder ${{{name}}}")));
        }
        rest = &after[end + 1..];
    }
    Ok(())
}

fn check_default_credentials(field: &str, value: &str) -> Result<(), Error> {
    let lower = value.to_ascii_lowercase();
    for marker in [
        ":quantrule@",
        ":change-me@",
        ":password@",
        "password=quantrule",
        "password=change-me",
    ] {
        if lower.contains(marker) {
            return Err(invalid(field, "uses a documented default credential"));
        }
    }
    Ok(())
}

fn check_endpoint_targets(
    descriptor: &Descriptor,
    database: &str,
    queue: &str,
    object_store: &str,
) -> Result<(), Error> {
    let infra = &descriptor.hosts[&descriptor.infra_host].address;
    let database = parse_postgres_target("endpoints.database", database)?;
    if database.user.is_empty()
        || database.password.is_none_or(|password| password.is_empty())
        || database.database.is_empty()
    {
        return Err(invalid(
            "endpoints.database",
            "must carry a user, password, and database",
        ));
    }
    require_verify_full("endpoints.database", database.query)?;
    check_host_port(
        "endpoints.database",
        database.host,
        database.port,
        infra,
        "5432",
    )?;
    let (queue_host, queue_port) = parse_scheme_target("endpoints.queue", queue, "amqps://")?;
    check_host_port("endpoints.queue", queue_host, queue_port, infra, "5671")?;
    let (object_host, object_port) =
        parse_scheme_target("endpoints.object_store", object_store, "https://")?;
    check_host_port(
        "endpoints.object_store",
        object_host,
        object_port,
        infra,
        "9000",
    )?;
    Ok(())
}

struct PostgresTarget<'a> {
    user: &'a str,
    password: Option<&'a str>,
    host: &'a str,
    port: &'a str,
    database: &'a str,
    query: &'a str,
}

fn parse_postgres_target<'a>(field: &str, value: &'a str) -> Result<PostgresTarget<'a>, Error> {
    let rest = value
        .strip_prefix("postgres://")
        .or_else(|| value.strip_prefix("postgresql://"))
        .ok_or_else(|| invalid(field, "must be a postgres:// URL"))?;
    let (authority, path_query) = rest
        .split_once('/')
        .ok_or_else(|| invalid(field, "must include a database path"))?;
    if path_query.contains('/') {
        return Err(invalid(
            field,
            "must have one database path and no extra slash",
        ));
    }
    let (userinfo, host_port) = authority
        .rsplit_once('@')
        .ok_or_else(|| invalid(field, "must carry userinfo and a host"))?;
    let (user, password) = userinfo
        .split_once(':')
        .map_or((userinfo, None), |(user, password)| (user, Some(password)));
    let (host, port) = host_port
        .rsplit_once(':')
        .ok_or_else(|| invalid(field, "must name a host and port"))?;
    let (database, query) = path_query.split_once('?').unwrap_or((path_query, ""));
    if user.is_empty() || host.is_empty() || port.is_empty() || database.is_empty() {
        return Err(invalid(
            field,
            "must carry a user, host, port, and database",
        ));
    }
    Ok(PostgresTarget {
        user,
        password,
        host,
        port,
        database,
        query,
    })
}

fn require_verify_full(field: &str, query: &str) -> Result<(), Error> {
    let modes: Vec<&str> = query
        .split('&')
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=')?;
            (key == "sslmode").then_some(value)
        })
        .collect();
    match modes.as_slice() {
        ["verify-full"] => Ok(()),
        [_] => Err(invalid(
            field,
            "must carry sslmode=verify-full; prefer, require and verify-ca are refused",
        )),
        [] => Err(invalid(
            field,
            "must carry sslmode=verify-full; prefer, require and verify-ca are refused",
        )),
        _ => Err(invalid(field, "must carry exactly one sslmode parameter")),
    }
}

fn parse_scheme_target<'a>(
    field: &str,
    value: &'a str,
    scheme: &str,
) -> Result<(&'a str, &'a str), Error> {
    let rest = value
        .strip_prefix(scheme)
        .ok_or_else(|| invalid(field, format!("must start with {scheme}")))?;
    let authority = rest
        .split_once('/')
        .map_or(rest, |(authority, _)| authority);
    let host_port = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host_port)| host_port);
    let (host, port) = host_port
        .rsplit_once(':')
        .ok_or_else(|| invalid(field, "must name a host and port"))?;
    if host.is_empty() || port.is_empty() {
        return Err(invalid(field, "must name a host and port"));
    }
    Ok((host, port))
}

fn check_host_port(
    field: &str,
    host: &str,
    port: &str,
    infra: &str,
    expected_port: &str,
) -> Result<(), Error> {
    if host != infra || port != expected_port {
        let message = if field == "endpoints.object_store" {
            format!("must target https://{infra}:{expected_port}")
        } else {
            format!("must target {infra}:{expected_port} on the infrastructure host")
        };
        return Err(invalid(field, message));
    }
    Ok(())
}

fn check_secret_quality(secrets: &BTreeMap<String, String>) -> Result<(), Error> {
    for (key, value) in secrets {
        if let Some(character) = value
            .chars()
            .find(|character| !is_safe_secret_character(*character))
        {
            return Err(invalid(
                key,
                format!("must contain only URL- and shell-safe characters (found {character:?})"),
            ));
        }
    }
    for key in [
        "QR_POSTGRES_PASSWORD",
        "QR_OBJECT_STORE_PASSWORD",
        "QR_QUEUE_PASSWORD",
    ] {
        let value = secrets.get(key).map(String::as_str).unwrap_or_default();
        let lower = value.to_ascii_lowercase();
        if value.len() < 16
            || lower.contains("replace-with")
            || lower.contains("change-me")
            || lower.contains("example")
            || lower.contains("password")
        {
            return Err(invalid(
                key,
                "must be at least 16 characters and not a template placeholder",
            ));
        }
    }
    let token = secrets
        .get("QR_BEARER_TOKEN")
        .map(String::as_str)
        .unwrap_or_default();
    let lower = token.to_ascii_lowercase();
    let repeated = token
        .chars()
        .next()
        .is_some_and(|first| token.chars().all(|character| character == first));
    if token.len() < 32
        || lower.contains("replace-with")
        || lower.contains("change-me")
        || lower.contains("example")
        || repeated
    {
        return Err(invalid(
            "QR_BEARER_TOKEN",
            "must be at least 32 characters and not a template placeholder",
        ));
    }
    Ok(())
}

fn is_safe_secret_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || "._~/-+:@%#=".contains(character)
}

fn invalid(field: impl Into<String>, message: impl Into<String>) -> Error {
    Error::Invalid {
        field: field.into(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests;
