//! Regression tests for destructive or remote-shell tooling safety.
//!
//! These tests use temporary directories and fake executables only. They never
//! call a real container runtime, SSH, or an operator PKI/secrets directory.

use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "qr-tooling-safety-{name}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("temp dir");
    path
}

fn write_executable(path: &Path, content: &str) {
    std::fs::write(path, content).expect("write executable");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).expect("chmod");
}

fn tool(name: &str) -> PathBuf {
    repo(&format!("tools/{name}"))
}

fn bash_tool(name: &str, args: &[&str], envs: &[(&str, String)]) -> Output {
    let mut command = Command::new("bash");
    command.arg(tool(name)).args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().expect("run tool")
}

fn path_with(bin: &Path) -> String {
    format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    )
}

#[test]
fn pki_force_refuses_unsafe_destinations_and_preserves_unrelated_files() {
    let directory = temp_dir("pki");
    let bin = directory.join("bin");
    std::fs::create_dir_all(&bin).expect("bin");
    write_executable(
        &bin.join("openssl"),
        r#"#!/bin/sh
out=""
prev=""
for arg in "$@"; do
  if [ "$prev" = "-out" ]; then out=$arg; fi
  prev=$arg
done
if [ -n "$out" ]; then
  mkdir -p "$(dirname "$out")"
  printf 'fake\n' > "$out"
fi
exit 0
"#,
    );
    let path = path_with(&bin);

    let output = bash_tool(
        "pki.sh",
        &["--force", "--out", ""],
        &[("PATH", path.clone())],
    );
    assert!(!output.status.success(), "empty --out must fail");

    let output = bash_tool(
        "pki.sh",
        &["--force", "--out", "/"],
        &[("PATH", path.clone())],
    );
    assert!(!output.status.success(), "/ must fail");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("refusing --out /"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let home = directory.join("home");
    std::fs::create_dir_all(&home).expect("home");
    std::fs::write(home.join("keep.txt"), "keep").expect("home sentinel");
    let output = bash_tool(
        "pki.sh",
        &["--force", "--out", home.to_str().expect("home")],
        &[("PATH", path.clone()), ("HOME", home.display().to_string())],
    );
    assert!(!output.status.success(), "home must fail");
    assert!(home.join("keep.txt").exists(), "home file was deleted");

    let unrelated = directory.join("unrelated");
    std::fs::create_dir_all(&unrelated).expect("unrelated");
    std::fs::write(unrelated.join("keep.txt"), "keep").expect("unrelated sentinel");
    let output = bash_tool(
        "pki.sh",
        &["--force", "--out", unrelated.to_str().expect("unrelated")],
        &[("PATH", path.clone())],
    );
    assert!(!output.status.success(), "unmarked directory must fail");
    assert!(
        unrelated.join("keep.txt").exists(),
        "unrelated file was deleted"
    );

    let empty = directory.join("empty");
    std::fs::create_dir_all(&empty).expect("empty dir");
    let output = bash_tool(
        "pki.sh",
        &["--force", "--out", empty.to_str().expect("empty")],
        &[("PATH", path.clone())],
    );
    assert!(
        !output.status.success(),
        "unmarked empty directory must fail"
    );

    let pki = directory.join("pki");
    let output = bash_tool(
        "pki.sh",
        &["--force", "--out", pki.to_str().expect("pki")],
        &[("PATH", path.clone())],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(pki.join(".quantrule-pki").is_file(), "marker missing");
    std::fs::write(pki.join("keep.txt"), "keep").expect("marker sentinel");
    let output = bash_tool(
        "pki.sh",
        &["--force", "--out", pki.to_str().expect("pki")],
        &[("PATH", path)],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(pki.join(".quantrule-pki").is_file());
    assert!(pki.join("ca/root.key").is_file());
    assert!(
        pki.join("keep.txt").exists(),
        "rotation deleted an unrelated file"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn secrets_sh_percent_encodes_reserved_userinfo_characters() {
    let directory = temp_dir("secrets");
    let output = bash_tool(
        "secrets.sh",
        &["--out", directory.to_str().expect("out"), "--force"],
        &[
            ("QR_POSTGRES_PASSWORD", "a/b?c".to_owned()),
            ("QR_RABBITMQ_PASSWORD", "r#1".to_owned()),
            ("QR_OBJECT_STORE_PASSWORD", "obj/1?x".to_owned()),
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for name in [
        "qr_gateway_database_url",
        "qr_catalog_database_url",
        "qr_evidence_database_url",
        "qr_simulation_database_url",
        "qr_gateway_owner_database_url",
        "qr_catalog_owner_database_url",
        "qr_evidence_owner_database_url",
        "qr_simulation_owner_database_url",
    ] {
        let url = std::fs::read_to_string(directory.join(name)).expect("database url");
        assert!(url.contains(":a%2Fb%3Fc@postgres:5432/"), "{name}: {url}");
        assert!(!url.contains("a/b?c"), "{name}: raw password in {url}");
    }
    let queue = std::fs::read_to_string(directory.join("queue_url")).expect("queue url");
    assert!(queue.contains(":r%231@rabbitmq:5671/%2f"), "{queue}");
    let env = std::fs::read_to_string(directory.join("compose.env")).expect("compose env");
    assert!(env.contains("QR_POSTGRES_PASSWORD=a/b?c"), "{env}");
    assert!(env.contains("QR_RABBITMQ_PASSWORD=r#1"), "{env}");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn stateful_copy_passes_a_quoted_descriptor_path_literally() {
    let directory = temp_dir("stateful");
    let root = directory.join("root");
    let marker = directory.join("tmp/injected-marker");
    let literal = root.join("srv/quantrule/evil';touch${IFS}");
    // The malicious path embeds a shell command after a single quote and
    // semicolon; quoting must keep it one literal directory argument.
    let evil_path = format!(
        "/srv/quantrule/evil';touch${{IFS}}{}/tmp/injected-marker",
        directory.display()
    );
    let descriptor = directory.join("descriptor.json");
    let descriptor_value = serde_json::json!({
        "stateful": {
            "postgres": {"nodes": ["h1"]},
            "etcd": {"nodes": []},
            "haproxy": {"nodes": []},
            "rabbitmq": {"nodes": []},
            "minio": {"nodes": [], "drives": []}
        },
        "swarm": {"managers": ["h1"]},
        "backup": {"repo": {"kind": "posix", "path": evil_path}}
    });
    std::fs::write(&descriptor, descriptor_value.to_string()).expect("descriptor");
    let deploy = directory.join("fake-qr-deploy");
    write_executable(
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
    );
    let ssh = directory.join("fake-ssh");
    write_executable(
        &ssh,
        r#"#!/usr/bin/env bash
set -eu
shift
cmd=$*
cmd=${cmd//\/etc\/quantrule/$FAKE_ROOT/etc/quantrule}
cmd=${cmd//\/srv\/quantrule/$FAKE_ROOT/srv/quantrule}
exec bash -c "$cmd"
"#,
    );
    let output = Command::new("bash")
        .arg(tool("stateful.sh"))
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
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        !marker.exists(),
        "the semicolon/touch suffix executed as a shell command"
    );
    // The path is literal (with the embedded path separators), proving the
    // argument was passed positionally rather than evaluated as syntax.
    let marker_relative = marker
        .strip_prefix("/")
        .expect("absolute temp marker")
        .to_string_lossy();
    let expected_literal = literal.join(marker_relative.as_ref());
    assert!(
        expected_literal.exists(),
        "literal directory missing under {}",
        root.display()
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn lab_provisioning_requires_confirm_before_docker_or_ssh() {
    let directory = temp_dir("lab-confirm");
    let bin = directory.join("bin");
    std::fs::create_dir_all(&bin).expect("bin");
    let docker_marker = directory.join("docker-called");
    let ssh_marker = directory.join("ssh-called");
    write_executable(
        &bin.join("docker"),
        &format!(
            "#!/bin/sh\nprintf x > '{}'\nexit 1\n",
            docker_marker.display()
        ),
    );
    write_executable(
        &bin.join("ssh"),
        &format!("#!/bin/sh\nprintf x > '{}'\nexit 1\n", ssh_marker.display()),
    );
    let deploy = directory.join("fake-qr-deploy");
    write_executable(&deploy, "#!/bin/sh\nexit 0\n");
    let output = Command::new("bash")
        .arg(repo("deploy/v3/lab.sh"))
        .args(["--reference", "lab"])
        .env("QR_DEPLOY_BIN", &deploy)
        .env("QR_LAB_DOCKER", bin.join("docker"))
        .env("PATH", path_with(&bin))
        .output()
        .expect("run lab without confirm");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--confirm"), "{stderr}");
    assert!(
        !docker_marker.exists(),
        "lab contacted Docker without --confirm"
    );
    assert!(!ssh_marker.exists(), "lab contacted SSH without --confirm");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn remote_sh_uses_the_selected_podman_runtime_for_inspect() {
    let directory = temp_dir("remote-podman");
    let bin = directory.join("bin");
    let secrets = directory.join("secrets");
    let pki = directory.join("pki");
    std::fs::create_dir_all(&bin).expect("bin");
    std::fs::create_dir_all(&secrets).expect("secrets");
    for path in ["ca", "postgres", "etcd", "rabbitmq", "minio/CAs"] {
        std::fs::create_dir_all(pki.join(path)).expect("pki tree");
    }
    for path in [
        "ca.crt",
        "ca/root.crt",
        "ca/root.key",
        "ca/intermediate.crt",
        "ca/intermediate.key",
        "postgres/server.crt",
        "postgres/server.key",
        "postgres/ca.crt",
        "etcd/server.crt",
        "etcd/server.key",
        "etcd/peer.crt",
        "etcd/peer.key",
        "etcd/client.crt",
        "etcd/client.key",
        "etcd/ca.crt",
        "rabbitmq/server.crt",
        "rabbitmq/server.key",
        "rabbitmq/ca.crt",
        "minio/public.crt",
        "minio/private.key",
        "minio/CAs/ca.crt",
    ] {
        std::fs::write(pki.join(path), "fixture\n").expect("pki file");
    }
    for name in [
        "bash", "env", "grep", "head", "cat", "chmod", "mkdir", "mktemp", "mv", "rm", "sed", "awk",
        "tr", "od", "find", "sort", "paste", "basename", "dirname", "seq",
    ] {
        let source = PathBuf::from("/usr/bin").join(name);
        if source.exists() {
            symlink(&source, bin.join(name)).expect("symlink");
        }
    }
    write_executable(
        &bin.join("openssl"),
        r#"#!/bin/sh
if [ "$1" = "rand" ] && [ "$2" = "-hex" ]; then
  count=$(( $3 * 2 ))
  while [ "$count" -gt 0 ]; do
    printf 'a'
    count=$((count - 1))
  done
  printf '\n'
  exit 0
fi
exit 0
"#,
    );
    let docker_marker = directory.join("docker-called");
    write_executable(
        &bin.join("docker"),
        &format!(
            "#!/bin/sh\nprintf x > '{}'\nexit 1\n",
            docker_marker.display()
        ),
    );
    let podman_log = directory.join("podman.log");
    write_executable(
        &bin.join("podman"),
        &format!(
            r#"#!/bin/sh
printf '%s\n' "$*" >> '{log}'
case "$*" in
  *" version"*) exit 0 ;;
  *" images -q gateway"*) printf 'sha256:podmanimage\n'; exit 0 ;;
  *" ps -q"*) printf 'cid1\n'; exit 0 ;;
  *" build"*|*" create gateway"*|*" up -d --wait"*|*" cp "*|*" exec "*|*" kill "*) exit 0 ;;
  *"inspect --format"*".Name"*) printf '/quantrule-gateway-1\n'; exit 0 ;;
  *"inspect --format"*"PortBindings"*) printf '8080->8080/tcp \n'; exit 0 ;;
  inspect*) exit 1 ;;
  *) exit 0 ;;
esac
"#,
            log = podman_log.display()
        ),
    );
    write_executable(
        &bin.join("curl"),
        r#"#!/bin/sh
url=""
out=""
headers=""
write_out=""
auth=""
printf '%s\n' "$*" >> "$QR_FAKE_CURL_ARGV_LOG"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --config)
      if [ "$2" = "-" ]; then
        while IFS= read -r line; do
          case "$line" in
            *'Authorization: Bearer '*)
              auth=${line#*Authorization: Bearer }
              auth="Authorization: Bearer ${auth%\"}"
              ;;
          esac
        done
      fi
      shift 2
      ;;
    -o) out=$2; shift 2 ;;
    -D) headers=$2; shift 2 ;;
    -w) write_out=$2; shift 2 ;;
    -H)
      case "$2" in
        "Authorization: Bearer "*) auth=$2 ;;
      esac
      shift 2
      ;;
    http*) url=$1; shift ;;
    *) shift ;;
  esac
done
case "$url" in
  */health) exit 0 ;;
  */version) printf '{"image_digest":"sha256:podmanimage"}\n'; exit 0 ;;
  */profiles)
    case "$auth" in
      "Authorization: Bearer 0123456789abcdef0123456789abcdef") code=200 ;;
      *) code=401 ;;
    esac
    if [ "$code" = 401 ]; then
      if [ -n "$headers" ]; then
        printf 'HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Bearer\r\n' > "$headers"
      fi
      if [ -n "$out" ] && [ "$out" != /dev/null ]; then
        printf '{"error":{"code":"auth.unauthorized"}}' > "$out"
      fi
    fi
    if [ -n "$write_out" ]; then printf '%s' "$code"; fi
    exit 0
    ;;
esac
exit 1
"#,
    );
    let curl_args_log = directory.join("curl-argv.log");
    std::fs::write(
        secrets.join("compose.env"),
        "QR_POSTGRES_PASSWORD=remote-postgres-pass\nQR_RABBITMQ_PASSWORD=remote-rabbit-pass\nQR_OBJECT_STORE_PASSWORD=remote-object-pass\n",
    )
    .expect("env file");
    let output = Command::new("bash")
        .arg(tool("remote.sh"))
        .env("PATH", bin.display().to_string())
        .env("COMPOSE", "podman compose")
        .env("QR_SECRETS_DIR", &secrets)
        .env("QR_PKI_DIR", &pki)
        .env("QR_BEARER_TOKEN", "0123456789abcdef0123456789abcdef")
        .env("QR_URL", "http://example.test")
        .env("PODMAN_LOG", &podman_log)
        .env("QR_FAKE_CURL_ARGV_LOG", &curl_args_log)
        .output()
        .expect("run remote.sh");
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let log = std::fs::read_to_string(&podman_log).expect("podman log");
    assert!(log.contains("inspect --format {{.Name}} cid1"), "{log}");
    assert!(log.contains("inspect --format {{range"), "{log}");
    let curl_argv = std::fs::read_to_string(&curl_args_log).expect("curl argv log");
    assert!(
        !curl_argv.contains("0123456789abcdef0123456789abcdef"),
        "remote.sh passed the bearer token in curl arguments:\n{curl_argv}"
    );
    assert!(
        !docker_marker.exists(),
        "remote.sh fell back to docker instead of the selected runtime:\n{log}"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn secrets_refuses_unsafe_destinations_and_preserves_unrelated_files() {
    let directory = temp_dir("secrets-out");
    let output = bash_tool("secrets.sh", &["--out", ""], &[]);
    assert!(!output.status.success(), "empty --out must fail");

    let output = bash_tool("secrets.sh", &["--out", "/"], &[]);
    assert!(!output.status.success(), "/ must fail");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("refusing --out /"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let home = directory.join("home");
    std::fs::create_dir_all(&home).expect("home");
    std::fs::write(home.join("keep.txt"), "keep").expect("home sentinel");
    let output = bash_tool(
        "secrets.sh",
        &["--out", home.to_str().expect("home")],
        &[("HOME", home.display().to_string())],
    );
    assert!(!output.status.success(), "home must fail");
    assert!(home.join("keep.txt").exists(), "home file was touched");

    let unrelated = directory.join("unrelated");
    std::fs::create_dir_all(&unrelated).expect("unrelated");
    std::fs::write(unrelated.join("keep.txt"), "keep").expect("sentinel");
    let output = bash_tool(
        "secrets.sh",
        &["--out", unrelated.to_str().expect("unrelated")],
        &[],
    );
    assert!(!output.status.success(), "unmarked directory must fail");
    assert!(unrelated.join("keep.txt").exists(), "sentinel was touched");

    let link = directory.join("link");
    symlink(&unrelated, &link).expect("symlink");
    let output = bash_tool("secrets.sh", &["--out", link.to_str().expect("link")], &[]);
    assert!(!output.status.success(), "symlink must fail");

    let file = directory.join("file");
    std::fs::write(&file, "x").expect("file");
    let output = bash_tool("secrets.sh", &["--out", file.to_str().expect("file")], &[]);
    assert!(!output.status.success(), "non-directory must fail");
    let _ = std::fs::remove_dir_all(directory);
}
