//! Internal-only bind validation for service configuration.
//!
//! An internal service has no application authentication, so a public bind is
//! a security defect even when the deployment descriptor validator missed it.
//! This module owns the private-address check; environment parsing stays in the
//! parent configuration module.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use super::ConfigError;

/// Refuse a bind address that is reachable from a public interface when the
/// service is marked internal.
///
/// # Errors
///
/// Returns [`ConfigError::Invalid`] when the bind is not an `IP:port` or names
/// a non-private address.
pub(super) fn validate_internal_bind(bind: &str) -> Result<(), ConfigError> {
    let address: SocketAddr = bind.parse().map_err(|_| ConfigError::Invalid {
        name: "QR_BIND",
        value: bind.to_owned(),
        reason: "must be an IP:port when QR_INTERNAL_ONLY is set",
    })?;
    validate_private_address("QR_BIND", address)
}

/// Refuse a non-private address for an internal-only bind.
///
/// # Errors
///
/// Returns [`ConfigError::Invalid`] when the address is public.
pub(super) fn validate_private_address(
    name: &'static str,
    address: SocketAddr,
) -> Result<(), ConfigError> {
    if is_private_bind(address.ip()) {
        return Ok(());
    }
    Err(ConfigError::Invalid {
        name,
        value: address.to_string(),
        reason: "must be a private or loopback address when QR_INTERNAL_ONLY is set",
    })
}

/// Whether an address belongs to a private, loopback, link-local, CGNAT, or
/// unique-local range.
fn is_private_bind(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(address) => is_private_v4(address),
        IpAddr::V6(address) => {
            address.is_loopback()
                || address.is_unique_local()
                || address.is_unicast_link_local()
                || address.to_ipv4_mapped().is_some_and(is_private_v4)
        }
    }
}

/// The IPv4 private set used by a multi-host overlay.
fn is_private_v4(address: Ipv4Addr) -> bool {
    let octets = address.octets();
    address.is_private()
        || address.is_loopback()
        || address.is_link_local()
        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
}
