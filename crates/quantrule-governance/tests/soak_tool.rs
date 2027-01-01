//! Contract tests for the soak harness.
//!
//! The full run needs a live Compose stack and 48 hours; these tests pin the
//! Docker-free preview and the argument checks that fail before Docker, a secret,
//! or a host is read.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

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
fn a_ready_queue_depth_above_zero_is_recorded_and_fails_the_cycle() {
    let directory = std::env::temp_dir().join(format!(
        "qr-soak-fixture-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&directory);
    let bin = directory.join("bin");
    let secrets = directory.join("secrets");
    let pki = directory.join("pki");
    let evidence = directory.join("evidence");
    std::fs::create_dir_all(&bin).expect("bin");
    std::fs::create_dir_all(&secrets).expect("secrets");
    std::fs::create_dir_all(&pki).expect("pki");
    std::fs::write(secrets.join("compose.env"), "").expect("compose env");
    let write = |name: &str, body: &str| {
        let path = bin.join(name);
        std::fs::write(&path, body).expect("stub");
        let mut permissions = std::fs::metadata(&path).expect("metadata").permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&path, permissions).expect("chmod");
        path
    };
    let curl_log = directory.join("curl.log");
    write(
        "curl",
        "#!/usr/bin/env bash\nurl=\"${@: -1}\"\nprintf '%s\\n' \"$url\" >> \"$FAKE_CURL_LOG\"\ncase \"$url\" in\n  */health) printf '{\"state\":\"healthy\"}' ;;\n  */ready) printf '{\"state\":\"healthy\",\"queue_depth\":3,\"workers\":2}' ;;\n  *) exit 1 ;;\nesac\n",
    );
    write(
        "docker",
        "#!/usr/bin/env bash\ncase \"$*\" in *exec*) printf '1\\n' ;; esac\nexit 0\n",
    );
    write("make", "#!/usr/bin/env bash\nexit 0\n");
    let verify = write("verify", "#!/usr/bin/env bash\nexit 0\n");
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = Command::new(tool())
        .args(["--duration", "1s", "--interval", "1s", "--cycles", "1"])
        .env("PATH", path)
        .env("FAKE_CURL_LOG", &curl_log)
        .env("SOAK_VERIFY", &verify)
        .env("SOAK_EVIDENCE", &evidence)
        .env("QR_SECRETS_DIR", &secrets)
        .env("QR_PKI_DIR", &pki)
        .env("SOAK_MIN_MEM_MB", "1")
        .env("SOAK_MIN_DISK_GB", "1")
        .env("QUANTRULE_API_URL", "http://fixture/api/v1")
        .output()
        .expect("soak fixture");
    assert!(
        !output.status.success(),
        "nonzero queue depth must fail the soak: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("queue depth is 3"), "{stderr}");
    let curls = std::fs::read_to_string(&curl_log).expect("curl log");
    assert!(curls.contains("/ready"), "{curls}");
    let ndjson = std::fs::read_to_string(evidence.join("soak.ndjson")).expect("soak ndjson");
    assert!(ndjson.contains("\"queue_depth\": 3"), "{ndjson}");
    assert!(ndjson.contains("\"ready_state\": \"healthy\""), "{ndjson}");
    let summary = std::fs::read_to_string(evidence.join("summary.json")).expect("summary");
    assert!(summary.contains("\"result\": \"fail\""), "{summary}");
    let _ = std::fs::remove_dir_all(&directory);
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
