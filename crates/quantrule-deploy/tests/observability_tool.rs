//! Shell contract for the observability operator wrapper.
//!
//! The fast tier never starts Docker or SSH. These tests prove `bash -n`, the
//! Docker-free `--preview`, the start order, the manager-quorum path, the absence
//! of a destructive command, and that no fixture secret value appears in the
//! output.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn temp_dir() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "qr-observability-tool-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("temp dir");
    path
}

fn run(args: &[&str], out: &Path) -> std::process::Output {
    Command::new("bash")
        .arg(repo("tools/observability.sh"))
        .args(args)
        .env("OUT", out)
        .env("QR_DEPLOY_BIN", "/bin/false")
        .env("QR_OBSERVABILITY_SSH", "false")
        .env("QR_OBSERVABILITY_SUDO", "")
        .env("QR_OBSERVABILITY_DOCKER", "false")
        .output()
        .expect("run tools/observability.sh")
}

#[test]
fn the_tool_is_valid_shell() {
    let output = Command::new("bash")
        .args(["-n", repo("tools/observability.sh").to_str().expect("path")])
        .output()
        .expect("bash -n");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn the_preview_is_docker_free_and_names_the_boot_order() {
    let directory = temp_dir();
    let output = run(&["--preview"], &directory);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "no Docker, SSH, jq, or secret file is read",
        "copy",
        "Alertmanager -> node_exporter + blackbox -> Prometheus -> Loki -> promtail (every host) -> Grafana",
        "Prometheus /-/ready",
        "38 rules across 17 failure_row values",
        "Alertmanager /-/ready",
        "Loki /-/ready",
        "promtail /ready",
        "Grafana /api/health",
        "promtool check rules",
        "amtool check-config",
        "manager-quorum",
        "docker node ls",
        "no stack, volume, secret, config, node, or service is removed",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn the_tool_has_no_destructive_command_or_secret_echo() {
    let text = std::fs::read_to_string(repo("tools/observability.sh")).expect("tool");
    assert!(!text.contains("set -x"), "{text}");
    for forbidden in [
        "stack rm",
        "down -v",
        "volume rm",
        "secret rm",
        "config rm",
        "service rm",
        "node rm",
        "rm -rf",
        "docker rm",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}: {text}");
    }
    for expected in [
        "docker node ls",
        "quantrule_swarm_managers_ready",
        "textfile",
        "observability-manifest.json",
        "QR_OBSERVABILITY_STAMP",
        "quantrule_verify_last_success_timestamp_seconds",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

#[test]
fn the_start_order_is_alertmanager_exporters_prometheus_loki_promtail_grafana() {
    let text = std::fs::read_to_string(repo("tools/observability.sh")).expect("tool");
    let positions = [
        "start_unit \"$(unit_host alertmanager)\" alertmanager",
        "start_unit \"$host\" \"node-exporter-$host\"",
        "start_unit \"$(unit_host prometheus)\" blackbox",
        "start_unit \"$(unit_host prometheus)\" prometheus",
        "start_unit \"$(unit_host loki)\" loki",
        "start_unit \"$host\" \"promtail-$host\"",
        "start_unit \"$(unit_host grafana)\" grafana",
    ];
    let mut last = 0;
    for expected in positions {
        let position = text.find(expected).expect(expected);
        assert!(position >= last, "{expected} is out of order");
        last = position;
    }
}

#[test]
fn the_manager_quorum_uses_a_textfile_not_a_container_socket() {
    let text = std::fs::read_to_string(repo("tools/observability.sh")).expect("tool");
    assert!(
        text.contains("docker_bin node ls --filter role=manager --format"),
        "{text}"
    );
    assert!(text.contains("quantrule_swarm_managers_ready"), "{text}");
    assert!(
        text.contains("/srv/quantrule/node_exporter/textfile"),
        "{text}"
    );
    assert!(!text.contains("docker.sock:/var/run/docker.sock"), "{text}");
}

#[test]
fn the_manager_quorum_counts_only_ready_managers() {
    use std::os::unix::fs::PermissionsExt;

    let directory = temp_dir();
    let ssh = directory.join("fake-ssh");
    let log = directory.join("ssh.log");
    let metric = directory.join("metric.prom");
    std::fs::write(
        &ssh,
        r#"#!/usr/bin/env bash
set -eu
shift
printf '%s\n' "$*" >> "$FAKE_SSH_LOG"
case "$*" in
  *"node ls"*)
    if [[ "$*" == *"--filter role=manager"* ]]; then
      printf 'Ready\nReady\nDown\n'
    else
      printf 'Ready\nReady\nReady\nReady\nReady\n'
    fi
    ;;
  *"cat >"*)
    cat > "$FAKE_METRIC"
    ;;
esac
"#,
    )
    .expect("fake ssh");
    let mut permissions = std::fs::metadata(&ssh).expect("metadata").permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&ssh, permissions).expect("chmod");
    let output = Command::new("bash")
        .arg(repo("tools/observability.sh"))
        .arg("manager-quorum")
        .env("OUT", &directory)
        .env("QR_DEPLOY_BIN", "/bin/false")
        .env("QR_OBSERVABILITY_SSH", &ssh)
        .env("QR_OBSERVABILITY_SUDO", "")
        .env("QR_OBSERVABILITY_DOCKER", "docker")
        .env("QR_OBSERVABILITY_MANAGER", "infra-1")
        .env("FAKE_SSH_LOG", &log)
        .env("FAKE_METRIC", &metric)
        .output()
        .expect("run manager-quorum");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("reports 2 Ready Swarm managers"),
        "{stdout}"
    );
    let metric_text = std::fs::read_to_string(&metric).expect("metric");
    assert!(
        metric_text.contains("quantrule_swarm_managers_ready 2"),
        "{metric_text}"
    );
    let log_text = std::fs::read_to_string(&log).expect("log");
    assert!(
        log_text.contains("node ls --filter role=manager"),
        "{log_text}"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_failed_remote_copy_exits_non_zero() {
    use std::os::unix::fs::PermissionsExt;

    let directory = temp_dir();
    let root = directory.join("root");
    let target = root.join("etc/quantrule/observability-manifest.json");
    std::fs::create_dir_all(target.join("stale")).expect("stale dir");
    std::fs::write(target.join("stale/keep"), "keep").expect("stale file");
    let descriptor = directory.join("descriptor.json");
    std::fs::write(
        &descriptor,
        r#"{"hosts":{"h1":{}},"observability":{"prometheus":{"host":"h1"}}}"#,
    )
    .expect("descriptor");
    let deploy = directory.join("fake-qr-deploy");
    std::fs::write(
        &deploy,
        r#"#!/usr/bin/env bash
set -eu
out=""
while [ "$#" -gt 0 ]; do
  if [ "$1" = "--out" ]; then out=$2; shift 2; else shift; fi
done
mkdir -p "$out/infra"
printf '%s\n' '{"files":[]}' > "$out/observability-manifest.json"
printf 'services: {}\n' > "$out/infra/h1.yaml"
"#,
    )
    .expect("fake deploy");
    let ssh = directory.join("fake-ssh");
    std::fs::write(
        &ssh,
        r#"#!/usr/bin/env bash
set -eu
shift
cmd=$*
cmd=${cmd//\/etc\/quantrule/$FAKE_ROOT/etc/quantrule}
cmd=${cmd//\/srv\/quantrule/$FAKE_ROOT/srv/quantrule}
exec bash -c "$cmd"
"#,
    )
    .expect("fake ssh");
    for script in [&deploy, &ssh] {
        let mut permissions = std::fs::metadata(script).expect("metadata").permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(script, permissions).expect("chmod");
    }
    let output = Command::new("bash")
        .arg(repo("tools/observability.sh"))
        .arg("copy")
        .env("OUT", directory.join("out"))
        .env("DESCRIPTOR", &descriptor)
        .env("QR_DEPLOY_BIN", &deploy)
        .env("QR_OBSERVABILITY_SSH", &ssh)
        .env("QR_OBSERVABILITY_SUDO", "")
        .env("QR_OBSERVABILITY_DOCKER", "false")
        .env("FAKE_ROOT", &root)
        .output()
        .expect("run copy");
    assert!(!output.status.success(), "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stdout.contains("copied"), "{stdout}");
    assert!(stderr.contains("cannot copy"), "{stderr}");
    assert!(target.join("stale/keep").exists());
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn the_copy_selector_honors_the_manifest_hosts() {
    let text = std::fs::read_to_string(repo("tools/observability.sh")).expect("tool");
    for expected in [
        "observability-manifest.json",
        ".hosts | index($host)",
        "--arg host",
        "set -eu; umask 077; mkdir -p \"$1\"",
        "tmp=\"$2.tmp.$$\"",
        "mv \"$tmp\" \"$2\"",
        "install -d",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

#[test]
fn no_fixture_secret_value_appears_in_the_preview_output() {
    let directory = temp_dir();
    let output = run(&["--preview"], &directory);
    let text = String::from_utf8_lossy(&output.stdout);
    for name in [
        "patroni_rest_password",
        "postgres_superuser_password",
        "gateway_token",
        "minio_root_password",
    ] {
        let value = std::fs::read_to_string(repo(&format!("deploy/v3/secrets/{name}")))
            .expect("fixture secret")
            .trim()
            .to_owned();
        assert!(
            !text.contains(&value),
            "{name} value leaked into the preview"
        );
    }
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn the_make_targets_forward_to_the_tool() {
    let makefile = std::fs::read_to_string(repo("Makefile")).expect("Makefile");
    assert!(makefile.contains("observability: ##"), "{makefile}");
    assert!(
        makefile.contains("./tools/observability.sh $(ARGS)"),
        "{makefile}"
    );
    assert!(makefile.contains("observability-preview: ##"), "{makefile}");
}
