//! Validate and flag-surface tests for the deploy CLI.

use serde_json::Value;

use super::support::{
    descriptor_value, local_descriptor, repo, run, stderr, stdout, temp_dir, write_v2,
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
