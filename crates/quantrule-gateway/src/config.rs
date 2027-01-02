//! Gateway-only account and mail configuration.
//!
//! The shared runtime owns deployment configuration. Identity and mail belong
//! to the gateway alone, so they are parsed here and never added to another
//! service's startup surface. Secrets still follow the runtime's file-backed
//! contract: the SMTP URL is read from `QR_SMTP_URL_FILE` and never from a plain
//! environment value.

use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

use quantrule_api::{AuthMode, Registration};
use quantrule_runtime::config::{
    ConfigError, FileSecretReader, SecretError, SecretFileReader, parse_secret_contents,
};

/// How a deployment delivers mail.
#[derive(Clone, PartialEq, Eq)]
pub enum MailConfig {
    /// Accounts are disabled; no mail is sent.
    Disabled,
    /// Write one `.eml` file per message to a local directory.
    File {
        /// The directory; created on first send.
        directory: PathBuf,
        /// The sender address.
        from: String,
    },
    /// Send through an SMTP relay.
    Smtp {
        /// The configured relay URL; contains credentials when present.
        url: String,
        /// The sender address.
        from: String,
    },
}

impl std::fmt::Debug for MailConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Disabled => formatter.write_str("Disabled"),
            Self::File { directory, from } => formatter
                .debug_struct("File")
                .field("directory", directory)
                .field("from", from)
                .finish(),
            Self::Smtp { from, .. } => formatter
                .debug_struct("Smtp")
                .field("url", &"<redacted>")
                .field("from", from)
                .finish(),
        }
    }
}

/// Default cap on concurrent in-flight gateway requests.
pub const DEFAULT_MAX_INFLIGHT_REQUESTS: usize = 256;

/// Read the bounded concurrent-request admission limit from the environment.
///
/// # Errors
///
/// Returns [`ConfigError`] when `QR_MAX_INFLIGHT_REQUESTS` is not an integer in
/// `1..=100000`.
pub fn admission_limit_from_env() -> Result<usize, ConfigError> {
    let limit = integer_value(
        "QR_MAX_INFLIGHT_REQUESTS",
        DEFAULT_MAX_INFLIGHT_REQUESTS as u64,
        1,
        100_000,
    )?;
    usize::try_from(limit).map_err(|_| ConfigError::Invalid {
        name: "QR_MAX_INFLIGHT_REQUESTS",
        value: limit.to_string(),
        reason: "does not fit this platform",
    })
}

/// The gateway's identity configuration.
#[derive(Clone, PartialEq, Eq)]
pub struct AuthConfig {
    /// The active auth mode.
    pub mode: AuthMode,
    /// Whether unknown emails may register.
    pub registration: Registration,
    /// The public origin used in links and cookie policy.
    pub public_url: Option<String>,
    /// The mail transport.
    pub mail: MailConfig,
    /// How long a sign-in link or code remains valid.
    pub login_ttl: Duration,
    /// How long a session or agent token remains valid by default.
    pub session_ttl: Duration,
    /// The minimum interval between sign-in requests for one email.
    pub login_cooldown: Duration,
    /// The maximum sign-in requests across all addresses in one minute.
    pub login_global_per_minute: u32,
    /// The email allowed to claim unowned legacy profiles.
    pub legacy_owner_email: Option<String>,
    /// The maximum agent-token lifetime accepted from a create request.
    pub agent_token_ttl_days: u32,
    /// A server-side pepper for the short sign-in code hash.
    pub code_pepper: String,
}

impl std::fmt::Debug for AuthConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AuthConfig")
            .field("mode", &self.mode)
            .field("registration", &self.registration)
            .field("public_url", &self.public_url)
            .field("mail", &self.mail)
            .field("login_ttl", &self.login_ttl)
            .field("session_ttl", &self.session_ttl)
            .field("login_cooldown", &self.login_cooldown)
            .field("login_global_per_minute", &self.login_global_per_minute)
            .field("legacy_owner_email", &self.legacy_owner_email)
            .field("agent_token_ttl_days", &self.agent_token_ttl_days)
            .field("code_pepper", &"<redacted>")
            .finish()
    }
}

impl AuthConfig {
    /// Read the gateway's account configuration from the environment.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] when a mode or URL is invalid, a required value
    /// is absent, or the SMTP secret file cannot be read.
    pub fn from_env(bearer_configured: bool) -> Result<Self, ConfigError> {
        let mode = match env_value("QR_AUTH_MODE") {
            Some(value) => parse_mode(&value)?,
            None if bearer_configured => AuthMode::Token,
            None => AuthMode::Open,
        };
        validate_auth_mode(mode, bearer_configured)?;
        if mode == AuthMode::Accounts && bearer_configured {
            return Err(ConfigError::Invalid {
                name: "QR_AUTH_MODE",
                value: "accounts".to_owned(),
                reason: "cannot be combined with QR_BEARER_TOKEN_FILE; accounts replace the shared token",
            });
        }
        if mode == AuthMode::Open && bearer_configured {
            return Err(ConfigError::Invalid {
                name: "QR_AUTH_MODE",
                value: "open".to_owned(),
                reason: "cannot be combined with QR_BEARER_TOKEN_FILE; use token mode",
            });
        }
        let registration = registration_value(env_value("QR_REGISTRATION").as_deref())?;
        let public_url = env_value("QR_PUBLIC_URL")
            .map(|value| normalize_public_url(&value))
            .transpose()?;
        if mode == AuthMode::Accounts {
            let Some(url) = public_url.as_deref() else {
                return Err(ConfigError::Missing {
                    name: "QR_PUBLIC_URL",
                });
            };
            validate_accounts_origin(url)?;
        }
        let mail = mail_config(mode)?;
        if mode == AuthMode::Accounts && matches!(mail, MailConfig::Disabled) {
            return Err(ConfigError::Missing {
                name: "QR_MAIL_MODE",
            });
        }
        let login_ttl = duration_value("QR_LOGIN_TTL_SECONDS", 15 * 60, 60, 3_600)?;
        let session_ttl = duration_value(
            "QR_SESSION_TTL_SECONDS",
            30 * 24 * 60 * 60,
            60,
            365 * 24 * 60 * 60,
        )?;
        let login_cooldown = duration_value("QR_LOGIN_COOLDOWN_SECONDS", 60, 0, 3_600)?;
        let login_global_per_minute = integer_value("QR_LOGIN_GLOBAL_PER_MINUTE", 60, 1, 10_000)?;
        let agent_token_ttl_days = integer_value("QR_AGENT_TOKEN_TTL_DAYS", 90, 1, 365)?;
        let legacy_owner_email = env_value("QR_LEGACY_OWNER_EMAIL")
            .map(|value| normalize_email(&value))
            .transpose()?
            .map(|value| value.0);
        let code_pepper = if mode == AuthMode::Accounts {
            let path = env_value("QR_CODE_PEPPER_FILE").map(PathBuf::from).ok_or(
                ConfigError::Missing {
                    name: "QR_CODE_PEPPER_FILE",
                },
            )?;
            read_secret(&path, "QR_CODE_PEPPER_FILE")?
        } else {
            String::new()
        };
        Ok(Self {
            mode,
            registration,
            public_url,
            mail,
            login_ttl,
            session_ttl,
            login_cooldown,
            login_global_per_minute: u32::try_from(login_global_per_minute).unwrap_or(60),
            legacy_owner_email,
            agent_token_ttl_days: u32::try_from(agent_token_ttl_days).unwrap_or(365),
            code_pepper,
        })
    }

    /// Whether this deployment can send mail.
    #[must_use]
    pub fn mail_configured(&self) -> bool {
        !matches!(self.mail, MailConfig::Disabled)
    }
}

/// Refuse an open-mode bind that is reachable off the host.
///
/// Open mode has no credential, so it is a loopback-only development surface.
/// The check lives here, next to the mode parser, rather than in the HTTP
/// server where a second listener could bypass it.
///
/// # Errors
///
/// Returns [`ConfigError::Invalid`] when open mode binds a non-loopback host.
pub fn validate_auth_bind(mode: AuthMode, bind: &str) -> Result<(), ConfigError> {
    if mode != AuthMode::Open {
        return Ok(());
    }
    let loopback = is_loopback_host(bind_host(bind));
    if loopback {
        Ok(())
    } else {
        Err(ConfigError::Invalid {
            name: "QR_AUTH_MODE",
            value: "open".to_owned(),
            reason: "open mode must bind a loopback host; use token or accounts mode off loopback",
        })
    }
}

/// Resolve the bind address used for the open/accounts startup guard.
///
/// A container process binds the container's unspecified address while Compose
/// publishes only a loopback host port. That explicit container shape must be
/// declared with `QR_CONTAINER_PUBLISHED_BIND=1`; otherwise a direct binary
/// cannot hide a public actual bind behind a loopback `QR_AUTH_PUBLIC_BIND`.
///
/// # Errors
///
/// Returns [`ConfigError::Invalid`] when the override disagrees with a
/// non-container bind, or when the container marker is used with a specific
/// non-unspecified actual bind.
pub fn resolve_public_bind(
    actual_bind: &str,
    override_bind: Option<&str>,
    container_published: bool,
) -> Result<String, ConfigError> {
    let Some(public_bind) = override_bind else {
        return Ok(actual_bind.to_owned());
    };
    if public_bind == actual_bind {
        return Ok(public_bind.to_owned());
    }
    if !container_published {
        return Err(ConfigError::Invalid {
            name: "QR_AUTH_PUBLIC_BIND",
            value: public_bind.to_owned(),
            reason: "differs from QR_BIND without QR_CONTAINER_PUBLISHED_BIND=1",
        });
    }
    let actual_host = actual_bind
        .rsplit_once(':')
        .map(|(host, _)| host)
        .unwrap_or(actual_bind)
        .trim_matches(['[', ']']);
    if !matches!(actual_host, "0.0.0.0" | "::") {
        return Err(ConfigError::Invalid {
            name: "QR_CONTAINER_PUBLISHED_BIND",
            value: actual_bind.to_owned(),
            reason: "container bind override requires an unspecified actual bind",
        });
    }
    Ok(public_bind.to_owned())
}

/// Refuse a token-mode deployment that has no bearer token to compare against.
///
/// Token mode is a shared-secret gate. Starting it with no source would leave
/// every API route open, so a missing source is a configuration error rather
/// than an unauthenticated mode.
fn validate_auth_mode(mode: AuthMode, bearer_configured: bool) -> Result<(), ConfigError> {
    if mode == AuthMode::Token && !bearer_configured {
        return Err(ConfigError::Missing {
            name: "QR_BEARER_TOKEN_FILE",
        });
    }
    Ok(())
}

fn parse_mode(value: &str) -> Result<AuthMode, ConfigError> {
    match value.trim() {
        "open" => Ok(AuthMode::Open),
        "token" => Ok(AuthMode::Token),
        "accounts" => Ok(AuthMode::Accounts),
        _ => Err(ConfigError::Invalid {
            name: "QR_AUTH_MODE",
            value: value.to_owned(),
            reason: "must be open, token, or accounts",
        }),
    }
}

pub(crate) fn normalize_public_url(value: &str) -> Result<String, ConfigError> {
    let trimmed = value.trim().trim_end_matches('/');
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(ConfigError::Invalid {
            name: "QR_PUBLIC_URL",
            value: value.to_owned(),
            reason: "must be an http:// or https:// origin",
        });
    }
    if trimmed.contains('?') || trimmed.contains('#') {
        return Err(ConfigError::Invalid {
            name: "QR_PUBLIC_URL",
            value: value.to_owned(),
            reason: "must be an origin without a query or fragment",
        });
    }
    let uri: axum::http::Uri = trimmed.parse().map_err(|_| ConfigError::Invalid {
        name: "QR_PUBLIC_URL",
        value: value.to_owned(),
        reason: "must be an http:// or https:// origin",
    })?;
    let scheme = uri.scheme_str().unwrap_or_default();
    let Some(authority) = uri.authority() else {
        return Err(ConfigError::Invalid {
            name: "QR_PUBLIC_URL",
            value: value.to_owned(),
            reason: "must name a host",
        });
    };
    if !matches!(uri.path(), "" | "/") || authority.as_str().contains('@') {
        return Err(ConfigError::Invalid {
            name: "QR_PUBLIC_URL",
            value: value.to_owned(),
            reason: "must be an origin without userinfo or a path",
        });
    }
    let host = authority.host().to_ascii_lowercase();
    if host.is_empty() {
        return Err(ConfigError::Invalid {
            name: "QR_PUBLIC_URL",
            value: value.to_owned(),
            reason: "must name a host",
        });
    }
    let host = if host.starts_with('[') {
        host
    } else if host.contains(':') {
        format!("[{host}]")
    } else {
        host
    };
    let port = authority.port_u16();
    let default_port = matches!((scheme, port), ("http", Some(80)) | ("https", Some(443)));
    let mut canonical = format!("{scheme}://{host}");
    if let Some(port) = port
        && !default_port
    {
        canonical.push_str(&format!(":{port}"));
    }
    Ok(canonical)
}

/// Whether a host string names the local loopback interface.
///
/// URI authorities bracket IPv6 literals (`[::1]`), while bind and SMTP URLs
/// may carry the bare form. Strip the brackets once here so every loopback
/// guard classifies both spellings and any equivalent IPv6 loopback literal.
pub(crate) fn is_loopback_host(host: &str) -> bool {
    let host = host.trim();
    let host = host
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .unwrap_or(host);
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    host.parse::<std::net::IpAddr>()
        .is_ok_and(|address| address.is_loopback())
}

/// Extract the host from a bind spelling such as `127.0.0.1:8080` or
/// `[::1]:8080`, handling bracketed and bare IPv6 literals.
fn bind_host(value: &str) -> &str {
    let value = value.trim();
    if let Some(rest) = value.strip_prefix('[') {
        return rest.split_once(']').map_or(value, |(host, _)| host);
    }
    if value.parse::<std::net::IpAddr>().is_ok() {
        return value;
    }
    value.rsplit_once(':').map_or(value, |(host, _)| host)
}

fn validate_accounts_origin(url: &str) -> Result<(), ConfigError> {
    let uri: axum::http::Uri = url.parse().map_err(|_| ConfigError::Invalid {
        name: "QR_PUBLIC_URL",
        value: url.to_owned(),
        reason: "must be an http:// or https:// origin",
    })?;
    let scheme = uri.scheme_str().unwrap_or_default();
    if !matches!(scheme, "http" | "https")
        || uri.query().is_some()
        || !matches!(uri.path(), "" | "/")
        || uri
            .authority()
            .is_some_and(|authority| authority.as_str().contains('@'))
    {
        return Err(ConfigError::Invalid {
            name: "QR_PUBLIC_URL",
            value: url.to_owned(),
            reason: "must be an origin without userinfo, a path, a query, or a fragment",
        });
    }
    let host = uri
        .authority()
        .map(axum::http::uri::Authority::host)
        .unwrap_or_default();
    let loopback = is_loopback_host(host);
    if scheme == "http" && !loopback {
        return Err(ConfigError::Invalid {
            name: "QR_PUBLIC_URL",
            value: url.to_owned(),
            reason: "accounts mode requires https off loopback",
        });
    }
    Ok(())
}

/// Refuse an accounts deployment that publishes plain HTTP on a non-loopback
/// host even though `QR_PUBLIC_URL` claims loopback.
///
/// # Errors
///
/// Returns [`ConfigError::Invalid`] when the declared public bind is not
/// loopback and the public URL is `http://`.
pub fn validate_accounts_bind(
    mode: AuthMode,
    public_url: Option<&str>,
    public_bind: &str,
) -> Result<(), ConfigError> {
    if mode != AuthMode::Accounts || public_url.is_none_or(|url| !url.starts_with("http://")) {
        return Ok(());
    }
    if is_loopback_host(bind_host(public_bind)) {
        Ok(())
    } else {
        Err(ConfigError::Invalid {
            name: "QR_PUBLIC_URL",
            value: public_url.unwrap_or_default().to_owned(),
            reason: "a non-loopback accounts bind requires https",
        })
    }
}

fn mail_config(mode: AuthMode) -> Result<MailConfig, ConfigError> {
    if mode != AuthMode::Accounts {
        return Ok(MailConfig::Disabled);
    }
    let from = env_value("QR_MAIL_FROM").unwrap_or_else(|| "no-reply@quantrule.local".to_owned());
    match env_value("QR_MAIL_MODE").as_deref() {
        Some("file") => {
            let directory = env_value("QR_MAIL_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("target/mail"));
            Ok(MailConfig::File { directory, from })
        }
        Some("smtp") => {
            let Some(path) = env_value("QR_SMTP_URL_FILE").map(PathBuf::from) else {
                return Err(ConfigError::Missing {
                    name: "QR_SMTP_URL_FILE",
                });
            };
            let url = read_secret(&path, "QR_SMTP_URL_FILE")?;
            Ok(MailConfig::Smtp { url, from })
        }
        Some(value) => Err(ConfigError::Invalid {
            name: "QR_MAIL_MODE",
            value: value.to_owned(),
            reason: "must be file or smtp",
        }),
        None => Ok(MailConfig::Disabled),
    }
}

fn read_secret(path: &Path, name: &'static str) -> Result<String, ConfigError> {
    if !path.is_absolute() {
        return Err(ConfigError::Secret {
            name,
            reason: "the path must be absolute",
        });
    }
    let bytes = FileSecretReader
        .read(path)
        .map_err(|_| ConfigError::Secret {
            name,
            reason: SecretError::Unreadable.reason(),
        })?;
    parse_secret_contents(&bytes).map_err(|error| ConfigError::Secret {
        name,
        reason: error.reason(),
    })
}

fn env_value(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

fn duration_value(
    name: &'static str,
    default: u64,
    minimum: u64,
    maximum: u64,
) -> Result<Duration, ConfigError> {
    let value = integer_value(name, default, minimum, maximum)?;
    Ok(Duration::from_secs(value))
}

fn integer_value(
    name: &'static str,
    default: u64,
    minimum: u64,
    maximum: u64,
) -> Result<u64, ConfigError> {
    let Some(value) = env_value(name) else {
        return Ok(default);
    };
    let parsed = value.parse::<u64>().map_err(|_| ConfigError::Invalid {
        name,
        value: value.clone(),
        reason: "must be an integer",
    })?;
    if !(minimum..=maximum).contains(&parsed) {
        return Err(ConfigError::Invalid {
            name,
            value,
            reason: "is outside the accepted range",
        });
    }
    Ok(parsed)
}

/// Normalize and validate one email address.
///
/// The parser is deliberately conservative: one `@`, a non-empty local part and
/// domain, no whitespace or controls, a dot in the domain, and 254 bytes at
/// most. It performs no DNS lookup, so `.test` addresses are accepted by the
/// development mail sink and rejected only by a real relay.
///
/// # Errors
///
/// Returns the original value and a stable reason when it is not usable.
pub fn normalize_email(value: &str) -> Result<(String, String), ConfigError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 254 {
        return Err(ConfigError::Invalid {
            name: "email",
            value: value.to_owned(),
            reason: "must be 1 to 254 characters",
        });
    }
    if trimmed.chars().any(|character| character.is_control()) {
        return Err(ConfigError::Invalid {
            name: "email",
            value: value.to_owned(),
            reason: "must not contain control characters",
        });
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(ConfigError::Invalid {
            name: "email",
            value: value.to_owned(),
            reason: "must not contain whitespace",
        });
    }
    let Some((local, domain)) = trimmed.split_once('@') else {
        return Err(ConfigError::Invalid {
            name: "email",
            value: value.to_owned(),
            reason: "must contain one @",
        });
    };
    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return Err(ConfigError::Invalid {
            name: "email",
            value: value.to_owned(),
            reason: "must contain one @ with text on both sides",
        });
    }
    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return Err(ConfigError::Invalid {
            name: "email",
            value: value.to_owned(),
            reason: "the domain must contain a dot",
        });
    }
    if domain
        .chars()
        .any(|character| !(character.is_ascii_alphanumeric() || matches!(character, '-' | '.')))
    {
        return Err(ConfigError::Invalid {
            name: "email",
            value: value.to_owned(),
            reason: "the domain contains an unsupported character",
        });
    }
    Ok((trimmed.to_ascii_lowercase(), local.to_owned()))
}

/// Validate an email and return only its normalized form.
///
/// # Errors
///
/// Returns [`ConfigError::Invalid`] when the address is not usable.
pub fn normalized_email(value: &str) -> Result<String, ConfigError> {
    normalize_email(value).map(|(normalized, _)| normalized)
}

/// Whether an email is the configured legacy owner.
#[must_use]
pub fn is_legacy_owner(configured: Option<&str>, email: &str) -> bool {
    configured.is_some_and(|owner| owner.eq_ignore_ascii_case(email))
}

fn registration_value(value: Option<&str>) -> Result<Registration, ConfigError> {
    match value {
        Some("open") => Ok(Registration::Open),
        // Registration is closed unless the operator explicitly opens it.
        None | Some("closed") => Ok(Registration::Closed),
        Some(value) => Err(ConfigError::Invalid {
            name: "QR_REGISTRATION",
            value: value.to_owned(),
            reason: "must be open or closed",
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_is_closed_by_default() {
        assert_eq!(registration_value(None), Ok(Registration::Closed));
        assert_eq!(registration_value(Some("closed")), Ok(Registration::Closed));
        assert_eq!(registration_value(Some("open")), Ok(Registration::Open));
        assert!(registration_value(Some("sometimes")).is_err());
    }

    #[test]
    fn auth_debug_redacts_the_pepper_and_the_smtp_url() {
        let config = AuthConfig {
            mode: AuthMode::Accounts,
            registration: Registration::Closed,
            public_url: Some("https://quantrule.test".to_owned()),
            mail: MailConfig::Smtp {
                url: "smtps://user:sentinel-password@mail.quantrule.test".to_owned(),
                from: "no-reply@quantrule.test".to_owned(),
            },
            login_ttl: Duration::from_secs(900),
            session_ttl: Duration::from_secs(86_400),
            login_cooldown: Duration::from_secs(60),
            login_global_per_minute: 60,
            legacy_owner_email: None,
            agent_token_ttl_days: 90,
            code_pepper: "sentinel-pepper".to_owned(),
        };
        let rendered = format!("{config:?}");
        assert!(!rendered.contains("sentinel-pepper"), "{rendered}");
        assert!(!rendered.contains("sentinel-password"), "{rendered}");
        assert!(rendered.contains("<redacted>"), "{rendered}");
    }

    #[test]
    fn email_normalization_lowercases_and_keeps_plus_addressing() {
        let (normalized, local) = normalize_email(" Alice+Agent@QuantRule.TEST ").expect("email");
        assert_eq!(normalized, "alice+agent@quantrule.test");
        assert_eq!(local, "Alice+Agent");
    }

    #[test]
    fn an_email_needs_one_at_and_a_dotted_domain() {
        assert!(normalize_email("alice").is_err());
        assert!(normalize_email("a@b").is_err());
        assert!(normalize_email("a@@b.test").is_err());
        assert!(normalize_email("a b@c.test").is_err());
        assert!(normalize_email("a@b.test").is_ok());
    }

    #[test]
    fn the_legacy_owner_is_case_insensitive() {
        assert!(is_legacy_owner(
            Some("legacy@quantrule.test"),
            "Legacy@QuantRule.Test"
        ));
        assert!(!is_legacy_owner(
            Some("legacy@quantrule.test"),
            "alice@quantrule.test"
        ));
        assert!(!is_legacy_owner(None, "legacy@quantrule.test"));
    }

    #[test]
    fn a_public_origin_cannot_carry_a_query() {
        assert!(normalize_public_url("http://localhost:8081/").is_ok());
        assert!(normalize_public_url("http://localhost:8081?x=1").is_err());
        assert!(normalize_public_url("ftp://localhost").is_err());
    }

    #[test]
    fn a_public_origin_is_canonicalized() {
        assert_eq!(
            normalize_public_url("https://Example.COM:443/").expect("origin"),
            "https://example.com"
        );
        assert_eq!(
            normalize_public_url("http://[::1]:8080").expect("origin"),
            "http://[::1]:8080"
        );
    }

    #[test]
    fn token_mode_requires_a_bearer_source() {
        assert!(validate_auth_mode(AuthMode::Token, false).is_err());
        assert!(validate_auth_mode(AuthMode::Token, true).is_ok());
        assert!(validate_auth_mode(AuthMode::Open, false).is_ok());
        assert!(validate_auth_mode(AuthMode::Accounts, false).is_ok());
    }

    #[test]
    fn open_mode_refuses_a_non_loopback_bind() {
        assert!(validate_auth_bind(AuthMode::Open, "127.0.0.1:8080").is_ok());
        assert!(validate_auth_bind(AuthMode::Open, "localhost:8080").is_ok());
        assert!(validate_auth_bind(AuthMode::Open, "[::1]:8080").is_ok());
        assert!(validate_auth_bind(AuthMode::Open, "0.0.0.0:8080").is_err());
        assert!(validate_auth_bind(AuthMode::Open, "[::]:8080").is_err());
        assert!(validate_auth_bind(AuthMode::Token, "0.0.0.0:8080").is_ok());
        assert!(validate_auth_bind(AuthMode::Accounts, "0.0.0.0:8080").is_ok());
    }

    #[test]
    fn accounts_refuses_plain_http_off_loopback() {
        assert!(validate_accounts_origin("http://localhost:8081").is_ok());
        assert!(validate_accounts_origin("http://127.0.0.1:8081").is_ok());
        assert!(validate_accounts_origin("http://[::1]:8081").is_ok());
        assert!(validate_accounts_origin("https://[::1]:8443").is_ok());
        assert!(validate_accounts_origin("http://quantrule.example").is_err());
        assert!(validate_accounts_origin("https://quantrule.example").is_ok());
        assert!(validate_accounts_origin("http://[2001:db8::1]:8081").is_err());
        assert!(validate_accounts_origin("https://[2001:db8::1]:8443").is_ok());
        assert!(validate_accounts_origin("http://127.0.0.1.evil.example").is_err());
        assert!(validate_accounts_origin("http://127.0.0.1@evil.example").is_err());
        assert!(validate_accounts_origin("http://localhost.evil.example").is_err());
        assert!(validate_accounts_origin("http://localhost:8081/path").is_err());
    }

    #[test]
    fn a_public_bind_override_requires_the_container_shape() {
        assert_eq!(
            resolve_public_bind("127.0.0.1:8080", None, false).expect("actual bind"),
            "127.0.0.1:8080"
        );
        assert!(
            resolve_public_bind("0.0.0.0:8080", Some("127.0.0.1"), false).is_err(),
            "a direct binary cannot hide a public bind behind a loopback override"
        );
        assert!(
            resolve_public_bind("0.0.0.0:8080", Some("127.0.0.1"), true).is_ok(),
            "the declared container shape is accepted"
        );
        assert!(
            resolve_public_bind("10.0.0.5:8080", Some("127.0.0.1"), true).is_err(),
            "the container marker only accepts an unspecified container bind"
        );
    }

    #[test]
    fn accounts_bind_requires_https_when_it_is_not_loopback() {
        assert!(
            validate_accounts_bind(
                AuthMode::Accounts,
                Some("http://localhost:8081"),
                "127.0.0.1"
            )
            .is_ok()
        );
        assert!(
            validate_accounts_bind(AuthMode::Accounts, Some("http://localhost:8081"), "0.0.0.0")
                .is_err()
        );
        assert!(
            validate_accounts_bind(
                AuthMode::Accounts,
                Some("https://quantrule.example"),
                "0.0.0.0"
            )
            .is_ok()
        );
        assert!(
            validate_accounts_bind(AuthMode::Accounts, Some("http://[::1]:8081"), "[::1]").is_ok()
        );
        assert!(
            validate_accounts_bind(
                AuthMode::Accounts,
                Some("http://[::1]:8081"),
                "[2001:db8::1]"
            )
            .is_err()
        );
    }
}
