//! Contract tests for the one-way object archive tool.
//!
//! The live mirror needs an operator-provided source and target; it is not part
//! of the fast gate. These tests pin the preview, the confirmation gate, the
//! distinct-bucket refusal, the absence of a destructive or replication flag,
//! and the no-secret-on-argv rule.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn tool() -> PathBuf {
    repo("tools/object-archive.sh")
}

#[test]
fn the_preview_is_docker_free_and_names_one_way_mirror_and_evidence() {
    let output = Command::new(tool())
        .arg("--preview")
        .env("QR_OBJECT_ARCHIVE_MC", "/nonexistent/mc")
        .env("QR_OBJECT_ARCHIVE_IMAGE", "missing")
        .output()
        .expect("object-archive --preview");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "preview (no Docker, jq, mc, SSH, or secret file is read)",
        "mode: archive",
        "mc mirror --overwrite --summary",
        "no --remove, no --watch, no mc replicate",
        "count/bytes and a SHA-256 for every key copied by this run",
        "target identity redacted",
        "Measured for this run only",
        "archive, not object replication",
        "object_replication stays false",
        "claim a second site, version history, or Real HA",
        "restore mode mirrors the archive into a fresh scratch bucket before rows",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

#[test]
fn a_live_archive_requires_confirm_before_any_host_is_contacted() {
    let output = Command::new(tool()).output().expect("object-archive");
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("requires --confirm"), "{text}");
    assert!(text.contains("no host was contacted"), "{text}");
}

#[test]
fn the_source_and_target_bucket_must_differ() {
    let output = Command::new(tool())
        .args([
            "--preview",
            "--source-bucket",
            "quantrule",
            "--target-bucket",
            "quantrule",
        ])
        .output()
        .expect("object-archive same bucket");
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(
        text.contains("source and target buckets must differ"),
        "{text}"
    );
}

#[test]
fn restore_mode_is_one_way_and_does_not_delete_the_archive() {
    let output = Command::new(tool())
        .args(["--preview", "--restore"])
        .output()
        .expect("object-archive --restore --preview");
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("mode: restore"), "{text}");
    assert!(
        text.contains("it never deletes the archive"),
        "the restore preview must not delete the archive: {text}"
    );
}

#[test]
fn restore_defaults_source_to_the_archive_target_and_requires_a_fresh_target() {
    let directory = std::env::temp_dir().join(format!(
        "qr-object-archive-restore-defaults-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("directory");
    let descriptor = directory.join("deploy.json");
    std::fs::write(
        &descriptor,
        r#"{"backup":{"object_archive":{"enabled":true,"target":"quantrule-archive"},"object_replication":false},"endpoints":{"object_store":{"scheme":"https","host":"minio","port":9000,"tls_ca":"/ca.crt"}}}"#,
    )
    .expect("descriptor");
    let output = Command::new(tool())
        .args([
            "--preview",
            "--restore",
            "--descriptor",
            descriptor.to_str().expect("path"),
            "--target-bucket",
            "quantrule-dr-test",
        ])
        .output()
        .expect("object-archive restore preview");
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("source: bucket quantrule-archive"), "{text}");
    assert!(text.contains("target: quantrule-dr-test"), "{text}");

    let output = Command::new(tool())
        .args([
            "--preview",
            "--restore",
            "--descriptor",
            descriptor.to_str().expect("path"),
            "--source-bucket",
            "quantrule-archive",
            "--target-bucket",
            "quantrule-archive",
        ])
        .output()
        .expect("object-archive same-bucket restore");
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(
        text.contains("source and target buckets must differ"),
        "{text}"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn a_live_restore_reads_the_archive_target_and_writes_restore_evidence() {
    use std::os::unix::fs::PermissionsExt;

    let directory = std::env::temp_dir().join(format!(
        "qr-object-archive-restore-live-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    let bin = directory.join("bin");
    std::fs::create_dir_all(&bin).expect("bin");
    let ca = directory.join("ca.crt");
    std::fs::write(&ca, "fixture CA\n").expect("CA");
    let descriptor = directory.join("deploy.json");
    std::fs::write(
        &descriptor,
        format!(
            r#"{{"backup":{{"object_archive":{{"enabled":true,"target":"quantrule-archive"}},"object_replication":false}},"endpoints":{{"object_store":{{"scheme":"https","host":"minio","port":9000,"tls_ca":"{}"}}}}}}"#,
            ca.display()
        ),
    )
    .expect("descriptor");
    let source_access = directory.join("source.access");
    let source_secret = directory.join("source.secret");
    let target_access = directory.join("target.access");
    let target_secret = directory.join("target.secret");
    for path in [
        &source_access,
        &source_secret,
        &target_access,
        &target_secret,
    ] {
        std::fs::write(path, "fixture-key\n").expect("credential");
    }
    let fake_mc = bin.join("mc");
    std::fs::write(
        &fake_mc,
        r#"#!/usr/bin/env bash
set -eu
printf '%s\n' "$*" >> "$FAKE_MC_LOG"
case "$*" in
  *" mb "*) exit 0 ;;
  *" mirror "*) printf '%s\n' '{"status":"success","target":"qr-target/quantrule-dr-test/object.txt","size":3}'; exit 0 ;;
  *" du "*) printf '%s\n' '{"objects":1,"size":3}'; exit 0 ;;
  *" cat "*) printf 'abc'; exit 0 ;;
esac
exit 0
"#,
    )
    .expect("fake mc");
    std::fs::set_permissions(&fake_mc, std::fs::Permissions::from_mode(0o755))
        .expect("chmod fake mc");
    let mc_log = directory.join("mc.log");
    let evidence = directory.join("restore.json");
    let output = Command::new(tool())
        .args(["--restore", "--confirm"])
        .env("DESCRIPTOR", &descriptor)
        .env(
            "QR_OBJECT_ARCHIVE_TARGET_URL",
            "https://scratch.example:9000",
        )
        .env("QR_OBJECT_ARCHIVE_TARGET_BUCKET", "quantrule-dr-test")
        .env("QR_OBJECT_ARCHIVE_SOURCE_ACCESS_KEY_FILE", &source_access)
        .env("QR_OBJECT_ARCHIVE_SOURCE_SECRET_KEY_FILE", &source_secret)
        .env("QR_OBJECT_ARCHIVE_TARGET_ACCESS_KEY_FILE", &target_access)
        .env("QR_OBJECT_ARCHIVE_TARGET_SECRET_KEY_FILE", &target_secret)
        .env("QR_OBJECT_ARCHIVE_CA", &ca)
        .env("QR_OBJECT_ARCHIVE_MC", &fake_mc)
        .env("QR_OBJECT_ARCHIVE_EVIDENCE", &evidence)
        .env("FAKE_MC_LOG", &mc_log)
        .output()
        .expect("restore live fixture");
    assert!(
        output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let document: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&evidence).expect("evidence"))
            .expect("evidence JSON");
    assert_eq!(document["mode"], "restore", "{document}");
    assert_eq!(document["source_bucket"], "quantrule-archive", "{document}");
    assert_eq!(document["target_bucket"], "quantrule-dr-test", "{document}");
    let mc = std::fs::read_to_string(&mc_log).expect("mc log");
    assert!(mc.contains("qr-source/quantrule-archive"), "{mc}");
    assert!(mc.contains("qr-target/quantrule-dr-test"), "{mc}");
    assert!(
        !mc.contains("qr-source/quantrule "),
        "restore must not re-archive the live quantrule bucket: {mc}"
    );
    let manifest = std::fs::read_to_string(evidence.with_extension("manifest")).expect("manifest");
    assert!(
        manifest.contains(
            "# mode=restore source_bucket=quantrule-archive target_bucket=quantrule-dr-test"
        ),
        "{manifest}"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn the_tool_is_valid_shell() {
    let output = Command::new("bash")
        .arg("-n")
        .arg(tool())
        .output()
        .expect("bash -n");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn no_destructive_or_replication_flag_is_executed() {
    let text = std::fs::read_to_string(tool()).expect("object-archive.sh");
    for forbidden in [
        "--remove",
        "--watch",
        "mc replicate",
        "mc rm",
        "mc delete",
        "docker stack rm",
        "docker volume rm",
        "docker secret rm",
        "docker config rm",
        "docker node rm",
        "docker service rm",
        "docker swarm leave",
        "mc admin policy remove local quantrule-app",
    ] {
        for line in text.lines() {
            let code = line.trim_start();
            if code.starts_with('#') || code.starts_with("object-archive:") {
                continue;
            }
            assert!(
                !code.contains(forbidden),
                "{forbidden} appears in an executable line: {line}"
            );
        }
    }
}

#[test]
fn no_secret_is_passed_on_a_command_line() {
    let text = std::fs::read_to_string(tool()).expect("object-archive.sh");
    for forbidden in [
        "mc alias set",
        "--secret-key",
        "--access-key",
        "--secret_key",
        "--access_key",
        "AWS_SECRET_ACCESS_KEY=",
        "AWS_ACCESS_KEY_ID=",
    ] {
        for line in text.lines() {
            let code = line.trim_start();
            if code.starts_with('#') || code.starts_with("object-archive:") {
                continue;
            }
            assert!(
                !code.contains(forbidden),
                "{forbidden} appears in an executable line: {line}"
            );
        }
    }
}
