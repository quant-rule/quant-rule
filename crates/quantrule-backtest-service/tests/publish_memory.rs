//! Artifact publishing streams one file at a time.
//!
//! The non-ignored test proves the upload path never hands the store a
//! concatenation of the bundle: each `put` is one artifact. The ignored test is
//! the peak-RSS benchmark; run it alone with
//! `cargo test -p quantrule-backtest-service --test publish_memory -- --ignored`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use quantrule_backtest_service::backtest::worker::publish_artifacts;
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, StoreError};

#[derive(Clone, Default)]
struct CountingStore {
    inner: MemoryObjects,
    largest: Arc<Mutex<usize>>,
    puts: Arc<AtomicUsize>,
}

impl ObjectStore for CountingStore {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        {
            let mut largest = self.largest.lock().expect("the counter lock");
            *largest = (*largest).max(bytes.len());
        }
        self.puts.fetch_add(1, Ordering::SeqCst);
        self.inner.put(key, bytes)
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        self.inner.get(key)
    }

    fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
        self.inner.exists(key)
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        self.inner.delete(key)
    }
}

/// A store that counts uploads and drops the bytes, so the benchmark measures
/// the publisher rather than the fake's own retention.
#[derive(Clone, Default)]
struct SinkStore {
    largest: Arc<Mutex<usize>>,
    puts: Arc<AtomicUsize>,
}

impl ObjectStore for SinkStore {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, _key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        {
            let mut largest = self.largest.lock().expect("the counter lock");
            *largest = (*largest).max(bytes.len());
        }
        self.puts.fetch_add(1, Ordering::SeqCst);
        drop(bytes);
        Box::pin(async { Ok(()) })
    }

    fn get(&self, _key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        Box::pin(async { Err(StoreError::missing("the sink stores nothing")) })
    }

    fn exists(&self, _key: &str) -> BoxFuture<Result<bool, StoreError>> {
        Box::pin(async { Ok(false) })
    }

    fn delete(&self, _key: &str) -> BoxFuture<Result<(), StoreError>> {
        Box::pin(async { Ok(()) })
    }
}

fn bundle(root: &PathBuf, files: usize, size: usize) {
    std::fs::create_dir_all(root).expect("the bundle directory");
    for index in 0..files {
        // A distinct first byte keeps every artifact's content address unique
        // while every file stays the same size.
        let mut bytes = vec![b'x'; size];
        bytes[0] = b'0' + u8::try_from(index).expect("fewer than ten files");
        std::fs::write(root.join(format!("artifact-{index}.csv")), bytes).expect("the artifact");
    }
}

fn rss_kib(field: &str) -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        (parts.next()?.trim_end_matches(':') == field)
            .then(|| parts.next()?.parse::<u64>().ok())
            .flatten()
    })
}

fn temp_root(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    std::env::temp_dir().join(format!(
        "quantrule-publish-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}

#[tokio::test]
async fn the_publish_walk_streams_one_file_at_a_time() {
    let root = temp_root("stream");
    let _cleanup = Cleanup(root.clone());
    bundle(&root, 4, 1_048_576);
    let store = CountingStore::default();
    let objects: Arc<dyn ObjectStore> = Arc::new(store.clone());
    let artifacts = publish_artifacts(&objects, &root).await.expect("publish");
    assert_eq!(artifacts.len(), 4);
    assert_eq!(store.puts.load(Ordering::SeqCst), 4);
    assert_eq!(
        *store.largest.lock().expect("largest"),
        1_048_576,
        "one put carried more than one artifact"
    );
}

#[tokio::test]
#[ignore = "manual peak-RSS benchmark; run alone"]
async fn the_peak_rss_benchmark_reports_one_file_in_flight() {
    let root = temp_root("rss");
    let _cleanup = Cleanup(root.clone());
    let file_size = 8 * 1024 * 1024;
    bundle(&root, 8, file_size);
    let before = rss_kib("VmHWM").expect("Linux VmHWM");
    let store = SinkStore::default();
    let objects: Arc<dyn ObjectStore> = Arc::new(store.clone());
    let artifacts = publish_artifacts(&objects, &root).await.expect("publish");
    let after = rss_kib("VmHWM").expect("Linux VmHWM");
    let growth = after.saturating_sub(before);
    eprintln!(
        "publish peak RSS: before={before} KiB after={after} KiB growth={growth} KiB for {} files of {} MiB",
        artifacts.len(),
        file_size / (1024 * 1024)
    );
    assert_eq!(artifacts.len(), 8);
    assert_eq!(store.puts.load(Ordering::SeqCst), 8);
    assert!(
        growth < 4 * file_size as u64 / 1024,
        "publishing retained the bundle: growth {growth} KiB"
    );
}

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
