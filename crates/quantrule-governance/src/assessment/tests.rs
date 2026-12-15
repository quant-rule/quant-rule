use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

fn temp_root(name: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "qr-assessment-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("temp root");
    root
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .expect("git");
    assert!(
        output.status.success(),
        "git {:?}: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn fixture() -> (PathBuf, String) {
    let root = temp_root("fixture");
    fs::write(root.join("a.md"), "# A\n\nEvidence: alpha.\n").expect("a");
    fs::create_dir_all(root.join("src")).expect("src");
    fs::write(root.join("src/lib.rs"), "pub fn x() -> i32 { 1 }\n").expect("lib");
    fs::write(
        root.join("briefing.md"),
        "# Brief\n\n## Evidence\n\nAlpha.\n",
    )
    .expect("briefing");
    git(&root, &["init", "-q"]);
    git(&root, &["config", "user.email", "test@example.test"]);
    git(&root, &["config", "user.name", "Test"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    let output = Command::new("git")
        .current_dir(&root)
        .args(["rev-parse", "HEAD"])
        .output()
        .expect("rev-parse");
    let commit = String::from_utf8(output.stdout)
        .expect("utf8")
        .trim()
        .to_owned();
    let manifest = serde_json::json!({
        "schema": "quantrule.assessment/v1",
        "id": "ASSESS-2026-12-14-01",
        "date": "2026-12-14",
        "status": "draft",
        "audience": "quant",
        "subject": "model:price-core@2026-12-13",
        "title": "Fixture Dossier",
        "briefing": "briefing.md",
        "snapshot": {"commit": commit, "release": "v2.0.7"},
        "parts": [
            {"title": "Part I — Product", "files": ["a.md"]},
            {"title": "Part II — Evidence", "files": ["src/lib.rs"]}
        ],
        "excluded": [{"path": "data/sources", "reason": "raw candle sources"}],
        "outputs": {
            "md": "out/ASSESS-2026-12-14-01.md",
            "pdf": "out/ASSESS-2026-12-14-01.pdf"
        }
    });
    fs::write(
        root.join("manifest.json"),
        serde_json::to_string_pretty(&manifest).expect("json"),
    )
    .expect("manifest");
    (root, commit)
}

#[test]
fn manifest_rejects_bad_id_and_bad_paths() {
    assert!(manifest::validate_id("ASSESS-2026-12-14-01").is_ok());
    assert!(manifest::validate_id("ASSESS-2026-12-14-1").is_err());
    assert!(manifest::validate_path("../escape.md").is_err());
    assert!(manifest::validate_path("/tmp/escape.md").is_err());
    assert!(manifest::reject_sensitive("secrets/key").is_err());
    assert!(manifest::reject_sensitive("data/sources/x.csv").is_err());
    assert!(manifest::reject_sensitive("src/lib.rs").is_ok());
}

#[test]
fn markdown_renders_evidence_tables_and_code() {
    let html = markdown::to_html(
        "# Title\n\n## Evidence\n\n| A | B |\n|---|---|\n| 1 | **2** |\n\n```rust\nfn x() {}\n```\n",
    );
    assert!(html.contains("<h1>Title</h1>"));
    assert!(html.contains("<table>"));
    assert!(html.contains("<strong>2</strong>"));
    assert!(html.contains("<pre class=\"code\">"));
}

#[test]
fn build_reads_the_snapshot_not_the_working_tree() {
    let (root, _) = fixture();
    fs::write(root.join("a.md"), "working tree changed\n").expect("dirty");
    let args = vec![
        "build".to_owned(),
        "--root".to_owned(),
        root.display().to_string(),
        "--manifest".to_owned(),
        "manifest.json".to_owned(),
        "--md-only".to_owned(),
    ];
    run(&args).expect("build");
    let dossier = fs::read_to_string(root.join("out/ASSESS-2026-12-14-01.md")).expect("dossier");
    assert!(dossier.contains("## FILE: a.md"));
    assert!(dossier.contains("# A"));
    assert!(!dossier.contains("working tree changed"));
    assert!(dossier.contains("## FILE: src/lib.rs"));
    assert!(dossier.contains("Part II — Evidence"));
    assert!(dossier.contains("data/sources"));
}

#[test]
fn build_refuses_a_missing_snapshot_file() {
    let (root, _) = fixture();
    let path = root.join("manifest.json");
    let mut document: Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("parse");
    document["parts"][0]["files"] = serde_json::json!(["missing.md"]);
    fs::write(&path, serde_json::to_string(&document).expect("json")).expect("write");
    let args = vec![
        "build".to_owned(),
        "--root".to_owned(),
        root.display().to_string(),
        "--manifest".to_owned(),
        "manifest.json".to_owned(),
        "--md-only".to_owned(),
    ];
    let error = run(&args).expect_err("missing file");
    assert!(error.contains("missing"));
}

#[test]
fn build_refuses_an_excluded_path() {
    let (root, _) = fixture();
    let path = root.join("manifest.json");
    let mut document: Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("parse");
    document["parts"][1]["files"] = serde_json::json!(["data/sources/x.csv"]);
    fs::write(&path, serde_json::to_string(&document).expect("json")).expect("write");
    let args = vec![
        "build".to_owned(),
        "--root".to_owned(),
        root.display().to_string(),
        "--manifest".to_owned(),
        "manifest.json".to_owned(),
        "--md-only".to_owned(),
    ];
    let error = run(&args).expect_err("excluded path");
    assert!(error.contains("excluded"));
}

#[test]
fn manifest_rejects_bad_date_and_malformed_exclusions() {
    let (root, _) = fixture();
    let path = root.join("manifest.json");
    let original: Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("parse");
    for mutate in [
        |document: &mut Value| document["date"] = Value::String("2026-12-13".to_owned()),
        |document: &mut Value| document["date"] = Value::String("2026-13-14".to_owned()),
        |document: &mut Value| document["excluded"] = serde_json::json!(["not-an-object"]),
        |document: &mut Value| {
            document["excluded"] = serde_json::json!([{"path": "data/sources"}]);
        },
    ] {
        let mut document = original.clone();
        mutate(&mut document);
        assert!(manifest::parse(&document).is_err());
    }
    let mut document = original;
    document["parts"][0]["files"] = serde_json::json!(["secrets/key"]);
    assert!(manifest::parse(&document).is_err());
}

#[test]
fn markdown_renders_blockquotes_and_keeps_code_links_intact() {
    let html = markdown::to_html("> quoted **text**\n");
    assert!(html.contains("<blockquote>quoted <strong>text</strong></blockquote>"));
    let manifest = manifest::parse(&serde_json::json!({
        "schema": "quantrule.assessment/v1",
        "id": "ASSESS-2026-12-14-01",
        "date": "2026-12-14",
        "status": "draft",
        "audience": "quant",
        "subject": "fixture",
        "title": "Fixture",
        "briefing": "docs/assessments/2026-12-14/dossier/ASSESS-2026-12-14-01.briefing.md",
        "snapshot": {"commit": "0000000000000000000000000000000000000000"},
        "parts": [{"title": "Part I — Evidence", "files": ["a.md"]}],
        "excluded": [],
        "outputs": {
            "md": "docs/assessments/2026-12-14/dossier/ASSESS-2026-12-14-01.md",
            "pdf": "docs/assessments/2026-12-14/dossier/ASSESS-2026-12-14-01.pdf"
        }
    }))
    .expect("manifest");
    let included = markdown::Included {
        path: "a.md".to_owned(),
        bytes: 1,
        sha256: "0".repeat(64),
        text: "Read [docs](docs/a.md) and [web](https://example.test).\n\n```md\n[code](missing.md)\n```\n\nUse `[inline](missing.md)` here.\n".to_owned(),
    };
    let parts = [markdown::ResolvedPart {
        part: &manifest.parts[0],
        files: vec![included],
    }];
    let dossier = markdown::compose(&manifest, "Brief", &"0".repeat(64), &parts);
    assert!(dossier.contains("Read docs and web (https://example.test)."));
    assert!(dossier.contains("[code](missing.md)"));
    assert!(dossier.contains("`[inline](missing.md)`"));
}

#[test]
fn build_is_deterministic_and_md_only_skips_pdf() {
    let (root, _) = fixture();
    let args = vec![
        "build".to_owned(),
        "--root".to_owned(),
        root.display().to_string(),
        "--manifest".to_owned(),
        "manifest.json".to_owned(),
        "--md-only".to_owned(),
    ];
    run(&args).expect("first build");
    let first = fs::read_to_string(root.join("out/ASSESS-2026-12-14-01.md")).expect("dossier");
    let manifest_path = root.join("manifest.json");
    let first_manifest: Value =
        serde_json::from_str(&fs::read_to_string(&manifest_path).expect("read")).expect("parse");
    assert!(!first_manifest["build"]["pdf_sha256"].is_string());
    assert!(!root.join("out/ASSESS-2026-12-14-01.pdf").exists());
    run(&args).expect("second build");
    let second = fs::read_to_string(root.join("out/ASSESS-2026-12-14-01.md")).expect("dossier");
    assert_eq!(first, second);
    let second_manifest: Value =
        serde_json::from_str(&fs::read_to_string(&manifest_path).expect("read")).expect("parse");
    assert_eq!(
        first_manifest["build"]["md_sha256"],
        second_manifest["build"]["md_sha256"]
    );
    assert_eq!(second_manifest["build"]["included_files"], 2);
}

#[test]
fn build_refuses_a_binary_file_and_a_missing_commit() {
    let (root, _) = fixture();
    fs::write(root.join("binary.bin"), [0u8, 1, 2]).expect("binary");
    git(&root, &["add", "binary.bin"]);
    git(&root, &["commit", "-q", "-m", "binary"]);
    let path = root.join("manifest.json");
    let mut document: Value =
        serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("parse");
    document["snapshot"]["commit"] = serde_json::json!(
        String::from_utf8(
            Command::new("git")
                .current_dir(&root)
                .args(["rev-parse", "HEAD"])
                .output()
                .expect("rev-parse")
                .stdout
        )
        .expect("utf8")
        .trim()
    );
    document["parts"][1]["files"] = serde_json::json!(["binary.bin"]);
    fs::write(&path, serde_json::to_string(&document).expect("json")).expect("write");
    let args = vec![
        "build".to_owned(),
        "--root".to_owned(),
        root.display().to_string(),
        "--manifest".to_owned(),
        "manifest.json".to_owned(),
        "--md-only".to_owned(),
    ];
    let error = run(&args).expect_err("binary");
    assert!(error.contains("binary"));
    document["snapshot"]["commit"] = serde_json::json!("0".repeat(40));
    fs::write(&path, serde_json::to_string(&document).expect("json")).expect("write");
    let error = run(&args).expect_err("missing commit");
    assert!(error.contains("snapshot commit"));
}

fn checker_fixture(status: &str) -> PathBuf {
    let root = temp_root("checker");
    fs::create_dir_all(root.join("docs/assessments/2026-12-14/dossier")).expect("dossier dir");
    fs::create_dir_all(root.join("docs/assessments/2026-12-14/diagnosis")).expect("diagnosis dir");
    fs::write(root.join("docs/assessments/README.md"), "# Assessments\n").expect("index");
    let id = "ASSESS-2026-12-14-01";
    let briefing = "docs/assessments/2026-12-14/dossier/ASSESS-2026-12-14-01.briefing.md";
    let md = "docs/assessments/2026-12-14/dossier/ASSESS-2026-12-14-01.md";
    let pdf = "docs/assessments/2026-12-14/dossier/ASSESS-2026-12-14-01.pdf";
    fs::write(root.join(briefing), "# Briefing\n\n## Evidence\n").expect("briefing");
    fs::write(
        root.join(md),
        "# Part 0 — Expert Briefing\n\nEvidence\n\n## FILE: a.md\n\n_SHA-256: `00` · 1 bytes_\n",
    )
    .expect("dossier md");
    fs::write(root.join(pdf), b"%PDF-fixture").expect("dossier pdf");
    let manifest = serde_json::json!({
        "schema": "quantrule.assessment/v1",
        "id": id,
        "date": "2026-12-14",
        "status": status,
        "audience": "quant",
        "subject": "fixture",
        "title": "Fixture",
        "briefing": briefing,
        "snapshot": {"commit": "0".repeat(40)},
        "parts": [{"title": "Part I — Evidence", "files": ["a.md"]}],
        "excluded": [],
        "outputs": {"md": md, "pdf": pdf}
    });
    fs::write(
        root.join("docs/assessments/2026-12-14/dossier/ASSESS-2026-12-14-01.manifest.json"),
        serde_json::to_string_pretty(&manifest).expect("json"),
    )
    .expect("manifest");
    root
}

#[test]
fn checker_requires_paired_diagnosis_for_an_answered_assessment() {
    let root = checker_fixture("answered");
    let diagnostics = crate::checks::assessments::check(&root);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("requires both diagnosis"))
    );
    let diagnosis = root.join("docs/assessments/2026-12-14/diagnosis/ASSESS-2026-12-14-01.md");
    let diagnosis_pdf = root.join("docs/assessments/2026-12-14/diagnosis/ASSESS-2026-12-14-01.pdf");
    fs::write(&diagnosis, "# Diagnosis\n").expect("diagnosis md");
    fs::write(&diagnosis_pdf, b"%PDF-fixture").expect("diagnosis pdf");
    assert!(
        crate::checks::assessments::check(&root).is_empty(),
        "complete paired records should pass: {:?}",
        crate::checks::assessments::check(&root)
    );
    fs::remove_file(&diagnosis_pdf).expect("remove pdf");
    assert!(
        crate::checks::assessments::check(&root)
            .iter()
            .any(
                |diagnostic| diagnostic.message.contains("both Markdown and PDF")
                    || diagnostic.message.contains("has no PDF")
                    || diagnostic.message.contains("requires both diagnosis")
            )
    );
}

#[test]
fn checker_reports_missing_file_marker_and_wrong_name() {
    let root = checker_fixture("draft");
    let manifest_path =
        root.join("docs/assessments/2026-12-14/dossier/ASSESS-2026-12-14-01.manifest.json");
    let mut document: Value =
        serde_json::from_str(&fs::read_to_string(&manifest_path).expect("read")).expect("parse");
    document["parts"][0]["files"] = serde_json::json!(["a.md", "missing.md"]);
    fs::write(
        &manifest_path,
        serde_json::to_string(&document).expect("json"),
    )
    .expect("write");
    let renamed = root.join("docs/assessments/2026-12-14/dossier/other.manifest.json");
    fs::rename(&manifest_path, &renamed).expect("rename");
    let diagnostics = crate::checks::assessments::check(&root);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("does not include missing.md"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("manifest file must be named"))
    );
}

#[test]
fn checker_requires_dated_assessment_folders() {
    let root = checker_fixture("draft");
    let legacy = root.join("docs/assessments/dossier");
    fs::create_dir_all(&legacy).expect("legacy dir");
    let diagnostics = crate::checks::assessments::check(&root);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("UTC YYYY-MM-DD date folder")),
        "{diagnostics:?}"
    );
}

#[test]
fn render_refuses_output_outside_diagnosis_directory() {
    let root = temp_root("render");
    fs::write(root.join("answer.md"), "# Diagnosis\n").expect("answer");
    let args = vec![
        "render".to_owned(),
        "--root".to_owned(),
        root.display().to_string(),
        "--md".to_owned(),
        "answer.md".to_owned(),
        "--pdf".to_owned(),
        "outside.pdf".to_owned(),
    ];
    let error = run(&args).expect_err("outside output");
    assert!(error.contains("--allow-outside"));
    let legacy = vec![
        "render".to_owned(),
        "--root".to_owned(),
        root.display().to_string(),
        "--md".to_owned(),
        "answer.md".to_owned(),
        "--pdf".to_owned(),
        "docs/assessments/diagnosis/ASSESS-2026-12-14-01.pdf".to_owned(),
    ];
    let error = run(&legacy).expect_err("legacy output");
    assert!(error.contains("YYYY-MM-DD"));
    let missing = vec![
        "render".to_owned(),
        "--root".to_owned(),
        root.display().to_string(),
        "--md".to_owned(),
        "missing.md".to_owned(),
        "--pdf".to_owned(),
        "docs/assessments/2026-12-14/diagnosis/ASSESS-2026-12-14-01.pdf".to_owned(),
    ];
    let error = run(&missing).expect_err("missing markdown");
    assert!(error.contains("cannot read"));
}
