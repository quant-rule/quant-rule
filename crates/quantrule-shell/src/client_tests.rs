use std::sync::atomic::{AtomicU64, Ordering};

use super::{
    DOWNLOAD_TIMEOUT, REQUEST_TIMEOUT, create_part_file, encode, load_ca, post_deadline, retry,
    validate_base_url, write_verified_stream,
};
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
fn long_routes_use_the_transfer_deadline() {
    assert_eq!(post_deadline("/signals"), retry::REQUEST_DEADLINE);
    assert_eq!(
        post_deadline("/api/v1/catalog/datasets"),
        retry::REQUEST_DEADLINE
    );
    assert_eq!(
        post_deadline("/catalog/configs?x=1"),
        retry::REQUEST_DEADLINE
    );
    assert_eq!(post_deadline("/catalog/packs"), retry::REQUEST_DEADLINE);
    assert_eq!(post_deadline("/runs"), REQUEST_TIMEOUT);
    assert_eq!(post_deadline("/profiles"), REQUEST_TIMEOUT);
}

#[test]
fn downloads_use_the_transfer_deadline() {
    assert_eq!(DOWNLOAD_TIMEOUT, retry::REQUEST_DEADLINE);
}

#[cfg(unix)]
#[test]
fn artifact_part_files_are_unique_and_never_follow_a_symlink() {
    let directory = temp_dir();
    let victim = directory.join("victim");
    std::fs::write(&victim, b"original").expect("victim");
    // The former fixed path and the first would-be candidate are symlinks to
    // the victim; neither may be opened or replaced.
    for name in [
        ".results.json.part".to_owned(),
        format!(".results.json.part-{}-0", std::process::id()),
    ] {
        std::os::unix::fs::symlink(&victim, directory.join(name)).expect("symlink");
    }

    let (first_path, _first) = create_part_file(&directory, "results.json").expect("first part");
    let (second_path, _second) = create_part_file(&directory, "results.json").expect("second part");
    assert_ne!(first_path, second_path, "concurrent parts must be distinct");
    assert!(
        first_path
            .file_name()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|name| name.starts_with(".results.json.part-")),
        "{}",
        first_path.display()
    );
    assert_eq!(std::fs::read(&victim).expect("victim"), b"original");
    assert!(
        !std::fs::symlink_metadata(&first_path)
            .expect("metadata")
            .is_symlink()
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_streamed_signal_at_the_cap_is_written_and_verified() {
    let directory = temp_dir();
    let target = directory.join("signal.json");
    let bytes = b"12345678";
    let expected = Digest::sha256(bytes);
    let written = write_verified_stream(&mut Cursor::new(bytes), &target, 8, &expected, "signal")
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
