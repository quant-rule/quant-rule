//! The runtime error.
//!
//! One error type for startup and serving. A dependency that is merely
//! unreachable is a health report, not a startup error: the process stays up so
//! the operator can see what is down.

use crate::client::ClientError;
use crate::config::ConfigError;

/// A failure that stops the process or a request.
#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    /// Invalid or missing configuration.
    #[error("configuration: {0}")]
    Config(#[from] crate::config::ConfigError),
    /// The object store client failed.
    #[error("object store: {0}")]
    ObjectStore(String),
    /// The database could not be reached.
    #[error("database: {0}")]
    Database(String),
    /// The broker could not be reached.
    #[error("queue: {0}")]
    Queue(String),
    /// The listener could not bind or the server failed.
    #[error("serve: {0}")]
    Serve(String),
    /// The schema could not be prepared.
    #[error("migrations: {0}")]
    Migrations(String),
    /// Standard I/O failed.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// An operator action failed.
    #[error("internal: {0}")]
    Internal(String),
}

/// Name the missing or invalid `QR_*_URL` behind a service client startup failure.
///
/// Every binary configures upstream clients through [`ClientError`]; this maps
/// the failure to the configuration error shape each started service prints,
/// deriving the URL variable from the failing service instead of repeating the
/// variant match in each binary.
#[must_use]
pub fn client_config_error(error: ClientError) -> RuntimeError {
    let name = match &error {
        ClientError::Unreachable { service, .. }
        | ClientError::Timeout { service }
        | ClientError::Unconfigured { service }
        | ClientError::Status { service, .. }
        | ClientError::InvalidResponse { service, .. }
        | ClientError::InvalidBase { service, .. }
        | ClientError::Interrupted { service } => service.url_variable(),
    };
    RuntimeError::Config(match error {
        ClientError::Unconfigured { .. } => ConfigError::Missing { name },
        _ => ConfigError::Invalid {
            name,
            value: "<invalid>".to_owned(),
            reason: "must be an absolute HTTP URL",
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::Service;

    #[test]
    fn an_unconfigured_client_names_the_missing_url_variable() {
        let error = client_config_error(ClientError::Unconfigured {
            service: Service::Data,
        });
        match error {
            RuntimeError::Config(ConfigError::Missing { name }) => {
                assert_eq!(name, "QR_DATA_URL");
            }
            other => panic!("unexpected error: {other}"),
        }
    }

    #[test]
    fn a_misconfigured_client_names_the_invalid_url_variable() {
        let error = client_config_error(ClientError::InvalidBase {
            service: Service::Model,
            message: "not an absolute URL".to_owned(),
        });
        match error {
            RuntimeError::Config(ConfigError::Invalid {
                name,
                value,
                reason,
            }) => {
                assert_eq!(name, "QR_MODEL_URL");
                assert_eq!(value, "<invalid>");
                assert_eq!(reason, "must be an absolute HTTP URL");
            }
            other => panic!("unexpected error: {other}"),
        }
    }

    #[test]
    fn another_client_failure_keeps_the_invalid_url_shape() {
        let error = client_config_error(ClientError::Timeout {
            service: Service::Evidence,
        });
        match error {
            RuntimeError::Config(ConfigError::Invalid {
                name,
                value,
                reason,
            }) => {
                assert_eq!(name, "QR_EVIDENCE_URL");
                assert_eq!(value, "<invalid>");
                assert_eq!(reason, "must be an absolute HTTP URL");
            }
            other => panic!("unexpected error: {other}"),
        }
    }
}
