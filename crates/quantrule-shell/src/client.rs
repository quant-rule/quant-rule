//! The one HTTP transport of the shell.
//!
//! Every command calls one gateway path through this module. The shell never
//! reaches an engine, opens a database, or computes a measurement; it builds a
//! request, forwards the profile header, attaches the bearer token when one is
//! configured, and returns the response bytes.
//!
//! A `GET` is the only retryable method: it repeats a transport failure, `408`,
//! `429`, `502`, `503` and `504` under the bounded policy in [`crate::retry`].
//! A mutation, a streaming upload and an invalid response are single-attempt. A
//! non-2xx response is not an I/O failure: the shared envelope is parsed and its
//! stable code is preserved. After the final attempt the transport failure names
//! the attempt count and never the URL, token, or body.

use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use quantrule_api::client_contract_hash::CLIENT_CONTRACT_HASH;
use quantrule_api::{CLIENT_CONTRACT_HEADER, Digest, PROFILE_HEADER, ProfileId, Sha256};
use ureq::tls::{Certificate, PemItem, RootCerts, TlsConfig, parse_pem};

use crate::error::RunError;
use crate::retry;
use crate::token::BearerToken;

/// The environment variable naming a PEM CA bundle for a private deployment.
pub(crate) const CA_CERT_ENV: &str = "QUANTRULE_CA_CERT";

/// The environment variable naming the gateway base.
pub(crate) const API_URL_ENV: &str = "QUANTRULE_API_URL";

/// The gateway base used when `QUANTRULE_API_URL` is unset.
pub(crate) const DEFAULT_API_URL: &str = "http://127.0.0.1:8080/api/v1";

/// Validate and normalize a gateway base URL.
///
/// Request paths are joined directly onto the base, so a relative, malformed,
/// or non-HTTP(S) value would otherwise surface as a retried transport failure.
/// Trailing slashes are removed after validation.
///
/// # Errors
///
/// Returns [`RunError::Usage`] when the value is not an absolute `http` or
/// `https` URL with a host.
pub(crate) fn validate_base_url(value: &str) -> Result<String, RunError> {
    let trimmed = value.trim();
    let uri: ureq::http::Uri = trimmed.parse().map_err(|_| invalid_base_url())?;
    match uri.scheme_str() {
        Some("http") | Some("https") => {}
        _ => return Err(invalid_base_url()),
    }
    if uri
        .authority()
        .is_none_or(|authority| authority.host().is_empty())
    {
        return Err(invalid_base_url());
    }
    Ok(trimmed.trim_end_matches('/').to_owned())
}

fn invalid_base_url() -> RunError {
    RunError::Usage(format!(
        "{API_URL_ENV} is invalid: use an absolute http:// or https:// URL"
    ))
}

/// The longest one exchange may take, matching the agent default.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
/// The largest JSON or text body the shell buffers.
///
/// `ureq`'s `read_to_vec` defaults to 10 MB, which was too small for a
/// full-year stage event table. Artifact downloads do not use this path; they
/// stream to disk with no body-size cap.
const MAX_TEXT_BODY: u64 = 256 * 1024 * 1024;
/// The largest signal artifact the data service serves.
const MAX_SIGNAL_ARTIFACT_BYTES: u64 = 512 * 1024 * 1024;
/// The deadline for one artifact download attempt.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
/// The bounded attempts for one immutable artifact download.
const DOWNLOAD_ATTEMPTS: u32 = retry::ATTEMPTS;

/// A partial download that removes itself unless it was renamed into place.
struct PartFile {
    path: PathBuf,
    keep: bool,
}

/// One failed download attempt, with the HTTP status when the gateway answered.
struct DownloadFailure {
    error: RunError,
    status: Option<u16>,
}

impl DownloadFailure {
    /// A failure that cannot be retried by status.
    fn other(error: RunError) -> Self {
        Self {
            error,
            status: None,
        }
    }
}

impl Drop for PartFile {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// One response, before the command decodes it.
pub(crate) struct Response {
    /// The HTTP status.
    pub(crate) status: u16,
    /// Lower-cased response headers.
    pub(crate) headers: std::collections::BTreeMap<String, String>,
    /// The response body.
    pub(crate) body: Vec<u8>,
}

impl Response {
    /// Read one response header by its lower-case name.
    pub(crate) fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }
}

/// A gateway client bound to one base URL, one profile, and one token.
pub(crate) struct Client {
    agent: ureq::Agent,
    base_url: String,
    profile: ProfileId,
    token: Option<BearerToken>,
}

impl Client {
    /// Build a client for one profile and an optional bearer token.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Usage`] when the base URL is not an absolute
    /// HTTP(S) URL, and the CA file failure when `QUANTRULE_CA_CERT` cannot be
    /// read or parsed.
    pub(crate) fn new(
        base_url: String,
        profile: ProfileId,
        token: Option<BearerToken>,
    ) -> Result<Self, RunError> {
        let base_url = validate_base_url(&base_url)?;
        let mut config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(REQUEST_TIMEOUT));
        if let Some(path) = std::env::var_os(CA_CERT_ENV) {
            let path = PathBuf::from(path);
            let certificates = load_ca(&path)?;
            config = config.tls_config(
                TlsConfig::builder()
                    .root_certs(RootCerts::from(certificates))
                    .build(),
            );
        }
        Ok(Self {
            agent: ureq::Agent::new_with_config(config.build()),
            base_url,
            profile,
            token,
        })
    }

    /// GET one path under the bounded retry policy.
    ///
    /// # Errors
    ///
    /// Returns [`RunError::Transport`] when every attempt fails and
    /// [`RunError::Api`] when the gateway refuses the call.
    pub(crate) fn get(&self, path: &str) -> Result<Response, RunError> {
        self.get_inner(path, false)
    }

    /// GET the readiness report.
    ///
    /// `/ready` answers `503` with the same `HealthReport` shape when a
    /// dependency is down. That body is data, not an error envelope, so the
    /// readiness call accepts both `200` and `503` without retrying them.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Client::get`] for any other status or a
    /// transport failure.
    pub(crate) fn get_readiness(&self, path: &str) -> Result<Response, RunError> {
        self.get_inner(path, true)
    }

    fn get_inner(&self, path: &str, readiness: bool) -> Result<Response, RunError> {
        let url = self.url(path);
        let mut last_attempt = 1;
        let mut last_rejection = None;

        for attempt in 1..=retry::ATTEMPTS {
            last_attempt = attempt;
            let builder = self
                .agent
                .get(&url)
                .config()
                .timeout_global(Some(retry::REQUEST_DEADLINE))
                .build();
            match exchange(self.common_headers(builder).call()) {
                Ok(response) if readiness && matches!(response.status, 200 | 503) => {
                    return Ok(response);
                }
                Ok(response) if retry::is_retryable_status(response.status) => {
                    last_rejection = Some(response);
                }
                Ok(response) => return checked(response, path),
                Err(()) => {}
            }

            let Some(delay) = retry::delay_after(attempt) else {
                break;
            };
            thread::sleep(delay);
        }

        // A retryable gateway response carries the shared envelope. Keep its
        // stable code instead of reporting a transport failure the server did
        // not have.
        match last_rejection {
            Some(response) => checked(response, path),
            None => Err(RunError::transport(last_attempt)),
        }
    }

    /// Download one immutable artifact to a file.
    ///
    /// The body streams through [`Sha256`] into a sibling `.part` file, so the
    /// shell never holds the artifact in memory. The file is renamed only after
    /// its byte count and digest match the run or stage record; a failure
    /// removes the partial file. The download uses the same three-attempt
    /// bounded retry and backoff over the same transport and transient statuses
    /// as a JSON `GET`, with a 300 s per-attempt deadline; a mismatch is never
    /// retried.
    ///
    /// # Errors
    ///
    /// Returns the gateway envelope for a refused artifact, the transport
    /// failure after the last attempt, or a file failure for the target.
    pub(crate) fn download(
        &self,
        path: &str,
        target: &Path,
        expected_bytes: u64,
        expected_sha256: &Digest,
        label: &str,
    ) -> Result<(), RunError> {
        let mut last = DownloadFailure::other(RunError::transport(1));
        for attempt in 1..=DOWNLOAD_ATTEMPTS {
            last = match self.download_once(path, target, expected_bytes, expected_sha256, label) {
                Ok(()) => return Ok(()),
                Err(failure) => failure,
            };
            let retryable = matches!(last.error, RunError::Transport { .. })
                || last.status.is_some_and(retry::is_retryable_status);
            if !retryable || attempt == DOWNLOAD_ATTEMPTS {
                break;
            }
            if let Some(delay) = retry::delay_after(attempt) {
                thread::sleep(delay);
            }
        }
        Err(last.error)
    }

    /// Download one content-addressed signal artifact to a file.
    ///
    /// The body streams through [`Sha256`] into a uniquely named sibling part
    /// file, is capped at [`MAX_SIGNAL_ARTIFACT_BYTES`] without buffering, and
    /// is renamed into place only after its digest matches the content id. A
    /// failed or oversized download leaves no partial file.
    ///
    /// # Errors
    ///
    /// Returns the gateway envelope for a refused signal, the transport
    /// failure after the last attempt, or a file failure for the target.
    pub(crate) fn download_signal(
        &self,
        path: &str,
        target: &Path,
        expected_sha256: &Digest,
        label: &str,
    ) -> Result<u64, RunError> {
        let mut last = DownloadFailure::other(RunError::transport(1));
        for attempt in 1..=DOWNLOAD_ATTEMPTS {
            last = match self.download_signal_once(path, target, expected_sha256, label) {
                Ok(written) => return Ok(written),
                Err(failure) => failure,
            };
            let retryable = matches!(last.error, RunError::Transport { .. })
                || last.status.is_some_and(retry::is_retryable_status);
            if !retryable || attempt == DOWNLOAD_ATTEMPTS {
                break;
            }
            if let Some(delay) = retry::delay_after(attempt) {
                thread::sleep(delay);
            }
        }
        Err(last.error)
    }

    fn download_signal_once(
        &self,
        path: &str,
        target: &Path,
        expected_sha256: &Digest,
        label: &str,
    ) -> Result<u64, DownloadFailure> {
        let url = self.url(path);
        let builder = self
            .agent
            .get(&url)
            .config()
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .build();
        let response = self
            .common_headers(builder)
            .call()
            .map_err(|_| DownloadFailure::other(RunError::transport(1)))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            let mut body = response.into_body();
            let bytes = body
                .with_config()
                .limit(MAX_TEXT_BODY)
                .read_to_vec()
                .map_err(|_| DownloadFailure::other(RunError::transport(1)))?;
            return checked(
                Response {
                    status,
                    headers: std::collections::BTreeMap::new(),
                    body: bytes,
                },
                path,
            )
            .map(|_| 0)
            .map_err(|error| DownloadFailure {
                error,
                status: Some(status),
            });
        }
        let mut reader = response.into_body().into_reader();
        write_verified_stream(
            &mut reader,
            target,
            MAX_SIGNAL_ARTIFACT_BYTES,
            expected_sha256,
            label,
        )
        .map_err(DownloadFailure::other)
    }

    fn download_once(
        &self,
        path: &str,
        target: &Path,
        expected_bytes: u64,
        expected_sha256: &Digest,
        label: &str,
    ) -> Result<(), DownloadFailure> {
        let url = self.url(path);
        let builder = self
            .agent
            .get(&url)
            .config()
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .build();
        let response = self
            .common_headers(builder)
            .call()
            .map_err(|_| DownloadFailure::other(RunError::transport(1)))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            let mut body = response.into_body();
            let bytes = body
                .with_config()
                .limit(MAX_TEXT_BODY)
                .read_to_vec()
                .map_err(|_| DownloadFailure::other(RunError::transport(1)))?;
            return checked(
                Response {
                    status,
                    headers: std::collections::BTreeMap::new(),
                    body: bytes,
                },
                path,
            )
            .map(|_| ())
            .map_err(|error| DownloadFailure {
                error,
                status: Some(status),
            });
        }

        let parent = target.parent().ok_or_else(|| {
            DownloadFailure::other(RunError::file(
                target.display(),
                "the target has no parent directory",
            ))
        })?;
        fs::create_dir_all(parent)
            .map_err(|error| DownloadFailure::other(RunError::file(parent.display(), error)))?;
        let file_name = target
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or("artifact");
        let part = target.with_file_name(format!(".{file_name}.part"));
        let _ = fs::remove_file(&part);
        let mut guard = PartFile {
            path: part.clone(),
            keep: false,
        };
        let mut writer = BufWriter::new(
            File::create(&part)
                .map_err(|error| DownloadFailure::other(RunError::file(part.display(), error)))?,
        );
        let mut reader = response.into_body().into_reader();
        let mut hasher = Sha256::new();
        let mut written = 0_u64;
        let mut buffer = [0_u8; 64 * 1024];
        loop {
            let read = reader
                .read(&mut buffer)
                .map_err(|error| DownloadFailure::other(RunError::file(target.display(), error)))?;
            if read == 0 {
                break;
            }
            written = written.saturating_add(read as u64);
            if written > expected_bytes {
                let _ = fs::remove_file(&part);
                return Err(DownloadFailure::other(RunError::Api {
                    code: String::from("internal"),
                    message: format!(
                        "artifact {label} is larger than the run record; the download was refused"
                    ),
                }));
            }
            hasher.update(&buffer[..read]);
            writer
                .write_all(&buffer[..read])
                .map_err(|error| DownloadFailure::other(RunError::file(target.display(), error)))?;
        }
        writer
            .flush()
            .map_err(|error| DownloadFailure::other(RunError::file(target.display(), error)))?;
        drop(writer);

        let digest = Digest::from_sha256(hasher.finish());
        if written != expected_bytes || digest != *expected_sha256 {
            let _ = fs::remove_file(&part);
            return Err(DownloadFailure::other(RunError::Api {
                code: String::from("internal"),
                message: format!(
                    "artifact {label} does not match the record; the download was refused"
                ),
            }));
        }
        // Windows refuses to rename over an existing file. On Unix, rename
        // replaces the target atomically, so keep the old file until success.
        #[cfg(windows)]
        {
            let _ = fs::remove_file(target);
        }
        fs::rename(&part, target).map_err(|error| {
            let _ = fs::remove_file(&part);
            DownloadFailure::other(RunError::file(target.display(), error))
        })?;
        guard.keep = true;
        Ok(())
    }

    /// POST a JSON body.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Client::get`], with one attempt.
    pub(crate) fn post_json(&self, path: &str, body: &str) -> Result<Response, RunError> {
        self.post_bytes(path, "application/json", body.as_bytes().to_vec())
    }

    /// POST a JSON body read from a local file.
    ///
    /// The bytes are sent unchanged; the server canonicalizes and hashes them.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Client::get`], with one attempt.
    pub(crate) fn post_json_bytes(&self, path: &str, body: Vec<u8>) -> Result<Response, RunError> {
        self.post_bytes(path, "application/json", body)
    }

    /// POST one body with an explicit content type.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Client::get`], with one attempt.
    pub(crate) fn post_bytes(
        &self,
        path: &str,
        content_type: &str,
        body: Vec<u8>,
    ) -> Result<Response, RunError> {
        let url = self.url(path);
        let response = exchange(
            self.common_headers(self.agent.post(&url))
                .header("content-type", content_type)
                .send(body),
        )
        .map_err(|()| RunError::transport(1))?;
        checked(response, path)
    }

    /// POST a CSV body.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Client::get`], with one attempt.
    pub(crate) fn post_csv(&self, path: &str, body: Vec<u8>) -> Result<Response, RunError> {
        self.post_bytes(path, "text/csv", body)
    }

    /// POST an empty body.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Client::get`], with one attempt.
    pub(crate) fn post_empty(&self, path: &str) -> Result<Response, RunError> {
        let url = self.url(path);
        let response = exchange(self.common_headers(self.agent.post(&url)).send_empty())
            .map_err(|()| RunError::transport(1))?;
        checked(response, path)
    }

    /// PATCH a JSON body.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Client::get`], with one attempt.
    pub(crate) fn patch_json(&self, path: &str, body: &str) -> Result<Response, RunError> {
        let url = self.url(path);
        let response = exchange(
            self.common_headers(self.agent.patch(&url))
                .header("content-type", "application/json")
                .send(body),
        )
        .map_err(|()| RunError::transport(1))?;
        checked(response, path)
    }

    /// DELETE one path, accepting a `204` with no body.
    ///
    /// # Errors
    ///
    /// Returns the same failures as [`Client::get`], with one attempt.
    pub(crate) fn delete_empty(&self, path: &str) -> Result<Response, RunError> {
        let url = self.url(path);
        let response = exchange(self.common_headers(self.agent.delete(&url)).call())
            .map_err(|()| RunError::transport(1))?;
        checked(response, path)
    }

    /// Attach the headers every gateway call carries.
    fn common_headers<B>(&self, request: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
        let request = request
            .header(PROFILE_HEADER, self.profile.as_str())
            .header(CLIENT_CONTRACT_HEADER, CLIENT_CONTRACT_HASH)
            .header("accept", "application/json");
        match &self.token {
            Some(token) => request.header("authorization", token.header()),
            None => request,
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

/// Stream one response body into a sibling part file and rename it into place
/// only after the byte cap and content digest both match.
fn write_verified_stream(
    reader: &mut impl Read,
    target: &Path,
    max_bytes: u64,
    expected_sha256: &Digest,
    label: &str,
) -> Result<u64, RunError> {
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|error| RunError::file(parent.display(), error))?;
    let name = target
        .file_name()
        .and_then(std::ffi::OsStr::to_str)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| {
            RunError::Usage(format!(
                "the download target {} must name a file",
                target.display()
            ))
        })?;
    let mut temporary: Option<(PathBuf, File)> = None;
    for attempt in 0..100u32 {
        let candidate = parent.join(format!(".{name}.part-{}-{attempt}", std::process::id()));
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                temporary = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(RunError::file(candidate.display(), error)),
        }
    }
    let Some((part, file)) = temporary else {
        return Err(RunError::Usage(format!(
            "cannot allocate a temporary file beside {}",
            target.display()
        )));
    };
    let mut guard = PartFile {
        path: part.clone(),
        keep: false,
    };
    let result = (|| -> Result<u64, RunError> {
        let mut writer = BufWriter::new(file);
        let mut hasher = Sha256::new();
        let mut written = 0_u64;
        let mut buffer = [0_u8; 64 * 1024];
        loop {
            let read = reader
                .read(&mut buffer)
                .map_err(|error| RunError::file(target.display(), error))?;
            if read == 0 {
                break;
            }
            written = written.saturating_add(read as u64);
            if written > max_bytes {
                return Err(RunError::Api {
                    code: String::from("internal"),
                    message: format!(
                        "artifact {label} is larger than the signal cap; the download was refused"
                    ),
                });
            }
            hasher.update(&buffer[..read]);
            writer
                .write_all(&buffer[..read])
                .map_err(|error| RunError::file(target.display(), error))?;
        }
        writer
            .flush()
            .map_err(|error| RunError::file(target.display(), error))?;
        drop(writer);
        let digest = Digest::from_sha256(hasher.finish());
        if digest != *expected_sha256 {
            return Err(RunError::Api {
                code: String::from("internal"),
                message: format!(
                    "the downloaded {label} does not match its content id; the file was not written"
                ),
            });
        }
        #[cfg(windows)]
        {
            let _ = fs::remove_file(target);
        }
        fs::rename(&part, target).map_err(|error| RunError::file(target.display(), error))?;
        Ok(written)
    })();
    match result {
        Ok(written) => {
            guard.keep = true;
            Ok(written)
        }
        Err(error) => Err(error),
    }
}

/// Read every certificate in a PEM CA bundle for a private deployment.
///
/// The default `ureq` roots are a fixed webpki set, so a private CA is not
/// trusted without this override. The bundle may carry a root and an
/// intermediate, or a rotation overlap; every certificate is trusted, exactly
/// as `curl --cacert` and `qr-deploy check` treat the same file.
fn load_ca(path: &Path) -> Result<Vec<Certificate<'static>>, RunError> {
    let pem = std::fs::read(path).map_err(|error| RunError::file(path.display(), error))?;
    let mut certificates = Vec::new();
    for item in parse_pem(&pem) {
        match item {
            Ok(PemItem::Certificate(certificate)) => certificates.push(certificate),
            Ok(_) => {}
            Err(error) => {
                return Err(RunError::File {
                    path: path.display().to_string(),
                    message: format!("is not a PEM CA bundle: {error}"),
                });
            }
        }
    }
    if certificates.is_empty() {
        return Err(RunError::File {
            path: path.display().to_string(),
            message: "contains no PEM CA certificate".to_owned(),
        });
    }
    Ok(certificates)
}

/// Read one exchange into status and bytes.
///
/// A transport or body failure is `Err(())`: the caller retries a GET and turns
/// a mutation failure into the stable attempt-count error. The raw error is not
/// kept because it can carry a URL, a token, or a response body.
fn exchange(
    response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<Response, ()> {
    let response = response.map_err(|_| ())?;
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_ascii_lowercase(), value.to_owned()))
        })
        .collect();
    let mut body = response.into_body();
    let body = body
        .with_config()
        .limit(MAX_TEXT_BODY)
        .read_to_vec()
        .map_err(|_| ())?;
    Ok(Response {
        status,
        headers,
        body,
    })
}

/// Percent-encode one path segment or query value.
///
/// The gateway accepts an identifier as one segment, so `sha256:` and a name
/// with a space must be encoded rather than pasted into the URL.
pub(crate) fn encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(char::from(byte));
            }
            _ => {
                encoded.push('%');
                encoded.push(hex_digit(byte >> 4));
                encoded.push(hex_digit(byte & 0x0f));
            }
        }
    }
    encoded
}

fn hex_digit(value: u8) -> char {
    match value {
        0..=9 => char::from(b'0' + value),
        _ => char::from(b'A' + (value - 10)),
    }
}

/// Preserve a 2xx, and turn a non-2xx into the shared envelope error.
fn checked(response: Response, path: &str) -> Result<Response, RunError> {
    if (200..300).contains(&response.status) {
        return Ok(response);
    }

    let value: Option<serde_json::Value> = serde_json::from_slice(&response.body).ok();
    let code = value
        .as_ref()
        .and_then(|value| value.pointer("/error/code"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("internal");
    let message = value
        .as_ref()
        .and_then(|value| value.pointer("/error/message"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| format!("{path} answered with HTTP {}", response.status));
    Err(RunError::api(code, &message))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::{encode, load_ca, validate_base_url, write_verified_stream};
    use crate::error::RunError;
    use quantrule_api::Digest;
    use std::io::Cursor;

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_file(name: &str, content: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "qr-shell-ca-{}-{}-{name}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, content).expect("temp file");
        path
    }

    fn temp_dir() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "qr-shell-stream-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("temp dir");
        path
    }

    #[test]
    fn a_missing_ca_file_is_a_local_error() {
        let path = std::env::temp_dir().join(format!(
            "qr-shell-missing-ca-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let error = load_ca(&path).expect_err("a missing CA");
        assert!(error.to_string().contains("cannot use"), "{}", error);
    }

    #[test]
    fn a_file_that_is_not_a_pem_certificate_is_refused() {
        let path = temp_file("not-a-cert", "not a certificate\n");
        let error = load_ca(&path).expect_err("a malformed CA");
        assert!(
            error.to_string().contains("PEM CA certificate"),
            "{}",
            error
        );
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_pem_bundle_loads_every_certificate() {
        let path =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/two-ca.pem");
        let certificates = load_ca(&path).expect("the two-certificate bundle");
        assert_eq!(certificates.len(), 2);
    }

    #[test]
    fn a_digest_becomes_one_encoded_segment() {
        assert_eq!(encode("sha256:abc"), "sha256%3Aabc");
    }

    #[test]
    fn an_unreserved_value_is_unchanged() {
        assert_eq!(encode("cfg_01-alpha.json~"), "cfg_01-alpha.json~");
    }

    #[test]
    fn a_space_and_a_slash_are_encoded() {
        assert_eq!(encode("a b/c"), "a%20b%2Fc");
    }

    #[test]
    fn an_absolute_http_or_https_base_is_accepted_and_normalized() {
        assert_eq!(
            validate_base_url(" http://127.0.0.1:8080/api/v1/ ").expect("http base"),
            "http://127.0.0.1:8080/api/v1"
        );
        assert_eq!(
            validate_base_url("https://quantrule.dev/api/v1").expect("https base"),
            "https://quantrule.dev/api/v1"
        );
    }

    #[test]
    fn a_relative_or_unsupported_base_url_is_a_usage_error() {
        for value in [
            "",
            "not a url",
            "ftp://example.com/api/v1",
            "/api/v1",
            "http://",
            "localhost:8080/api/v1",
        ] {
            let error = validate_base_url(value).expect_err(value);
            assert!(matches!(error, RunError::Usage(_)), "{value}: {error}");
            assert!(
                error.to_string().contains("QUANTRULE_API_URL is invalid"),
                "{value}: {error}"
            );
        }
    }

    #[test]
    fn a_streamed_signal_at_the_cap_is_written_and_verified() {
        let directory = temp_dir();
        let target = directory.join("signal.json");
        let bytes = b"12345678";
        let expected = Digest::sha256(bytes);
        let written =
            write_verified_stream(&mut Cursor::new(bytes), &target, 8, &expected, "signal")
                .expect("a body at the cap is accepted");
        assert_eq!(written, 8);
        assert_eq!(std::fs::read(&target).expect("written file"), bytes);
        assert_eq!(
            std::fs::read_dir(&directory).expect("directory").count(),
            1,
            "no partial file remains"
        );
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn a_streamed_signal_over_the_cap_or_mismatched_is_refused() {
        let directory = temp_dir();
        let target = directory.join("signal.json");
        let bytes = b"123456789";
        let expected = Digest::sha256(bytes);
        let error = write_verified_stream(&mut Cursor::new(bytes), &target, 8, &expected, "signal")
            .expect_err("a body over the cap is refused");
        assert!(
            error.to_string().contains("larger than the signal cap"),
            "{error}"
        );
        assert!(!target.exists());

        let expected_other = Digest::sha256(b"different");
        let error = write_verified_stream(
            &mut Cursor::new(bytes),
            &target,
            64,
            &expected_other,
            "signal",
        )
        .expect_err("a mismatched digest is refused");
        assert!(error.to_string().contains("does not match"), "{error}");
        assert!(!target.exists());
        assert_eq!(
            std::fs::read_dir(&directory).expect("directory").count(),
            0,
            "no partial file remains"
        );
        let _ = std::fs::remove_dir_all(directory);
    }

    #[cfg(unix)]
    #[test]
    fn a_streamed_signal_replaces_a_symlink_instead_of_following_it() {
        let directory = temp_dir();
        let victim = directory.join("victim");
        std::fs::write(&victim, b"original").expect("victim");
        let target = directory.join("signal.json");
        std::os::unix::fs::symlink(&victim, &target).expect("symlink");
        let bytes = b"the verified bytes";
        let expected = Digest::sha256(bytes);
        write_verified_stream(&mut Cursor::new(bytes), &target, 1024, &expected, "signal")
            .expect("the download is written");
        assert_eq!(std::fs::read(&victim).expect("victim"), b"original");
        assert_eq!(std::fs::read(&target).expect("target"), bytes);
        assert!(
            !std::fs::symlink_metadata(&target)
                .expect("metadata")
                .is_symlink()
        );
        let _ = std::fs::remove_dir_all(directory);
    }
}
