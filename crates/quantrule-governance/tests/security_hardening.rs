//! Keep the hardening record reconciled with the actual container and runtime docs.

use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn hardening_docs_state_the_actual_image_uid_and_no_python_runtime() {
    let root = workspace_root();
    let dockerfile = fs::read_to_string(root.join("Dockerfile")).expect("Dockerfile");
    let hardening = fs::read_to_string(root.join("docs/architecture/security-hardening.md"))
        .expect("security-hardening");
    let operations =
        fs::read_to_string(root.join("docs/architecture/operations.md")).expect("operations");
    assert!(dockerfile.contains("--uid 10001"));
    assert!(dockerfile.contains("FROM oven/bun"));
    assert!(dockerfile.contains("FROM debian"));
    assert!(!hardening.contains("65532"), "stale UID in hardening doc");
    assert!(hardening.contains("UID 10001"));
    assert!(operations.contains("UID 10001"));
}

#[test]
fn docker_image_contains_no_script_runtime_and_drops_privileges() {
    let root = workspace_root();
    let dockerfile = fs::read_to_string(root.join("Dockerfile")).expect("Dockerfile");
    let script_runtime = ["py", "thon"].concat();
    assert!(dockerfile.contains("check-no-python"));
    assert!(dockerfile.contains("USER"));
    assert!(!dockerfile.contains(&format!("FROM {script_runtime}")));
    assert!(!dockerfile.contains(&format!(
        "install -y --no-install-recommends {script_runtime}"
    )));
}

#[test]
fn offline_runbook_commands_exist_and_links_are_present() {
    let root = workspace_root();
    let runbook = fs::read_to_string(root.join("docs/architecture/offline-operations.md"))
        .expect("offline runbook");
    let makefile = fs::read_to_string(root.join("Makefile")).expect("Makefile");
    for target in ["backup", "verify", "down", "up"] {
        assert!(runbook.contains(&format!("make {target}")));
        assert!(
            makefile.contains(&format!("\n{target}:")),
            "Makefile target {target} missing"
        );
    }
    assert!(runbook.contains("tools/backup.sh"));
    assert!(runbook.contains("tools/restore.sh"));
    let release_workflow = fs::read_to_string(root.join("docs/workflows/release-operations.md"))
        .expect("release workflow");
    assert!(release_workflow.contains("release-readiness.md"));
    let release_record =
        fs::read_to_string(root.join("docs/workflows/templates/release-record.md"))
            .expect("release record");
    for field in ["Demonstrated evidence", "Recovery", "Residual risk", "SLI"] {
        assert!(release_record.contains(field), "missing {field}");
    }
    let spine =
        fs::read_to_string(root.join("docs/architecture/evidence-spine.md")).expect("spine");
    assert!(spine.contains("release-readiness.md"));
    assert!(spine.contains("threat-model.md"));
    let docs_readme = fs::read_to_string(root.join("docs/README.md")).expect("docs readme");
    assert!(docs_readme.contains("evidence-spine.md"));
    assert!(docs_readme.contains("v2.6.0 baseline"));
}

#[test]
fn auth_attempt_documentation_matches_the_production_constant() {
    let root = workspace_root();
    let model = fs::read_to_string(root.join("crates/quantrule-gateway/src/auth/model.rs"))
        .expect("gateway auth model");
    assert!(
        model.contains("pub const MAX_LOGIN_ATTEMPTS: u32 = 5;"),
        "production auth attempt constant changed; update the docs and this test deliberately"
    );
    for relative in [
        "docs/architecture/key-management.md",
        "docs/architecture/tamarin-auth-model.md",
        "docs/architecture/formal-models.md",
        "docs/architecture/security-audit-events.md",
    ] {
        let text = fs::read_to_string(root.join(relative)).expect("auth doc");
        let lower = text.to_lowercase();
        assert!(
            !lower.contains("max 3")
                && !lower.contains("at most three")
                && !lower.contains("third wrong attempt"),
            "stale three-attempt auth wording in {relative}"
        );
    }
    let key_management =
        fs::read_to_string(root.join("docs/architecture/key-management.md")).expect("key doc");
    assert!(key_management.contains("five-attempt"));
    let tamarin = fs::read_to_string(root.join("docs/architecture/tamarin-auth-model.md"))
        .expect("tamarin doc");
    assert!(tamarin.contains("at most five"));
}

#[test]
fn operational_metrics_stay_out_of_canonical_and_signal_paths() {
    let root = workspace_root();
    let development = fs::read_to_string(root.join("docs/architecture/development-method.md"))
        .expect("development method");
    assert!(development.contains("quantrule_queue_depth"));
    assert!(development.contains("quantrule_workers"));
    assert!(development.contains("operational metadata"));
    for relative in [
        "crates/quantrule-api/src/digest.rs",
        "crates/quantrule-service-api/src/manifest.rs",
        "crates/quantrule-model/src/lib.rs",
    ] {
        let text = fs::read_to_string(root.join(relative)).expect("guarded source");
        for metric in ["quantrule_queue_depth", "quantrule_workers"] {
            assert!(
                !text.contains(metric),
                "{metric} leaked into canonical/signal boundary {relative}"
            );
        }
    }
    let strategy_dir = root.join("crates/quantrule-backtest/src/strategy");
    for entry in fs::read_dir(strategy_dir).expect("strategy dir").flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            let text = fs::read_to_string(&path).expect("strategy source");
            for metric in ["quantrule_queue_depth", "quantrule_workers"] {
                assert!(
                    !text.contains(metric),
                    "{metric} leaked into strategy input source {}",
                    path.display()
                );
            }
        }
    }
}

#[test]
fn failure_matrix_test_references_exist() {
    let root = workspace_root();
    let matrix = fs::read_to_string(root.join("docs/architecture/failure-matrix.md"))
        .expect("failure matrix");
    assert!(
        !matrix.contains("retries_are_bounded_and_dlq_is_terminal"),
        "stale failure-matrix test reference"
    );
    let stage = fs::read_to_string(
        root.join("crates/quantrule-backtest-service/tests/stage_lifecycle_model.rs"),
    )
    .expect("stage model");
    assert!(
        stage.contains(
            "fn attempts_are_bounded_exhaustion_is_terminal_and_no_queued_state_is_stuck"
        )
    );
}

#[test]
fn queue_backpressure_contract_and_release_sbom_diff_are_documented_and_checked() {
    let root = workspace_root();
    let rabbit = fs::read_to_string(root.join("crates/quantrule-runtime/src/adapters/rabbitmq.rs"))
        .expect("rabbit adapter");
    assert!(rabbit.contains(".basic_qos(1"));
    assert!(rabbit.contains("\"x-delivery-limit\""));
    assert!(rabbit.contains("requeue: true"));
    let release_ops =
        fs::read_to_string(root.join("docs/workflows/release-operations.md")).expect("release ops");
    assert!(release_ops.contains("tools/release.sh sbom-diff"));
    let hardening = fs::read_to_string(root.join("docs/architecture/security-hardening.md"))
        .expect("hardening doc");
    assert!(hardening.contains("a_stalled_body_hits_the_request_deadline"));
    assert!(hardening.contains("a_forwarded_body_hits_the_request_deadline"));
}

#[test]
fn browser_sources_do_not_use_raw_html_injection() {
    let root = workspace_root();
    let source_root = root.join("apps/web/src");
    let mut files = Vec::new();
    collect_web_sources(&source_root, &mut files);
    assert!(!files.is_empty());
    for path in files {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        assert!(
            !text.contains("{@html}"),
            "raw Svelte HTML injection in {}",
            path.display()
        );
        assert!(
            !text.contains(".innerHTML"),
            "raw innerHTML assignment in {}",
            path.display()
        );
    }
    let export =
        fs::read_to_string(root.join("apps/web/src/lib/chart/export.ts")).expect("chart export");
    assert!(export.contains("textContent"));
}

fn collect_web_sources(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_web_sources(&path, found);
        } else if path
            .extension()
            .is_some_and(|extension| matches!(extension.to_str(), Some("svelte" | "ts" | "js")))
        {
            found.push(path);
        }
    }
}
