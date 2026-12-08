//! Fast tests for the HA-014 chaos matrix.
//!
//! The fast tier never starts a Swarm. These tests prove that the previews are
//! Docker-free, `--chaos` is opt-in behind `--confirm`, and the matrix covers
//! all 23 rows. They do not run a chaos case or claim `Real HA`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "qr-chaos-harness-{name}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("temp dir");
    path
}

fn write_mode(path: &Path, content: &str, mode: u32) {
    std::fs::write(path, content).expect("write file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("mode");
    }
    #[cfg(not(unix))]
    let _ = mode;
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn run_preview(script: &str, args: &[&str], docker: Option<&Path>) -> Output {
    let mut command = Command::new("bash");
    command.arg(repo(script)).args(args);
    if let Some(docker) = docker {
        command.env("QR_SWARM_DOCKER", docker);
    }
    command.output().expect("run preview")
}

#[test]
fn the_chaos_preview_names_every_live_row_and_the_f_row_mappings() {
    let output = run_preview("deploy/v3/chaos.sh", &["--preview"], None);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    for expected in [
        "HA-18",
        "HA-19",
        "HA-20",
        "HA-21",
        "HA-22",
        "HA-23",
        "F01",
        "F01..F17",
        "F03",
        "F06",
        "F07",
        "F11",
        "AZ1",
        "permanent boundary",
        "Simulated HA only after a pass",
        "no Real HA",
        "--chaos requires --confirm",
        "--skip-chaos",
        "QR_HA_EVIDENCE",
    ] {
        assert!(printed.contains(expected), "{expected}: {printed}");
    }
}

#[test]
fn the_ha_preview_is_docker_free_and_names_the_chaos_cases() {
    let directory = temp_dir("preview");
    let marker = directory.join("docker-called");
    let docker = directory.join("fake-docker");
    write_mode(
        &docker,
        &format!("#!/bin/sh\ntouch '{}'\nexit 1\n", marker.display()),
        0o755,
    );
    let output = run_preview("deploy/v3/test.sh", &["--preview"], Some(&docker));
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!marker.exists(), "the preview contacted Docker");
    let printed = stdout(&output);
    for expected in [
        "HA-18",
        "HA-19",
        "HA-20",
        "HA-21",
        "HA-22",
        "HA-23",
        "F01",
        "F11",
        "--chaos requires --confirm",
        "Real HA is a permanent non-goal",
    ] {
        assert!(printed.contains(expected), "{expected}: {printed}");
    }
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn chaos_without_confirm_is_refused_before_docker() {
    let directory = temp_dir("confirm");
    let marker = directory.join("docker-called");
    let docker = directory.join("fake-docker");
    write_mode(
        &docker,
        &format!("#!/bin/sh\ntouch '{}'\nexit 1\n", marker.display()),
        0o755,
    );
    let output = run_preview("deploy/v3/test.sh", &["--chaos"], Some(&docker));
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("--chaos requires --confirm"),
        "{}",
        stderr(&output)
    );
    assert!(!marker.exists(), "the refusal contacted Docker");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn lab_chaos_without_confirm_is_refused_before_provisioning() {
    let output = run_preview("deploy/v3/lab.sh", &["--chaos"], None);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("--chaos requires --confirm"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn skip_chaos_is_the_default_and_the_lab_forwards_it() {
    let test_sh = std::fs::read_to_string(repo("deploy/v3/test.sh")).expect("test.sh");
    assert!(test_sh.contains("skip_chaos=1"));
    assert!(test_sh.contains("--skip-chaos"));
    let lab_sh = std::fs::read_to_string(repo("deploy/v3/lab.sh")).expect("lab.sh");
    assert!(lab_sh.contains("args+=(--chaos)"));
    assert!(lab_sh.contains("args+=(--skip-chaos)"));
    let output = run_preview("deploy/v3/lab.sh", &["--preview", "--chaos"], None);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    assert!(printed.contains("5d chaos"), "{printed}");
    assert!(
        printed.contains("deploy/v3/chaos.sh --preview")
            || printed.contains("HA-18 worker SIGKILL"),
        "{printed}"
    );
}

#[test]
fn the_matrix_covers_all_23_rows_and_the_live_claims_are_scoped() {
    let text = std::fs::read_to_string(repo("docs/config/2026-11-24/chaos-matrix.json"))
        .expect("chaos matrix");
    let matrix: serde_json::Value = serde_json::from_str(&text).expect("matrix JSON");
    let rows = matrix["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 23);
    for (index, row) in rows.iter().enumerate() {
        let expected = format!("HA-{:02}", index + 1);
        assert_eq!(row["id"].as_str(), Some(expected.as_str()));
    }
    for row in rows.iter().skip(1) {
        if let Some(id) = row["id"].as_str() {
            if matches!(id, "HA-18" | "HA-19" | "HA-20" | "HA-21") {
                assert_eq!(row["status"], json!("Simulated HA"), "{id}");
                assert_eq!(row["live_evidence"], json!("Simulated HA"), "{id}");
            }
            if matches!(id, "HA-22" | "HA-23") {
                assert_eq!(row["status"], json!("Permanent non-goal"), "{id}");
                assert_eq!(row["live_evidence"], json!("Not applicable"), "{id}");
                assert_eq!(
                    row["superseded_by"],
                    json!("docs/adr/2026-11-29/1230-programme-boundary.md"),
                    "{id}"
                );
            }
        }
    }
    let risks = matrix["accepted_risks"].as_array().expect("risks");
    assert!(
        risks.iter().any(|risk| {
            let text = format!(
                "{} {} {}",
                risk["risk"].as_str().unwrap_or(""),
                risk["impact"].as_str().unwrap_or(""),
                risk["residual_risk"].as_str().unwrap_or("")
            );
            text.contains("AZ1") && text.contains("MinIO") && text.contains("ingress")
        }),
        "{risks:?}"
    );
}

#[test]
fn the_scripts_keep_destructive_commands_out() {
    for script in [
        "deploy/v3/chaos.sh",
        "deploy/v3/chaos/lib.sh",
        "deploy/v3/chaos/cases.sh",
    ] {
        let text = std::fs::read_to_string(repo(script)).expect(script);
        for forbidden in [
            "docker stack rm",
            "docker volume rm",
            "docker secret rm",
            "docker config rm",
            "docker node rm",
            "docker service rm",
            "swarm leave",
            "down -v",
            "system prune",
            "mkfs",
            "shutdown",
            "poweroff",
            "reboot",
            "rm -rf /",
        ] {
            assert!(!text.contains(forbidden), "{script}: {forbidden}");
        }
        let output = Command::new("bash")
            .args(["-n", repo(script).to_str().expect("path")])
            .output()
            .expect("bash -n");
        assert!(
            output.status.success(),
            "{script}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
