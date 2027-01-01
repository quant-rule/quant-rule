//! Contract tests for the backup/restore/DR drill tool.
//!
//! The live drill needs a disposable lab, a resolved derived image, a
//! pgBackRest repository, and an object archive. These tests pin the preview, the
//! confirmation gates, the target selection, and the absence of a destructive
//! command.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn tool() -> PathBuf {
    repo("deploy/v3/dr.sh")
}

#[test]
fn the_scratch_preview_names_the_phases_evidence_and_labels_without_docker() {
    let output = Command::new(tool())
        .args([
            "--preview",
            "--skip-objects",
            "--skip-queue",
            "--skip-digest",
        ])
        .env("QR_DEPLOY_BIN", "/nonexistent/qr-deploy")
        .output()
        .expect("dr --preview");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "preview (no Docker, SSH, jq, qr-deploy, or secret file is read)",
        "target: scratch",
        "1 preflight:",
        "2 digest:",
        "3 markers:",
        "4 restore:",
        "5 queue: skipped, row Unverified",
        "6 digest:",
        "7 evidence:",
        "labels: Measured for executed rows",
        "Simulated HA at most for the three-VM lab",
        "Unverified when skipped or missing",
        "Real HA is a permanent non-goal",
        "this preview is not evidence",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

#[test]
fn the_in_place_preview_is_available_without_confirm_but_a_live_run_is_not() {
    let output = Command::new(tool())
        .args(["--preview", "--target", "in-place"])
        .output()
        .expect("dr in-place --preview");
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("target: in-place"), "{text}");
    assert!(
        text.contains("stop apps and every lab Patroni node"),
        "{text}"
    );

    let output = Command::new(tool())
        .arg("--in-place")
        .output()
        .expect("dr --in-place without confirm");
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("pass --confirm"), "{text}");
    assert!(text.contains("destructive"), "{text}");

    let output = Command::new(tool())
        .args(["--in-place", "--confirm", "--skip-backup"])
        .output()
        .expect("dr --in-place --skip-backup");
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("requires a pre-restore backup"), "{text}");
}

#[test]
fn a_live_scratch_drill_requires_confirm() {
    let output = Command::new(tool()).arg("--target").arg("scratch").output();
    let output = output.expect("dr scratch");
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("pass --confirm"), "{text}");
    assert!(text.contains("performs a restore"), "{text}");
}

#[test]
fn scratch_prepare_writes_its_env_file_under_a_fresh_root() {
    use std::os::unix::fs::PermissionsExt;

    let directory =
        std::env::temp_dir().join(format!("qr-dr-scratch-prepare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let root = directory.join("root");
    let render = directory.join("render");
    for path in [
        root.join("env"),
        root.join("secrets"),
        root.join("pgdata"),
        root.join("work"),
        render.join("secrets"),
        render.join("pki/postgres"),
        render.join("pki/rabbitmq"),
        render.join("pki/minio/CAs"),
    ] {
        std::fs::create_dir_all(path).expect("tree");
    }
    for name in [
        "gateway_database_url",
        "data_database_url",
        "evidence_database_url",
        "simulation_database_url",
        "gateway_owner_database_url",
        "data_owner_database_url",
        "evidence_owner_database_url",
        "simulation_owner_database_url",
        "queue_url",
        "object_store_access_key",
        "object_store_secret_key",
        "gateway_token",
        "minio_root_user",
        "minio_root_password",
        "postgres_superuser_password",
    ] {
        std::fs::write(
            render.join("secrets").join(name),
            format!("fixture-{name}\n"),
        )
        .expect("secret fixture");
    }
    for name in [
        "pki/postgres/server.crt",
        "pki/rabbitmq/server.crt",
        "pki/minio/public.crt",
        "pki/minio/CAs/ca.crt",
        "pki/database-ca.crt",
    ] {
        std::fs::write(render.join(name), "cert\n").expect("cert fixture");
    }
    for name in [
        "pki/postgres/server.key",
        "pki/rabbitmq/server.key",
        "pki/minio/private.key",
    ] {
        std::fs::write(render.join(name), "key\n").expect("key fixture");
    }
    std::fs::write(render.join("pgbackrest-infra-1.conf"), "conf\n").expect("pgbackrest fixture");
    let policy = r#"{
  "Version": "2012-10-17",
  "Statement": [
    {"Effect":"Allow","Action":["s3:ListBucket"],"Resource":["arn:aws:s3:::quantrule"]},
    {"Effect":"Allow","Action":["s3:GetObject"],"Resource":["arn:aws:s3:::quantrule/*"]}
  ]
}
"#;
    std::fs::write(render.join("minio-policy.json"), policy).expect("minio policy fixture");
    let script = r#"
set -euo pipefail
dr_die() { echo "die: $*" >&2; exit 2; }
dr_unverified() { echo "unverified: $*" >&2; exit 1; }
source "$1"
DR_RENDER=$2
DR_NODE=infra-1
DR_SCRATCH_ROOT=$3
DR_SCRATCH_SECRETS=$3/secrets
DR_SCRATCH_PKI=$3/pki
DR_DATABASE_CA=
DR_SCRATCH_ENV=$3/env/compose.env
DR_SCRATCH_PROJECT=quantrule-dr-test
DR_SCRATCH_APP_IMAGE=quantrule-server:test@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
DR_PGDATA=$3/pgdata
DR_SCRATCH_BUCKET=quantrule-dr-test
DR_SCRATCH_PORT=18080
DR_WORK=$3/work
dr_scratch_prepare
"#;
    let output = Command::new("bash")
        .arg("-c")
        .arg(script)
        .arg("scratch-prepare-test")
        .arg(repo("deploy/v3/dr/scratch.sh"))
        .arg(&render)
        .arg(&root)
        .output()
        .expect("run dr_scratch_prepare");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let env_path = root.join("env/compose.env");
    let env = std::fs::read_to_string(&env_path).expect("compose env");
    assert!(
        env.contains("COMPOSE_PROJECT_NAME=quantrule-dr-test"),
        "{env}"
    );
    assert!(env.contains("QR_DR_PORT=18080"), "{env}");
    let mode = std::fs::metadata(&env_path)
        .expect("metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600);
    let scratch_policy =
        std::fs::read_to_string(root.join("work/minio-policy.json")).expect("scratch minio policy");
    assert!(
        scratch_policy.contains("\"arn:aws:s3:::quantrule-dr-test\""),
        "{scratch_policy}"
    );
    assert!(
        scratch_policy.contains("\"arn:aws:s3:::quantrule-dr-test/*\""),
        "{scratch_policy}"
    );
    assert!(
        !scratch_policy.contains("\"arn:aws:s3:::quantrule\""),
        "{scratch_policy}"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn scratch_start_app_waits_for_ready_before_recording_startup() {
    let directory =
        std::env::temp_dir().join(format!("qr-dr-scratch-ready-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("directory");
    let calls = directory.join("calls.log");
    let script = r#"
set -euo pipefail
source "$1"
dr_say() { :; }
dr_unverified() { echo "unverified: $*" >&2; exit 1; }
dr_now_epoch() { echo 10; }
dr_startup_timing() { printf 'startup\n' >> "$CALLS"; }
dr_scratch_compose() { :; }
sleep() { :; }
ready_checks=0
curl() {
  case "$*" in
    *"/health"*) printf '{"state":"healthy"}\n'; return 0 ;;
    *"/ready"*) printf 'ready\n' >> "$CALLS"; ready_checks=$((ready_checks + 1)); if [ "$ready_checks" -ge 2 ]; then return 0; else return 22; fi ;;
  esac
  return 1
}
DR_SCRATCH_PROJECT=quantrule-dr-test
DR_SCRATCH_PORT=18080
DR_WORK="$2"
dr_scratch_start_app
printf 'api=%s\n' "$DR_API_URL" >> "$CALLS"
"#;
    let output = Command::new("bash")
        .arg("-c")
        .arg(script)
        .arg("scratch-start-test")
        .arg(repo("deploy/v3/dr/scratch.sh"))
        .arg(&directory)
        .env("CALLS", &calls)
        .output()
        .expect("run dr_scratch_start_app");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let log = std::fs::read_to_string(&calls).expect("call log");
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(
        lines,
        vec![
            "ready",
            "ready",
            "startup",
            "api=http://127.0.0.1:18080/api/v1"
        ],
        "{log}"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn scratch_clean_restore_records_queue_measured_and_keeps_pending_counts() {
    let directory =
        std::env::temp_dir().join(format!("qr-dr-scratch-queue-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("directory");
    let facts = directory.join("facts.log");
    let script = r#"
set -euo pipefail
source "$1"
dr_say() { :; }
dr_unverified() { echo "unverified: $*" >&2; exit 1; }
dr_fact() { printf 'fact:%s=%s\n' "$1" "$2" >> "$FACTS"; }
dr_fact_num() { printf 'num:%s=%s\n' "$1" "$2" >> "$FACTS"; }
dr_scratch_compose() {
  case "$1" in
    logs) printf '%s\n' "${FAKE_EVIDENCE_LOGS:-}" ;;
    ps) printf 'evidence-container\n' ;;
  esac
}
docker() { printf 'running\n'; }
curl() { return 0; }
DR_SCRATCH_PROJECT=quantrule-dr-test
DR_SCRATCH_PORT=18080
DR_SKIP_QUEUE=0
DR_WORK="$2"
DR_ROWS=""
dr_scratch_queue_counts
printf 'rows=%s\n' "$DR_ROWS" >> "$FACTS"
"#;
    let clean = Command::new("bash")
        .arg("-c")
        .arg(script)
        .arg("scratch-queue-clean")
        .arg(repo("deploy/v3/dr/scratch.sh"))
        .arg(&directory)
        .env("FACTS", &facts)
        .output()
        .expect("run clean queue check");
    assert!(
        clean.status.success(),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    let clean_log = std::fs::read_to_string(&facts).expect("facts");
    assert!(
        clean_log.contains("fact:queue_status=Measured"),
        "{clean_log}"
    );
    assert!(clean_log.contains("num:queue_rearmed=0"), "{clean_log}");
    assert!(
        clean_log.contains(
            "no pending outbox rows; the evidence service is running and /ready is healthy"
        ),
        "{clean_log}"
    );
    assert!(clean_log.contains("queue=Measured"), "{clean_log}");

    let pending = Command::new("bash")
        .arg("-c")
        .arg(script)
        .arg("scratch-queue-pending")
        .arg(repo("deploy/v3/dr/scratch.sh"))
        .arg(&directory)
        .env("FACTS", &facts)
        .env(
            "FAKE_EVIDENCE_LOGS",
            "{\"message\":\"run notifications reconciled\",\"rearmed\":2}\n{\"message\":\"stage notifications reconciled\",\"rearmed\":1}\n",
        )
        .output()
        .expect("run pending queue check");
    assert!(
        pending.status.success(),
        "{}",
        String::from_utf8_lossy(&pending.stderr)
    );
    let pending_log = std::fs::read_to_string(&facts).expect("facts");
    assert!(pending_log.contains("num:queue_rearmed=3"), "{pending_log}");
    assert!(
        pending_log.contains("num:queue_replayed_runs=1"),
        "{pending_log}"
    );
    assert!(
        pending_log.contains("num:queue_replayed_stages=1"),
        "{pending_log}"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn scratch_pgbackrest_info_and_restore_attach_to_the_repository_network() {
    use std::os::unix::fs::PermissionsExt;

    let directory =
        std::env::temp_dir().join(format!("qr-dr-scratch-network-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let render = directory.join("render");
    let work = directory.join("work");
    let bin = directory.join("bin");
    let log = directory.join("docker.log");
    for path in [render.join("secrets"), work.join("pgdata"), bin.clone()] {
        std::fs::create_dir_all(path).expect("tree");
    }
    for name in [
        "pgbackrest_cipher_pass",
        "pgbackrest_s3_access_key",
        "pgbackrest_s3_secret_key",
    ] {
        std::fs::write(render.join("secrets").join(name), "fixture-value\n").expect("secret");
    }
    std::fs::write(render.join("pgbackrest-infra-1.conf"), "conf\n").expect("config");
    let docker = bin.join("docker");
    std::fs::write(
        &docker,
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$FAKE_DOCKER_LOG\"\nexit 0\n",
    )
    .expect("fake docker");
    std::fs::set_permissions(&docker, std::fs::Permissions::from_mode(0o755))
        .expect("fake docker mode");
    let script = r#"
set -euo pipefail
dr_now_epoch() { echo 1; }
dr_elapsed() { echo 0; }
dr_fact_num() { :; }
dr_fact() { :; }
dr_die() { echo "die: $*" >&2; exit 2; }
dr_unverified() { echo "unverified: $*" >&2; exit 1; }
dr_say() { :; }
source "$1"
DR_MODE=scratch
DR_OVERLAY=quantrule
DR_NODE=infra-1
DR_RENDER=$2
DR_WORK=$3
DR_REPO_KIND=s3
DR_REPO_CA=
DR_PATRONI_IMAGE=patroni@sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
DR_TARGET_TYPE=time
DR_TARGET_TIME=2026-11-24T02:00:00Z
dr_pgbackrest_run "$DR_WORK/pgbackrest.env" info --output=json
dr_restore_pgdata "$3/pgdata" scratch
"#;
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = Command::new("bash")
        .arg("-c")
        .arg(script)
        .arg("dr-scratch-network-test")
        .arg(repo("deploy/v3/dr/target.sh"))
        .arg(&render)
        .arg(&work)
        .env("PATH", path)
        .env("FAKE_DOCKER_LOG", &log)
        .output()
        .expect("run scratch pgBackRest helpers");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let logged = std::fs::read_to_string(&log).expect("docker log");
    let lines: Vec<&str> = logged.lines().collect();
    assert_eq!(lines.len(), 2, "{logged}");
    for line in &lines {
        assert!(line.contains("--network quantrule"), "{line}");
    }
    assert!(lines[0].contains("info"), "{logged}");
    assert!(lines[1].contains("restore"), "{logged}");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn an_unknown_target_is_refused() {
    let output = Command::new(tool())
        .args(["--target", "production"])
        .output()
        .expect("dr bad target");
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("must be scratch or in-place"), "{text}");
}

#[test]
fn the_dr_scripts_are_valid_shell() {
    for script in [
        "deploy/v3/dr.sh",
        "deploy/v3/dr/evidence.sh",
        "deploy/v3/dr/target.sh",
        "deploy/v3/dr/scratch.sh",
        "deploy/v3/dr/inplace.sh",
        "deploy/v3/dr/digest.sh",
    ] {
        let output = Command::new("bash")
            .arg("-n")
            .arg(repo(script))
            .output()
            .expect("bash -n");
        assert!(
            output.status.success(),
            "{script}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn no_forbidden_destructive_command_is_executed() {
    for script in [
        "deploy/v3/dr.sh",
        "deploy/v3/dr/evidence.sh",
        "deploy/v3/dr/target.sh",
        "deploy/v3/dr/scratch.sh",
        "deploy/v3/dr/inplace.sh",
        "deploy/v3/dr/digest.sh",
    ] {
        let text = std::fs::read_to_string(repo(script)).expect(script);
        for forbidden in [
            "docker stack rm",
            "docker volume rm",
            "docker secret rm",
            "docker config rm",
            "docker node rm",
            "docker service rm",
            "docker swarm leave",
            "pgbackrest expire",
            "stanza-delete",
            "mc rm",
            "DROP DATABASE",
            "DROP SCHEMA",
            "rm -rf",
        ] {
            for line in text.lines() {
                let code = line.trim_start();
                if code.starts_with('#') || code.starts_with("dr:") {
                    continue;
                }
                assert!(
                    !code.contains(forbidden),
                    "{script}: {forbidden} appears in an executable line: {line}"
                );
            }
        }
    }
}
