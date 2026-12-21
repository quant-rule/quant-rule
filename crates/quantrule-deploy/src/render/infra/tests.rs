use super::*;

fn descriptor() -> Descriptor {
    serde_json::from_str(include_str!("../../../../../deploy/v3/deploy.example.json"))
        .expect("v3 example")
}

#[test]
fn the_derived_patroni_image_is_non_root_and_uses_the_shell_entrypoint() {
    let dockerfile = include_str!("../../../../../deploy/v3/images/patroni/Dockerfile");
    let last_user = dockerfile
        .lines()
        .rev()
        .find(|line| line.trim_start().starts_with("USER "))
        .map(str::trim);
    assert_eq!(last_user, Some("USER postgres"), "{dockerfile}");
    assert!(
        dockerfile.contains("ENTRYPOINT [\"/bin/sh\", \"-c\"]"),
        "{dockerfile}"
    );
    assert!(
        dockerfile.contains("CMD [\"exec patroni /etc/patroni/config.yml\"]"),
        "{dockerfile}"
    );
}

#[test]
fn the_patroni_unit_executes_the_secret_wrapper() {
    let descriptor = descriptor();
    let units = host_units(&descriptor);
    let patroni = host_yaml(&descriptor, "infra-1", &units["infra-1"]);
    assert!(patroni.contains("entrypoint:"), "{patroni}");
    assert!(
        patroni.contains("entrypoint:\n      -\n        \"/bin/sh\"\n      -\n        \"-c\""),
        "{patroni}"
    );
    assert!(
        patroni.contains("command:\n      -\n        \"set -eu"),
        "{patroni}"
    );
    assert!(patroni.contains("PATRONI_SUPERUSER_PASSWORD"), "{patroni}");
    assert!(
        patroni.contains("exec patroni /etc/patroni/patroni.yml"),
        "{patroni}"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let directory =
            std::env::temp_dir().join(format!("qr-patroni-wrapper-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        let bin = directory.join("bin");
        std::fs::create_dir_all(&bin).expect("fixture bin");
        let cat = bin.join("cat");
        std::fs::write(&cat, "#!/bin/sh\nprintf 'fixture-secret\\n'\n").expect("fake cat");
        let patroni_bin = bin.join("patroni");
        std::fs::write(
                &patroni_bin,
                "#!/bin/sh\nprintf 'args=%s\\n' \"$*\"\nprintf 'superuser=%s\\n' \"$PATRONI_SUPERUSER_PASSWORD\"\nprintf 'replication=%s\\n' \"$PATRONI_REPLICATION_PASSWORD\"\nprintf 'rewind=%s\\n' \"$PATRONI_REWIND_PASSWORD\"\nprintf 'rest=%s\\n' \"$PATRONI_RESTAPI_PASSWORD\"\n",
            )
            .expect("fake patroni");
        for path in [&cat, &patroni_bin] {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
                .expect("executable fixture");
        }
        // Compose unescapes `$$` to `$` before passing the command to the
        // container shell; do the same here so the test exercises the
        // exact wrapper the rendered unit starts.
        let script = PATRONI_COMMAND.replace("$$", "$");
        let output = std::process::Command::new("/bin/sh")
            .arg("-c")
            .arg(script)
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .output()
            .expect("the wrapper runs");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let printed = String::from_utf8_lossy(&output.stdout);
        for expected in [
            "args=/etc/patroni/patroni.yml",
            "superuser=fixture-secret",
            "replication=fixture-secret",
            "rewind=fixture-secret",
            "rest=fixture-secret",
        ] {
            assert!(printed.contains(expected), "{expected}: {printed}");
        }
        let _ = std::fs::remove_dir_all(&directory);
    }
}

#[test]
fn every_infra_host_has_no_published_port_and_pins_its_image() {
    let units = host_units(&descriptor());
    for (host, values) in &units {
        let text = host_yaml(&descriptor(), host, values);
        assert!(!text.contains("ports:"), "{host}: {text}");
        assert!(text.contains("@sha256:"), "{host}: {text}");
        assert!(text.contains("restart: \"unless-stopped\""), "{host}");
        assert!(text.contains("external: true"), "{host}");
        assert!(text.contains("overlay, attachable, encrypted"), "{host}");
    }
}

#[test]
fn the_edge_hosts_run_keepalived_with_host_networking() {
    let units = host_units(&descriptor());
    for host in ["edge-1", "edge-2"] {
        let text = host_yaml(&descriptor(), host, &units[host]);
        assert!(text.contains("\n  keepalived:\n"), "{host}: {text}");
        assert!(text.contains("network_mode: \"host\""), "{host}: {text}");
        assert!(text.contains("NET_ADMIN"), "{host}: {text}");
        assert!(text.contains("NET_BROADCAST"), "{host}: {text}");
        assert!(
            text.contains("/etc/quantrule/keepalived.conf"),
            "{host}: {text}"
        );
        assert!(!text.contains("ports:"), "{host}: {text}");
        assert!(!text.contains("deploy:"), "{host}: {text}");
    }
    let core = host_yaml(&descriptor(), "core-1", &[]);
    assert!(!core.contains("keepalived:"), "{core}");
}

#[test]
fn the_stateful_units_use_the_new_images_commands_and_aliases() {
    let descriptor = descriptor();
    let units = host_units(&descriptor);
    let patroni = host_yaml(&descriptor, "infra-1", &units["infra-1"]);
    assert!(patroni.contains("\n  patroni:\n"), "{patroni}");
    assert!(
        patroni.contains("ghcr.io/quant-rule/patroni-pgbackrest@sha256:"),
        "{patroni}"
    );
    assert!(!patroni.contains("postgres@sha256:"), "{patroni}");
    assert!(patroni.contains("\"patroni-infra-1\""), "{patroni}");
    assert!(
        patroni.contains("/etc/quantrule/patroni/patroni.yml"),
        "{patroni}"
    );
    assert!(
        patroni.contains("/run/secrets/patroni_rest_password"),
        "{patroni}"
    );
    assert!(patroni.contains("PATRONI_RESTAPI_PASSWORD"), "{patroni}");
    assert!(!patroni.contains("/dev/watchdog"), "{patroni}");
    assert!(!patroni.contains("devices:"), "{patroni}");

    let etcd = host_yaml(&descriptor, "infra-1", &units["infra-1"]);
    assert!(etcd.contains("\n  etcd:\n"), "{etcd}");
    assert!(etcd.contains("--config-file"), "{etcd}");
    assert!(etcd.contains("\"etcd-infra-1\""), "{etcd}");
    assert!(etcd.contains("/etc/quantrule/etcd/etcd.conf.yml"), "{etcd}");
    assert!(etcd.contains("/etc/quantrule/pki/etcd"), "{etcd}");

    let haproxy = host_yaml(&descriptor, "edge-1", &units["edge-1"]);
    assert!(haproxy.contains("\n  haproxy:\n"), "{haproxy}");
    assert!(haproxy.contains("\"haproxy-edge-1\""), "{haproxy}");
    assert!(haproxy.contains("\"postgres\""), "{haproxy}");
    assert!(haproxy.contains("\"rabbitmq\""), "{haproxy}");
    assert!(haproxy.contains("\"minio\""), "{haproxy}");
    assert!(
        haproxy.contains("/run/secrets/patroni_rest_password"),
        "{haproxy}"
    );
    assert!(haproxy.contains("command:"), "{haproxy}");
    assert!(!haproxy.contains("ports:"), "{haproxy}");
}

#[test]
fn the_rabbitmq_unit_uses_the_short_node_name_and_broker_only_alias() {
    let descriptor = descriptor();
    let units = host_units(&descriptor);
    let text = host_yaml(&descriptor, "infra-1", &units["infra-1"]);
    for expected in [
        "\n  rabbitmq-broker-infra-1:\n",
        "hostname: \"rabbitmq-infra-1\"",
        "RABBITMQ_NODENAME: \"rabbit@rabbitmq-infra-1\"",
        "RABBITMQ_CONFIG_FILE: \"/var/lib/rabbitmq/rabbitmq.conf\"",
        "RABBITMQ_ENABLED_PLUGINS_FILE: \"/var/lib/rabbitmq/enabled_plugins\"",
        "user: \"0:0\"",
        "/etc/quantrule/rabbitmq/rabbitmq.conf",
        "/etc/quantrule/rabbitmq/enabled_plugins",
        "/etc/quantrule/rabbitmq/erlang.cookie",
        "/etc/quantrule/pki/rabbitmq",
        "/srv/quantrule/rabbitmq/data",
        "/srv/quantrule/rabbitmq/definitions",
        "/srv/quantrule/rabbitmq/conf.d",
        "install -o rabbitmq -g rabbitmq -m 600 /etc/quantrule/rabbitmq/rabbitmq.conf /var/lib/rabbitmq/rabbitmq.conf",
        "export RABBITMQ_CONFIG_FILE=/var/lib/rabbitmq/rabbitmq.conf",
        "gosu rabbitmq rabbitmq-server",
        "rabbitmq-infra-1",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
    assert!(!text.contains("\"rabbitmq\""), "{text}");
    assert!(!text.contains("\n  rabbitmq:\n"), "{text}");
    assert!(text.contains("\n  rabbitmq-broker-infra-1:\n"), "{text}");
    assert!(!text.contains("RABBITMQ_USE_LONGNAME"), "{text}");
    assert!(!text.contains("ports:"), "{text}");
    assert!(!text.contains("RABBITMQ_ERLANG_COOKIE:"), "{text}");
    let edge = host_yaml(&descriptor, "edge-1", &units["edge-1"]);
    assert!(edge.contains("\"rabbitmq\""), "{edge}");
}

#[test]
fn the_watchdog_mapping_is_required_only() {
    let automatic = descriptor();
    let automatic_yaml =
        super::super::stateful::patroni_yaml(&automatic, "infra-1").expect("automatic patroni");
    assert!(
        automatic_yaml.contains("mode: \"automatic\""),
        "{automatic_yaml}"
    );
    assert!(
        automatic_yaml.contains("device: \"/dev/watchdog\""),
        "{automatic_yaml}"
    );
    let automatic_infra = host_yaml(&automatic, "infra-1", &host_units(&automatic)["infra-1"]);
    assert!(!automatic_infra.contains("devices:"), "{automatic_infra}");
    assert!(
        !automatic_infra.contains("/dev/watchdog"),
        "{automatic_infra}"
    );

    for (mode, expected) in [("required", true), ("off", false)] {
        let mut value: serde_json::Value =
            serde_json::from_str(include_str!("../../../../../deploy/v3/deploy.example.json"))
                .expect("example");
        value["stateful"]["postgres"]["watchdog"] = serde_json::json!(mode);
        let descriptor: Descriptor = serde_json::from_value(value).expect("descriptor");
        let text = host_yaml(&descriptor, "infra-1", &host_units(&descriptor)["infra-1"]);
        assert_eq!(text.contains("devices:"), expected, "{mode}: {text}");
        assert_eq!(
            text.contains("/dev/watchdog:/dev/watchdog"),
            expected,
            "{mode}: {text}"
        );
    }
}

#[test]
fn the_minio_drive_counts_are_rendered() {
    let descriptor = descriptor();
    let units = host_units(&descriptor);
    for host in ["infra-1", "infra-2", "infra-3", "infra-4"] {
        let text = host_yaml(&descriptor, host, &units[host]);
        assert!(
            text.contains(&format!("\n  minio-{host}:\n")),
            "{host}: {text}"
        );
        assert!(text.contains("/data1"), "{host}: {text}");
        assert!(!text.contains("/data2"), "{host}: {text}");
    }
    let lab: Descriptor =
        serde_json::from_str(include_str!("../../../../../deploy/v3/deploy.lab.json"))
            .expect("v3 lab");
    let lab_units = host_units(&lab);
    for host in ["lab-1", "lab-2", "lab-3"] {
        let text = host_yaml(&lab, host, &lab_units[host]);
        assert!(text.contains("/data2"), "{host}: {text}");
    }
}

#[test]
fn the_minio_unit_has_a_unique_alias_certs_and_root_files() {
    let descriptor = descriptor();
    let units = host_units(&descriptor);
    let text = host_yaml(&descriptor, "infra-1", &units["infra-1"]);
    for expected in [
        "\n  minio-infra-1:\n",
        "hostname: \"minio-infra-1\"",
        "\"minio-infra-1\"",
        "command:",
        "MINIO_CONFIG_ENV_FILE: \"/etc/minio/minio.conf\"",
        "MINIO_SERVER_URL: \"https://minio:9000\"",
        "MINIO_BROWSER: \"off\"",
        "MINIO_ROOT_USER_FILE: \"/run/secrets/minio_root_user\"",
        "MINIO_ROOT_PASSWORD_FILE: \"/run/secrets/minio_root_password\"",
        "/etc/quantrule/minio/minio.conf",
        "/etc/quantrule/pki/minio",
        "/etc/quantrule/secrets/minio_root_user",
        "/etc/quantrule/secrets/minio_root_password",
        "/srv/quantrule/minio/infra-1/drive1",
        "--certs-dir /certs",
        "exec minio server",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
    assert!(!text.contains("ports:"), "{text}");
    assert!(!text.contains("\"minio\""), "{text}");
    assert!(!text.contains("9001"), "{text}");
    let edge = host_yaml(&descriptor, "edge-1", &units["edge-1"]);
    assert!(edge.contains("\"minio\""), "{edge}");
    for secret in ["minio_root_user", "minio_root_password"] {
        assert!(!edge.contains(secret), "{secret}: {edge}");
    }
}

#[test]
fn every_host_has_the_agent_units_and_stateful_hosts_keep_theirs() {
    let descriptor = descriptor();
    let units = host_units(&descriptor);
    assert!(units.contains_key("infra-1"));
    assert!(units.contains_key("core-1"));
    let core = host_yaml(&descriptor, "core-1", &units["core-1"]);
    assert!(core.contains("\n  node-exporter-core-1:\n"), "{core}");
    assert!(core.contains("\n  promtail-core-1:\n"), "{core}");
    assert!(!core.contains("\n  patroni:\n"), "{core}");
    assert!(!core.contains("\n  minio-"), "{core}");
}
