//! Contract tests for the soak harness.
//!
//! The full run needs a live Compose stack and 48 hours; these tests pin the
//! Docker-free preview and the argument checks that fail before Docker, a secret,
//! or a host is read.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn tool() -> PathBuf {
    repo("tools/soak.sh")
}

#[test]
fn the_preview_is_docker_free_and_names_the_gate() {
    let output = Command::new(tool())
        .arg("--preview")
        .output()
        .expect("soak --preview");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "preview (no Docker, network, secret, or host is read)",
        "MemAvailable >= SOAK_MIN_MEM_MB",
        "tools/verify.sh --expected",
        "48h is the release gate",
        "a shorter --duration is a sample",
        "a longer run is a non-goal sample, not the gate",
        "value-free JSON",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
    assert!(!text.contains("72h is the release gate"), "{text}");
    let help = Command::new(tool())
        .arg("--help")
        .output()
        .expect("soak --help");
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(help.contains("48-hour"), "{help}");
    assert!(help.contains("--duration 48h"), "{help}");
}

#[test]
fn a_longer_run_is_labeled_a_non_goal_sample() {
    let output = Command::new(tool())
        .args(["--duration", "72h", "--cycles", "0"])
        .output()
        .expect("soak --duration 72h");
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(
        text.contains("non-goal sample: 259200s exceeds the 48h release gate"),
        "{text}"
    );
    assert!(text.contains("worker counts must be at least 1"), "{text}");
}

#[test]
fn a_bad_duration_is_refused_before_preflight() {
    let output = Command::new(tool())
        .args(["--duration", "5x"])
        .output()
        .expect("soak --duration");
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("duration must be"), "{text}");
}

#[test]
fn a_zero_worker_cycle_is_refused() {
    let output = Command::new(tool())
        .args(["--duration", "1s", "--cycles", "0"])
        .output()
        .expect("soak --cycles");
    assert!(!output.status.success());
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("worker counts must be at least 1"), "{text}");
}
