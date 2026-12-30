//! Bounded request-body spooling.
//!
//! A dataset upload is never collected into one buffer. Each chunk is written
//! to a private temporary file as it arrives, and the cap is enforced before a
//! write, so a producer that outlives the limit is refused without reading the
//! rest of the body into memory. The file is removed when the request ends.
//!
//! The ingest step then reads that file one line at a time and builds the
//! canonical object bytes in place. The canonical copy is the one object-store
//! payload; the source text and the candle vector are not retained.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use axum::body::Body;
use futures_util::StreamExt;
use tokio::io::{AsyncWrite, AsyncWriteExt};

static NEXT: AtomicU64 = AtomicU64::new(1);

/// Why a body could not be spooled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpoolError {
    /// The body exceeded the configured cap.
    TooLarge,
    /// Reading the body failed.
    Read(String),
    /// Writing the temporary file failed.
    Write(String),
}

impl std::fmt::Display for SpoolError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge => formatter.write_str("the upload exceeds the limit"),
            Self::Read(message) => write!(formatter, "the upload could not be read: {message}"),
            Self::Write(message) => write!(formatter, "the upload could not be stored: {message}"),
        }
    }
}

impl std::error::Error for SpoolError {}

/// A spooled upload file, removed when it leaves scope.
#[derive(Debug)]
pub struct Spool {
    directory: PathBuf,
    path: PathBuf,
    bytes: u64,
}

impl Spool {
    /// The private file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// How many bytes were written.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

impl Drop for Spool {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// Create a private directory with an unpredictable name and mode 0700.
///
/// `create_dir` is the atomic `O_EXCL` step: a pre-created file or symlink at
/// the name is refused instead of followed. The mode keeps another local user
/// from reading or replacing the staged bytes on a shared host. The suffix
/// mixes a process-local counter with a `RandomState` seed, so a local user
/// cannot pre-create the next path by predicting the pid and counter.
pub(crate) fn private_directory(parent: &Path, prefix: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(parent)?;
    let counter = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = parent.join(format!(
        "{prefix}-{}-{counter}-{:016x}",
        std::process::id(),
        random_token(counter)
    ));
    create_private_directory(&path)?;
    Ok(path)
}

/// A per-call token seeded from the standard library's randomized hasher state.
fn random_token(counter: u64) -> u64 {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u32(std::process::id());
    hasher.write_u64(counter);
    hasher.finish()
}

fn create_private_directory(path: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

/// Spool one body into a private file under `directory`.
///
/// # Errors
///
/// Returns [`SpoolError::TooLarge`] when the body passes `limit`, and a read or
/// write error when the transport or the filesystem fails.
struct SpoolGuard {
    directory: PathBuf,
    keep: bool,
}

impl Drop for SpoolGuard {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_dir_all(&self.directory);
        }
    }
}

/// Spool one body into a private file under `directory`.
///
/// # Errors
///
/// Returns [`SpoolError::TooLarge`] when the body passes `limit`, and a read or
/// write error when the transport or the filesystem fails.
pub async fn spool(body: Body, limit: u64, directory: &Path) -> Result<Spool, SpoolError> {
    let directory = private_directory(directory, "quantrule-upload")
        .map_err(|error| SpoolError::Write(error.to_string()))?;
    let mut guard = SpoolGuard {
        directory: directory.clone(),
        keep: false,
    };
    let path = directory.join("body");
    let file = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .await
        .map_err(|error| SpoolError::Write(error.to_string()))?;
    let mut file = tokio::io::BufWriter::new(file);
    let bytes = spool_to(body, limit, &mut file).await?;
    file.flush()
        .await
        .map_err(|error| SpoolError::Write(error.to_string()))?;
    guard.keep = true;
    Ok(Spool {
        directory,
        path,
        bytes,
    })
}

/// Write a body's chunks to one writer without buffering the whole body.
///
/// The function is generic so a test can observe that the first chunk reaches
/// the writer before the producer finishes. The limit is checked before each
/// write; an over-limit chunk is not written.
pub async fn spool_to<W>(body: Body, limit: u64, writer: &mut W) -> Result<u64, SpoolError>
where
    W: AsyncWrite + Unpin,
{
    let mut stream = body.into_data_stream();
    let mut written = 0_u64;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| SpoolError::Read(error.to_string()))?;
        let next = written.saturating_add(chunk.len() as u64);
        if next > limit {
            return Err(SpoolError::TooLarge);
        }
        writer
            .write_all(&chunk)
            .await
            .map_err(|error| SpoolError::Write(error.to_string()))?;
        written = next;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use futures_util::stream;
    use tokio::sync::Notify;

    use super::*;

    #[test]
    fn a_pre_created_path_is_refused_and_the_directory_is_private() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let parent = std::env::temp_dir().join(format!(
            "qr-upload-private-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&parent).expect("test directory");
        let target = parent.join("target");
        std::fs::create_dir(&target).expect("target");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&target, parent.join("link")).expect("symlink");
            assert!(create_private_directory(&parent.join("link")).is_err());
            let created = parent.join("created");
            create_private_directory(&created).expect("private directory");
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&created)
                    .expect("created metadata")
                    .permissions()
                    .mode()
                    & 0o777,
                0o700
            );
        }
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn staging_names_are_not_the_predictable_pid_counter_pair() {
        let parent = std::env::temp_dir().join(format!(
            "qr-upload-names-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&parent).expect("test directory");
        let first = private_directory(&parent, "quantrule-upload").expect("first");
        let second = private_directory(&parent, "quantrule-upload").expect("second");
        assert_ne!(first, second);
        let name = first
            .file_name()
            .and_then(|name| name.to_str())
            .expect("name");
        let token = name.rsplit('-').next().expect("token");
        assert_eq!(token.len(), 16, "{name}");
        assert!(token.chars().all(|character| character.is_ascii_hexdigit()));
        assert_ne!(
            first.file_name(),
            second.file_name(),
            "two stagings must not share a name"
        );
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[tokio::test]
    async fn the_first_chunk_is_written_before_the_producer_finishes() {
        let first = Arc::new(Notify::new());
        let writer_first = Arc::clone(&first);
        let producer_first = Arc::clone(&first);

        let chunks = stream::unfold(0_u8, move |state| {
            let producer_first = Arc::clone(&producer_first);
            async move {
                match state {
                    0 => Some((Ok::<_, std::io::Error>(b"first".to_vec()), 1)),
                    1 => {
                        // Do not yield the second chunk until the writer has
                        // written the first one. A body that is collected
                        // before the first write would wait forever here.
                        producer_first.notified().await;
                        Some((Ok(b"second".to_vec()), 2))
                    }
                    _ => None,
                }
            }
        });
        let body = Body::from_stream(chunks);

        let mut writer = Observer {
            bytes: Vec::new(),
            first: writer_first,
        };
        let bytes = spool_to(body, 64, &mut writer).await.expect("spool");
        assert_eq!(bytes, 11);
        assert_eq!(writer.bytes, b"firstsecond");
    }

    #[tokio::test]
    async fn a_body_over_the_cap_is_refused_before_the_rest_is_read() {
        let chunks = stream::iter(vec![
            Ok::<_, std::io::Error>(vec![0_u8; 8]),
            Ok(vec![0_u8; 8]),
        ]);
        let body = Body::from_stream(chunks);
        let mut sink = tokio::io::sink();
        assert_eq!(
            spool_to(body, 10, &mut sink).await,
            Err(SpoolError::TooLarge)
        );
    }

    struct Observer {
        bytes: Vec<u8>,
        first: Arc<Notify>,
    }

    impl AsyncWrite for Observer {
        fn poll_write(
            mut self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
            buf: &[u8],
        ) -> std::task::Poll<std::io::Result<usize>> {
            self.bytes.extend_from_slice(buf);
            self.first.notify_one();
            std::task::Poll::Ready(Ok(buf.len()))
        }

        fn poll_flush(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }

        fn poll_shutdown(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }
    }
}

#[cfg(test)]
mod cleanup_tests {
    use super::spool;
    use axum::body::Body;
    use futures_util::stream;

    #[tokio::test]
    async fn a_refused_spool_leaves_no_temporary_directory() {
        let parent = std::env::temp_dir().join(format!("qr-upload-cleanup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&parent);
        std::fs::create_dir_all(&parent).expect("parent");
        let chunks = stream::iter(vec![
            Ok::<_, std::io::Error>(vec![0_u8; 8]),
            Ok(vec![0_u8; 8]),
        ]);
        let error = spool(Body::from_stream(chunks), 10, &parent)
            .await
            .expect_err("the body is too large");
        assert_eq!(error, super::SpoolError::TooLarge);
        let remaining: Vec<_> = std::fs::read_dir(&parent)
            .expect("read")
            .filter_map(Result::ok)
            .collect();
        assert!(remaining.is_empty(), "left temp entries: {remaining:?}");
        let _ = std::fs::remove_dir_all(&parent);
    }
}
