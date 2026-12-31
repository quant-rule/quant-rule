//! The mail transport seam.
//!
//! A deployment chooses SMTP, a local `.eml` directory, or no mail at all. The
//! gateway renders one plain-text message and the transport sends it. Templates
//! are pure functions of their inputs, so a fixed clock and token factory make
//! an email byte for byte reproducible in a test.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::SmtpTransport;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, Transport};
use quantrule_runtime::adapters::BoxFuture;

use super::token::display_code;
use crate::config::MailConfig;

/// One attached file. The bytes are already the canonical artifact bytes; the
/// mailer does not render or transform them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailAttachment {
    /// File name shown by the mailbox.
    pub name: String,
    /// MIME type, such as `application/json`.
    pub content_type: String,
    /// File bytes.
    pub bytes: Vec<u8>,
}

/// One rendered message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailMessage {
    /// Recipient address.
    pub to: String,
    /// Subject line.
    pub subject: String,
    /// Plain-text body.
    pub text: String,
    /// Optional files. Empty for a sign-in message.
    pub attachments: Vec<MailAttachment>,
}

impl MailMessage {
    /// A text-only message.
    #[must_use]
    pub fn text(to: &str, subject: String, text: String) -> Self {
        Self {
            to: to.to_owned(),
            subject,
            text,
            attachments: Vec::new(),
        }
    }
}

/// The configured sender address, when a transport is configured.
#[must_use]
pub fn sender_address(config: &MailConfig) -> Option<&str> {
    match config {
        MailConfig::Disabled => None,
        MailConfig::File { from, .. } | MailConfig::Smtp { from, .. } => Some(from.as_str()),
    }
}

/// The encoded MIME message size through the same builder the transport uses.
///
/// # Errors
///
/// Returns a mail error when the sender, recipient, or message cannot be built.
pub fn encoded_message_size(from: &str, message: &MailMessage) -> Result<usize, MailError> {
    Ok(build_message(from, message)?.formatted().len())
}

/// Build the transport message, with one mixed part when files are present.
fn build_message(from: &str, message: &MailMessage) -> Result<Message, MailError> {
    let from = from
        .parse::<Mailbox>()
        .map_err(|_| MailError("the sender address is invalid".to_owned()))?;
    let to = message
        .to
        .parse::<Mailbox>()
        .map_err(|_| MailError("the recipient address is invalid".to_owned()))?;
    let builder = Message::builder()
        .from(from)
        .to(to)
        .subject(message.subject.clone());
    if message.attachments.is_empty() {
        return builder
            .body(message.text.clone())
            .map_err(|_| MailError("the message cannot be built".to_owned()));
    }
    let mut mixed = MultiPart::mixed().singlepart(SinglePart::plain(message.text.clone()));
    for attachment in &message.attachments {
        let content_type =
            ContentType::parse(&attachment.content_type).unwrap_or(ContentType::TEXT_PLAIN);
        mixed = mixed.singlepart(
            Attachment::new(attachment.name.clone()).body(attachment.bytes.clone(), content_type),
        );
    }
    builder
        .multipart(mixed)
        .map_err(|_| MailError("the message cannot be built".to_owned()))
}

/// Why a message was not sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MailError(pub String);

impl std::fmt::Display for MailError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for MailError {}

/// Send one rendered message.
pub trait Mailer: Send + Sync {
    /// Deliver the message.
    fn send(&self, message: MailMessage) -> BoxFuture<Result<(), MailError>>;
}

/// A mailer that keeps messages in memory, for tests and local probes.
#[derive(Debug, Clone, Default)]
pub struct MemoryMailer {
    messages: Arc<Mutex<Vec<MailMessage>>>,
}

impl MemoryMailer {
    /// Every message sent so far.
    ///
    /// # Panics
    ///
    /// Panics only if the test-held lock is poisoned, which is a test failure.
    #[must_use]
    pub fn messages(&self) -> Vec<MailMessage> {
        self.messages
            .lock()
            .map(|messages| messages.clone())
            .unwrap_or_default()
    }

    /// Take the last message.
    #[must_use]
    pub fn last(&self) -> Option<MailMessage> {
        self.messages().last().cloned()
    }
}

impl Mailer for MemoryMailer {
    fn send(&self, message: MailMessage) -> BoxFuture<Result<(), MailError>> {
        let messages = Arc::clone(&self.messages);
        Box::pin(async move {
            messages
                .lock()
                .map_err(|_| MailError("the mail lock is poisoned".to_owned()))?
                .push(message);
            Ok(())
        })
    }
}

/// A mailer that writes one `.eml` file per message.
#[derive(Debug, Clone)]
pub struct FileMailer {
    directory: PathBuf,
    from: String,
    counter: Arc<AtomicU64>,
}

impl FileMailer {
    /// Build a file mailer.
    #[must_use]
    pub fn new(directory: PathBuf, from: String) -> Self {
        // A restart must not reuse `mail-000000.eml`. Continue after the
        // highest file already present; `create_new` below is the race guard.
        let next = fs::read_dir(&directory)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter_map(|entry| {
                entry
                    .file_name()
                    .to_str()?
                    .strip_prefix("mail-")?
                    .strip_suffix(".eml")?
                    .parse::<u64>()
                    .ok()
            })
            .max()
            .map_or(0, |highest| highest.saturating_add(1));
        Self {
            directory,
            from,
            counter: Arc::new(AtomicU64::new(next)),
        }
    }
}

impl Mailer for FileMailer {
    fn send(&self, message: MailMessage) -> BoxFuture<Result<(), MailError>> {
        let directory = self.directory.clone();
        let from = self.from.clone();
        let counter = Arc::clone(&self.counter);
        Box::pin(async move {
            tokio::task::spawn_blocking(move || {
                fs::create_dir_all(&directory)
                    .map_err(|_| MailError("the mail directory cannot be created".to_owned()))?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).map_err(
                        |_| MailError("the mail directory cannot be secured".to_owned()),
                    )?;
                }
                let body = build_message(&from, &message)?;
                let mut id = counter.fetch_add(1, Ordering::Relaxed);
                let mut file = loop {
                    let path = directory.join(format!("mail-{id:06}.eml"));
                    let mut options = fs::OpenOptions::new();
                    options.write(true).create_new(true);
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::OpenOptionsExt;
                        options.mode(0o600);
                    }
                    match options.open(&path) {
                        Ok(file) => break (path, file),
                        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                            id = counter.fetch_add(1, Ordering::Relaxed);
                        }
                        Err(_) => {
                            return Err(MailError("the mail file cannot be written".to_owned()));
                        }
                    }
                };
                let (path, handle) = &mut file;
                if let Err(_error) = handle.write_all(&body.formatted()) {
                    let _ = fs::remove_file(&*path);
                    return Err(MailError("the mail file cannot be written".to_owned()));
                }
                Ok(())
            })
            .await
            .map_err(|_| MailError("the mail writer stopped".to_owned()))?
        })
    }
}

/// A mailer that sends through an SMTP relay.
#[derive(Debug, Clone)]
pub struct SmtpMailer {
    url: String,
    from: String,
}

impl SmtpMailer {
    /// Build an SMTP mailer from a relay URL and sender.
    #[must_use]
    pub fn new(url: String, from: String) -> Self {
        Self { url, from }
    }

    fn transport(&self) -> Result<(SmtpTransport, Mailbox), MailError> {
        let (scheme, rest) = self
            .url
            .split_once("://")
            .ok_or_else(|| MailError("the SMTP URL has no scheme".to_owned()))?;
        let authority = rest.split('/').next().unwrap_or(rest);
        let (credentials, host_port) = match authority.rsplit_once('@') {
            Some((user_pass, host_port)) => {
                let (user, pass) = user_pass.split_once(':').ok_or_else(|| {
                    MailError("the SMTP URL credentials are incomplete".to_owned())
                })?;
                (
                    Some(Credentials::new(percent_decode(user), percent_decode(pass))),
                    host_port,
                )
            }
            None => (None, authority),
        };
        let default_port = if scheme == "smtps" { 465 } else { 25 };
        let (host, port) = parse_smtp_authority(host_port, default_port)?;
        let builder = if scheme == "smtps" {
            SmtpTransport::relay(&host)
                .map_err(|_| MailError("the SMTP relay is invalid".to_owned()))?
        } else if scheme == "smtp" {
            let allow_plaintext =
                std::env::var("QR_SMTP_ALLOW_PLAINTEXT").ok().as_deref() == Some("1");
            if !plaintext_smtp_permitted(&host, allow_plaintext) {
                return Err(MailError(
                    "plaintext SMTP is allowed only on loopback unless QR_SMTP_ALLOW_PLAINTEXT=1"
                        .to_owned(),
                ));
            }
            SmtpTransport::builder_dangerous(&host)
        } else {
            return Err(MailError("the SMTP scheme is not smtp or smtps".to_owned()));
        };
        let mut builder = builder.port(port);
        if let Some(credentials) = credentials {
            builder = builder.credentials(credentials);
        }
        let from = self
            .from
            .parse::<Mailbox>()
            .map_err(|_| MailError("the sender address is invalid".to_owned()))?;
        Ok((builder.build(), from))
    }
}

fn parse_smtp_authority(host_port: &str, default_port: u16) -> Result<(String, u16), MailError> {
    if let Some(rest) = host_port.strip_prefix('[') {
        let (host, tail) = rest
            .split_once(']')
            .ok_or_else(|| MailError("the SMTP host is invalid".to_owned()))?;
        let port = match tail {
            "" => default_port,
            tail => tail
                .strip_prefix(':')
                .ok_or_else(|| MailError("the SMTP port is invalid".to_owned()))?
                .parse::<u16>()
                .map_err(|_| MailError("the SMTP port is invalid".to_owned()))?,
        };
        return Ok((format!("[{host}]"), port));
    }
    match host_port.rsplit_once(':') {
        Some((host, port)) => Ok((
            host.to_owned(),
            port.parse::<u16>()
                .map_err(|_| MailError("the SMTP port is invalid".to_owned()))?,
        )),
        None => Ok((host_port.to_owned(), default_port)),
    }
}

fn plaintext_smtp_permitted(host: &str, allow_plaintext: bool) -> bool {
    allow_plaintext || crate::config::is_loopback_host(host)
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(byte) = u8::from_str_radix(&value[index + 1..index + 3], 16)
        {
            decoded.push(byte);
            index += 3;
            continue;
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

impl Mailer for SmtpMailer {
    fn send(&self, message: MailMessage) -> BoxFuture<Result<(), MailError>> {
        let (transport, from) = match self.transport() {
            Ok(pair) => pair,
            Err(error) => return Box::pin(async move { Err(error) }),
        };
        Box::pin(async move {
            let email = build_message(from.email.as_ref(), &message)?;
            tokio::task::spawn_blocking(move || {
                transport
                    .send(&email)
                    .map(|_| ())
                    .map_err(|_| MailError("the SMTP relay refused the message".to_owned()))
            })
            .await
            .map_err(|_| MailError("the SMTP sender stopped".to_owned()))?
        })
    }
}

/// Build the mailer a configuration names.
#[must_use]
pub fn from_config(config: &MailConfig) -> Option<Arc<dyn Mailer>> {
    match config {
        MailConfig::Disabled => None,
        MailConfig::File { directory, from } => {
            Some(Arc::new(FileMailer::new(directory.clone(), from.clone())))
        }
        MailConfig::Smtp { url, from } => {
            Some(Arc::new(SmtpMailer::new(url.clone(), from.clone())))
        }
    }
}

/// Render the sign-in email.
///
/// The link carries the token in the fragment, so a mailbox scanner that
/// prefetches the URL does not consume it. The code is the CLI path.
#[must_use]
pub fn login_message(public_url: &str, to: &str, link_token: &str, code: &str) -> MailMessage {
    let link = format!("{public_url}/auth#token={link_token}");
    MailMessage::text(
        to,
        "Sign in to QuantRule".to_owned(),
        format!(
            "Open this link to sign in to QuantRule:\n\nLink: {link}\n\nOr enter this code in the terminal:\n\nCode: {}\n\nThis link and code expire shortly and can be used once. If you did not request this email, ignore it.\n",
            display_code(code)
        ),
    )
}

/// Render a result email for one terminal run with its published metrics.
#[must_use]
pub struct RunEmail<'a> {
    /// Public origin for the link.
    pub public_url: &'a str,
    /// Recipient.
    pub to: &'a str,
    /// Run id.
    pub run_id: &'a str,
    /// Terminal state code.
    pub status: &'a str,
    /// Profile id.
    pub profile: &'a str,
    /// Config hash, or `unavailable`.
    pub config_hash: &'a str,
    /// Dataset identity.
    pub data_version: &'a str,
    /// Canonical digest, when present.
    pub digest: Option<&'a str>,
    /// Published report, when available.
    pub report: Option<&'a quantrule_api::RunReport>,
    /// Why metrics are unavailable when no report record was returned.
    pub metrics_note: Option<&'a str>,
    /// Configuration files and run artifacts, already capped by the caller.
    pub attachments: &'a [MailAttachment],
    /// A note when some artifacts were replaced by the manifest.
    pub attachment_note: Option<&'a str>,
}

/// Render the result email for one terminal run.
#[must_use]
pub fn run_result_message(email: &RunEmail<'_>) -> MailMessage {
    let public_url = email.public_url;
    let to = email.to;
    let run_id = email.run_id;
    let status = email.status;
    let profile = email.profile;
    let config_id = email.config_hash;
    let data_version = email.data_version;
    let digest = email.digest;
    let report = email.report;
    let link = format!("{public_url}/#/runs/{run_id}");
    let mut body = format!(
        "QuantRule run {run_id} is {status}.\n\nProfile: {profile}\nConfig: {config_id}\nData: {data_version}\nDigest: {}\n\n",
        digest.unwrap_or("unavailable")
    );
    if let Some(report) = report {
        if let Some(metrics) = &report.metrics {
            body.push_str(&format!(
                "Portfolio:\n  initial cash: {:.2}\n  final equity: {:.2}\n  total return: {:.4}\n  net P&L: {:.2}\n  max drawdown: {:.4}\n  trades: {}\n  wins: {}\n  losses: {}\n  win rate: {}\n  profit factor: {}\n\n",
                metrics.initial_cash,
                metrics.final_equity,
                metrics.total_return,
                metrics.net_pnl,
                metrics.max_drawdown,
                metrics.trades,
                metrics.wins,
                metrics.losses,
                metrics
                    .win_rate
                    .map(|value| format!("{value:.4}"))
                    .unwrap_or_else(|| "unavailable".to_owned()),
                metrics
                    .profit_factor
                    .map(|value| format!("{value:.4}"))
                    .unwrap_or_else(|| "unavailable".to_owned()),
            ));
        } else {
            let note = report
                .note
                .as_deref()
                .or(email.metrics_note)
                .unwrap_or("the report carries no metrics");
            body.push_str(&format!("Portfolio metrics: unavailable ({note})\n\n"));
        }
    } else {
        let note = email.metrics_note.unwrap_or("the report is unavailable");
        body.push_str(&format!("Portfolio metrics: unavailable ({note})\n\n"));
    }
    if let Some(note) = email.attachment_note {
        body.push_str(note);
        body.push_str("\n\n");
    }
    body.push_str(&format!(
        "Open the run:\n{link}\n\nThe run record remains the canonical copy; this email is a convenience copy.\n"
    ));
    MailMessage {
        to: to.to_owned(),
        subject: format!("QuantRule run {run_id} {status}"),
        text: body,
        attachments: email.attachments.to_vec(),
    }
}

/// Render a result email for one recorded research decision.
#[must_use]
pub fn research_message(
    public_url: &str,
    to: &str,
    improvement_id: &str,
    profile: &str,
    decision: &str,
) -> MailMessage {
    let link = format!("{public_url}/#/research/{improvement_id}");
    MailMessage::text(
        to,
        format!("QuantRule research {improvement_id} {decision}"),
        format!(
            "QuantRule research decision recorded.\n\nImprovement: {improvement_id}\nProfile: {profile}\nDecision: {decision}\n\nOpen the record:\n{link}\n\nThe research record remains the canonical copy; this email is a convenience copy.\n"
        ),
    )
}

/// Render a result email for one terminal run.
#[must_use]
pub fn run_message(
    public_url: &str,
    to: &str,
    run_id: &str,
    status: &str,
    profile: &str,
    digest: Option<&str>,
) -> MailMessage {
    let link = format!("{public_url}/runs/{run_id}");
    MailMessage::text(
        to,
        format!("QuantRule run {run_id} {status}"),
        format!(
            "QuantRule run {run_id} is {status}.\n\nProfile: {profile}\nDigest: {}\n\nOpen the run:\n{link}\n\nThe run record remains the canonical copy; this email is a convenience copy.\n",
            digest.unwrap_or("unavailable")
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_login_email_carries_stable_labels() {
        let message = login_message(
            "http://localhost:8081",
            "alice@quantrule.test",
            "qrl_example",
            "ABCDEFGH",
        );
        assert!(
            message
                .text
                .contains("Link: http://localhost:8081/auth#token=qrl_example")
        );
        assert!(message.text.contains("Code: ABCD-EFGH"));
        assert_eq!(message.subject, "Sign in to QuantRule");
    }

    #[test]
    fn a_result_email_carries_the_config_and_artifact_attachments() {
        let attachments = vec![
            MailAttachment {
                name: "config/run.json".to_owned(),
                content_type: "application/json".to_owned(),
                bytes: br#"{"model_id":"model:price-core@2026-12-12"}"#.to_vec(),
            },
            MailAttachment {
                name: "results.json".to_owned(),
                content_type: "application/json".to_owned(),
                bytes: br#"{"trades":0}"#.to_vec(),
            },
        ];
        let message = run_result_message(&RunEmail {
            public_url: "http://localhost:8081",
            to: "alice@quantrule.test",
            run_id: "run-1",
            status: "succeeded",
            profile: "alice",
            config_hash: "cfg",
            data_version: "data",
            digest: Some("digest"),
            report: None,
            metrics_note: Some("the report record was not found"),
            attachments: &attachments,
            attachment_note: Some("1 artifact did not fit"),
        });
        assert_eq!(message.attachments, attachments);
        assert!(message.text.contains("1 artifact did not fit"));
        assert_eq!(message.to, "alice@quantrule.test");
    }

    #[tokio::test]
    async fn a_memory_mailer_records_messages() {
        let mailer = MemoryMailer::default();
        mailer
            .send(login_message(
                "http://localhost",
                "a@b.test",
                "t",
                "ABCDEFGH",
            ))
            .await
            .expect("send");
        assert_eq!(mailer.messages().len(), 1);
        assert_eq!(mailer.last().expect("last").to, "a@b.test");
    }

    #[test]
    fn plaintext_smtp_accepts_ipv6_loopback_and_rejects_remote_hosts() {
        let (host, port) = parse_smtp_authority("[::1]:25", 25).expect("ipv6 authority");
        assert_eq!(host, "[::1]");
        assert_eq!(port, 25);
        assert!(plaintext_smtp_permitted(&host, false));
        let mailer = SmtpMailer::new("smtp://[::1]:25".to_owned(), "a@b.test".to_owned());
        assert!(mailer.transport().is_ok());

        let (remote, port) =
            parse_smtp_authority("[2001:db8::1]:2525", 25).expect("remote ipv6 authority");
        assert_eq!(port, 2525);
        assert!(!plaintext_smtp_permitted(&remote, false));
        assert!(plaintext_smtp_permitted(&remote, true));
        let (loopback, port) = parse_smtp_authority("[::1]", 25).expect("bare ipv6 authority");
        assert_eq!(loopback, "[::1]");
        assert_eq!(port, 25);
    }
}

#[tokio::test]
async fn a_file_mailer_continues_after_a_restart() {
    let directory = std::env::temp_dir().join(format!(
        "qr-file-mailer-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    let first = FileMailer::new(directory.clone(), "quantrule@example.test".to_owned());
    first
        .send(login_message(
            "http://localhost",
            "a@b.test",
            "token-one",
            "ABCDEFGH",
        ))
        .await
        .expect("the first send");
    assert_eq!(std::fs::read_dir(&directory).expect("dir").count(), 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let directory_mode = std::fs::metadata(&directory)
            .expect("directory metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(
            directory_mode, 0o700,
            "the mail directory must be owner-only"
        );
        let file = std::fs::read_dir(&directory)
            .expect("dir")
            .flatten()
            .next()
            .expect("one message file")
            .path();
        let file_mode = std::fs::metadata(&file)
            .expect("file metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(file_mode, 0o600, "the mail file must be owner-only");
    }

    let second = FileMailer::new(directory.clone(), "quantrule@example.test".to_owned());
    second
        .send(login_message(
            "http://localhost",
            "a@b.test",
            "token-two",
            "ABCDEFGH",
        ))
        .await
        .expect("the second send");
    assert_eq!(
        std::fs::read_dir(&directory).expect("dir").count(),
        2,
        "a restarted mailer must not overwrite an existing message"
    );
    std::fs::remove_dir_all(&directory).expect("cleanup");
}

#[cfg(unix)]
#[tokio::test]
async fn a_file_mailer_secures_a_preexisting_permissive_directory() {
    use std::os::unix::fs::PermissionsExt;

    let directory = std::env::temp_dir().join(format!(
        "qr-file-mailer-permissive-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&directory).expect("directory");
    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o755))
        .expect("permissive mode");
    let mailer = FileMailer::new(directory.clone(), "quantrule@example.test".to_owned());
    mailer
        .send(login_message(
            "http://localhost",
            "a@b.test",
            "token-one",
            "ABCDEFGH",
        ))
        .await
        .expect("send");
    let mode = std::fs::metadata(&directory)
        .expect("directory metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(
        mode, 0o700,
        "a pre-existing permissive directory is tightened"
    );
    let file = std::fs::read_dir(&directory)
        .expect("dir")
        .flatten()
        .next()
        .expect("one message file")
        .path();
    let file_mode = std::fs::metadata(&file)
        .expect("file metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(file_mode, 0o600, "the mail file is created owner-only");
    std::fs::remove_dir_all(&directory).expect("cleanup");
}

#[tokio::test]
async fn a_file_mailer_reports_a_directory_failure() {
    let path = std::env::temp_dir().join(format!(
        "qr-file-mailer-file-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::write(&path, b"not a directory").expect("fixture");
    let mailer = FileMailer::new(path.clone(), "quantrule@example.test".to_owned());
    let error = mailer
        .send(login_message(
            "http://localhost",
            "a@b.test",
            "token-one",
            "ABCDEFGH",
        ))
        .await
        .expect_err("a file at the mail directory path must fail");
    assert!(
        error
            .to_string()
            .contains("mail directory cannot be created"),
        "{error}"
    );
    let _ = std::fs::remove_file(&path);
}
