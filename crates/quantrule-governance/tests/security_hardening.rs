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
