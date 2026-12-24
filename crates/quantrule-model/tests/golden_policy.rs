//! Golden-fixture regeneration policy.
//!
//! A checked-in fixture is a regression lock, not an oracle. Regenerating one
//! must be a deliberate, explicit action (`cargo test -- --ignored`), never a
//! normal test run. Every `regenerate_*` fixture writer in the model test suite
//! therefore has to carry an `#[ignore]` attribute, and independent formula or
//! availability assertions must be changed and passing before a fixture is
//! regenerated.

use std::fs;
use std::path::PathBuf;

#[test]
fn fixture_regenerators_are_ignored_by_default() {
    let tests = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut checked = 0_usize;
    let mut entries: Vec<_> = fs::read_dir(&tests)
        .expect("the model tests directory is readable")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .collect();
    entries.sort();
    for path in entries {
        let source = fs::read_to_string(&path).expect("a test source is readable");
        let lines: Vec<&str> = source.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            if !trimmed.starts_with("fn regenerate_") {
                continue;
            }
            checked += 1;
            let ignored = lines[..index]
                .iter()
                .rev()
                .take(6)
                .any(|candidate| candidate.trim_start().starts_with("#[ignore"));
            assert!(
                ignored,
                "{}:{} regenerates a fixture without #[ignore]",
                path.display(),
                index + 1
            );
        }
    }
    assert!(
        checked >= 6,
        "expected the known model fixture regenerators, found {checked}"
    );
}

#[test]
fn fixture_regenerators_reference_checked_in_fixtures() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixtures = root.join("tests/fixtures");
    let names: Vec<String> = fs::read_dir(&fixtures)
        .expect("the fixtures directory is readable")
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    assert!(!names.is_empty(), "the fixtures directory is empty");
    for name in names {
        assert!(
            name.ends_with(".csv") || name.ends_with(".txt"),
            "unexpected fixture format {name}"
        );
    }
}
