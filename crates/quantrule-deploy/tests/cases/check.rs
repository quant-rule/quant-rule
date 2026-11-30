//! Check tests for the deploy CLI.

use super::support::{
    descriptor_value, error_fixture, local_descriptor, probe_fixture, run, run_env, run_envs,
    stderr, stdout, temp_dir, write_v2,
};

#[test]
fn v3_check_passes_with_a_healthy_recorded_probe() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let descriptor = descriptor_value(&descriptor_path);
    let digest = descriptor["image"]["digest"].as_str().expect("digest");
    let fixture = probe_fixture(&directory, &descriptor, digest, "healthy");
    let output = run_env(
        &["check", descriptor_path.to_str().expect("path")],
        "QR_DEPLOY_PROBE_FIXTURE",
        fixture.to_str().expect("fixture"),
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    assert!(
        printed.contains("evidence\tHA profile (unverified)"),
        "{printed}"
    );
    assert!(printed.contains(digest), "{printed}");
    assert!(printed.contains("ingress"), "{printed}");
    assert!(printed.contains("secret\tgateway_token"), "{printed}");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_fails_on_a_digest_mismatch() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let descriptor = descriptor_value(&descriptor_path);
    let fixture = probe_fixture(
        &directory,
        &descriptor,
        &format!("sha256:{}", "b".repeat(64)),
        "healthy",
    );
    let output = run_env(
        &["check", descriptor_path.to_str().expect("path")],
        "QR_DEPLOY_PROBE_FIXTURE",
        fixture.to_str().expect("fixture"),
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("does not match"),
        "{}",
        stdout(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_fails_on_an_unhealthy_ingress() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let descriptor = descriptor_value(&descriptor_path);
    let digest = descriptor["image"]["digest"].as_str().expect("digest");
    let fixture = probe_fixture(&directory, &descriptor, digest, "down");
    let output = run_env(
        &["check", descriptor_path.to_str().expect("path")],
        "QR_DEPLOY_PROBE_FIXTURE",
        fixture.to_str().expect("fixture"),
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("state is down"),
        "{}",
        stdout(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_reports_an_unreachable_probe() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let fixture = error_fixture(&directory, "connection refused");
    let output = run_env(
        &["check", descriptor_path.to_str().expect("path")],
        "QR_DEPLOY_PROBE_FIXTURE",
        fixture.to_str().expect("fixture"),
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("connection refused"),
        "{}",
        stdout(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_reports_a_wrong_tls_or_san() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let fixture = error_fixture(
        &directory,
        "invalid peer certificate: certificate is not valid for the requested name",
    );
    let output = run_env(
        &["check", descriptor_path.to_str().expect("path")],
        "QR_DEPLOY_PROBE_FIXTURE",
        fixture.to_str().expect("fixture"),
    );
    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(
        printed.contains("not valid for the requested name"),
        "{printed}"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_files_reports_a_missing_secret() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let mut value = descriptor_value(&descriptor_path);
    let missing = directory.join("missing-token");
    value["secrets"]["files"]["gateway_token"] = serde_json::json!(missing.display().to_string());
    std::fs::write(&descriptor_path, value.to_string()).expect("descriptor");
    let descriptor = descriptor_value(&descriptor_path);
    let digest = descriptor["image"]["digest"].as_str().expect("digest");
    let fixture = probe_fixture(&directory, &descriptor, digest, "healthy");
    let output = run_env(
        &["check", descriptor_path.to_str().expect("path")],
        "QR_DEPLOY_PROBE_FIXTURE",
        fixture.to_str().expect("fixture"),
    );
    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(printed.contains("deploy.file.unreadable"), "{printed}");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_refuses_a_second_public_port() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let mut value = descriptor_value(&descriptor_path);
    value["ingress"]["port"] = serde_json::json!(8443);
    std::fs::write(&descriptor_path, value.to_string()).expect("descriptor");
    let output = run(&["check", descriptor_path.to_str().expect("path")]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("deploy.ingress.port"),
        "{}",
        stderr(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_reports_a_missing_openssl_as_limited() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let descriptor = descriptor_value(&descriptor_path);
    let digest = descriptor["image"]["digest"].as_str().expect("digest");
    let fixture = probe_fixture(&directory, &descriptor, digest, "healthy");
    let missing = directory.join("no-openssl-here");
    let output = run_envs(
        &["check", descriptor_path.to_str().expect("path")],
        &[
            (
                "QR_DEPLOY_PROBE_FIXTURE",
                fixture.to_str().expect("fixture"),
            ),
            (
                "QR_DEPLOY_OPENSSL",
                missing.to_str().expect("missing openssl"),
            ),
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(
        printed.contains("FAIL\tingress\tcertificate\tlimited"),
        "{printed}"
    );
    assert!(printed.contains("cannot run"), "{printed}");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_labels_a_lab_as_simulated_ha() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let mut value = descriptor_value(&descriptor_path);
    value["profile"] = serde_json::json!("lab-single-host");
    std::fs::write(&descriptor_path, value.to_string()).expect("descriptor");
    let descriptor = descriptor_value(&descriptor_path);
    let digest = descriptor["image"]["digest"].as_str().expect("digest");
    let fixture = probe_fixture(&directory, &descriptor, digest, "healthy");
    let output = run_env(
        &["check", descriptor_path.to_str().expect("path")],
        "QR_DEPLOY_PROBE_FIXTURE",
        fixture.to_str().expect("fixture"),
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let printed = stdout(&output);
    assert!(printed.contains("Simulated HA"), "{printed}");
    assert!(!printed.contains("Real HA"), "{printed}");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_with_out_reads_the_rendered_stateful_tree() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let descriptor = descriptor_value(&descriptor_path);
    let digest = descriptor["image"]["digest"].as_str().expect("digest");
    let fixture = probe_fixture(&directory, &descriptor, digest, "healthy");
    let out = directory.join("out");
    let render = run(&[
        "render",
        descriptor_path.to_str().expect("path"),
        "--out",
        out.to_str().expect("path"),
        "--target",
        "all",
    ]);
    assert!(render.status.success(), "{}", stderr(&render));
    let output = run_envs(
        &[
            "check",
            descriptor_path.to_str().expect("path"),
            "--out",
            out.to_str().expect("path"),
        ],
        &[(
            "QR_DEPLOY_PROBE_FIXTURE",
            fixture.to_str().expect("fixture"),
        )],
    );
    assert!(
        output.status.success(),
        "{}{}",
        stdout(&output),
        stderr(&output)
    );
    let printed = stdout(&output);
    for expected in [
        "ok\tstateful\trender tree\tcomplete",
        "ok\tstateful\tpatroni\tsynchronous-mode",
        "ok\tstateful\tetcd\tclient-tls",
        "ok\tstateful\thaproxy\thealth-check",
        "ok\tstateful\tmanifest\tsans",
        "ok\tstateful\tpostgres certificate\tsan",
        "ok\tstateful\tetcd peer certificate\tsan",
    ] {
        assert!(printed.contains(expected), "{expected}: {printed}");
    }
    let env_output = run_envs(
        &["check", descriptor_path.to_str().expect("path")],
        &[
            (
                "QR_DEPLOY_PROBE_FIXTURE",
                fixture.to_str().expect("fixture"),
            ),
            ("QR_DEPLOY_OUT", out.to_str().expect("out")),
        ],
    );
    assert!(
        env_output.status.success(),
        "{}{}",
        stdout(&env_output),
        stderr(&env_output)
    );
    assert!(
        stdout(&env_output).contains("ok\tstateful\trender tree\tcomplete"),
        "{}",
        stdout(&env_output)
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_with_out_reports_a_missing_stateful_file() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let descriptor = descriptor_value(&descriptor_path);
    let digest = descriptor["image"]["digest"].as_str().expect("digest");
    let fixture = probe_fixture(&directory, &descriptor, digest, "healthy");
    let out = directory.join("out");
    let render = run(&[
        "render",
        descriptor_path.to_str().expect("path"),
        "--out",
        out.to_str().expect("path"),
        "--target",
        "all",
    ]);
    assert!(render.status.success(), "{}", stderr(&render));
    std::fs::remove_file(out.join("patroni-infra-1.yml")).expect("remove patroni");
    let output = run_envs(
        &[
            "check",
            descriptor_path.to_str().expect("path"),
            "--out",
            out.to_str().expect("path"),
        ],
        &[(
            "QR_DEPLOY_PROBE_FIXTURE",
            fixture.to_str().expect("fixture"),
        )],
    );
    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(
        printed.contains("FAIL\tstateful\trender tree\tmissing"),
        "{printed}"
    );
    assert!(printed.contains("patroni-infra-1.yml"), "{printed}");
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_check_out_is_v3_only() {
    let directory = temp_dir();
    let v2 = write_v2(&directory);
    let output = run(&[
        "check",
        v2.to_str().expect("path"),
        "--out",
        directory.join("out").to_str().expect("out"),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("only valid for quantrule.deploy/v3"),
        "{}",
        stderr(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}
