//! Validate and flag-surface tests for the deploy CLI.

use serde_json::Value;

use super::support::{
    descriptor_value, local_descriptor, local_descriptor_from, repo, run, run_env, stderr, stdout,
    temp_dir, write_mode, write_v2,
};

#[test]
fn v3_validate_dispatches_and_reports_the_profile() {
    let sample = repo("deploy/v3/deploy.example.json");
    let output = run(&["validate", sample.to_str().expect("path")]);
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    assert!(
        printed.contains("ok: v3 swarm-ha, 11 hosts, 7 services"),
        "{printed}"
    );
    assert!(
        printed.contains("ingress quantrule.dev:443 (files not checked; pass --files)"),
        "{printed}"
    );
}

#[test]
fn v3_validate_refuses_an_even_or_undeclared_manager_set() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let mut value = descriptor_value(&descriptor_path);
    value["swarm"]["managers"] = serde_json::json!(["edge-1", "core-1"]);
    std::fs::write(&descriptor_path, value.to_string()).expect("descriptor");
    let output = run(&["validate", descriptor_path.to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("deploy.swarm.managers"),
        "{}",
        stderr(&output)
    );

    let mut value = descriptor_value(&descriptor_path);
    value["swarm"]["managers"] = serde_json::json!(["edge-1", "core-1", "missing"]);
    std::fs::write(&descriptor_path, value.to_string()).expect("descriptor");
    let output = run(&["validate", descriptor_path.to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("not declared in hosts"),
        "{}",
        stderr(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v2_validate_output_is_unchanged() {
    let directory = temp_dir();
    let mut value: Value = serde_json::from_str(
        &std::fs::read_to_string(repo("deploy/multi-host/deploy.example.json"))
            .expect("v2 example"),
    )
    .expect("v2 JSON");
    let digest = "3f5a9c1e7b2d4f608a1c3e5d7b9f0a2c4e6d8f1b3a5c7e9d0f2a4c6e8b1d3f5a";
    value["image"]["digest"] = serde_json::json!(format!("sha256:{digest}"));
    let descriptor = directory.join("deploy.json");
    std::fs::write(&descriptor, value.to_string()).expect("descriptor");

    let output = run(&["validate", descriptor.to_str().expect("path")]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "ok: 4 hosts, 6 services, image sha256:{digest}, gate wireguard (secrets not checked; pass --secrets)\n"
        )
    );
    let _ = std::fs::remove_dir_all(directory);
}
#[test]
fn v3_validate_files_checks_the_staged_secrets() {
    let directory = temp_dir();
    let descriptor = local_descriptor(&directory);
    let output = run(&["validate", descriptor.to_str().expect("path"), "--files"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("files checked"),
        "{}",
        stdout(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}

const REAL_STYLE: &str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn unblock_fixture_images(value: &mut Value) {
    value["image"]["digest"] = serde_json::json!(REAL_STYLE);
    for name in ["minio", "minio_client", "patroni"] {
        value["images"][name]["digest"] = serde_json::json!(REAL_STYLE);
    }
}

fn generated_secrets() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "data_database_url",
            "postgres://qr_catalog_app:gen-da-a1b2c3d4e5f60718@postgres:5432/qr_catalog?sslmode=verify-full",
        ),
        (
            "data_owner_database_url",
            "postgres://qr_catalog_owner:gen-do-b1c2d3e4f5061728@postgres:5432/qr_catalog?sslmode=verify-full",
        ),
        (
            "evidence_database_url",
            "postgres://qr_evidence_app:gen-ea-c1d2e3f405162738@postgres:5432/qr_evidence?sslmode=verify-full",
        ),
        (
            "evidence_owner_database_url",
            "postgres://qr_evidence_owner:gen-eo-d1e2f30415263748@postgres:5432/qr_evidence?sslmode=verify-full",
        ),
        (
            "gateway_database_url",
            "postgres://qr_gateway_app:gen-ga-e1f2031425364758@postgres:5432/qr_gateway?sslmode=verify-full",
        ),
        (
            "gateway_owner_database_url",
            "postgres://qr_gateway_owner:gen-go-f102132435465768@postgres:5432/qr_gateway?sslmode=verify-full",
        ),
        (
            "gateway_token",
            "gen-token-0a1b2c3d4e5f60718293a4b5c6d7e8f9",
        ),
        ("minio_root_password", "gen-mroot-1122334455667788"),
        ("minio_root_user", "gen-mroot-user-8899aabb"),
        (
            "object_archive_reader_secret_key",
            "gen-areader-99887766554433221100ffeeddccbbaa",
        ),
        ("object_store_access_key", "qr_app"),
        (
            "object_store_secret_key",
            "gen-ostore-00112233445566778899aabbccddeeff",
        ),
        (
            "patroni_replication_password",
            "gen-repl-102030405060708090a0b0c0d0e0f001",
        ),
        (
            "patroni_rest_password",
            "gen-rest-2030405060708090a0b0c0d0e0f01011",
        ),
        (
            "patroni_rewind_password",
            "gen-rewind-30405060708090a0b0c0d0e0f0201221",
        ),
        ("pgbackrest_cipher_pass", "gen-cipher-405060708090a0b0c0"),
        ("pgbackrest_s3_access_key", "gen_repo_access"),
        (
            "pgbackrest_s3_secret_key",
            "gen-repo-secret-5060708090a0b0c0d0e0f001",
        ),
        (
            "postgres_superuser_password",
            "gen-superuser-60708090a0b0c0d0e0f00102",
        ),
        (
            "queue_url",
            "amqps://qr_queue:gen-queue-708090a0b0c0d0e0f0010203@rabbitmq:5671/%2f",
        ),
        (
            "rabbitmq_erlang_cookie",
            "gen-cookie-8090a0b0c0d0e0f00102030405060708",
        ),
        (
            "simulation_database_url",
            "postgres://qr_simulation_app:gen-sa-90a0b0c0d0e0f0010203@postgres:5432/qr_simulation?sslmode=verify-full",
        ),
        (
            "simulation_owner_database_url",
            "postgres://qr_simulation_owner:gen-so-a0b0c0d0e0f00102030405@postgres:5432/qr_simulation?sslmode=verify-full",
        ),
    ]
}

#[test]
fn release_files_refuse_fixture_secrets_and_accept_generated_or_lab_opt_in() {
    for source in ["deploy/v3/deploy.example.json", "deploy/v3/deploy.lab.json"] {
        let directory = temp_dir();
        let descriptor_path = local_descriptor_from(source, &directory);
        let mut value = descriptor_value(&descriptor_path);
        unblock_fixture_images(&mut value);
        let descriptor_path_string = descriptor_path.display().to_string();
        std::fs::write(&descriptor_path, value.to_string()).expect("descriptor");

        let output = run(&["validate", &descriptor_path_string, "--files", "--release"]);
        assert_eq!(output.status.code(), Some(1), "{source}");
        assert!(
            stderr(&output).contains("deploy.secret.fixture"),
            "{source}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("secrets.files."),
            "{source}: {}",
            stderr(&output)
        );

        let output = run_env(
            &["validate", &descriptor_path_string, "--files", "--release"],
            "QR_DEPLOY_ALLOW_FIXTURE_SECRETS",
            "1",
        );
        assert!(output.status.success(), "{source}: {}", stderr(&output));
        let output = run(&[
            "validate",
            &descriptor_path_string,
            "--files",
            "--release",
            "--allow-fixture-secrets",
        ]);
        assert!(output.status.success(), "{source}: {}", stderr(&output));

        for (name, content) in generated_secrets() {
            write_mode(&directory.join(name), &format!("{content}\n"), 0o600);
        }
        let output = run(&["validate", &descriptor_path_string, "--files", "--release"]);
        assert!(output.status.success(), "{source}: {}", stderr(&output));
        let _ = std::fs::remove_dir_all(directory);
    }
}

#[test]
fn the_old_and_new_flag_surfaces_do_not_cross() {
    let directory = temp_dir();
    let v2 = write_v2(&directory);
    let output = run(&["validate", v2.to_str().expect("path"), "--files"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("only valid for quantrule.deploy/v3"));

    let v3 = repo("deploy/v3/deploy.example.json");
    let output = run(&[
        "validate",
        v3.to_str().expect("path"),
        "--secrets",
        "secrets.env",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("use --files"));
    let output = run(&["check", v2.to_str().expect("path"), "--remote", "docker"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("only valid for quantrule.deploy/v3"),
        "{}",
        stderr(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}
