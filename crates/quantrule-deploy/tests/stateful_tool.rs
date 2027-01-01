//! Shell contract for the stateful operator wrapper.
//!
//! The fast tier never starts Docker or SSH. These tests prove `bash -n`, the
//! Docker-free `--preview`, the absence of a destructive command, and that no
//! fixture secret value appears in the output.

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
        "qr-stateful-tool-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("temp dir");
    path
}

fn run(args: &[&str], out: &Path) -> std::process::Output {
    Command::new("bash")
        .arg(repo("tools/stateful.sh"))
        .args(args)
        .env("OUT", out)
        .env("QR_DEPLOY_BIN", "/bin/false")
        .env("QR_STATEFUL_SSH", "false")
        .env("QR_STATEFUL_SUDO", "")
        .env("QR_STATEFUL_DOCKER", "false")
        .output()
        .expect("run tools/stateful.sh")
}

#[test]
fn the_tool_is_valid_shell() {
    let output = Command::new("bash")
        .args(["-n", repo("tools/stateful.sh").to_str().expect("path")])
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
        "network",
        "copy",
        "MinIO nodes -> etcd -> Patroni -> HAProxy",
        "seed the first RabbitMQ broker",
        "MinIO mc admin info (all nodes/drives, 0 offline, 0 healing)",
        "etcdctl endpoint health",
        "patronictl list",
        "RabbitMQ cluster_status (3 running, no alarms)",
        "queue-bootstrap",
        "object-bootstrap",
        "put/get/delete probe",
        "psql -h postgres",
        "no stack, volume, secret, config, node, service, or bucket object outside the bootstrap probe is removed",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn object_bootstrap_creates_the_user_before_attaching_the_policy() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("stateful script");
    let user = text.find("admin user add").expect("user add");
    let attach = text.find("admin policy attach").expect("policy attach");
    assert!(user < attach, "policy attach precedes user add");
}

#[test]
fn the_copy_selector_keeps_broker_material_on_brokers() {
    let manifest =
        repo("crates/quantrule-deploy/tests/fixtures/render-v3/expected/stateful-manifest.json");
    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(manifest).expect("stateful manifest"))
            .expect("manifest JSON");
    let files = value["files"].as_array().expect("files");
    let selector = |host: &str| {
        files
            .iter()
            .filter(|entry| {
                entry["hosts"]
                    .as_array()
                    .is_some_and(|hosts| hosts.iter().any(|value| value == host))
            })
            .filter_map(|entry| entry["source"].as_str())
            .collect::<Vec<_>>()
    };
    let edge = selector("edge-1");
    assert!(edge.contains(&"haproxy-edge-1.cfg"), "{edge:?}");
    assert!(edge.contains(&"secrets/patroni_rest_password"), "{edge:?}");
    assert!(
        !edge.contains(&"secrets/rabbitmq_erlang_cookie"),
        "{edge:?}"
    );
    assert!(!edge.contains(&"rabbitmq-infra-1.conf"), "{edge:?}");
    assert!(!edge.contains(&"pki/rabbitmq/server.key"), "{edge:?}");
    assert!(!edge.contains(&"patroni-infra-1.yml"), "{edge:?}");
    assert!(!edge.contains(&"minio-infra-1.conf"), "{edge:?}");
    assert!(!edge.contains(&"secrets/minio_root_password"), "{edge:?}");
    assert!(!edge.contains(&"pki/minio/private.key"), "{edge:?}");

    let broker = selector("infra-1");
    assert!(broker.contains(&"rabbitmq-infra-1.conf"), "{broker:?}");
    assert!(
        broker.contains(&"secrets/rabbitmq_erlang_cookie"),
        "{broker:?}"
    );
    assert!(broker.contains(&"pki/rabbitmq/server.key"), "{broker:?}");
    assert!(broker.contains(&"minio-infra-1.conf"), "{broker:?}");
    assert!(broker.contains(&"secrets/minio_root_user"), "{broker:?}");
    assert!(
        broker.contains(&"secrets/minio_root_password"),
        "{broker:?}"
    );
    assert!(broker.contains(&"pki/minio/private.key"), "{broker:?}");
    assert!(!broker.contains(&"haproxy-edge-1.cfg"), "{broker:?}");

    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    assert!(text.contains(".hosts | index($host)"), "{text}");
    assert!(text.contains("--arg host"), "{text}");
}

#[test]
fn a_failed_remote_copy_exits_non_zero() {
    use std::os::unix::fs::PermissionsExt;

    let directory = temp_dir();
    let root = directory.join("root");
    let target = root.join("etc/quantrule/stateful-manifest.json");
    std::fs::create_dir_all(target.join("stale")).expect("stale dir");
    std::fs::write(target.join("stale/keep"), "keep").expect("stale file");
    let descriptor = directory.join("descriptor.json");
    std::fs::write(
        &descriptor,
        r#"{"stateful":{"postgres":{"nodes":["h1"]},"etcd":{"nodes":[]},"haproxy":{"nodes":[]},"rabbitmq":{"nodes":[]},"minio":{"nodes":[]}},"swarm":{"managers":["h1"]}}"#,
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
printf '%s\n' '{"files":[]}' > "$out/stateful-manifest.json"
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
        .arg(repo("tools/stateful.sh"))
        .arg("copy")
        .env("OUT", directory.join("out"))
        .env("DESCRIPTOR", &descriptor)
        .env("QR_DEPLOY_BIN", &deploy)
        .env("QR_STATEFUL_SSH", &ssh)
        .env("QR_STATEFUL_SUDO", "")
        .env("QR_STATEFUL_DOCKER", "false")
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
fn the_start_seeds_one_broker_before_the_rest() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    assert!(
        text.contains("start_phase \"rabbitmq-broker-$seed\" \"$seed\""),
        "{text}"
    );
    assert!(text.contains("wait_rabbitmq_seed \"$seed\""), "{text}");
    assert!(
        text.contains("[ \"$host\" = \"$seed\" ] && continue"),
        "{text}"
    );
    assert!(text.contains("rabbitmq-diagnostics -q ping"), "{text}");
    assert!(text.contains("rabbitmqctl await_startup"), "{text}");
}

#[test]
fn the_wait_checks_three_running_nodes_and_no_alarms() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    assert!(
        text.contains("length(rabbit_nodes:list_running())."),
        "{text}"
    );
    assert!(
        text.contains("length(rabbit_alarm:get_alarms())."),
        "{text}"
    );
    assert!(text.contains("rabbitmq_cluster_ready"), "{text}");
    assert!(text.contains("cluster_status"), "{text}");
}

#[test]
fn queue_bootstrap_uses_the_local_rendered_secret_when_the_descriptor_path_is_remote() {
    use std::os::unix::fs::PermissionsExt;

    let directory = temp_dir();
    let out = directory.join("out");
    std::fs::create_dir_all(out.join("secrets")).expect("out secrets");
    let local_url = out.join("secrets/queue_url");
    std::fs::write(&local_url, "amqps://qr_queue:rendered@rabbitmq/qr\n").expect("queue url");
    let override_url = directory.join("override-queue-url");
    std::fs::write(&override_url, "amqps://qr_queue:override@rabbitmq/qr\n")
        .expect("override queue url");
    let descriptor = directory.join("deploy.json");
    std::fs::write(
        &descriptor,
        r#"{"stateful":{"rabbitmq":{"nodes":["h1"]}},"secrets":{"files":{"queue_url":"/etc/quantrule/secrets/queue_url"}}}"#,
    )
    .expect("descriptor");
    let captured = directory.join("ssh.stdin");
    let ssh = directory.join("fake-ssh");
    std::fs::write(
        &ssh,
        format!(
            "#!/usr/bin/env bash\ncat > '{}'\nexit 0\n",
            captured.display()
        ),
    )
    .expect("fake ssh");
    std::fs::set_permissions(&ssh, std::fs::Permissions::from_mode(0o755)).expect("chmod ssh");

    let output = Command::new("bash")
        .arg(repo("tools/stateful.sh"))
        .arg("queue-bootstrap")
        .env("DESCRIPTOR", &descriptor)
        .env("OUT", &out)
        .env_remove("QR_STATEFUL_QUEUE_URL")
        .env("QR_STATEFUL_SSH", &ssh)
        .env("QR_STATEFUL_SUDO", "")
        .env("QR_STATEFUL_DOCKER", "false")
        .output()
        .expect("run queue-bootstrap");
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        std::fs::read_to_string(&captured)
            .expect("captured stdin")
            .contains("amqps://qr_queue:rendered@rabbitmq/qr"),
        "the local rendered queue_url was not used"
    );

    let output = Command::new("bash")
        .arg(repo("tools/stateful.sh"))
        .arg("queue-bootstrap")
        .env("DESCRIPTOR", &descriptor)
        .env("OUT", &out)
        .env("QR_STATEFUL_QUEUE_URL", &override_url)
        .env("QR_STATEFUL_SSH", &ssh)
        .env("QR_STATEFUL_SUDO", "")
        .env("QR_STATEFUL_DOCKER", "false")
        .output()
        .expect("run queue-bootstrap override");
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        std::fs::read_to_string(&captured)
            .expect("captured stdin")
            .contains("amqps://qr_queue:override@rabbitmq/qr"),
        "QR_STATEFUL_QUEUE_URL override was not preserved"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn the_queue_bootstrap_never_passes_the_password_as_an_argument() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    assert!(text.contains("IFS= read -r url"), "{text}");
    assert!(text.contains("rabbitmqctl -q hash_password"), "{text}");
    assert!(
        text.contains("rabbit_auth_backend_internal:add_user"),
        "{text}"
    );
    assert!(text.contains("set_permissions"), "{text}");
    assert!(text.contains("exec -i -u rabbitmq"), "{text}");
    assert!(text.contains("exec -u rabbitmq"), "{text}");
    assert!(!text.contains("set -x"), "{text}");
    for forbidden in [
        "rabbitmqctl -q add_user",
        "rabbitmqctl add_user",
        "add_user \"$user\" \"$password\"",
        "add_user '$user'",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}: {text}");
    }
    assert!(
        text.contains("printf '%s\\n' \"$url\" | $ssh_bin"),
        "the URL must travel on stdin: {text}"
    );
}

#[test]
fn the_start_puts_minio_before_the_other_stateful_units() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    let minio = text
        .find("start_phase \"minio-$host\"")
        .expect("minio start");
    let etcd = text.find("start_phase etcd").expect("etcd start");
    assert!(minio < etcd, "{text}");
    assert!(text.contains("minio_drives"), "{text}");
    assert!(
        text.contains("/srv/quantrule/minio/$host/drive$drive"),
        "{text}"
    );
}

#[test]
fn the_wait_checks_every_minio_node_and_drive() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    for expected in [
        "minio_ready",
        "admin info local",
        "minio-$node:9000",
        "0 drives offline",
        "[1-9][0-9]* drives healing",
        "$total drives online",
        "minio_total_drives",
        "minio_write_config \"$minio_host\" \"$minio_mc_dir\"",
        "MinIO $minio_host (nodes/drives/healing)",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

#[test]
fn the_minio_client_mounts_the_private_ca() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    for function in ["minio_mc", "minio_mc_shell"] {
        let header = format!("{function}() {{");
        let start = text
            .find(&header)
            .unwrap_or_else(|| panic!("{function} is missing: {text}"));
        let rest = &text[start..];
        let end = rest[1..]
            .find("\n}\n")
            .map(|index| index + 1)
            .unwrap_or(rest.len());
        let body = &rest[..end];
        for expected in [
            "-v /etc/quantrule/pki/minio/CAs/ca.crt:/certs/ca.crt:ro",
            "-e SSL_CERT_FILE=/certs/ca.crt",
        ] {
            assert!(
                body.contains(expected),
                "{function} lacks {expected}: {body}"
            );
        }
        assert!(!body.contains("--insecure"), "{function}: {body}");
    }
    assert_eq!(
        text.matches("-e SSL_CERT_FILE=/certs/ca.crt").count(),
        2,
        "{text}"
    );
    assert_eq!(
        text.matches("-v /etc/quantrule/pki/minio/CAs/ca.crt:/certs/ca.crt:ro")
            .count(),
        2,
        "{text}"
    );
}

#[test]
fn the_object_bootstrap_is_pinned_and_never_prints_a_secret() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    for expected in [
        "minio_image()",
        "images.minio_client",
        "minio_write_config",
        "config.json",
        "chmod 600 \"$directory/config.json\"",
        "admin policy create local __POLICY__ /policy.json",
        "admin policy attach local __POLICY__ --user __USER__",
        "admin user add local",
        "printf \"%s\\n%s\\n\" __USER__ \"$secret\" | mc --config-dir /mc",
        "mb --ignore-existing",
        "version enable",
        "version info",
        "bootstrap-probe",
        "--force --versions",
        "the existing user may have a different secret",
        "--entrypoint /bin/sh",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
    assert!(!text.contains("set -x"), "{text}");
    assert!(
        !text.contains("docker run --rm --network $overlay -e MINIO"),
        "{text}"
    );
    assert!(!text.contains("-e MC_"), "{text}");
    let marker = "stateful-minio-secret-must-not-appear";
    assert!(!text.contains(marker), "{text}");
}

#[test]
fn the_tool_has_no_destructive_command() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    for forbidden in [
        "stack rm",
        "secret rm",
        "config rm",
        "volume rm",
        "down -v",
        "docker system prune",
        "rm -rf",
    ] {
        assert!(!text.contains(forbidden), "{forbidden}: {text}");
    }
}

#[test]
fn the_optional_data_owner_is_env_gated() {
    let text = std::fs::read_to_string(repo("tools/stateful.sh")).expect("tool");
    assert!(text.contains("QR_STATEFUL_DATA_OWNER"), "{text}");
    assert!(
        text.contains("chown $(shell_quote \"$QR_STATEFUL_DATA_OWNER\")"),
        "the owner change must be an explicit, safely quoted optional step: {text}"
    );
    assert!(
        !text.contains("chown $QR_STATEFUL_DATA_OWNER $owned"),
        "the owner must not be interpolated unquoted: {text}"
    );
}

#[test]
fn the_preview_prints_no_secret_value() {
    let directory = temp_dir();
    std::fs::create_dir_all(directory.join("secrets")).expect("secrets dir");
    let marker = "stateful-preview-must-not-print-7f3c1a9e";
    std::fs::write(
        directory.join("secrets/postgres_superuser_password"),
        format!("{marker}\n"),
    )
    .expect("secret");
    let output = run(&["--preview"], &directory);
    assert!(output.status.success());
    let printed = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!printed.contains(marker), "the preview printed a secret");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn an_unknown_argument_is_a_usage_error() {
    let directory = temp_dir();
    let output = run(&["--surprise"], &directory);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("unknown argument"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let _ = std::fs::remove_dir_all(directory);
}
