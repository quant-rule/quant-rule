//! Regression guard for the renamed preview flag.
//!
//! `--preview` prints or validates the intended sequence and must not contact
//! Docker. `--plan` was the old spelling; it is refused everywhere so the
//! ambiguous term cannot return without a visible failure. Development
//! Execution Plan documents and the product `history --dry-run` command are
//! separate contracts and are not covered here.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("qr-preview-flag-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("temp dir");
    path
}

const PREVIEW_TOOLS: [&str; 16] = [
    "tools/test_tiers.sh",
    "tools/stateful.sh",
    "tools/observability.sh",
    "tools/queue-rebuild.sh",
    "tools/queue-definitions.sh",
    "tools/object-archive.sh",
    "tools/release.sh",
    "tools/soak.sh",
    "tools/test_backup.sh",
    "tools/accounts/smoke.sh",
    "deploy/v3/lab.sh",
    "deploy/v3/lab/dind.sh",
    "deploy/v3/test.sh",
    "deploy/v3/chaos.sh",
    "deploy/v3/dr.sh",
    "deploy/v3/images/patroni/build.sh",
];

#[test]
fn every_preview_tool_refuses_the_old_plan_flag_and_names_the_replacement() {
    for tool in PREVIEW_TOOLS {
        let output = Command::new("bash")
            .arg(repo(tool))
            .arg("--plan")
            .output()
            .unwrap_or_else(|error| panic!("run {tool}: {error}"));
        assert!(!output.status.success(), "{tool} accepted --plan");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("--preview"),
            "{tool} did not name --preview: {stderr}"
        );
    }
}

#[test]
fn every_preview_tool_runs_without_contacting_docker() {
    let directory = temp_dir("docker-free");
    let marker = directory.join("docker-called");
    let docker = directory.join("docker");
    std::fs::write(
        &docker,
        format!("#!/bin/sh\ntouch '{}'\nexit 1\n", marker.display()),
    )
    .expect("fake docker");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755))
            .expect("chmod fake docker");
    }
    let path = format!(
        "{}:{}",
        directory.display(),
        std::env::var("PATH").unwrap_or_default()
    );

    for tool in PREVIEW_TOOLS {
        let output = Command::new("bash")
            .arg(repo(tool))
            .arg("--preview")
            .env("PATH", &path)
            .output()
            .unwrap_or_else(|error| panic!("run {tool}: {error}"));
        assert!(
            output.status.success(),
            "{tool}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!marker.exists(), "{tool} contacted Docker during --preview");
    }
    let _ = std::fs::remove_dir_all(directory);
}
