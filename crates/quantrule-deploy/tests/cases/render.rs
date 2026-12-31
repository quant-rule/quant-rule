//! Render tests for the deploy CLI.

use std::path::PathBuf;
use std::process::Command;

use super::support::{
    descriptor_value, local_descriptor, run, stderr, temp_dir, walk, write_mode, write_v2,
};

#[test]
fn v3_render_all_writes_the_stack_infra_jobs_and_manifest() {
    let directory = temp_dir();
    let descriptor = local_descriptor(&directory);
    let out = directory.join("out");
    let output = run(&[
        "render",
        descriptor.to_str().expect("path"),
        "--out",
        out.to_str().expect("path"),
        "--target",
        "all",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    for path in [
        "stack.yaml",
        "infra/infra-1.yaml",
        "infra/edge-1.yaml",
        "bootstrap.sh",
        "jobs/cluster-bootstrap.sh",
        "jobs/db-bootstrap.sh",
        "jobs/migrate.sh",
        "patroni-infra-1.yml",
        "etcd-infra-1.conf.yml",
        "haproxy-edge-1.cfg",
        "minio-infra-1.conf",
        "minio-policy.json",
        "stateful-manifest.json",
        "secrets/manifest.json",
        "pki/database-ca.crt",
        "pki/postgres/server.crt",
        "pki/postgres/server.key",
        "pki/etcd/server.crt",
        "pki/etcd/peer.crt",
        "pki/etcd/client.crt",
        "pki/minio/public.crt",
        "pki/minio/private.key",
        "pki/minio/CAs/ca.crt",
        "pki/ingress.crt",
        "pki/ingress.key",
        "quantrule_traefik.yml",
        "traefik-dynamic.yml",
        "keepalived-edge-1.conf",
        "keepalived-edge-2.conf",
        "render.json",
    ] {
        assert!(out.join(path).is_file(), "missing {path}");
    }
    let stack = std::fs::read_to_string(out.join("stack.yaml")).expect("stack");
    assert!(stack.contains("published: 443"), "{stack}");
    assert!(stack.contains("mode: \"host\""), "{stack}");
    assert_eq!(stack.matches("published:").count(), 1, "{stack}");
    assert!(!stack.contains("QR_DATABASE_URL="), "{stack}");
    assert!(!stack.contains("postgres://"), "{stack}");
    assert!(stack.contains("quantrule_traefik_dynamic"), "{stack}");
    assert!(
        stack.contains("target: \"/etc/traefik/dynamic/dynamic.yml\""),
        "{stack}"
    );
    assert!(
        stack.contains("target: \"/etc/traefik/certs/ingress.key\""),
        "{stack}"
    );
    assert_eq!(
        stack.matches("order: \"stop-first\"").count(),
        16,
        "{stack}"
    );
    assert_eq!(stack.matches("healthcheck:").count(), 7, "{stack}");
    let dynamic = std::fs::read_to_string(out.join("traefik-dynamic.yml")).expect("dynamic");
    assert!(dynamic.contains("Host(`quantrule.dev`)"), "{dynamic}");
    assert!(
        dynamic.contains("http://quantrule-ha_gateway:8080"),
        "{dynamic}"
    );
    let static_config = std::fs::read_to_string(out.join("quantrule_traefik.yml")).expect("static");
    assert!(
        static_config.contains("address: \":443\""),
        "{static_config}"
    );
    assert!(
        !static_config.contains("address: \":80\""),
        "{static_config}"
    );
    let keepalived =
        std::fs::read_to_string(out.join("keepalived-edge-1.conf")).expect("keepalived");
    assert!(
        keepalived.contains("203.0.113.20/32 dev eth0"),
        "{keepalived}"
    );
    for script in [
        "bootstrap.sh",
        "jobs/cluster-bootstrap.sh",
        "jobs/db-bootstrap.sh",
        "jobs/migrate.sh",
    ] {
        let checked = Command::new("sh")
            .args(["-n", out.join(script).to_str().expect("path")])
            .output()
            .expect("sh -n");
        assert!(
            checked.status.success(),
            "{script}: {}",
            String::from_utf8_lossy(&checked.stderr)
        );
    }
    let manifest = std::fs::read_to_string(out.join("render.json")).expect("manifest");
    assert!(manifest.contains("descriptor_hash"), "{manifest}");
    assert!(!manifest.contains("timestamp"), "{manifest}");
    for path in [
        "quantrule_traefik.yml",
        "traefik-dynamic.yml",
        "keepalived-edge-1.conf",
        "keepalived-edge-2.conf",
        "patroni-infra-1.yml",
        "etcd-infra-1.conf.yml",
        "haproxy-edge-1.cfg",
        "stateful-manifest.json",
    ] {
        assert!(manifest.contains(path), "{path}: {manifest}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for (path, expected) in [
            (out.clone(), 0o700),
            (out.join("secrets"), 0o700),
            (out.join("secrets/gateway_token"), 0o600),
            (out.join("pki/database-ca.crt"), 0o644),
            (out.join("pki/postgres/server.crt"), 0o644),
            (out.join("pki/postgres/server.key"), 0o600),
            (out.join("pki/etcd/server.crt"), 0o644),
            (out.join("pki/etcd/server.key"), 0o600),
            (out.join("pki/etcd/peer.key"), 0o600),
            (out.join("pki/etcd/client.key"), 0o600),
            (out.join("pki/ingress.crt"), 0o644),
            (out.join("pki/ingress.key"), 0o600),
            (out.join("patroni-infra-1.yml"), 0o600),
            (out.join("etcd-infra-1.conf.yml"), 0o600),
            (out.join("haproxy-edge-1.cfg"), 0o600),
            (out.join("stateful-manifest.json"), 0o644),
            (out.join("quantrule_traefik.yml"), 0o644),
            (out.join("traefik-dynamic.yml"), 0o644),
            (out.join("keepalived-edge-1.conf"), 0o600),
            (out.join("bootstrap.sh"), 0o700),
            (out.join("jobs/migrate.sh"), 0o700),
            (out.join("render.json"), 0o644),
        ] {
            let mode = std::fs::metadata(&path)
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, expected, "{}", path.display());
        }
    }
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn two_renders_are_byte_identical() {
    let directory = temp_dir();
    let descriptor = local_descriptor(&directory);
    let first = directory.join("first");
    let second = directory.join("second");
    for out in [&first, &second] {
        let output = run(&[
            "render",
            descriptor.to_str().expect("path"),
            "--out",
            out.to_str().expect("path"),
            "--target",
            "all",
        ]);
        assert!(output.status.success(), "{}", stderr(&output));
    }
    let mut first_files: Vec<PathBuf> = walk(&first);
    let mut second_files: Vec<PathBuf> = walk(&second);
    first_files.sort();
    second_files.sort();
    assert_eq!(first_files.len(), second_files.len());
    for (a, b) in first_files.iter().zip(&second_files) {
        let relative = a.strip_prefix(&first).expect("relative");
        assert_eq!(relative, b.strip_prefix(&second).expect("relative"));
        assert_eq!(
            std::fs::read(a).expect("first bytes"),
            std::fs::read(b).expect("second bytes"),
            "{}",
            relative.display()
        );
    }
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn the_target_selects_the_expected_half() {
    let directory = temp_dir();
    let descriptor = local_descriptor(&directory);
    let swarm = directory.join("swarm");
    let output = run(&[
        "render",
        descriptor.to_str().expect("path"),
        "--out",
        swarm.to_str().expect("path"),
        "--target",
        "swarm",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(swarm.join("stack.yaml").is_file());
    assert!(!swarm.join("infra").exists());

    let infra = directory.join("infra");
    let output = run(&[
        "render",
        descriptor.to_str().expect("path"),
        "--out",
        infra.to_str().expect("path"),
        "--target",
        "infra",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(infra.join("infra/infra-1.yaml").is_file());
    assert!(!infra.join("stack.yaml").exists());
    assert!(!infra.join("bootstrap.sh").exists());
    let _ = std::fs::remove_dir_all(directory);
}
#[test]
fn v3_render_cert_mode_keeps_the_ingress_key_private() {
    let directory = temp_dir();
    let descriptor_path = local_descriptor(&directory);
    let mut value = descriptor_value(&descriptor_path);
    let certificate = directory.join("ingress.crt");
    let key = directory.join("ingress.key");
    write_mode(
        &certificate,
        "-----BEGIN CERTIFICATE-----\nfixture\n-----END CERTIFICATE-----\n",
        0o644,
    );
    write_mode(&key, "key-fixture\n", 0o600);
    value["ingress"]["tls"] = serde_json::json!("cert");
    value["ingress"]["files"] = serde_json::json!({
        "certificate": certificate.display().to_string(),
        "key": key.display().to_string(),
    });
    std::fs::write(&descriptor_path, value.to_string()).expect("descriptor");
    let out = directory.join("out");
    let output = run(&[
        "render",
        descriptor_path.to_str().expect("path"),
        "--out",
        out.to_str().expect("path"),
        "--target",
        "swarm",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let stack = std::fs::read_to_string(out.join("stack.yaml")).expect("stack");
    assert!(stack.contains("quantrule_ingress_cert"), "{stack}");
    assert!(stack.contains("quantrule_ingress_key"), "{stack}");
    assert!(
        stack.contains("target: \"/etc/traefik/certs/ingress.crt\""),
        "{stack}"
    );
    assert!(
        stack.contains("target: \"/etc/traefik/certs/ingress.key\""),
        "{stack}"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for (path, expected) in [
            (out.join("pki/ingress.crt"), 0o644),
            (out.join("pki/ingress.key"), 0o600),
        ] {
            let mode = std::fs::metadata(&path)
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, expected, "{}", path.display());
        }
    }
    let _ = std::fs::remove_dir_all(directory);
}

#[cfg(unix)]
#[test]
fn v3_render_refuses_a_symlinked_secrets_subdirectory() {
    let directory = temp_dir();
    let descriptor = local_descriptor(&directory);
    let out = directory.join("out");
    let first = run(&[
        "render",
        descriptor.to_str().expect("path"),
        "--out",
        out.to_str().expect("path"),
        "--target",
        "swarm",
    ]);
    assert!(first.status.success(), "{}", stderr(&first));

    let victim = directory.join("victim");
    std::fs::create_dir_all(&victim).expect("victim dir");
    std::fs::write(victim.join("keep"), "original").expect("victim file");
    std::fs::remove_dir_all(out.join("secrets")).expect("remove rendered secrets");
    std::os::unix::fs::symlink(&victim, out.join("secrets")).expect("secrets symlink");

    let second = run(&[
        "render",
        descriptor.to_str().expect("path"),
        "--out",
        out.to_str().expect("path"),
        "--target",
        "swarm",
    ]);
    assert!(
        !second.status.success(),
        "the symlinked subdir must be refused"
    );
    let error = stderr(&second);
    assert!(error.contains("deploy.render.path"), "{error}");
    assert!(error.contains("symlink"), "{error}");
    assert_eq!(
        std::fs::read_to_string(victim.join("keep")).expect("victim file"),
        "original"
    );
    let victim_entries: Vec<String> = std::fs::read_dir(&victim)
        .expect("victim entries")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        victim_entries,
        vec!["keep".to_owned()],
        "no secret was written outside out"
    );
    let _ = std::fs::remove_dir_all(directory);
}

#[test]
fn v3_render_requires_a_target_and_v2_refuses_one() {
    let directory = temp_dir();
    let descriptor = local_descriptor(&directory);
    let out = directory.join("out");
    let output = run(&[
        "render",
        descriptor.to_str().expect("path"),
        "--out",
        out.to_str().expect("path"),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("--target"), "{}", stderr(&output));

    let v2 = write_v2(&directory);
    let output = run(&[
        "render",
        v2.to_str().expect("path"),
        "--out",
        out.to_str().expect("path"),
        "--target",
        "all",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("only valid for quantrule.deploy/v3"),
        "{}",
        stderr(&output)
    );
    let _ = std::fs::remove_dir_all(directory);
}
