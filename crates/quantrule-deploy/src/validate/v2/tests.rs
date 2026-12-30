use super::*;
use crate::descriptor::Descriptor;

fn example() -> serde_json::Value {
    serde_json::from_str(include_str!(
        "../../../../../deploy/multi-host/deploy.example.json"
    ))
    .expect("the example parses")
}

fn valid_example() -> serde_json::Value {
    let mut value = example();
    value["image"]["digest"] = serde_json::json!(
        "sha256:3f5a9c1e7b2d4f608a1c3e5d7b9f0a2c4e6d8f1b3a5c7e9d0f2a4c6e8b1d3f5a"
    );
    value
}

fn parse(value: serde_json::Value) -> Descriptor {
    serde_json::from_value(value).expect("the mutated example stays structurally valid")
}

fn secrets() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("QR_POSTGRES_USER".to_owned(), "quantrule".to_owned()),
        (
            "QR_POSTGRES_PASSWORD".to_owned(),
            "db-secret-0123456789abcdef".to_owned(),
        ),
        ("QR_POSTGRES_DB".to_owned(), "quantrule".to_owned()),
        ("QR_OBJECT_STORE_USER".to_owned(), "quantrule".to_owned()),
        (
            "QR_OBJECT_STORE_PASSWORD".to_owned(),
            "object-secret-0123456789abcdef".to_owned(),
        ),
        ("QR_QUEUE_USER".to_owned(), "quantrule".to_owned()),
        (
            "QR_QUEUE_PASSWORD".to_owned(),
            "queue-secret-0123456789abcdef".to_owned(),
        ),
        ("QR_QUEUE_VHOST".to_owned(), "/".to_owned()),
        (
            "QR_BEARER_TOKEN".to_owned(),
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_owned(),
        ),
    ])
}

#[test]
fn the_example_is_valid() {
    validate(&parse(valid_example())).expect("the example validates");
}

#[test]
fn the_example_is_valid_with_secrets() {
    validate_with_secrets(&parse(valid_example()), &secrets()).expect("the example validates");
}

#[test]
fn the_example_placeholder_digest_is_rejected() {
    let error = validate(&parse(example())).expect_err("the placeholder digest");
    assert!(error.to_string().contains("placeholder"), "{error}");
}

#[test]
fn a_template_secret_is_rejected() {
    let mut secrets = secrets();
    secrets.insert(
        "QR_OBJECT_STORE_PASSWORD".to_owned(),
        "replace-with-a-long-random-value".to_owned(),
    );
    let error =
        validate_with_secrets(&parse(valid_example()), &secrets).expect_err("a template secret");
    assert!(
        error.to_string().contains("QR_OBJECT_STORE_PASSWORD"),
        "{error}"
    );
}

#[test]
fn unsafe_secret_values_are_rejected_before_render() {
    for value in [
        "  spaced-secret-123456  ",
        "$(printf INJECTED)-secret-1234",
        "quote'secret-1234567890",
        "line\nbreak-secret-123456",
    ] {
        let mut secrets = secrets();
        secrets.insert("QR_POSTGRES_PASSWORD".to_owned(), value.to_owned());
        let error = validate_with_secrets(&parse(valid_example()), &secrets)
            .expect_err("an unsafe secret must be refused");
        assert!(
            error.to_string().contains("QR_POSTGRES_PASSWORD"),
            "{value:?}: {error}"
        );
    }
}

#[test]
fn a_public_infra_host_is_rejected() {
    let mut value = valid_example();
    value["hosts"]["infra"]["address"] = serde_json::json!("8.8.8.8");
    let error = validate(&parse(value)).expect_err("a public infra host");
    assert!(error.to_string().contains("infrastructure host"), "{error}");
}

#[test]
fn an_unspecified_or_ipv6_host_is_rejected() {
    for address in ["0.0.0.0", "::", "fd00::10"] {
        let mut value = valid_example();
        value["hosts"]["core"]["address"] = serde_json::json!(address);
        assert!(validate(&parse(value)).is_err(), "{address} was accepted");
    }
}

#[test]
fn a_port_zero_is_rejected() {
    let mut value = valid_example();
    value["services"]["data"]["port"] = serde_json::json!(0);
    let error = validate(&parse(value)).expect_err("port zero");
    assert!(error.to_string().contains("port"), "{error}");
}

#[test]
fn an_external_endpoint_is_rejected() {
    let mut value = valid_example();
    value["endpoints"]["database"] = serde_json::json!(
        "postgres://quantrule:db-secret@8.8.8.8:5432/quantrule?sslmode=verify-full"
    );
    let error = validate_with_secrets(&parse(value), &secrets()).expect_err("an external database");
    assert!(error.to_string().contains("infrastructure host"), "{error}");
}

#[test]
fn a_plaintext_endpoint_is_rejected() {
    for (field, endpoint) in [
        (
            "database",
            "postgres://quantrule:secret@10.10.0.20:5432/quantrule",
        ),
        (
            "database",
            "postgres://quantrule:secret@10.10.0.20:5432/quantrule?sslmode=require",
        ),
        ("object_store", "http://10.10.0.20:9000"),
        ("queue", "amqp://quantrule:secret@10.10.0.20:5672/%2f"),
    ] {
        let mut value = valid_example();
        value["endpoints"][field] = serde_json::json!(endpoint);
        assert!(
            validate(&parse(value)).is_err(),
            "{field}={endpoint} was accepted"
        );
    }
}

#[test]
fn a_relative_ca_path_is_rejected() {
    let mut value = valid_example();
    value["endpoints"]["queue_tls_ca"] = serde_json::json!("pki/ca.crt");
    let error = validate(&parse(value)).expect_err("a relative CA path");
    assert!(error.to_string().contains("absolute path"), "{error}");
}

#[test]
fn the_endpoint_targets_use_the_tls_ports() {
    let mut value = valid_example();
    value["endpoints"]["queue"] = serde_json::json!("amqps://quantrule:secret@10.10.0.20:5672/%2f");
    let error =
        validate_with_secrets(&parse(value), &secrets()).expect_err("a plaintext AMQP port");
    assert!(error.to_string().contains("5671"), "{error}");
}

#[test]
fn a_duplicate_or_downgraded_database_sslmode_is_rejected() {
    for endpoint in [
        "postgres://quantrule:db-secret-0123456789abcdef@10.10.0.20:5432/quantrule?sslmode=verify-full&sslmode=disable",
        "postgres://quantrule:db-secret-0123456789abcdef@10.10.0.20:5432/quantrule?sslmode=verify-full&sslmode=prefer",
        "postgres://quantrule:db-secret-0123456789abcdef@10.10.0.20:5432/quantrule?sslmode=disable",
    ] {
        let mut value = valid_example();
        value["endpoints"]["database"] = serde_json::json!(endpoint);
        let error = validate(&parse(value.clone())).expect_err("an ambiguous database sslmode");
        assert!(error.to_string().contains("endpoints.database"), "{error}");
        let error =
            validate_with_secrets(&parse(value), &secrets()).expect_err("an ambiguous sslmode");
        assert!(error.to_string().contains("endpoints.database"), "{error}");
    }
}

#[test]
fn a_spoofed_database_or_object_store_target_is_rejected() {
    for endpoint in [
        "postgres://quantrule:db-secret-0123456789abcdef@evil:5432/quantrule?ref=@10.10.0.20:5432/&sslmode=verify-full",
        "postgres://quantrule:db-secret-0123456789abcdef@10.10.0.20:5432/quantrule?sslmode=verify-full&next=@10.10.0.20:5432/",
        "postgres://quantrule:db-secret-0123456789abcdef@10.10.0.20:5432.evil/quantrule?sslmode=verify-full",
    ] {
        let mut value = valid_example();
        value["endpoints"]["database"] = serde_json::json!(endpoint);
        let error = validate_with_secrets(&parse(value), &secrets())
            .expect_err("a spoofed database target");
        assert!(error.to_string().contains("endpoints.database"), "{error}");
    }
    let mut value = valid_example();
    value["endpoints"]["object_store"] = serde_json::json!("https://10.10.0.20:9000@evil");
    let error = validate_with_secrets(&parse(value), &secrets())
        .expect_err("a spoofed object store target");
    assert!(
        error.to_string().contains("endpoints.object_store"),
        "{error}"
    );
}

#[test]
fn the_postgres_bootstrap_never_passes_passwords_in_psql_arguments() {
    let script = include_str!("../../../../../deploy/postgres/bootstrap.sh");
    for line in script.lines() {
        let trimmed = line.trim_start();
        assert!(
            !(trimmed.starts_with("psql ") && line.contains("password=")),
            "psql receives a password in argv: {line}"
        );
        assert!(
            !line.contains("-v gateway_owner_password")
                && !line.contains("-v gateway_app_password")
                && !line.contains("-v catalog_owner_password")
                && !line.contains("-v catalog_app_password")
                && !line.contains("-v evidence_owner_password")
                && !line.contains("-v evidence_app_password")
                && !line.contains("-v simulation_owner_password")
                && !line.contains("-v simulation_app_password"),
            "psql receives a password variable in argv: {line}"
        );
    }
    for name in [
        "gateway_owner_password",
        "gateway_app_password",
        "catalog_owner_password",
        "catalog_app_password",
        "evidence_owner_password",
        "evidence_app_password",
        "simulation_owner_password",
        "simulation_app_password",
    ] {
        assert!(
            script.contains(&format!("\\getenv {name} ")),
            "the bootstrap does not read {name} from the environment"
        );
    }
}

#[cfg(unix)]
#[test]
fn the_postgres_bootstrap_runs_psql_without_password_arguments() {
    use std::os::unix::fs::PermissionsExt;

    let root = std::env::temp_dir().join(format!(
        "qr-bootstrap-argv-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&root).expect("temp directory");
    let args_path = root.join("args");
    let env_path = root.join("env");
    let stdin_path = root.join("stdin");
    let psql = root.join("psql");
    std::fs::write(
        &psql,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\nenv > '{}'\ncat > '{}'\n",
            args_path.display(),
            env_path.display(),
            stdin_path.display()
        ),
    )
    .expect("fake psql");
    std::fs::set_permissions(&psql, std::fs::Permissions::from_mode(0o755)).expect("mode");
    let secrets = [
        ("QR_GATEWAY_OWNER_PASSWORD", "gateway-owner-secret-0001"),
        ("QR_GATEWAY_APP_PASSWORD", "gateway-app-secret-0002"),
        ("QR_CATALOG_OWNER_PASSWORD", "catalog-owner-secret-0003"),
        ("QR_CATALOG_APP_PASSWORD", "catalog-app-secret-0004"),
        ("QR_EVIDENCE_OWNER_PASSWORD", "evidence-owner-secret-0005"),
        ("QR_EVIDENCE_APP_PASSWORD", "evidence-app-secret-0006"),
        (
            "QR_SIMULATION_OWNER_PASSWORD",
            "simulation-owner-secret-0007",
        ),
        ("QR_SIMULATION_APP_PASSWORD", "simulation-app-secret-0008"),
    ];
    let mut command = std::process::Command::new("sh");
    command
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../deploy/postgres/bootstrap.sh"
        ))
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
        .env("QR_DB_ROLE_PASSWORD", "unused-fallback-secret-9999");
    for (name, value) in secrets {
        command.env(name, value);
    }
    let status = command.status().expect("the bootstrap script runs");
    assert!(status.success(), "bootstrap failed: {status}");
    let args = std::fs::read_to_string(&args_path).expect("psql args");
    for (_, secret) in secrets {
        assert!(
            !args.contains(secret),
            "psql argv exposed the password {secret}: {args}"
        );
    }
    let env = std::fs::read_to_string(&env_path).expect("psql env");
    for (_, secret) in secrets {
        assert!(
            env.contains(secret),
            "psql did not receive {secret} through its environment"
        );
    }
    let stdin = std::fs::read_to_string(&stdin_path).expect("psql stdin");
    assert!(stdin.contains("\\getenv gateway_owner_password"));
    assert!(stdin.contains("\\getenv simulation_app_password"));
    std::fs::remove_dir_all(&root).expect("cleanup");
}

#[test]
fn a_second_public_service_is_rejected() {
    let mut value = valid_example();
    value["services"]["data"]["public"] = serde_json::json!(true);
    let error = validate(&parse(value)).expect_err("a public internal service");
    assert!(error.to_string().contains("only the gateway"), "{error}");
}

#[test]
fn a_public_internal_host_is_rejected() {
    let mut value = valid_example();
    value["hosts"]["core"]["address"] = serde_json::json!("8.8.8.8");
    let error = validate(&parse(value)).expect_err("a public core host");
    assert!(error.to_string().contains("private address"), "{error}");
}

#[test]
fn a_lan_gateway_needs_a_token() {
    let mut value = valid_example();
    value["auth"]["gateway_token"] = serde_json::json!(false);
    let error = validate(&parse(value)).expect_err("a tokenless LAN gateway");
    assert!(error.to_string().contains("gateway_token"), "{error}");
}

#[test]
fn an_empty_token_is_a_missing_secret() {
    let mut secrets = secrets();
    secrets.insert("QR_BEARER_TOKEN".to_owned(), "  ".to_owned());
    let error = validate_with_secrets(&parse(valid_example()), &secrets).expect_err("empty token");
    assert!(error.to_string().contains("QR_BEARER_TOKEN"), "{error}");
}

#[test]
fn a_public_gateway_needs_tls() {
    let mut value = valid_example();
    value["exposure"]["gateway"] = serde_json::json!("public");
    value["auth"]["tls"] = serde_json::json!("none");
    let error = validate(&parse(value)).expect_err("a public gateway without TLS");
    assert!(error.to_string().contains("auth.tls"), "{error}");
}

#[test]
fn a_second_model_replica_is_rejected() {
    let mut value = valid_example();
    value["services"]["model"]["replicas"] = serde_json::json!(2);
    let error = validate(&parse(value)).expect_err("two model replicas");
    assert!(error.to_string().contains("replicas"), "{error}");
}

#[test]
fn a_second_data_replica_is_rejected_by_v2() {
    let mut value = valid_example();
    value["services"]["data"]["replicas"] = serde_json::json!(2);
    let error = validate(&parse(value)).expect_err("two data replicas");
    assert!(
        error.to_string().contains("services.data.replicas"),
        "{error}"
    );
    assert!(
        error.to_string().contains("must be one"),
        "the refusal must name the v2 replica rule: {error}"
    );
}

#[test]
fn a_duplicate_host_port_is_rejected() {
    let mut value = valid_example();
    value["services"]["evidence"]["port"] = serde_json::json!(18081);
    let error = validate(&parse(value)).expect_err("a duplicate port");
    assert!(
        error.to_string().contains("already uses the port"),
        "{error}"
    );
}

#[test]
fn a_default_password_is_rejected_after_expansion() {
    let mut value = valid_example();
    value["endpoints"]["database"] = serde_json::json!(
        "postgres://quantrule:quantrule@10.10.0.20:5432/quantrule?sslmode=verify-full"
    );
    let error = validate_with_secrets(&parse(value), &secrets()).expect_err("the default password");
    assert!(error.to_string().contains("default credential"), "{error}");
}

#[test]
fn a_missing_secret_is_reported() {
    let mut value = valid_example();
    value["endpoints"]["database"] = serde_json::json!(
        "postgres://${MISSING_PASSWORD}@10.10.0.20:5432/quantrule?sslmode=verify-full"
    );
    let error = validate_with_secrets(&parse(value), &secrets()).expect_err("the missing secret");
    assert!(error.to_string().contains("MISSING_PASSWORD"), "{error}");
}

#[test]
fn an_unknown_descriptor_field_is_rejected() {
    let mut value = valid_example();
    value["unexpected"] = serde_json::json!(true);
    let error = serde_json::from_value::<Descriptor>(value).expect_err("an unknown field");
    assert!(error.to_string().contains("unknown field"), "{error}");
}

#[test]
fn the_private_address_set_is_the_overlay_set() {
    for value in [
        "10.1.2.3",
        "172.16.0.1",
        "192.168.1.1",
        "127.0.0.1",
        "100.64.0.1",
        "169.254.1.1",
        "fd00::1",
        "fe80::1",
        "::1",
    ] {
        assert!(
            is_private_ip(value.parse().expect("ip")),
            "{value} should be private"
        );
    }
    for value in ["0.0.0.0", "8.8.8.8", "1.1.1.1", "2001:4860:4860::8888"] {
        assert!(
            !is_private_ip(value.parse().expect("ip")),
            "{value} should be public"
        );
    }
}

#[test]
fn placeholders_expand_and_malformed_placeholders_fail() {
    let secrets = BTreeMap::from([("NAME".to_owned(), "value".to_owned())]);
    assert_eq!(
        expand("x-${NAME}-y", &secrets).expect("expand"),
        "x-value-y"
    );
    assert!(expand("x-${NAME", &secrets).is_err());
    assert!(expand("x-${}", &secrets).is_err());
    assert!(expand("x-${MISSING}", &secrets).is_err());
}

#[test]
fn a_queue_url_encodes_only_the_userinfo() {
    let secrets = BTreeMap::from([
        ("USER".to_owned(), "qr@user/name".to_owned()),
        ("PASS".to_owned(), "p@ss/w%rd#:0123456789".to_owned()),
    ]);
    let url = expand_queue_url("amqps://${USER}:${PASS}@10.10.0.20:5671/%2f", &secrets)
        .expect("queue url");
    assert_eq!(
        url,
        "amqps://qr%40user%2Fname:p%40ss%2Fw%25rd%23%3A0123456789@10.10.0.20:5671/%2f"
    );
}

#[test]
fn the_dotenv_parser_handles_comments_quotes_and_duplicates() {
    let env = crate::descriptor::v2::parse_env("# comment\nA=one\n\nB='two words'\nC=\"three\"\n")
        .expect("dotenv");
    assert_eq!(env["A"], "one");
    assert_eq!(env["B"], "two words");
    assert_eq!(env["C"], "three");
    assert!(crate::descriptor::v2::parse_env("A=1\nA=2\n").is_err());
    assert!(crate::descriptor::v2::parse_env("no-equals\n").is_err());
}
