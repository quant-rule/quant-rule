//! Temporary-directory retention helpers for the service entry points.

use std::collections::hash_map::RandomState;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

static NEXT: AtomicU64 = AtomicU64::new(1);

/// How many names the helper tries before giving up on a collision.
const CREATE_ATTEMPTS: u32 = 16;

/// Create a private directory with mode 0700 under `parent`.
///
/// `create_dir` is the atomic `O_EXCL` step: a pre-created file or symlink at
/// the generated name is refused instead of followed. The suffix mixes a
/// process-local counter with a `RandomState` token, so a local user cannot
/// predict and pre-create the next path. An existing collision is retried a
/// bounded number of times.
///
/// # Errors
///
/// Returns the parent-creation or directory-creation error.
pub fn private_directory(parent: &Path, prefix: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(parent)?;
    let mut last_collision = None;
    for _ in 0..CREATE_ATTEMPTS {
        let counter = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!(
            "{prefix}-{}-{counter}-{:016x}",
            std::process::id(),
            random_token(counter)
        ));
        match create_private_directory(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                last_collision = Some(error);
            }
            Err(error) => return Err(error),
        }
    }
    Err(last_collision.unwrap_or_else(|| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "the private staging directory name collided repeatedly",
        )
    }))
}

/// A per-call token seeded from the standard library's randomized hasher state.
fn random_token(counter: u64) -> u64 {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u32(std::process::id());
    hasher.write_u64(counter);
    hasher.finish()
}

/// Create exactly one private directory at `path`.
///
/// `create_dir` is the atomic `O_EXCL` step: a pre-created file or symlink is
/// refused instead of followed. The helper is separate from the generated name
/// so a test can prove the refusal at a fixed path.
fn create_private_directory(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

/// Create a new file with mode 0600 and refuse an existing path.
///
/// # Errors
///
/// Returns the creation error; `AlreadyExists` means the path was pre-created.
pub fn private_file(path: &Path) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

/// Remove stale private directories under `root` whose name starts with
/// `prefix` and whose modification time is older than `max_age`.
///
/// The service calls this once at startup. A staged model bundle is removed by
/// its executor guard on every ordinary exit, but a `SIGKILL` cannot run
/// `Drop`; this sweep reclaims those directories on the next start. A directory
/// younger than `max_age` is left alone, so a second process on the same host
/// does not lose an in-flight stage.
///
/// `now` is passed in rather than read here, so a test can prove the age rule
/// without a clock or a sleep.
///
/// # Errors
///
/// Returns the first directory read or removal error. A missing `root` is not an
/// error; it means there is nothing to sweep. An entry that cannot be inspected
/// is skipped.
pub fn sweep_stale_directories(
    root: &Path,
    prefix: &str,
    max_age: Duration,
    now: SystemTime,
) -> io::Result<usize> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if !name.starts_with(prefix) {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let modified = metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let age = now.duration_since(modified).unwrap_or_default();
        if age < max_age {
            continue;
        }
        match fs::remove_dir_all(entry.path()) {
            Ok(()) => removed += 1,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, SystemTime};

    use super::sweep_stale_directories;

    static NEXT: AtomicU64 = AtomicU64::new(1);

    fn root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "quantrule-temp-sweep-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("the fixture root");
        path
    }

    fn set_modified(path: &std::path::Path, modified: SystemTime) {
        let file = fs::File::open(path).expect("the directory opens");
        file.set_modified(modified).expect("the mtime is set");
    }

    #[test]
    fn a_private_directory_and_file_use_owner_only_modes() {
        let root = root("private");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let directory = super::private_directory(&root, "staging").expect("directory");
            let mode = fs::metadata(&directory)
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o700);

            let path = directory.join("file");
            let mut file = super::private_file(&path).expect("file");
            std::io::Write::write_all(&mut file, b"bytes").expect("write");
            let mode = fs::metadata(&path).expect("metadata").permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
            assert!(
                super::private_file(&path).is_err(),
                "a second create must not follow or replace the first file"
            );
        }
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_precreated_symlink_is_not_followed_by_a_private_create() {
        let root = root("symlink");
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;

            let target_directory = root.join("target-directory");
            fs::create_dir_all(&target_directory).expect("target directory");
            let directory_link = root.join("directory-link");
            symlink(&target_directory, &directory_link).expect("directory symlink");
            let error = super::create_private_directory(&directory_link)
                .expect_err("a pre-created directory symlink is refused");
            assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
            assert!(target_directory.exists(), "the symlink target is untouched");

            let target_file = root.join("target-file");
            fs::write(&target_file, b"keep").expect("target file");
            let file_link = root.join("file-link");
            symlink(&target_file, &file_link).expect("file symlink");
            let error =
                super::private_file(&file_link).expect_err("a pre-created file symlink is refused");
            assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
            assert_eq!(fs::read(&target_file).expect("target file"), b"keep");
        }
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_precreated_predictable_path_does_not_block_a_private_directory() {
        let root = root("predictable");
        let next = super::NEXT.load(Ordering::Relaxed);
        let predicted = root.join(format!("staging-{}-{}", std::process::id(), next));
        fs::create_dir_all(&predicted).expect("the pre-created predicted path");
        let directory = super::private_directory(&root, "staging")
            .expect("the randomized helper must not use the predictable path");
        assert_ne!(directory, predicted);
        let name = directory
            .file_name()
            .and_then(|name| name.to_str())
            .expect("the directory name");
        let token = name.rsplit('-').next().expect("the random token");
        assert_eq!(token.len(), 16, "{name}");
        assert!(token.chars().all(|character| character.is_ascii_hexdigit()));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn an_old_prefixed_directory_is_removed_and_a_new_one_is_kept() {
        let root = root("age");
        let old = root.join("quantrule-stage-model-old");
        let new = root.join("quantrule-stage-model-new");
        fs::create_dir_all(&old).expect("old");
        fs::create_dir_all(&new).expect("new");
        let now = SystemTime::now();
        set_modified(&old, now - Duration::from_secs(7_200));
        set_modified(&new, now);
        let removed = sweep_stale_directories(
            &root,
            "quantrule-stage-model-",
            Duration::from_secs(3_600),
            now,
        )
        .expect("sweep");
        assert_eq!(removed, 1);
        assert!(!old.exists());
        assert!(new.exists());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_different_prefix_and_a_file_are_left_alone() {
        let root = root("prefix");
        let other = root.join("another-prefix-old");
        let file = root.join("quantrule-stage-model-file");
        fs::create_dir_all(&other).expect("other");
        fs::write(&file, b"not a directory").expect("file");
        let now = SystemTime::now();
        set_modified(&other, now - Duration::from_secs(7_200));
        let removed = sweep_stale_directories(
            &root,
            "quantrule-stage-model-",
            Duration::from_secs(3_600),
            now,
        )
        .expect("sweep");
        assert_eq!(removed, 0);
        assert!(other.exists());
        assert!(file.exists());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_root_is_not_an_error() {
        let root = std::env::temp_dir().join(format!(
            "quantrule-temp-sweep-missing-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let removed = sweep_stale_directories(
            &root,
            "quantrule-stage-model-",
            Duration::from_secs(3_600),
            SystemTime::now(),
        )
        .expect("missing root");
        assert_eq!(removed, 0);
    }
}
