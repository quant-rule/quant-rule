//! Tests for the Rust test scanner.

use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

fn fixture(name: &str, files: &[(&str, &str)]) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-rust-tests-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    for (path, body) in files {
        let full = root.join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("tree");
        }
        fs::write(full, body).expect("fixture");
    }
    root
}

#[test]
fn helpers_after_or_inside_a_test_are_not_tests() {
    let root = fixture(
        "helpers",
        &[(
            "crates/demo/src/lib.rs",
            r#"
#[test]
fn real_test() {
fn nested_helper() {}
}

fn plain_helper() {}
"#,
        )],
    );
    let index = TestIndex::load(&root);
    assert!(index.contains("real_test"), "{:?}", index.tests);
    assert!(!index.contains("nested_helper"));
    assert!(!index.contains("plain_helper"));
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn async_tokio_and_visibility_tests_are_recognized() {
    let root = fixture(
        "async",
        &[(
            "crates/demo/src/lib.rs",
            r#"
pub mod tests {
#[tokio::test]
pub async fn async_test() {}

#[test]
pub(crate) fn visible_test() {}

pub async fn helper() {}
}
"#,
        )],
    );
    let index = TestIndex::load(&root);
    assert!(index.contains("tests::async_test"), "{:?}", index.tests);
    assert!(index.contains("tests::visible_test"));
    assert!(!index.contains("tests::helper"));
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn qualified_citations_do_not_resolve_to_another_module() {
    let root = fixture(
        "wrong-module",
        &[
            (
                "crates/demo/src/alpha.rs",
                "#[cfg(test)]\nmod tests {\n    #[test]\n    fn shared() {}\n}\n",
            ),
            (
                "crates/demo/src/beta.rs",
                "#[cfg(test)]\nmod tests {\n    #[test]\n    fn shared() {}\n}\n",
            ),
        ],
    );
    let index = TestIndex::load(&root);
    assert!(index.contains("alpha::tests::shared"), "{:?}", index.tests);
    assert!(index.contains("beta::tests::shared"));
    assert!(!index.contains("gamma::tests::shared"));
    assert!(index.contains("shared"));
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn constant_list_helpers_do_not_count_as_event_observation() {
    let root = fixture(
        "constant-list",
        &[
            (
                "crates/quantrule-model/src/events/codes.rs",
                "pub const SIGNAL_TEST: u64 = 42;\n",
            ),
            (
                "crates/demo/tests/events.rs",
                r#"
fn all_test_codes() -> Vec<u64> {
vec![codes::SIGNAL_TEST]
}

#[test]
fn weak_test() {
let codes = all_test_codes();
assert_eq!(codes.len(), 1);
let mut events: Vec<EventRecord> = Vec::new();
events.clear();
}

#[test]
fn observing_test() {
let events: Vec<EventRecord> = Vec::new();
assert!(events.iter().any(|event| event.event_code == codes::SIGNAL_TEST));
}
"#,
            ),
        ],
    );
    let index = TestIndex::load(&root);
    assert!(
        index.event_codes("events::weak_test").is_empty(),
        "{:?}",
        index.event_codes("events::weak_test")
    );
    assert!(index.event_codes("events::observing_test").contains(&42));
    fs::remove_dir_all(&root).expect("cleanup");
}
