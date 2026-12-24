//! Shared fixtures and process helpers for the deploy CLI tests.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_qr-deploy")
}

pub fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

pub fn temp_dir() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "qr-deploy-cli-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("temp dir");
    path
}

pub fn run(args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .output()
        .expect("run qr-deploy")
}

pub fn run_env(args: &[&str], key: &str, value: &str) -> Output {
    run_envs(args, &[(key, value)])
}

pub fn run_envs(args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new(binary());
    command.args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    if !envs.iter().any(|(key, _)| *key == "QR_DEPLOY_OPENSSL") {
        command.env("QR_DEPLOY_OPENSSL", default_openssl());
    }
    command.output().expect("run qr-deploy")
}

/// One fake `openssl` per test process; the fixture certificate is not a real one.
pub fn default_openssl() -> &'static Path {
    static PATH: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        let path = std::env::temp_dir().join(format!("qr-fake-openssl-{}", std::process::id()));
        write_mode(
            &path,
            "#!/bin/sh\nprintf 'Certificate will not expire\\nX509v3 Subject Alternative Name:\\n    DNS:quantrule.dev, DNS:postgres, DNS:patroni-infra-1, DNS:patroni-infra-2, DNS:patroni-infra-3, DNS:etcd-infra-1, DNS:etcd-infra-2, DNS:etcd-infra-3, DNS:rabbitmq, DNS:rabbitmq-infra-1, DNS:rabbitmq-infra-2, DNS:rabbitmq-infra-3, DNS:minio, DNS:minio-infra-1, DNS:minio-infra-2, DNS:minio-infra-3, DNS:minio-infra-4, DNS:minio-lab-1, DNS:minio-lab-2, DNS:minio-lab-3\\n'\nexit 0\n",
            0o755,
        );
        path
    })
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub fn write_mode(path: &Path, content: &str, mode: u32) {
    std::fs::write(path, content).expect("write file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("mode");
    }
    #[cfg(not(unix))]
    let _ = mode;
}

pub fn stage_pki(directory: &Path) -> PathBuf {
    let root = directory.join("pki");
    std::fs::create_dir_all(root.join("postgres")).expect("postgres pki");
    std::fs::create_dir_all(root.join("etcd")).expect("etcd pki");
    std::fs::create_dir_all(root.join("rabbitmq")).expect("rabbitmq pki");
    std::fs::create_dir_all(root.join("minio/CAs")).expect("minio pki");
    let ca = root.join("ca.crt");
    write_mode(&ca, "fixture CA\n", 0o644);
    for (directory, name) in [
        ("postgres", "server"),
        ("etcd", "server"),
        ("etcd", "peer"),
        ("etcd", "client"),
        ("rabbitmq", "server"),
    ] {
        write_mode(
            &root.join(directory).join(format!("{name}.crt")),
            "fixture certificate\n",
            0o644,
        );
        write_mode(
            &root.join(directory).join(format!("{name}.key")),
            "fixture key\n",
            0o600,
        );
    }
    write_mode(
        &root.join("minio/public.crt"),
        "fixture certificate\n",
        0o644,
    );
    write_mode(&root.join("minio/private.key"), "fixture key\n", 0o600);
    write_mode(&root.join("minio/CAs/ca.crt"), "fixture CA\n", 0o644);
    ca
}

/// Create a descriptor whose secret and CA paths are local, mode-600 copies.
pub fn local_descriptor(directory: &Path) -> PathBuf {
    local_descriptor_from("deploy/v3/deploy.example.json", directory)
}

/// Stage local secret, PKI, and ingress copies for one descriptor source.
pub fn local_descriptor_from(source: &str, directory: &Path) -> PathBuf {
    let mut value: Value =
        serde_json::from_str(&std::fs::read_to_string(repo(source)).expect("descriptor"))
            .expect("JSON");
    let files = value["secrets"]["files"].as_object_mut().expect("files");
    for (name, path) in files.iter_mut() {
        let content = std::fs::read_to_string(repo(&format!("deploy/v3/secrets/{name}")))
            .expect("fixture secret");
        let destination = directory.join(name);
        write_mode(&destination, &content, 0o600);
        *path = serde_json::json!(destination.display().to_string());
    }
    let ca = stage_pki(directory);
    for endpoint in ["database", "queue", "object_store"] {
        value["endpoints"][endpoint]["tls_ca"] = serde_json::json!(ca.display().to_string());
    }
    let certificate = directory.join("ingress.crt");
    let key = directory.join("ingress.key");
    write_mode(
        &certificate,
        &std::fs::read_to_string(repo("deploy/v3/pki/ingress.crt")).expect("fixture cert"),
        0o644,
    );
    write_mode(
        &key,
        &std::fs::read_to_string(repo("deploy/v3/pki/ingress-key.pem")).expect("fixture key"),
        0o600,
    );
    value["ingress"]["files"] = serde_json::json!({
        "certificate": certificate.display().to_string(),
        "key": key.display().to_string(),
    });
    let path = directory.join("deploy.json");
    std::fs::write(&path, value.to_string()).expect("descriptor");
    path
}

pub fn descriptor_value(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).expect("descriptor")).expect("JSON")
}

pub fn probe_fixture(
    directory: &Path,
    descriptor: &Value,
    version_digest: &str,
    state: &str,
) -> PathBuf {
    let dns = descriptor["ingress"]["dns"].as_str().expect("dns");
    let body = format!(r#"{{"state":"{state}"}}"#);
    let version = format!(r#"{{"image_digest":"{version_digest}"}}"#);
    let mut responses = serde_json::Map::new();
    for path in ["health", "ready"] {
        responses.insert(
            format!("https://{dns}/{path}"),
            serde_json::json!({
                "status": 200,
                "headers": {
                    "strict-transport-security": "max-age=31536000; includeSubDomains",
                    "x-content-type-options": "nosniff",
                    "referrer-policy": "no-referrer"
                },
                "body": body
            }),
        );
    }
    responses.insert(
        format!("https://{dns}/version"),
        serde_json::json!({"status": 200, "body": version}),
    );
    responses.insert(
        format!("http://{dns}/"),
        serde_json::json!({"error": "connection refused"}),
    );
    let path = directory.join("probe.json");
    std::fs::write(&path, serde_json::Value::Object(responses).to_string()).expect("fixture");
    path
}

pub fn error_fixture(directory: &Path, error: &str) -> PathBuf {
    let path = directory.join("probe-error.json");
    let fixture = serde_json::json!({
        "https://quantrule.dev/health": {"error": error},
        "https://quantrule.dev/ready": {"error": error},
        "https://quantrule.dev/version": {"error": error},
        "http://quantrule.dev/": {"error": error},
    });
    std::fs::write(&path, fixture.to_string()).expect("fixture");
    path
}

pub fn walk(directory: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(directory).expect("read dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}

pub fn write_v2(directory: &Path) -> PathBuf {
    let mut value: Value = serde_json::from_str(
        &std::fs::read_to_string(repo("deploy/multi-host/deploy.example.json"))
            .expect("v2 example"),
    )
    .expect("v2 JSON");
    value["image"]["digest"] = serde_json::json!(format!("sha256:{}", "3".repeat(64)));
    let path = directory.join("v2.json");
    std::fs::write(&path, value.to_string()).expect("v2 descriptor");
    path
}
