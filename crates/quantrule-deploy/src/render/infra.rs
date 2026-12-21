//! Pinned per-host Compose units for the stateful and observability tiers.
//!
//! The descriptor places the units; this renderer writes one file per host. The
//! Patroni, etcd, and HAProxy units carry their PLAT-003 commands, config, PKI,
//! and secret mounts; their configuration bodies live in [`super::stateful`].
//! The RabbitMQ unit carries its PLAT-004 config, plugin list, cookie, PKI, and
//! data/definitions directories; its configuration body lives in
//! [`super::queue`]. The MinIO unit carries its PLAT-005 config, PKI, and root
//! secret files; its configuration body lives in [`super::minio`]. Prometheus,
//! Alertmanager, Loki, Grafana, blackbox, node_exporter, and promtail carry their
//! PLAT-006 commands, mounts, health checks, and logging; their configuration
//! bodies live in [`super::observability`]. Every unit attaches to the encrypted
//! overlay, publishes no port, and keeps its data on a host-local path.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::descriptor::v3::{Descriptor, Watchdog};
use crate::error::Error;
use crate::validate::secrets::{MINIO_SECRETS, STATEFUL_SECRETS};

use super::minio::{
    MINIO_CERTS_TARGET, MINIO_CONFIG_TARGET, MINIO_PORT, MINIO_ROOT_PASSWORD_FILE,
    MINIO_ROOT_USER_FILE,
};
use super::observability::{HealthcheckSpec, UnitSpec, VolumeSpec};
use super::queue::{
    RABBITMQ_COOKIE_TARGET, RABBITMQ_DATA_PKI, RABBITMQ_DATA_TARGET, RABBITMQ_DEFINITIONS_TARGET,
    RABBITMQ_PKI_TARGET,
};
use super::stateful::{ETCD_CONFIG_TARGET, HAPROXY_CONFIG_TARGET, PATRONI_CONFIG_TARGET};
use super::yaml::Yaml;
use super::{create_dir, evidence_tier, pinned, safe_component, write_public};

/// The Patroni supervisor command. The four password files are read before exec
/// and passed to Patroni through its documented `PATRONI_*` environment; no
/// password enters the rendered YAML. The pgBackRest passphrase and optional S3
/// credentials are exported only in this process tree, so `archive-push` and
/// `archive-get` inherit them without a rendered value or an argument.
const PATRONI_COMMAND: &str = "set -eu\n\
umask 077\n\
export PATRONI_SUPERUSER_PASSWORD=\"$$(cat /run/secrets/postgres_superuser_password)\"\n\
export PATRONI_REPLICATION_PASSWORD=\"$$(cat /run/secrets/patroni_replication_password)\"\n\
export PATRONI_REWIND_PASSWORD=\"$$(cat /run/secrets/patroni_rewind_password)\"\n\
export PATRONI_RESTAPI_PASSWORD=\"$$(cat /run/secrets/patroni_rest_password)\"\n\
if [ -f /run/secrets/pgbackrest_cipher_pass ]; then\n\
  export PGBACKREST_REPO1_CIPHER_PASS=\"$$(cat /run/secrets/pgbackrest_cipher_pass)\"\n\
fi\n\
if [ -f /run/secrets/pgbackrest_s3_access_key ]; then\n\
  export PGBACKREST_REPO1_S3_KEY=\"$$(cat /run/secrets/pgbackrest_s3_access_key)\"\n\
  export PGBACKREST_REPO1_S3_KEY_SECRET=\"$$(cat /run/secrets/pgbackrest_s3_secret_key)\"\n\
fi\n\
exec patroni /etc/patroni/patroni.yml";

/// The HAProxy command. It expands the REST basic-auth header into a runtime
/// copy of the configuration; the rendered file carries only a placeholder.
const HAPROXY_COMMAND: &str = "set -eu\n\
umask 077\n\
auth=\"patroni:$$(cat /run/secrets/patroni_rest_password)\"\n\
encoded=$$(printf '%s' \"$$auth\" | base64 | tr -d '\\n')\n\
sed \"s|__PATRONI_REST_AUTH__|$$encoded|g\" /usr/local/etc/haproxy/haproxy.cfg > /tmp/haproxy.cfg\n\
exec haproxy -W -db -f /tmp/haproxy.cfg";

/// The MinIO command. It exports the root credentials from the mounted files
/// (never an environment value in the descriptor), sources the non-secret
/// config, and starts the server with the TLS certificate directory.
const MINIO_COMMAND: &str = "set -eu\n\
umask 077\n\
export MINIO_ROOT_USER=\"$$(cat /run/secrets/minio_root_user)\"\n\
export MINIO_ROOT_PASSWORD=\"$$(cat /run/secrets/minio_root_password)\"\n\
. /etc/minio/minio.conf\n\
exec minio server --certs-dir /certs";

/// Write `infra/<host>.yaml` for every host that owns a unit.
pub fn render(
    descriptor: &Descriptor,
    out: &Path,
    written: &mut Vec<PathBuf>,
) -> Result<(), Error> {
    let directory = out.join("infra");
    create_dir(&directory)?;
    for (host, units) in host_units(descriptor) {
        safe_component(&host, "hosts")?;
        let text = host_yaml(descriptor, &host, &units);
        let path = directory.join(format!("{host}.yaml"));
        write_public(&path, text.as_bytes())?;
        written.push(path);
    }
    Ok(())
}

#[derive(Debug)]
struct Unit {
    name: String,
    image: String,
    container_name: String,
    hostname: Option<String>,
    environment: BTreeMap<String, String>,
    user: Option<String>,
    volumes: Vec<Volume>,
    aliases: Vec<String>,
    host_network: bool,
    cap_add: Vec<&'static str>,
    entrypoint: Vec<String>,
    command: Vec<String>,
    devices: Vec<String>,
    healthcheck: Option<HealthcheckSpec>,
    logging: bool,
}

#[derive(Debug)]
struct Volume {
    source: String,
    target: String,
    read_only: bool,
    propagation: Option<&'static str>,
}

fn volume(source: impl Into<String>, target: impl Into<String>, read_only: bool) -> Volume {
    Volume {
        source: source.into(),
        target: target.into(),
        read_only,
        propagation: None,
    }
}

fn from_volume(spec: VolumeSpec) -> Volume {
    Volume {
        source: spec.source,
        target: spec.target,
        read_only: spec.read_only,
        propagation: spec.propagation,
    }
}

fn from_spec(descriptor: &Descriptor, spec: UnitSpec) -> Unit {
    Unit {
        name: spec.name,
        image: pinned(&descriptor.images[spec.image_key]),
        container_name: spec.container_name,
        hostname: spec.hostname,
        environment: spec.environment.into_iter().collect(),
        user: spec.user.map(str::to_owned),
        volumes: spec.volumes.into_iter().map(from_volume).collect(),
        aliases: spec.aliases,
        host_network: false,
        cap_add: Vec::new(),
        entrypoint: Vec::new(),
        command: spec.command,
        devices: Vec::new(),
        healthcheck: spec.healthcheck,
        logging: true,
    }
}

fn unit(
    descriptor: &Descriptor,
    name: &str,
    image_key: &str,
    host: &str,
    volumes: Vec<Volume>,
    aliases: Vec<String>,
) -> Unit {
    Unit {
        name: name.to_owned(),
        image: pinned(&descriptor.images[image_key]),
        container_name: format!("quantrule-{name}-{host}"),
        hostname: None,
        environment: BTreeMap::new(),
        user: None,
        volumes,
        aliases,
        host_network: false,
        cap_add: Vec::new(),
        entrypoint: Vec::new(),
        command: Vec::new(),
        devices: Vec::new(),
        healthcheck: None,
        logging: true,
    }
}

/// A host-network unit with the two capabilities keepalived needs.
fn host_unit(
    descriptor: &Descriptor,
    name: &str,
    image_key: &str,
    host: &str,
    volumes: Vec<Volume>,
) -> Unit {
    Unit {
        name: name.to_owned(),
        image: pinned(&descriptor.images[image_key]),
        container_name: format!("quantrule-{name}-{host}"),
        hostname: None,
        environment: BTreeMap::new(),
        user: None,
        volumes,
        aliases: Vec::new(),
        host_network: true,
        cap_add: vec!["NET_ADMIN", "NET_BROADCAST"],
        entrypoint: Vec::new(),
        command: Vec::new(),
        devices: Vec::new(),
        healthcheck: None,
        logging: true,
    }
}

/// The units assigned to each host.
fn host_units(descriptor: &Descriptor) -> BTreeMap<String, Vec<Unit>> {
    let mut hosts: BTreeMap<String, Vec<Unit>> = BTreeMap::new();
    for host in &descriptor.stateful.postgres.nodes {
        let mut volumes = vec![
            volume(
                "/srv/quantrule/patroni/data",
                "/var/lib/postgresql/data",
                false,
            ),
            volume(
                "/etc/quantrule/patroni/patroni.yml",
                PATRONI_CONFIG_TARGET,
                true,
            ),
            volume(
                "/etc/pgbackrest/pgbackrest.conf",
                super::backup::CONFIG_TARGET,
                true,
            ),
            volume(
                "/etc/quantrule/pki/ca.crt",
                "/etc/quantrule/pki/ca.crt",
                true,
            ),
            volume(
                "/etc/quantrule/pki/postgres",
                "/etc/quantrule/pki/postgres",
                true,
            ),
            volume("/etc/quantrule/pki/etcd", "/etc/quantrule/pki/etcd", true),
        ];
        if let Some(path) = super::backup::posix_path(descriptor) {
            // The posix path must be the same shared mount on every Patroni
            // host; PostgreSQL's archive-push writes it and every node needs it.
            volumes.push(volume(path, path, false));
        }
        for secret in STATEFUL_SECRETS {
            volumes.push(volume(
                format!("/etc/quantrule/secrets/{secret}"),
                format!("/run/secrets/{secret}"),
                true,
            ));
        }
        if descriptor
            .secrets
            .files
            .contains_key(crate::validate::secrets::BACKUP_CIPHER_SECRET)
        {
            volumes.push(volume(
                format!(
                    "/etc/quantrule/secrets/{}",
                    crate::validate::secrets::BACKUP_CIPHER_SECRET
                ),
                format!(
                    "/run/secrets/{}",
                    crate::validate::secrets::BACKUP_CIPHER_SECRET
                ),
                true,
            ));
        }
        if descriptor.backup.repo.kind == crate::descriptor::v3::BackupRepoKind::S3 {
            for secret in crate::validate::secrets::BACKUP_S3_SECRETS {
                volumes.push(volume(
                    format!("/etc/quantrule/secrets/{secret}"),
                    format!("/run/secrets/{secret}"),
                    true,
                ));
            }
            if let Some(tls_ca) = descriptor.backup.repo.tls_ca.as_deref()
                && tls_ca != "/etc/quantrule/pki/ca.crt"
            {
                volumes.push(volume(tls_ca, tls_ca, true));
            }
        }
        let mut patroni = unit(
            descriptor,
            "patroni",
            "patroni",
            host,
            volumes,
            vec![format!("patroni-{host}")],
        );
        patroni.entrypoint = vec!["/bin/sh".to_owned(), "-c".to_owned()];
        patroni.command = vec![PATRONI_COMMAND.to_owned()];
        if descriptor.stateful.postgres.watchdog == Watchdog::Required {
            patroni
                .devices
                .push("/dev/watchdog:/dev/watchdog".to_owned());
        }
        hosts.entry(host.clone()).or_default().push(patroni);
    }
    for host in &descriptor.stateful.etcd.nodes {
        let mut etcd = unit(
            descriptor,
            "etcd",
            "etcd",
            host,
            vec![
                volume("/srv/quantrule/etcd/data", "/etcd-data", false),
                volume(
                    "/etc/quantrule/etcd/etcd.conf.yml",
                    ETCD_CONFIG_TARGET,
                    true,
                ),
                volume(
                    "/etc/quantrule/pki/ca.crt",
                    "/etc/quantrule/pki/ca.crt",
                    true,
                ),
                volume("/etc/quantrule/pki/etcd", "/etc/quantrule/pki/etcd", true),
            ],
            vec![format!("etcd-{host}")],
        );
        etcd.command = vec![
            "etcd".to_owned(),
            "--config-file".to_owned(),
            ETCD_CONFIG_TARGET.to_owned(),
        ];
        hosts.entry(host.clone()).or_default().push(etcd);
    }
    let database_host = descriptor.endpoints.database.host.clone();
    let queue_host = descriptor.endpoints.queue.host.clone();
    let object_host = descriptor.endpoints.object_store.host.clone();
    for host in &descriptor.stateful.haproxy.nodes {
        let mut haproxy = unit(
            descriptor,
            "haproxy",
            "haproxy",
            host,
            vec![
                volume(
                    "/etc/quantrule/haproxy/haproxy.cfg",
                    HAPROXY_CONFIG_TARGET,
                    true,
                ),
                volume(
                    "/etc/quantrule/secrets/patroni_rest_password",
                    "/run/secrets/patroni_rest_password",
                    true,
                ),
            ],
            vec![
                format!("haproxy-{host}"),
                database_host.clone(),
                queue_host.clone(),
                object_host.clone(),
            ],
        );
        haproxy.command = vec![
            "/bin/sh".to_owned(),
            "-c".to_owned(),
            HAPROXY_COMMAND.to_owned(),
        ];
        hosts.entry(host.clone()).or_default().push(haproxy);
    }
    for host in &descriptor.ingress.hosts {
        hosts.entry(host.clone()).or_default().push(host_unit(
            descriptor,
            "keepalived",
            "keepalived",
            host,
            vec![volume(
                "/etc/quantrule/keepalived.conf",
                "/etc/keepalived/keepalived.conf",
                true,
            )],
        ));
    }
    for host in &descriptor.stateful.rabbitmq.nodes {
        let service = format!("rabbitmq-broker-{host}");
        let mut rabbitmq = unit(
            descriptor,
            &service,
            "rabbitmq",
            host,
            vec![
                volume("/srv/quantrule/rabbitmq/data", RABBITMQ_DATA_TARGET, false),
                volume(
                    "/srv/quantrule/rabbitmq/definitions",
                    RABBITMQ_DEFINITIONS_TARGET,
                    false,
                ),
                volume(
                    "/srv/quantrule/rabbitmq/conf.d",
                    "/etc/rabbitmq/conf.d",
                    true,
                ),
                volume("/etc/quantrule/rabbitmq", "/etc/quantrule/rabbitmq", true),
                volume("/etc/quantrule/pki/rabbitmq", RABBITMQ_PKI_TARGET, true),
            ],
            vec![format!("rabbitmq-{host}")],
        );
        // The Compose service key must not be `rabbitmq`: Compose adds the
        // service name as an implicit network alias, which would put the shared
        // front-door name on a broker. It is unique per host for the same
        // reason. The container name stays stable for the operator tool.
        rabbitmq.container_name = format!("quantrule-rabbitmq-{host}");
        rabbitmq.hostname = Some(format!("rabbitmq-{host}"));
        rabbitmq.environment.insert(
            "RABBITMQ_NODENAME".to_owned(),
            format!("rabbit@rabbitmq-{host}"),
        );
        rabbitmq.environment.insert(
            "RABBITMQ_CONFIG_FILE".to_owned(),
            format!("{RABBITMQ_DATA_TARGET}/rabbitmq.conf"),
        );
        rabbitmq.environment.insert(
            "RABBITMQ_ENABLED_PLUGINS_FILE".to_owned(),
            format!("{RABBITMQ_DATA_TARGET}/enabled_plugins"),
        );
        // The official image runs as the rabbitmq user. The unit starts as root
        // only to install the cookie and the PKI copy, then drops to rabbitmq.
        rabbitmq.user = Some("0:0".to_owned());
        rabbitmq.command = vec![
            "/bin/sh".to_owned(),
            "-c".to_owned(),
            format!(
                "set -eu\n\
                 umask 077\n\
                 install -d -o rabbitmq -g rabbitmq -m 700 {RABBITMQ_DATA_PKI}\n\
                 install -o rabbitmq -g rabbitmq -m 600 {RABBITMQ_COOKIE_TARGET} {RABBITMQ_DATA_TARGET}/.erlang.cookie\n\
                 install -o rabbitmq -g rabbitmq -m 600 /etc/quantrule/rabbitmq/rabbitmq.conf {RABBITMQ_DATA_TARGET}/rabbitmq.conf\n\
                 install -o rabbitmq -g rabbitmq -m 600 /etc/quantrule/rabbitmq/enabled_plugins {RABBITMQ_DATA_TARGET}/enabled_plugins\n\
                 install -o rabbitmq -g rabbitmq -m 644 {RABBITMQ_PKI_TARGET}/ca.crt {RABBITMQ_DATA_PKI}/ca.crt\n\
                 install -o rabbitmq -g rabbitmq -m 644 {RABBITMQ_PKI_TARGET}/server.crt {RABBITMQ_DATA_PKI}/server.crt\n\
                 install -o rabbitmq -g rabbitmq -m 600 {RABBITMQ_PKI_TARGET}/server.key {RABBITMQ_DATA_PKI}/server.key\n\
                 chown -R rabbitmq:rabbitmq {RABBITMQ_DATA_TARGET} {RABBITMQ_DEFINITIONS_TARGET}\n\
                 export RABBITMQ_CONFIG_FILE={RABBITMQ_DATA_TARGET}/rabbitmq.conf\n\
                 export RABBITMQ_ENABLED_PLUGINS_FILE={RABBITMQ_DATA_TARGET}/enabled_plugins\n\
                 exec gosu rabbitmq rabbitmq-server"
            ),
        ];
        hosts.entry(host.clone()).or_default().push(rabbitmq);
    }
    for (index, host) in descriptor.stateful.minio.nodes.iter().enumerate() {
        let drives = descriptor
            .stateful
            .minio
            .drives
            .get(index)
            .copied()
            .unwrap_or(0);
        let mut volumes = Vec::new();
        for drive in 1..=drives {
            volumes.push(volume(
                format!("/srv/quantrule/minio/{host}/drive{drive}"),
                format!("/data{drive}"),
                false,
            ));
        }
        volumes.push(volume(
            "/etc/quantrule/minio/minio.conf",
            MINIO_CONFIG_TARGET,
            true,
        ));
        volumes.push(volume("/etc/quantrule/pki/minio", MINIO_CERTS_TARGET, true));
        for name in MINIO_SECRETS {
            volumes.push(volume(
                format!("/etc/quantrule/secrets/{name}"),
                format!("/run/secrets/{name}"),
                true,
            ));
        }
        let service = format!("minio-{host}");
        let mut minio = unit(
            descriptor,
            &service,
            "minio",
            host,
            volumes,
            vec![format!("minio-{host}")],
        );
        // Compose adds the service key as an implicit alias. The key is unique
        // per host so the shared front-door name cannot appear on a node.
        minio.container_name = format!("quantrule-minio-{host}");
        minio.hostname = Some(format!("minio-{host}"));
        minio.environment.insert(
            "MINIO_CONFIG_ENV_FILE".to_owned(),
            MINIO_CONFIG_TARGET.to_owned(),
        );
        minio.environment.insert(
            "MINIO_SERVER_URL".to_owned(),
            format!(
                "{}://{}:{}",
                descriptor.endpoints.object_store.scheme,
                descriptor.endpoints.object_store.host,
                MINIO_PORT
            ),
        );
        minio
            .environment
            .insert("MINIO_BROWSER".to_owned(), "off".to_owned());
        minio.environment.insert(
            "MINIO_ROOT_USER_FILE".to_owned(),
            MINIO_ROOT_USER_FILE.to_owned(),
        );
        minio.environment.insert(
            "MINIO_ROOT_PASSWORD_FILE".to_owned(),
            MINIO_ROOT_PASSWORD_FILE.to_owned(),
        );
        minio.command = vec![
            "/bin/sh".to_owned(),
            "-c".to_owned(),
            MINIO_COMMAND.to_owned(),
        ];
        hosts.entry(host.clone()).or_default().push(minio);
    }

    let observability = &descriptor.observability;
    hosts
        .entry(observability.prometheus.host.clone())
        .or_default()
        .push(from_spec(
            descriptor,
            super::observability::prometheus_spec(),
        ));
    hosts
        .entry(observability.prometheus.host.clone())
        .or_default()
        .push(from_spec(descriptor, super::observability::blackbox_spec()));
    hosts
        .entry(observability.grafana.host.clone())
        .or_default()
        .push(from_spec(descriptor, super::observability::grafana_spec()));
    hosts
        .entry(observability.loki.host.clone())
        .or_default()
        .push(from_spec(descriptor, super::observability::loki_spec()));
    hosts
        .entry(observability.alertmanager.host.clone())
        .or_default()
        .push(from_spec(
            descriptor,
            super::observability::alertmanager_spec(),
        ));
    for host in descriptor.hosts.keys() {
        hosts.entry(host.clone()).or_default().push(from_spec(
            descriptor,
            super::observability::node_exporter_spec(host),
        ));
        hosts.entry(host.clone()).or_default().push(from_spec(
            descriptor,
            super::observability::promtail_spec(host),
        ));
    }
    hosts.retain(|_, units| !units.is_empty());
    hosts
}

/// The rendered Compose unit for one host, or `None` when the host owns no unit.
///
/// The check reads the same in-memory text the renderer writes, so a row can
/// prove the `postgres` alias without a rendered tree on disk.
pub(crate) fn unit_yaml(descriptor: &Descriptor, host: &str) -> Option<String> {
    let units = host_units(descriptor);
    units
        .get(host)
        .map(|units| host_yaml(descriptor, host, units))
}

fn host_yaml(descriptor: &Descriptor, host: &str, units: &[Unit]) -> String {
    let mut services = BTreeMap::new();
    for value in units {
        let mut service = Yaml::map()
            .with("image", Yaml::string(value.image.as_str()))
            .with(
                "container_name",
                Yaml::string(value.container_name.as_str()),
            )
            .with("restart", Yaml::string("unless-stopped"))
            .with("stop_grace_period", Yaml::string("40s"));
        if let Some(hostname) = &value.hostname {
            service = service.with("hostname", Yaml::string(hostname.as_str()));
        }
        if let Some(user) = &value.user {
            service = service.with("user", Yaml::string(user.as_str()));
        }
        if !value.environment.is_empty() {
            service = service.with(
                "environment",
                Yaml::mapping(
                    value
                        .environment
                        .iter()
                        .map(|(key, value)| (key.clone(), Yaml::string(value))),
                ),
            );
        }
        if let Some(check) = &value.healthcheck {
            service = service.with("healthcheck", healthcheck_yaml(check));
        }
        if value.logging {
            service = service.with("logging", logging_yaml());
        }
        if value.host_network {
            service = service.with("network_mode", Yaml::string("host"));
        }
        if !value.cap_add.is_empty() {
            service = service.with(
                "cap_add",
                Yaml::list(value.cap_add.iter().map(|cap| Yaml::string(*cap))),
            );
        }
        if !value.entrypoint.is_empty() {
            service = service.with(
                "entrypoint",
                Yaml::list(value.entrypoint.iter().map(Yaml::string)),
            );
        }
        if !value.command.is_empty() {
            service = service.with(
                "command",
                Yaml::list(value.command.iter().map(Yaml::string)),
            );
        }
        if !value.devices.is_empty() {
            service = service.with(
                "devices",
                Yaml::list(value.devices.iter().map(Yaml::string)),
            );
        }
        if !value.volumes.is_empty() {
            service = service.with(
                "volumes",
                Yaml::list(value.volumes.iter().map(|volume| {
                    let mount = Yaml::map()
                        .with("type", Yaml::string("bind"))
                        .with("source", Yaml::string(volume.source.as_str()))
                        .with("target", Yaml::string(volume.target.as_str()))
                        .with("read_only", Yaml::Bool(volume.read_only));
                    if let Some(propagation) = volume.propagation {
                        mount.with(
                            "bind",
                            Yaml::map().with("propagation", Yaml::string(propagation)),
                        )
                    } else {
                        mount
                    }
                })),
            );
        }
        if !value.host_network {
            if value.aliases.is_empty() {
                service = service.with(
                    "networks",
                    Yaml::list([Yaml::string(descriptor.network.overlay.as_str())]),
                );
            } else {
                service = service.with(
                    "networks",
                    Yaml::mapping([(
                        descriptor.network.overlay.clone(),
                        Yaml::map().with(
                            "aliases",
                            Yaml::list(value.aliases.iter().map(Yaml::string)),
                        ),
                    )]),
                );
            }
        }
        services.insert(value.name.clone(), service);
    }
    let root = Yaml::map()
        .with(
            "name",
            Yaml::string(format!("quantrule-infra-{host}")),
        )
        .with(
            "x-quantrule",
            Yaml::map()
                .with("owner", Yaml::string("PLAT-003/PLAT-004/PLAT-005/PLAT-006"))
                .with("profile", Yaml::string(descriptor.profile.as_str()))
                .with("evidence", Yaml::string(evidence_tier(descriptor.profile)))
                .with(
                    "network",
                    Yaml::string("overlay, attachable, encrypted; created by bootstrap.sh"),
                )
                .with(
                    "platform",
                    Yaml::string(
                        "keepalived is PLAT-002; Patroni, etcd, and HAProxy are configured by PLAT-003; RabbitMQ is PLAT-004; MinIO is PLAT-005; Prometheus, Alertmanager, Loki, Grafana, blackbox, node_exporter, and promtail are PLAT-006",
                    ),
                ),
        )
        .with("services", Yaml::Map(services))
        .with(
            "networks",
            Yaml::mapping([(
                descriptor.network.overlay.clone(),
                external(&descriptor.network.overlay),
            )]),
        );
    root.render()
}

fn external(name: &str) -> Yaml {
    Yaml::map()
        .with("external", Yaml::Bool(true))
        .with("name", Yaml::string(name))
}

fn healthcheck_yaml(check: &HealthcheckSpec) -> Yaml {
    Yaml::map()
        .with("test", Yaml::list(check.test.iter().map(Yaml::string)))
        .with("interval", Yaml::string(check.interval))
        .with("timeout", Yaml::string(check.timeout))
        .with("retries", Yaml::number(check.retries))
        .with("start_period", Yaml::string(check.start_period))
}

fn logging_yaml() -> Yaml {
    Yaml::map().with("driver", Yaml::string("json-file")).with(
        "options",
        Yaml::map()
            .with("max-size", Yaml::string("50m"))
            .with("max-file", Yaml::string("5")),
    )
}

#[cfg(test)]
mod tests;
