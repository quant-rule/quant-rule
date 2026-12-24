//! The generated Swarm bootstrap script.
//!
//! The script is the executable control plane: it creates the external objects,
//! labels nodes, resolves each descriptor host, runs the database jobs before
//! the stack, deploys, and verifies convergence. This module only assembles the
//! text; `tests/swarm_bootstrap.rs` executes it against a fake `docker`.

use crate::descriptor::v3::{Descriptor, IngressTls, Profile};
use crate::validate::secrets::scope;

use super::ingress::{TRAEFIK_CONFIG, TRAEFIK_DYNAMIC_CONFIG};
use super::swarm::CONFIG_BUNDLE_CONFIG;
use super::{APP_SERVICES, app_image, pinned, shell_quote, stack_name};

/// One host labelled by the bootstrap script.
#[derive(Debug, Clone)]
pub struct NodeRow {
    /// The descriptor host key.
    pub host: String,
    /// The private address.
    pub address: String,
    /// The failure domain.
    pub domain: String,
    /// The services that may run on the host.
    pub services: Vec<&'static str>,
    /// Whether the ingress may run on the host.
    pub ingress: bool,
}

/// The host-to-service table the bootstrap script applies.
#[must_use]
pub fn node_rows(descriptor: &Descriptor) -> Vec<NodeRow> {
    descriptor
        .hosts
        .iter()
        .map(|(host, value)| NodeRow {
            host: host.clone(),
            address: value.address.clone(),
            domain: value.failure_domain.clone(),
            services: APP_SERVICES
                .iter()
                .filter(|(name, _)| {
                    descriptor
                        .services
                        .get(*name)
                        .is_some_and(|service| service.hosts.contains(host))
                })
                .map(|(name, _)| *name)
                .collect(),
            ingress: descriptor.ingress.hosts.contains(host),
        })
        .collect()
}

pub(super) fn bootstrap_script(descriptor: &Descriptor) -> String {
    let manager_hosts: std::collections::BTreeSet<&str> = descriptor
        .swarm
        .managers
        .iter()
        .map(String::as_str)
        .collect();
    let mut nodes = String::new();
    for row in node_rows(descriptor) {
        let services = if row.services.is_empty() {
            "-".to_owned()
        } else {
            row.services.join(",")
        };
        let ingress = if row.ingress { "1" } else { "0" };
        let manager = if manager_hosts.contains(row.host.as_str()) {
            "1"
        } else {
            "0"
        };
        nodes.push_str(&format!(
            "{} {} {} {} {} {}\n",
            row.host, row.address, row.domain, services, ingress, manager
        ));
    }
    let mut secret_names: Vec<&String> = descriptor
        .secrets
        .files
        .keys()
        .filter(|name| scope(name) == "app")
        .collect();
    secret_names.sort();
    let secrets = secret_names
        .iter()
        .map(|name| name.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let mut config_creates = String::from(
        "create_object config quantrule_database_ca pki/database-ca.crt\n\
         create_object config quantrule_queue_ca pki/queue-ca.crt\n\
         create_object config quantrule_object_store_ca pki/object-store-ca.crt\n",
    );
    config_creates.push_str(&format!(
        "create_object config {CONFIG_BUNDLE_CONFIG} config-bundle.tar\n"
    ));
    config_creates.push_str(&format!(
        "create_object config {TRAEFIK_CONFIG} quantrule_traefik.yml\n"
    ));
    config_creates.push_str(&format!(
        "create_object config {TRAEFIK_DYNAMIC_CONFIG} traefik-dynamic.yml\n"
    ));
    if descriptor.ingress.tls == IngressTls::Cert {
        config_creates.push_str("create_object config quantrule_ingress_cert pki/ingress.crt\n");
        config_creates.push_str("create_object secret quantrule_ingress_key pki/ingress.key\n");
    }
    let replicas = APP_SERVICES
        .iter()
        .map(|(name, _)| {
            let count = descriptor
                .services
                .get(*name)
                .map_or(0, |service| service.replicas);
            format!("{name}:{count}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let host_counts = APP_SERVICES
        .iter()
        .map(|(name, _)| {
            let count = descriptor
                .services
                .get(*name)
                .map_or(0, |service| service.hosts.len());
            format!("{name}:{count}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    let domain_min = match descriptor.profile {
        Profile::SwarmHa | Profile::SingleAz => "replicas",
        Profile::LabSingleHost => "1",
    };
    let ingress_image = descriptor
        .images
        .get("traefik")
        .map(pinned)
        .unwrap_or_default();
    BOOTSTRAP_TEMPLATE
        .replace("__OVERLAY__", &shell_quote(&descriptor.network.overlay))
        .replace("__STACK__", &shell_quote(stack_name(descriptor)))
        .replace("__PROFILE__", &shell_quote(descriptor.profile.as_str()))
        .replace("__EXPECTED_IMAGE__", &shell_quote(&app_image(descriptor)))
        .replace("__REPLICAS__", &replicas)
        .replace("__HOST_COUNTS__", &host_counts)
        .replace("__DOMAIN_MIN__", domain_min)
        .replace(
            "__INGRESS_HOSTS__",
            &descriptor.ingress.hosts.len().to_string(),
        )
        .replace(
            "__INGRESS_REPLICAS__",
            &descriptor.ingress.replicas.to_string(),
        )
        .replace("__EXPECTED_INGRESS_IMAGE__", &shell_quote(&ingress_image))
        .replace("__SECRETS__", &secrets)
        .replace("__CONFIG_CREATES__", &config_creates)
        .replace("__NODES__", &nodes)
}

const BOOTSTRAP_TEMPLATE: &str = r#"#!/bin/sh
# Generated by qr-deploy; run on a Swarm manager.
#
# The script creates only the external objects the deployment owns. The two
# Traefik configs are PLAT-002; Patroni, etcd, and HAProxy files are PLAT-003;
# RabbitMQ is PLAT-004; MinIO is PLAT-005; observability is PLAT-006. The five
# stateful secrets, the two MinIO root secrets, and the pgBackRest passphrase
# and S3 credentials are copied to the hosts by tools/stateful.sh, never created
# as app Swarm secrets. No secret value is read,
# printed, or passed as an argument. A changed rendered file is refused: rotation
# is a new object name plus a rolling service update, never an in-place overwrite.
set -eu
NETWORK_ONLY=0
if [ "${1:-}" = "--network-only" ]; then
    NETWORK_ONLY=1
elif [ "$#" -gt 0 ]; then
    printf 'qr-deploy bootstrap: unknown argument: %s\n' "$1" >&2
    exit 2
fi
OVERLAY=__OVERLAY__
STACK=__STACK__
PROFILE=__PROFILE__
EXPECTED_IMAGE=__EXPECTED_IMAGE__
REPLICAS="__REPLICAS__"
HOST_COUNTS="__HOST_COUNTS__"
DOMAIN_MIN=__DOMAIN_MIN__
INGRESS_HOSTS=__INGRESS_HOSTS__
INGRESS_REPLICAS=__INGRESS_REPLICAS__
EXPECTED_INGRESS_IMAGE=__EXPECTED_INGRESS_IMAGE__
CONVERGE_ATTEMPTS=120

fail() {
    printf 'qr-deploy bootstrap: %s\n' "$*" >&2
    exit 1
}

file_sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | awk '{print $1}'
    else
        fail "sha256sum or shasum is required to compare rendered secret files"
    fi
}

create_object() {
    kind=$1
    name=$2
    file=$3
    [ -f "$file" ] || fail "missing rendered $kind source $file"
    hash=$(file_sha256 "$file")
    if docker "$kind" inspect "$name" >/dev/null 2>&1; then
        labels=$(docker "$kind" inspect --format '{{json .Spec.Labels}}' "$name" 2>/dev/null || true)
        if printf '%s' "$labels" | grep -Fq "\"quantrule.source_sha256\":\"$hash\""; then
            return 0
        fi
        case "$labels" in
            *quantrule.source_sha256*)
                fail "$kind $name already exists with a different rendered file; rotate with a new name and a rolling update"
                ;;
            *)
                fail "$kind $name exists without the quantrule.source_sha256 label; create a new name, update the stack, and remove the old object after it drains"
                ;;
        esac
    fi
    docker "$kind" create --label "quantrule.source_sha256=$hash" "$name" "$file" >/dev/null
}

command -v docker >/dev/null 2>&1 || fail "docker is required on the Swarm manager"
docker info >/dev/null 2>&1 || fail "cannot reach the Docker daemon"
docker node ls >/dev/null 2>&1 || fail "run this script on a Swarm manager"

if docker network inspect "$OVERLAY" >/dev/null 2>&1; then
    [ "$(docker network inspect --format '{{.Driver}}' "$OVERLAY")" = "overlay" ] || \
        fail "network $OVERLAY exists but is not an overlay"
    # Docker 27 reports an encrypted overlay as `"encrypted": ""`; older
    # releases use `"true"`. Both mean the option was set; an absent key or an
    # explicit false does not.
    case "$(docker network inspect --format '{{json .Options}}' "$OVERLAY")" in
        *'"encrypted":""'* | *'"encrypted":"true"'*) ;;
        *) fail "network $OVERLAY must be encrypted" ;;
    esac
    [ "$(docker network inspect --format '{{.Attachable}}' "$OVERLAY")" = "true" ] || \
        fail "network $OVERLAY must be attachable"
else
    docker network create --driver overlay --attachable --opt encrypted "$OVERLAY" >/dev/null
fi

if [ "$NETWORK_ONLY" = "1" ]; then
    printf 'overlay %s ready\n' "$OVERLAY"
    exit 0
fi

node_label() {
    node=$1
    key=$2
    value=$(docker node inspect --format "{{index .Spec.Labels \"$key\"}}" "$node" 2>/dev/null || true)
    [ "$value" = "<no value>" ] && value=""
    printf '%s' "$value"
}

resolve_node() {
    name=$1
    address=$2
    found=""
    for node in $(docker node ls -q); do
        if [ "$(node_label "$node" quantrule.host)" = "$name" ]; then
            [ -z "$found" ] || fail "host $name matches more than one node by quantrule.host; remove the duplicate label"
            found=$node
        fi
    done
    if [ -z "$found" ]; then
        for node in $(docker node ls -q); do
            hostname=$(docker node inspect --format '{{.Description.Hostname}}' "$node")
            if [ "$hostname" = "$name" ]; then
                [ -z "$found" ] || fail "host $name matches more than one node hostname; label one node quantrule.host=$name"
                found=$node
            fi
        done
    fi
    if [ -z "$found" ]; then
        for node in $(docker node ls -q); do
            if [ "$(docker node inspect --format '{{.Status.Addr}}' "$node")" = "$address" ]; then
                [ -z "$found" ] || fail "address $address matches more than one node for host $name"
                found=$node
            fi
        done
    fi
    [ -n "$found" ] || fail "cannot map host $name ($address) to a Swarm node; label a node quantrule.host=$name"
    existing=$(node_label "$found" quantrule.host)
    [ -z "$existing" ] || [ "$existing" = "$name" ] || \
        fail "node $found is labelled quantrule.host=$existing, not $name"
    deploy=$(node_label "$found" quantrule.deploy)
    [ -z "$deploy" ] || [ "$deploy" = "$STACK" ] || \
        fail "node $found belongs to deployment $deploy; refusing to relabel it for $STACK"
    availability=$(docker node inspect --format '{{.Spec.Availability}}' "$found")
    [ "$availability" = "active" ] || \
        fail "node $found is $availability; activate and undrain it before bootstrap"
    printf '%s' "$found"
}

label_host() {
    name=$1
    address=$2
    domain=$3
    services=$4
    ingress=$5
    manager=$6
    [ "$services" = "-" ] && services=""
    node=$(resolve_node "$name" "$address")
    if [ "$manager" = "1" ]; then
        role=$(docker node inspect --format '{{.Spec.Role}}' "$node")
        [ "$role" = "manager" ] || \
            fail "host $name is a $role; swarm.managers must name Swarm managers"
    fi
    docker node update --label-add "quantrule.host=$name" \
        --label-add "quantrule.domain=$domain" \
        --label-add "quantrule.profile=$PROFILE" \
        --label-add "quantrule.deploy=$STACK" "$node" >/dev/null
    for service in gateway data model strategy backtest evidence simulation; do
        docker node update --label-rm "quantrule.$service" "$node" >/dev/null 2>&1 || true
    done
    docker node update --label-rm quantrule.ingress "$node" >/dev/null 2>&1 || true
    old_ifs=$IFS
    IFS=,
    for service in $services; do
        [ -n "$service" ] || continue
        docker node update --label-add "quantrule.$service=true" "$node" >/dev/null
    done
    IFS=$old_ifs
    if [ "$ingress" = "1" ]; then
        docker node update --label-add quantrule.ingress=true "$node" >/dev/null
    fi
}

# Docker 27's `node ls --filter label=...` returns no matches for ordinary
# node labels, so count them through inspect. This is also what the remote
# check does; the two paths must agree.
count_label() {
    count=0
    for node in $(docker node ls -q); do
        value=$(docker node inspect --format "{{index .Spec.Labels \"$1\"}}" "$node" 2>/dev/null || true)
        [ "$value" = "true" ] && count=$((count + 1))
    done
    printf '%s' "$count"
}

domain_count() {
    for node in $(docker node ls -q); do
        value=$(docker node inspect --format "{{index .Spec.Labels \"$1\"}}" "$node" 2>/dev/null || true)
        [ "$value" = "true" ] || continue
        docker node inspect --format '{{index .Spec.Labels "quantrule.domain"}}' "$node"
    done | sort -u | wc -l | tr -d ' '
}

check_placement() {
    for entry in $HOST_COUNTS; do
        service=${entry%%:*}
        wanted=${entry##*:}
        have=$(count_label "quantrule.$service")
        [ "$have" -eq "$wanted" ] || \
            fail "service $service is labelled on $have hosts; the descriptor names $wanted"
    done
    for entry in $REPLICAS; do
        service=${entry%%:*}
        wanted=${entry##*:}
        have=$(count_label "quantrule.$service")
        if [ "$DOMAIN_MIN" = "replicas" ]; then
            [ "$have" -ge "$wanted" ] || \
                fail "service $service needs $wanted labelled hosts; found $have"
            domains=$(domain_count "quantrule.$service")
            [ "$domains" -ge "$wanted" ] || \
                fail "service $service needs $wanted failure domains; found $domains"
        else
            [ "$have" -ge 1 ] || fail "service $service has no labelled host"
        fi
    done
    ingress_have=$(count_label quantrule.ingress)
    [ "$ingress_have" -eq "$INGRESS_HOSTS" ] || \
        fail "ingress is labelled on $ingress_have hosts; the descriptor names $INGRESS_HOSTS"
    if [ "$PROFILE" != "lab-single-host" ]; then
        ingress_domains=$(domain_count quantrule.ingress)
        [ "$ingress_domains" -ge 2 ] || \
            fail "the ingress needs two failure domains; found $ingress_domains"
    fi
}

# Docker 27's `stack services --format {{.Image}}` prints the tag even when
# the service spec pins a digest. Accept the tag here; the runtime digest
# probe and `qr-deploy check --runtime` prove the running digest.
image_matches() {
    expected=$1
    actual=$2
    [ "$actual" = "$expected" ] || [ "$actual" = "${expected%%@*}" ]
}

wait_for_stack() {
    attempt=1
    while :; do
        rows=$(docker stack services "$STACK" --format '{{.Name}} {{.Replicas}} {{.Image}}' 2>/dev/null || true)
        pending=0
        if [ -z "$rows" ]; then
            pending=1
        else
            for entry in $REPLICAS; do
                service=${entry%%:*}
                wanted=${entry##*:}
                row=$(printf '%s\n' "$rows" | awk -v name="${STACK}_${service}" '$1 == name { print; exit }')
                [ -n "$row" ] || fail "service ${STACK}_${service} is missing from the stack"
                replicas=$(printf '%s\n' "$row" | awk '{print $2}')
                running=${replicas%%/*}
                desired=${replicas##*/}
                [ "$desired" = "$wanted" ] || \
                    fail "service ${STACK}_${service} has $desired desired replicas; expected $wanted"
                [ "$running" = "$desired" ] || pending=1
                image=$(printf '%s\n' "$row" | awk '{print $NF}')
                image_matches "$EXPECTED_IMAGE" "$image" || \
                    fail "service ${STACK}_${service} runs $image; expected $EXPECTED_IMAGE"
            done
            row=$(printf '%s\n' "$rows" | awk -v name="${STACK}_ingress" '$1 == name { print; exit }')
            [ -n "$row" ] || fail "service ${STACK}_ingress is missing from the stack"
            replicas=$(printf '%s\n' "$row" | awk '{print $2}')
            running=${replicas%%/*}
            desired=${replicas##*/}
            [ "$desired" = "$INGRESS_REPLICAS" ] || \
                fail "service ${STACK}_ingress has $desired desired replicas; expected $INGRESS_REPLICAS"
            [ "$running" = "$desired" ] || pending=1
            image=$(printf '%s\n' "$row" | awk '{print $NF}')
            image_matches "$EXPECTED_INGRESS_IMAGE" "$image" || \
                fail "service ${STACK}_ingress runs $image; expected $EXPECTED_INGRESS_IMAGE"
        fi
        [ "$pending" -eq 0 ] && break
        [ "$attempt" -lt "$CONVERGE_ATTEMPTS" ] || \
            fail "stack $STACK did not converge within 10 minutes"
        attempt=$((attempt + 1))
        sleep 5
    done
    for entry in $REPLICAS; do
        service=${entry%%:*}
        states=$(docker service ps --filter desired-state=running --format '{{.CurrentState}}' "${STACK}_${service}")
        case "$states" in
            *Failed*|*Rejected*|*Shutdown*) fail "service ${STACK}_${service} has a failed task" ;;
        esac
        [ -n "$states" ] || fail "service ${STACK}_${service} has no running task"
    done
    states=$(docker service ps --filter desired-state=running --format '{{.CurrentState}}' "${STACK}_ingress")
    case "$states" in
        *Failed*|*Rejected*|*Shutdown*) fail "service ${STACK}_ingress has a failed task" ;;
    esac
    [ -n "$states" ] || fail "service ${STACK}_ingress has no running task"
}

verify_ports() {
    ports=$(docker service inspect --format '{{json .Endpoint.Ports}}' "${STACK}_ingress")
    case "$ports" in
        *'"PublishedPort":443'*) ;;
        *) fail "the ingress does not publish 443: $ports" ;;
    esac
    for entry in $REPLICAS; do
        service=${entry%%:*}
        ports=$(docker service inspect --format '{{json .Endpoint.Ports}}' "${STACK}_$service")
        [ "$ports" = "null" ] || [ "$ports" = "[]" ] || \
            fail "service ${STACK}_$service publishes a port: $ports"
    done
}

for name in __SECRETS__; do
    create_object secret "$name" "secrets/$name"
done
__CONFIG_CREATES__
label_nodes() {
    while read -r host address domain services ingress manager; do
        [ -n "$host" ] || continue
        label_host "$host" "$address" "$domain" "$services" "$ingress" "$manager"
    done <<'NODES'
__NODES__NODES
}
label_nodes
check_placement

attempt=1
while ! sh jobs/cluster-bootstrap.sh; do
    [ "$attempt" -lt 30 ] || fail "cluster-bootstrap did not converge after 30 attempts"
    attempt=$((attempt + 1))
    sleep 2
done
attempt=1
while ! sh jobs/db-bootstrap.sh; do
    [ "$attempt" -lt 30 ] || fail "db-bootstrap did not converge after 30 attempts"
    attempt=$((attempt + 1))
    sleep 2
done
sh jobs/migrate.sh || fail "owner migrations failed; the stack was not deployed"
printf 'databases and migrations ready; deploying the stack\n'

docker stack deploy --with-registry-auth -c stack.yaml "$STACK"
printf 'stack %s deployed; image %s; profile %s\n' "$STACK" "$EXPECTED_IMAGE" "$PROFILE"
wait_for_stack
verify_ports
printf 'bootstrap complete: stack converged, 443 published, databases and migrations applied\n'
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor() -> Descriptor {
        serde_json::from_str(include_str!("../../../../deploy/v3/deploy.example.json"))
            .expect("v3 example")
    }

    #[test]
    fn the_bootstrap_script_never_contains_a_secret_value() {
        let script = bootstrap_script(&descriptor());
        assert!(script.contains("create_object secret \"$name\" \"secrets/$name\""));
        assert!(!script.contains("postgres://"));
        assert!(!script.contains("amqps://"));
        let token = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../deploy/v3/secrets/gateway_token"),
        )
        .expect("fixture token");
        assert!(
            !script.contains(token.trim()),
            "the bootstrap script copied a token"
        );
    }

    #[test]
    fn the_bootstrap_labels_nodes_and_orders_jobs_before_the_stack() {
        let script = bootstrap_script(&descriptor());
        for label in [
            "quantrule.host=$name",
            "quantrule.domain=$domain",
            "quantrule.profile=$PROFILE",
            "quantrule.deploy=$STACK",
            "quantrule.$service=true",
            "quantrule.ingress=true",
        ] {
            assert!(script.contains(label), "{label}: {script}");
        }
        assert!(script.contains("quantrule.source_sha256"), "{script}");
        assert!(script.contains("already exists with a different rendered file"));
        assert!(script.contains("belongs to deployment"));
        assert!(script.contains("matches more than one node"));
        assert!(script.contains("activate and undrain"));
        for expected in [
            "create_object config quantrule_traefik quantrule_traefik.yml",
            "create_object config quantrule_traefik_dynamic traefik-dynamic.yml",
            "create_object config quantrule_ingress_cert pki/ingress.crt",
            "create_object secret quantrule_ingress_key pki/ingress.key",
        ] {
            assert!(script.contains(expected), "{expected}: {script}");
        }
        let static_config = script
            .find("create_object config quantrule_traefik quantrule_traefik.yml")
            .expect("static config");
        let dynamic_config = script
            .find("create_object config quantrule_traefik_dynamic traefik-dynamic.yml")
            .expect("dynamic config");
        let jobs = script
            .find("sh jobs/db-bootstrap.sh")
            .expect("db-bootstrap");
        let cluster = script
            .find("sh jobs/cluster-bootstrap.sh")
            .expect("cluster-bootstrap");
        let migrate = script.find("sh jobs/migrate.sh").expect("migrate");
        let deploy = script.find("docker stack deploy").expect("stack deploy");
        assert!(
            static_config < deploy && dynamic_config < deploy,
            "{script}"
        );
        assert!(
            cluster < jobs && jobs < migrate && migrate < deploy,
            "{script}"
        );
        assert!(!script.contains("postgres_superuser_password"), "{script}");
        assert!(!script.contains("patroni_rest_password"), "{script}");
        assert!(!script.contains("minio_root_user"), "{script}");
        assert!(!script.contains("minio_root_password"), "{script}");
        let network_only = script
            .find("if [ \"$NETWORK_ONLY\" = \"1\" ]")
            .expect("network only");
        let secrets = script.find("for name in ").expect("secret loop");
        assert!(network_only < secrets, "{script}");
        assert!(script.contains("printf 'overlay %s ready"), "{script}");
        assert!(script.contains("wait_for_stack"));
        assert!(script.contains("verify_ports"));
        assert!(script.contains("PublishedPort\":443"));
    }
}
