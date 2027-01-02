//! The declared `QR_*` environment variables and the unknown-name guard.
//!
//! A service reads its configuration before it installs a logger, so this
//! module keeps the allowlist and the near-miss check separate from the value
//! parsers. A near miss of a secret variable is refused; any other unknown
//! `QR_*` variable is written to stderr and ignored.

use std::collections::BTreeMap;

use super::ConfigError;

/// The secret-bearing variable and its file-backed counterpart.
///
/// The plain variable is refused in every profile: a value that reaches the
/// process environment is visible to `/proc`, `docker inspect` and a child
/// process. The `_FILE` variable names an absolute path the runtime reads once
/// at startup.
pub const SECRET_VARIABLES: [(&str, &str); 8] = [
    ("QR_DATABASE_URL", "QR_DATABASE_URL_FILE"),
    ("QR_DATABASE_OWNER_URL", "QR_DATABASE_OWNER_URL_FILE"),
    ("QR_QUEUE_URL", "QR_QUEUE_URL_FILE"),
    ("QR_BEARER_TOKEN", "QR_BEARER_TOKEN_FILE"),
    ("QR_SMTP_URL", "QR_SMTP_URL_FILE"),
    ("QR_CODE_PEPPER", "QR_CODE_PEPPER_FILE"),
    (
        "QR_OBJECT_STORE_ACCESS_KEY",
        "QR_OBJECT_STORE_ACCESS_KEY_FILE",
    ),
    (
        "QR_OBJECT_STORE_SECRET_KEY",
        "QR_OBJECT_STORE_SECRET_KEY_FILE",
    ),
];

/// Every `QR_*` variable a service reads, directly or through its helpers.
///
/// The list is the allowlist for the unknown-variable check. A service URL,
/// the logging switch, and the instance, worker, and leader identities are read
/// outside `Config`, so they are listed here too; otherwise a legitimate
/// deployment variable would be treated as a typo.
const KNOWN_VARIABLES: &[&str] = &[
    "QR_AGENT_TOKEN_TTL_DAYS",
    "QR_ALLOWED_HOSTS",
    "QR_AUTH_MODE",
    "QR_AUTH_PUBLIC_BIND",
    "QR_BACKTEST_CONCURRENCY",
    "QR_BACKTEST_HEALTH_URL",
    "QR_BEARER_TOKEN",
    "QR_BEARER_TOKEN_FILE",
    "QR_BIND",
    "QR_BIND_IP",
    "QR_BIND_PORT",
    "QR_CODE_PEPPER",
    "QR_CODE_PEPPER_FILE",
    "QR_CONFIG_ROOT",
    "QR_CONTAINER_PUBLISHED_BIND",
    "QR_DATA_URL",
    "QR_DATABASE_OWNER_URL",
    "QR_DATABASE_OWNER_URL_FILE",
    "QR_DATABASE_TLS_CA_PATH",
    "QR_DATABASE_URL",
    "QR_DATABASE_URL_FILE",
    "QR_DRAIN_TIMEOUT_HTTP",
    "QR_DRAIN_TIMEOUT_WORK",
    "QR_EVIDENCE_URL",
    "QR_IMAGE",
    "QR_IMAGE_DIGEST",
    "QR_INSTANCE_ID",
    "QR_INTERNAL_ONLY",
    "QR_LEADER_ID",
    "QR_LEGACY_OWNER_EMAIL",
    "QR_LOG",
    "QR_LOG_FORMAT",
    "QR_LOGIN_COOLDOWN_SECONDS",
    "QR_LOGIN_GLOBAL_PER_MINUTE",
    "QR_LOGIN_TTL_SECONDS",
    "QR_MAIL_DIR",
    "QR_MAIL_FROM",
    "QR_MAIL_MODE",
    "QR_MAX_INFLIGHT_REQUESTS",
    "QR_METRICS_BIND",
    "QR_MIGRATE",
    "QR_MODEL_COMPUTE_LIMIT",
    "QR_MODEL_URL",
    "QR_OBJECT_BUCKET",
    "QR_OBJECT_STORE_ACCESS_KEY",
    "QR_OBJECT_STORE_ACCESS_KEY_FILE",
    "QR_OBJECT_STORE_SECRET_KEY",
    "QR_OBJECT_STORE_SECRET_KEY_FILE",
    "QR_OBJECT_STORE_TLS_CA_PATH",
    "QR_OBJECT_STORE_URL",
    "QR_PROFILE",
    "QR_PUBLIC_URL",
    "QR_QUEUE_GENERATION",
    "QR_QUEUE_TLS_CA_PATH",
    "QR_QUEUE_URL",
    "QR_QUEUE_URL_FILE",
    "QR_REGISTRATION",
    "QR_SESSION_TTL_SECONDS",
    "QR_SIMULATION_URL",
    "QR_SMTP_ALLOW_PLAINTEXT",
    "QR_SMTP_URL",
    "QR_SMTP_URL_FILE",
    "QR_STAGE_RETENTION_DAYS",
    "QR_STATIC_DIR",
    "QR_STRATEGY_COMPUTE_LIMIT",
    "QR_STRATEGY_URL",
    "QR_TOKEN_RELOAD_SECONDS",
    "QR_UPLOAD_LIMIT_BYTES",
    "QR_WORKER_ID",
];

/// Markers that make a variable name secret-bearing even when it is unknown.
const SECRET_MARKERS: &[&str] = &[
    "TOKEN",
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "CREDENTIAL",
    "ACCESSKEY",
    "APIKEY",
    "PRIVATEKEY",
];

/// Whether `name` is a declared variable.
pub(super) fn is_known(name: &str) -> bool {
    KNOWN_VARIABLES.contains(&name)
}

/// Whether an unknown name is close enough to a secret variable to refuse.
///
/// A one-character typo in a secret path or name must not silently disable the
/// control it configures. The check is deliberately conservative: a generic
/// secret marker anywhere in the name, or a normalized name within one edit of
/// a declared secret, is refused.
fn is_secret_near_miss(name: &str) -> bool {
    let normalized = normalize_variable(name);
    if SECRET_MARKERS
        .iter()
        .any(|marker| normalized.contains(marker))
    {
        return true;
    }
    SECRET_VARIABLES.iter().any(|(plain, file)| {
        within_one_edit(&normalized, &normalize_variable(plain))
            || within_one_edit(&normalized, &normalize_variable(file))
    })
}

fn normalize_variable(name: &str) -> String {
    name.chars()
        .filter(|character| *character != '_')
        .flat_map(char::to_uppercase)
        .collect()
}

/// Whether `left` and `right` differ by at most one insertion, deletion, or
/// substitution.
fn within_one_edit(left: &str, right: &str) -> bool {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    if left.len().abs_diff(right.len()) > 1 {
        return false;
    }
    if left.len() == right.len() {
        return left.iter().zip(&right).filter(|(a, b)| a != b).count() <= 1;
    }
    let (long, short) = if left.len() > right.len() {
        (&left, &right)
    } else {
        (&right, &left)
    };
    let mut long_index = 0;
    let mut short_index = 0;
    let mut skipped = false;
    while long_index < long.len() && short_index < short.len() {
        if long[long_index] == short[short_index] {
            long_index += 1;
            short_index += 1;
        } else if skipped {
            return false;
        } else {
            skipped = true;
            long_index += 1;
        }
    }
    true
}

/// Refuse an unknown variable that looks like a secret and warn for the rest.
///
/// The warning goes to stderr because a service reads its configuration before
/// it installs the logger; a `tracing` event at this point would be dropped.
pub(super) fn check_unknown_variables(
    values: &BTreeMap<String, String>,
) -> Result<(), ConfigError> {
    for name in values.keys().filter(|name| !is_known(name)) {
        if is_secret_near_miss(name) {
            return Err(ConfigError::Unknown {
                name: name.clone(),
                reason: "must use a declared secret variable; a near miss is refused",
            });
        }
        eprintln!("warning: ignoring unknown QR_* variable {name}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_known;

    #[test]
    fn the_gateway_account_variables_are_declared() {
        assert!(is_known("QR_AUTH_PUBLIC_BIND"));
        assert!(is_known("QR_SMTP_ALLOW_PLAINTEXT"));
    }

    #[test]
    fn the_compute_limit_variables_are_declared() {
        assert!(is_known("QR_MODEL_COMPUTE_LIMIT"));
        assert!(is_known("QR_STRATEGY_COMPUTE_LIMIT"));
    }
}
