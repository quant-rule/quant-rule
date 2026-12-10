//! Tests for the release checker.

use super::*;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

fn fixture(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-releases-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("tree");
    root
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("parent");
    }
    fs::write(path, text).expect("write");
}
fn note(path: &Path, tag: &str, date: &str) {
    write(
        path,
        &format!(
            "# {tag} - Test\n\n- Date: {date} (UTC)\n- Tag: `{tag}`\n- Commit: `209530b`\n- Status: Released\n"
        ),
    );
}
fn changelog(release: &str) -> String {
    format!("# Changelog\n\n## [Unreleased]\n\n### Added\n\n- Pending change.\n\n{release}")
}
fn readme(mapping: &str, table: &[&str]) -> String {
    let rows = table
        .iter()
        .map(|tag| format!("| `{tag}` | `abc1234` | `{tag}` |"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "# Releases and Tags\n\n### Renumbering (2026-11-15 and 2026-11-16)\n\n| Current tag | Commit | Was |\n|---|---|---|\n{rows}\n\n<!-- current-tags:start -->\n```json\n{mapping}\n```\n<!-- current-tags:end -->\n\n## 4. Historical tags\n"
    )
}
#[test]
fn a_post_baseline_release_with_changelog_passes() {
    let root = fixture("pass");
    note(
        &root.join("docs/releases/2026-11-07/v0.6.0.md"),
        "v0.6.0",
        "2026-11-07",
    );
    write(
        &root.join("CHANGELOG.md"),
        &changelog("## [0.6.0] - 2026-11-07\n\n### Added\n\n- Release.\n"),
    );
    assert!(check(&root).is_empty(), "{:?}", check(&root));
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_historical_release_is_exempt_from_the_changelog() {
    let root = fixture("historical");
    note(
        &root.join("docs/releases/2026-10-28/v0.2.0.md"),
        "v0.2.0",
        "2026-10-28",
    );
    write(&root.join("CHANGELOG.md"), &changelog(""));
    assert!(check(&root).is_empty(), "{:?}", check(&root));
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_missing_changelog_section_is_reported() {
    let root = fixture("changelog");
    note(
        &root.join("docs/releases/2026-11-07/v0.6.0.md"),
        "v0.6.0",
        "2026-11-07",
    );
    write(&root.join("CHANGELOG.md"), &changelog(""));
    assert!(
        check(&root)
            .iter()
            .any(|d| d.message.contains("no changelog section"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_missing_release_note_is_reported() {
    let root = fixture("note");
    write(
        &root.join("CHANGELOG.md"),
        &changelog("## [0.6.0] - 2026-11-07\n\n### Added\n\n- Release.\n"),
    );
    assert!(
        check(&root)
            .iter()
            .any(|d| d.message.contains("no release note"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_tag_mismatch_is_reported() {
    let root = fixture("tag");
    note(
        &root.join("docs/releases/2026-11-07/v0.6.0.md"),
        "v0.6.1",
        "2026-11-07",
    );
    write(&root.join("CHANGELOG.md"), &changelog(""));
    assert!(
        check(&root)
            .iter()
            .any(|d| d.message.contains("expected v0.6.0"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_bad_release_file_name_is_reported() {
    let root = fixture("name");
    note(
        &root.join("docs/releases/2026-11-07/release.md"),
        "v0.6.0",
        "2026-11-07",
    );
    write(&root.join("CHANGELOG.md"), &changelog(""));
    assert!(
        check(&root)
            .iter()
            .any(|d| d.message.contains("vMAJOR.MINOR.PATCH"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_current_tag_resolves_through_the_map() {
    let root = fixture("resolve");
    let note_path = root.join("docs/releases/2026-10-30/v0.3.0.md");
    note(&note_path, "v0.3.0", "2026-10-30");
    write(
        &root.join("docs/releases/README.md"),
        &readme(r#"{"v0.2.0": "2026-10-30/v0.3.0.md"}"#, &["v0.2.0"]),
    );
    assert_eq!(resolve(&root, "v0.2.0").expect("resolved"), note_path);
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn an_invalid_map_is_reported() {
    let root = fixture("map");
    write(
        &root.join("docs/releases/README.md"),
        &readme(r#"{"v1.0.0": }"#, &[]),
    );
    let mut diagnostics = Vec::new();
    let tags = current_tags(&root, &mut diagnostics);
    assert!(tags.is_empty());
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("not valid JSON"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_current_tag_missing_from_the_map_is_reported() {
    let root = fixture("missing-current-tag");
    write(
        &root.join("docs/releases/README.md"),
        &readme("{}", &["v0.9.9"]),
    );
    let mut diagnostics = Vec::new();
    let _ = current_tags(&root, &mut diagnostics);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("current-tag map is missing v0.9.9")),
        "{diagnostics:?}"
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn an_extra_current_tag_is_reported() {
    let root = fixture("extra-current-tag");
    note(
        &root.join("docs/releases/2026-10-30/v0.9.9.md"),
        "v0.9.9",
        "2026-10-30",
    );
    write(
        &root.join("docs/releases/README.md"),
        &readme(r#"{"v0.9.9": "2026-10-30/v0.9.9.md"}"#, &[]),
    );
    let mut diagnostics = Vec::new();
    let _ = current_tags(&root, &mut diagnostics);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("current-tag map names v0.9.9")),
        "{diagnostics:?}"
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

const DIGEST: &str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn supply_note(tag: &str, date: &str, status: &str, signature: &str) -> String {
    format!(
        "# {tag} - Test\n\n- Date: {date} (UTC)\n- Tag: `{tag}`\n- Status: {status}\n\
             - Image: `ghcr.io/quant-rule/quantrule-platform:{tag}`\n\
             - Image digest: `{DIGEST}`\n\
             - Image signature: {signature}\n\
             - SBOM: `sbom-{tag}.spdx.json sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef`\n\
             - CVE scan: `cve-report-{tag}.json sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef` (0 Critical, 0 High)\n"
    )
}

fn supply_changelog(tag: &str, date: &str) -> String {
    let version = &tag[1..];
    changelog(&format!(
        "## [{version}] - {date}\n\n### Added\n\n- Supply chain.\n"
    ))
}

#[test]
fn a_post_supply_chain_release_with_evidence_passes() {
    let root = fixture("supply-pass");
    write(
        &root.join("docs/releases/2026-11-24/v1.6.0.md"),
        &supply_note(
            "v1.6.0",
            "2026-11-24",
            "Released",
            "cosign sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        ),
    );
    write(
        &root.join("CHANGELOG.md"),
        &supply_changelog("v1.6.0", "2026-11-24"),
    );
    assert!(check(&root).is_empty(), "{:?}", check(&root));
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_supply_chain_release_may_start_pending() {
    let root = fixture("supply-pending");
    write(
        &root.join("docs/releases/2026-11-24/v1.6.0.md"),
        &supply_note("v1.6.0", "2026-11-24", "Prepared", "pending"),
    );
    write(
        &root.join("CHANGELOG.md"),
        &supply_changelog("v1.6.0", "2026-11-24"),
    );
    assert!(check(&root).is_empty(), "{:?}", check(&root));
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_pending_signature_in_a_released_note_is_reported() {
    let root = fixture("supply-pending-final");
    write(
        &root.join("docs/releases/2026-11-24/v1.6.0.md"),
        &supply_note("v1.6.0", "2026-11-24", "Released", "pending"),
    );
    write(
        &root.join("CHANGELOG.md"),
        &supply_changelog("v1.6.0", "2026-11-24"),
    );
    assert!(
        check(&root)
            .iter()
            .any(|d| d.message.contains("pending in a Status: Released"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_missing_supply_chain_field_is_reported() {
    for field in ["- Image signature:", "- SBOM:", "- CVE scan:"] {
        let root = fixture("supply-missing");
        let note = supply_note(
            "v1.6.0",
            "2026-11-24",
            "Released",
            "cosign sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        .lines()
        .filter(|line| !line.starts_with(field))
        .collect::<Vec<_>>()
        .join("\n")
            + "\n";
        write(&root.join("docs/releases/2026-11-24/v1.6.0.md"), &note);
        write(
            &root.join("CHANGELOG.md"),
            &supply_changelog("v1.6.0", "2026-11-24"),
        );
        assert!(
            check(&root)
                .iter()
                .any(|d| d.message.contains(&format!("missing '{field}'"))),
            "{field}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}

#[test]
fn a_malformed_supply_chain_digest_is_reported() {
    let root = fixture("supply-digest");
    let note = supply_note("v1.6.0", "2026-11-24", "Released", "cosign sha256:abc");
    write(&root.join("docs/releases/2026-11-24/v1.6.0.md"), &note);
    write(
        &root.join("CHANGELOG.md"),
        &supply_changelog("v1.6.0", "2026-11-24"),
    );
    assert!(
        check(&root)
            .iter()
            .any(|d| d.message.contains("image signature must name cosign"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_historical_note_without_supply_chain_fields_passes() {
    let root = fixture("supply-historical");
    write(
        &root.join("docs/releases/2026-11-21/v1.5.2.md"),
        &format!(
            "# v1.5.2 - Historical\n\n- Date: 2026-11-21 (UTC)\n- Tag: `v1.5.2`\n\
                 - Status: Released\n- Image: `ghcr.io/quant-rule/quantrule-platform`, digest `{DIGEST}`\n"
        ),
    );
    write(
        &root.join("CHANGELOG.md"),
        &supply_changelog("v1.5.2", "2026-11-21"),
    );
    assert!(check(&root).is_empty(), "{:?}", check(&root));
    fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_missing_renumbering_table_is_reported() {
    let root = fixture("renumbering");
    note(
        &root.join("docs/releases/2026-11-07/v0.6.0.md"),
        "v0.6.0",
        "2026-11-07",
    );
    write(
        &root.join("CHANGELOG.md"),
        &changelog("## [0.6.0] - 2026-11-07\n\n### Added\n\n- Release.\n"),
    );
    let text = readme(r#"{"v0.6.0":"2026-11-07/v0.6.0.md"}"#, &[])
        .replace("### Renumbering (2026-11-15 and 2026-11-16)", "");
    write(&root.join("docs/releases/README.md"), &text);
    assert!(
        check(&root)
            .iter()
            .any(|d| d.message.contains("renumbering table is missing"))
    );
    fs::remove_dir_all(&root).expect("cleanup");
}
