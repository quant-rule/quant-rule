//! The S3-compatible object store adapter.
//!
//! Content addressing is the caller's rule: the key is the digest exposed by
//! `quantrule-api`. This adapter only moves bytes.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use aws_sdk_s3::Client;
use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_s3::primitives::ByteStream;
use aws_smithy_http_client::Builder as HttpClientBuilder;
use aws_smithy_http_client::tls::{Provider, TlsContext, TrustStore, rustls_provider::CryptoMode};
use quantrule_api::{Digest, Sha256};

use crate::adapters::{Backend, BoxFuture, ObjectStore, StoreError};

/// The log filter directives for these drivers.
pub const LOG_FILTER_DIRECTIVE: &str =
    "aws_sdk_s3=warn,aws_smithy_runtime=warn,aws_smithy_runtime_api=warn,aws_smithy_types=warn";

/// An S3-compatible bucket.
#[derive(Clone)]
pub struct S3Store {
    client: Client,
    bucket: String,
}

impl std::fmt::Debug for S3Store {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("S3Store")
            .field("bucket", &self.bucket)
            .finish_non_exhaustive()
    }
}

impl S3Store {
    /// Build a client for a local S3-compatible endpoint.
    ///
    /// The two credentials are the values the runtime resolved from their
    /// `_FILE` variables. The AWS default chain is deliberately not consulted:
    /// it would be a second, unaudited secret reader with its own environment
    /// variables, config files and instance metadata. Path-style addressing is
    /// forced because the endpoint is not `amazonaws.com`.
    ///
    /// When `ca` names a PEM bundle, the client trusts only that bundle and
    /// verifies the endpoint hostname. A missing or malformed bundle is a
    /// constructor error: the caller fails closed rather than silently
    /// connecting to a server it cannot authenticate.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the CA bundle cannot be read or the TLS
    /// context cannot be built.
    pub fn new(
        endpoint: &str,
        bucket: impl Into<String>,
        access_key: impl Into<String>,
        secret_key: impl Into<String>,
        ca: Option<&Path>,
    ) -> Result<Self, StoreError> {
        let credentials =
            Credentials::new(access_key, secret_key, None, None, "quantrule-secret-file");
        let mut config = aws_sdk_s3::config::Builder::new()
            .behavior_version(BehaviorVersion::latest())
            .endpoint_url(endpoint)
            .region(Region::new("us-east-1"))
            .credentials_provider(credentials)
            .force_path_style(true);
        if let Some(ca) = ca {
            let pem = std::fs::read(ca).map_err(|error| {
                StoreError(format!("cannot read the object-store CA bundle: {error}"))
            })?;
            let context = TlsContext::builder()
                .with_trust_store(TrustStore::empty().with_pem_certificate(pem))
                .build()
                .map_err(|error| StoreError(error.to_string()))?;
            let client = HttpClientBuilder::new()
                .tls_provider(Provider::Rustls(CryptoMode::AwsLc))
                .tls_context(context)
                .build_https();
            config = config.http_client(client);
        }
        Ok(Self {
            client: Client::from_conf(config.build()),
            bucket: bucket.into(),
        })
    }

    /// Whether the bucket answers.
    ///
    /// # Errors
    ///
    /// Returns the service message when the call fails.
    pub async fn check(&self) -> Result<(), StoreError> {
        self.client
            .head_bucket()
            .bucket(&self.bucket)
            .send()
            .await
            .map(|_| ())
            .map_err(|error| StoreError(error.to_string()))
    }
}

impl ObjectStore for S3Store {
    fn backend(&self) -> Backend {
        Backend::S3
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        let client = self.client.clone();
        let bucket = self.bucket.clone();
        let key = key.to_owned();
        Box::pin(async move {
            client
                .put_object()
                .bucket(bucket)
                .key(key)
                .body(ByteStream::from(bytes))
                .send()
                .await
                .map(|_| ())
                .map_err(|error| StoreError(error.to_string()))
        })
    }

    fn put_file(&self, key: &str, path: &Path) -> BoxFuture<Result<(), StoreError>> {
        let client = self.client.clone();
        let bucket = self.bucket.clone();
        let key = key.to_owned();
        let path = path.to_owned();
        Box::pin(async move {
            let body = ByteStream::from_path(path)
                .await
                .map_err(|error| StoreError(error.to_string()))?;
            client
                .put_object()
                .bucket(bucket)
                .key(key)
                .body(body)
                .send()
                .await
                .map(|_| ())
                .map_err(|error| StoreError(error.to_string()))
        })
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        let client = self.client.clone();
        let bucket = self.bucket.clone();
        let key = key.to_owned();
        Box::pin(async move {
            let response = match client
                .get_object()
                .bucket(bucket)
                .key(key.clone())
                .send()
                .await
            {
                Ok(response) => response,
                Err(error)
                    if error
                        .as_service_error()
                        .is_some_and(|error| error.is_no_such_key()) =>
                {
                    return Err(StoreError::missing(&key));
                }
                Err(error) => return Err(StoreError(error.to_string())),
            };
            let body = response
                .body
                .collect()
                .await
                .map_err(|error| StoreError(error.to_string()))?;
            Ok(body.into_bytes().to_vec())
        })
    }

    fn hash(&self, key: &str) -> BoxFuture<Result<(u64, Digest), StoreError>> {
        let client = self.client.clone();
        let bucket = self.bucket.clone();
        let key = key.to_owned();
        Box::pin(async move {
            let response = match client
                .get_object()
                .bucket(bucket)
                .key(key.clone())
                .send()
                .await
            {
                Ok(response) => response,
                Err(error)
                    if error
                        .as_service_error()
                        .is_some_and(|error| error.is_no_such_key()) =>
                {
                    return Err(StoreError::missing(&key));
                }
                Err(error) => return Err(StoreError(error.to_string())),
            };
            let mut body = response.body;
            let mut hasher = Sha256::new();
            let mut length = 0_u64;
            while let Some(chunk) = body.next().await {
                let chunk = chunk.map_err(|error| StoreError(error.to_string()))?;
                length = length.saturating_add(chunk.len() as u64);
                hasher.update(&chunk);
            }
            Ok((length, Digest::from_sha256(hasher.finish())))
        })
    }

    fn get_file(&self, key: &str, path: &Path) -> BoxFuture<Result<(u64, Digest), StoreError>> {
        let client = self.client.clone();
        let bucket = self.bucket.clone();
        let key = key.to_owned();
        let path = path.to_owned();
        Box::pin(async move {
            let response = match client
                .get_object()
                .bucket(bucket)
                .key(key.clone())
                .send()
                .await
            {
                Ok(response) => response,
                Err(error)
                    if error
                        .as_service_error()
                        .is_some_and(|error| error.is_no_such_key()) =>
                {
                    return Err(StoreError::missing(&key));
                }
                Err(error) => return Err(StoreError(error.to_string())),
            };
            let mut body = response.body;
            let mut file = File::create(&path).map_err(|error| StoreError(error.to_string()))?;
            let mut hasher = Sha256::new();
            let mut length = 0_u64;
            while let Some(chunk) = body.next().await {
                let chunk = chunk.map_err(|error| StoreError(error.to_string()))?;
                length = length.saturating_add(chunk.len() as u64);
                hasher.update(&chunk);
                file.write_all(&chunk)
                    .map_err(|error| StoreError(error.to_string()))?;
            }
            file.flush()
                .map_err(|error| StoreError(error.to_string()))?;
            Ok((length, Digest::from_sha256(hasher.finish())))
        })
    }

    fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
        let client = self.client.clone();
        let bucket = self.bucket.clone();
        let key = key.to_owned();
        Box::pin(async move {
            match client.head_object().bucket(bucket).key(key).send().await {
                Ok(_) => Ok(true),
                Err(error) => {
                    let missing = error.as_service_error().is_some_and(
                        aws_sdk_s3::operation::head_object::HeadObjectError::is_not_found,
                    );
                    if missing {
                        Ok(false)
                    } else {
                        Err(StoreError(error.to_string()))
                    }
                }
            }
        })
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        let client = self.client.clone();
        let bucket = self.bucket.clone();
        let key = key.to_owned();
        Box::pin(async move {
            // S3 delete is idempotent: deleting an absent key succeeds.
            client
                .delete_object()
                .bucket(bucket)
                .key(key)
                .send()
                .await
                .map(|_| ())
                .map_err(|error| StoreError(error.to_string()))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::S3Store;

    #[test]
    fn explicit_credentials_and_the_bucket_are_accepted() {
        let store = S3Store::new(
            "http://minio:9000",
            "quantrule",
            "quantrule",
            "sentinel-secret",
            None,
        )
        .expect("plain endpoint");
        assert_eq!(store.bucket, "quantrule");
        assert!(
            !format!("{store:?}").contains("sentinel-secret"),
            "the secret leaked through Debug"
        );
    }

    #[test]
    fn a_missing_ca_bundle_fails_closed() {
        let error = S3Store::new(
            "https://minio:9000",
            "quantrule",
            "quantrule",
            "sentinel-secret",
            Some(Path::new("/nonexistent/quantrule-ca.crt")),
        )
        .expect_err("a missing CA must not fall back to the platform roots");
        assert!(error.to_string().contains("CA bundle"), "{error}");
    }

    #[test]
    fn the_aws_default_chain_is_not_a_credential_source() {
        // The source is the contract: a second reader would make the AWS
        // environment, shared config and instance metadata an unaudited path.
        let source = include_str!("s3.rs");
        let production = source.split("#[cfg(test)]").next().unwrap_or(source);
        assert!(!production.contains("aws_config::defaults("));
        assert!(!production.contains("AWS_ACCESS_KEY_ID"));
        assert!(!production.contains("AWS_SECRET_ACCESS_KEY"));
    }
}
