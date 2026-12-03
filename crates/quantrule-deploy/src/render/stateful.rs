//! Patroni, etcd, HAProxy, and MinIO configuration for the v3 stateful tier.
//!
//! The renderer writes one Patroni YAML per PostgreSQL node, one etcd YAML per
//! etcd node, one HAProxy configuration per edge host, one MinIO environment
//! file per object-store node, the Postgres/etcd/RabbitMQ/MinIO PKI leaves, and
//! a `stateful-manifest.json` that names every file the operator copies to a
//! host. No rendered file carries a password: the units read the mounted secret
//! files before exec. HAProxy forwards TCP; it never terminates database,
//! broker, or object-store TLS.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::descriptor::v3::{Descriptor, Watchdog};
use crate::error::Error;
use crate::validate::v3::LoadedFiles;

use super::yaml::Yaml;
use super::{create_dir, safe_component, stack_name, write_private, write_public, write_script};

use crate::validate::secrets::{
    BACKUP_CIPHER_SECRET, BACKUP_S3_SECRETS, OBJECT_ARCHIVE_READER_SECRET,
};
pub(crate) use crate::validate::secrets::{MINIO_SECRETS, STATEFUL_SECRETS};

/// The HAProxy health-check placeholder the unit command replaces from the file.
pub(crate) const REST_AUTH_PLACEHOLDER: &str = "__PATRONI_REST_AUTH__";

/// Write the stateful configuration, PKI leaves, and manifest for an infra render.
pub fn render(
    descriptor: &Descriptor,
    files: &LoadedFiles,
    out: &Path,
    written: &mut Vec<PathBuf>,
) -> Result<(), Error> {
    let pki = out.join("pki");
    create_dir(&pki)?;
    for host in &descriptor.stateful.postgres.nodes {
        safe_component(host, "stateful.postgres.nodes")?;
        let path = out.join(format!("patroni-{host}.yml"));
        write_private(&path, patroni_yaml(descriptor, host)?.as_bytes())?;
        written.push(path);
        let path = out.join(super::backup::config_source(host));
        // The repository config carries no credential, and PostgreSQL's
        // archive-push runs as the postgres OS user; it must be readable there.
        write_public(&path, super::backup::config(descriptor, host)?.as_bytes())?;
        written.push(path);
    }
    let backup_script = out.join(super::backup::SCRIPT_SOURCE);
    write_script(&backup_script, &super::backup::script(descriptor)?)?;
    written.push(backup_script);
    for host in &descriptor.stateful.etcd.nodes {
        safe_component(host, "stateful.etcd.nodes")?;
        let path = out.join(format!("etcd-{host}.conf.yml"));
        write_private(&path, etcd_yaml(descriptor, host)?.as_bytes())?;
        written.push(path);
    }
    for host in &descriptor.stateful.haproxy.nodes {
        safe_component(host, "stateful.haproxy.nodes")?;
        let path = out.join(format!("haproxy-{host}.cfg"));
        write_private(&path, haproxy_cfg(descriptor, host)?.as_bytes())?;
        written.push(path);
    }
    super::queue::render(descriptor, files, out, written)?;
    super::minio::render(descriptor, files, out, written)?;

    let postgres = pki.join("postgres");
    create_dir(&postgres)?;
    for (path, content) in [
        (
            postgres.join("server.crt"),
            files.stateful_pki.postgres.certificate.as_str(),
        ),
        (
            postgres.join("server.key"),
            files.stateful_pki.postgres.key.as_str(),
        ),
    ] {
        if path.extension().is_some_and(|extension| extension == "key") {
            write_private(&path, content.as_bytes())?;
        } else {
            write_public(&path, content.as_bytes())?;
        }
        written.push(path);
    }
    let etcd = pki.join("etcd");
    create_dir(&etcd)?;
    for (name, leaf) in [
        ("server", &files.stateful_pki.etcd.server),
        ("peer", &files.stateful_pki.etcd.peer),
        ("client", &files.stateful_pki.etcd.client),
    ] {
        let certificate = etcd.join(format!("{name}.crt"));
        write_public(&certificate, leaf.certificate.as_bytes())?;
        written.push(certificate);
        let key = etcd.join(format!("{name}.key"));
        write_private(&key, leaf.key.as_bytes())?;
        written.push(key);
    }

    let path = out.join("stateful-manifest.json");
    write_public(&path, stateful_manifest(descriptor)?.as_bytes())?;
    written.push(path);
    Ok(())
}

/// The in-cluster DNS names the stateful PKI must cover.
///
/// `postgres` is the application name on HAProxy; every Patroni member also
/// carries `patroni-<host>` for replication/rewind, every etcd member carries
/// `etcd-<host>` for client and peer TLS, the `rabbitmq` front door and every
/// broker carry `rabbitmq-<host>`, and the MinIO leaf carries `minio` plus every
/// `minio-<host>`. `tools/pki.sh` receives this set through `PKI_EXTRA_SANS`
/// (the base names are already in each leaf).
#[must_use]
pub fn stateful_sans(descriptor: &Descriptor) -> Vec<String> {
    let mut names = BTreeSet::from(["postgres".to_owned()]);
    for host in &descriptor.stateful.postgres.nodes {
        names.insert(format!("patroni-{host}"));
    }
    for host in &descriptor.stateful.etcd.nodes {
        names.insert(format!("etcd-{host}"));
    }
    names.extend(super::queue::queue_sans(descriptor));
    names.extend(super::minio::minio_sans(descriptor));
    names.into_iter().collect()
}

/// Build one Patroni node's YAML.
///
/// # Errors
///
/// Returns a rule when the node host is not declared. Validation refuses that
/// before rendering; this is the defensive boundary. In-cluster addresses are
/// overlay aliases, never the host underlay address.
pub fn patroni_yaml(descriptor: &Descriptor, host: &str) -> Result<String, Error> {
    host_by_name(descriptor, host, "stateful.postgres.nodes")?;
    let mut etcd_hosts = Vec::new();
    for etcd_host in &descriptor.stateful.etcd.nodes {
        host_by_name(descriptor, etcd_host, "stateful.etcd.nodes")?;
        etcd_hosts.push(Yaml::string(format!("etcd-{etcd_host}:2379")));
    }
    let parameters = Yaml::map()
        .with("archive_command", Yaml::string(archive_command()))
        .with("archive_mode", Yaml::string("on"))
        .with("archive_timeout", Yaml::number(60_u64))
        .with("hot_standby", Yaml::string("on"))
        .with("restore_command", Yaml::string(restore_command()))
        .with("ssl", Yaml::string("on"))
        .with("ssl_ca_file", Yaml::string("/etc/quantrule/pki/ca.crt"))
        .with(
            "ssl_cert_file",
            Yaml::string("/etc/quantrule/pki/postgres/server.crt"),
        )
        .with(
            "ssl_key_file",
            Yaml::string("/etc/quantrule/pki/postgres/server.key"),
        )
        .with("ssl_min_protocol_version", Yaml::string("TLSv1.2"))
        .with("synchronous_commit", Yaml::string("on"))
        .with("unix_socket_directories", Yaml::string("/run/postgresql"))
        .with("wal_level", Yaml::string("replica"))
        .with("wal_log_hints", Yaml::string("on"));
    let dcs_parameters = Yaml::map()
        .with("archive_command", Yaml::string(archive_command()))
        .with("archive_mode", Yaml::string("on"))
        .with("archive_timeout", Yaml::number(60_u64))
        .with("hot_standby", Yaml::string("on"))
        .with("synchronous_commit", Yaml::string("on"))
        .with("wal_level", Yaml::string("replica"))
        .with("wal_log_hints", Yaml::string("on"));

    let authentication = Yaml::map()
        .with(
            "replication",
            Yaml::map()
                .with("sslmode", Yaml::string("verify-full"))
                .with("sslrootcert", Yaml::string("/etc/quantrule/pki/ca.crt"))
                .with("username", Yaml::string("replicator")),
        )
        .with(
            "rewind",
            Yaml::map()
                .with("sslmode", Yaml::string("verify-full"))
                .with("sslrootcert", Yaml::string("/etc/quantrule/pki/ca.crt"))
                .with("username", Yaml::string("rewind")),
        )
        .with(
            "superuser",
            Yaml::map()
                .with("sslmode", Yaml::string("verify-full"))
                .with("sslrootcert", Yaml::string("/etc/quantrule/pki/ca.crt"))
                .with("username", Yaml::string("postgres")),
        );

    let pg_hba = Yaml::list([
        Yaml::string("local all all peer"),
        Yaml::string("hostssl all all 0.0.0.0/0 scram-sha-256"),
        Yaml::string("hostssl replication replicator 0.0.0.0/0 scram-sha-256"),
        Yaml::string("hostssl all all ::/0 scram-sha-256"),
    ]);

    let postgresql = Yaml::map()
        .with("authentication", authentication)
        .with(
            "connect_address",
            Yaml::string(format!("patroni-{host}:5432")),
        )
        .with("data_dir", Yaml::string("/var/lib/postgresql/data/pgdata"))
        .with("listen", Yaml::string("0.0.0.0:5432"))
        .with("parameters", parameters)
        .with("pg_hba", pg_hba)
        .with("pgpass", Yaml::string("/tmp/pgpass"))
        .with(
            "recovery_conf",
            Yaml::map().with("restore_command", Yaml::string(restore_command())),
        );

    let dcs_postgresql = Yaml::map()
        .with("parameters", dcs_parameters)
        .with("use_pg_rewind", Yaml::Bool(true))
        .with("use_slots", Yaml::Bool(true));
    let dcs = Yaml::map()
        .with("loop_wait", Yaml::number(10_u64))
        .with("maximum_lag_on_failover", Yaml::number(1_048_576_u64))
        .with("postgresql", dcs_postgresql)
        .with("retry_timeout", Yaml::number(10_u64))
        .with("synchronous_mode", Yaml::Bool(true))
        .with("synchronous_mode_strict", Yaml::Bool(true))
        .with(
            "synchronous_node_count",
            Yaml::number(u64::from(descriptor.stateful.postgres.synchronous_standby)),
        )
        .with("ttl", Yaml::number(30_u64));
    let initdb = Yaml::list([
        Yaml::string("data-checksums"),
        Yaml::map().with("auth-host", Yaml::string("scram-sha-256")),
        Yaml::map().with("auth-local", Yaml::string("peer")),
        Yaml::map().with("encoding", Yaml::string("UTF8")),
    ]);
    let bootstrap = Yaml::map().with("dcs", dcs).with("initdb", initdb);

    let etcd3 = Yaml::map()
        .with("cacert", Yaml::string("/etc/quantrule/pki/ca.crt"))
        .with("cert", Yaml::string("/etc/quantrule/pki/etcd/client.crt"))
        .with("hosts", Yaml::list(etcd_hosts))
        .with("key", Yaml::string("/etc/quantrule/pki/etcd/client.key"))
        .with("protocol", Yaml::string("https"));

    let restapi = Yaml::map()
        .with(
            "authentication",
            Yaml::map().with("username", Yaml::string("patroni")),
        )
        .with(
            "connect_address",
            Yaml::string(format!("patroni-{host}:8008")),
        )
        .with("listen", Yaml::string("0.0.0.0:8008"));

    let watchdog = match descriptor.stateful.postgres.watchdog {
        Watchdog::Off => Yaml::map().with("mode", Yaml::string("off")),
        mode => Yaml::map()
            .with("device", Yaml::string("/dev/watchdog"))
            .with("mode", Yaml::string(mode.as_str())),
    };

    let root = Yaml::map()
        .with("bootstrap", bootstrap)
        .with("etcd3", etcd3)
        .with("name", Yaml::string(format!("patroni-{host}")))
        .with("namespace", Yaml::string("/service/"))
        .with("postgresql", postgresql)
        .with("restapi", restapi)
        .with("scope", Yaml::string(stack_name(descriptor)))
        .with("watchdog", watchdog);
    Ok(root.render())
}

/// Build one etcd node's YAML.
///
/// # Errors
///
/// Returns a rule when the node host is not declared. In-cluster addresses are
/// overlay aliases, never the host underlay address.
pub fn etcd_yaml(descriptor: &Descriptor, host: &str) -> Result<String, Error> {
    host_by_name(descriptor, host, "stateful.etcd.nodes")?;
    let mut initial_cluster = Vec::new();
    for etcd_host in &descriptor.stateful.etcd.nodes {
        host_by_name(descriptor, etcd_host, "stateful.etcd.nodes")?;
        initial_cluster.push(format!("etcd-{etcd_host}=https://etcd-{etcd_host}:2380"));
    }
    let client_security = Yaml::map()
        .with(
            "cert-file",
            Yaml::string("/etc/quantrule/pki/etcd/server.crt"),
        )
        .with("client-cert-auth", Yaml::Bool(true))
        .with(
            "key-file",
            Yaml::string("/etc/quantrule/pki/etcd/server.key"),
        )
        .with("trusted-ca-file", Yaml::string("/etc/quantrule/pki/ca.crt"));
    let peer_security = Yaml::map()
        .with(
            "cert-file",
            Yaml::string("/etc/quantrule/pki/etcd/peer.crt"),
        )
        .with("client-cert-auth", Yaml::Bool(true))
        .with("key-file", Yaml::string("/etc/quantrule/pki/etcd/peer.key"))
        .with("trusted-ca-file", Yaml::string("/etc/quantrule/pki/ca.crt"));
    let root = Yaml::map()
        .with(
            "advertise-client-urls",
            Yaml::string(format!("https://etcd-{host}:2379")),
        )
        .with("client-transport-security", client_security)
        .with("data-dir", Yaml::string("/etcd-data"))
        .with(
            "initial-advertise-peer-urls",
            Yaml::string(format!("https://etcd-{host}:2380")),
        )
        .with("initial-cluster", Yaml::string(initial_cluster.join(",")))
        .with(
            "initial-cluster-token",
            Yaml::string(format!("{}-etcd", stack_name(descriptor))),
        )
        .with("initial-cluster-state", Yaml::string("new"))
        .with("listen-client-urls", Yaml::string("https://0.0.0.0:2379"))
        .with("listen-metrics-urls", Yaml::string("http://0.0.0.0:2381"))
        .with("listen-peer-urls", Yaml::string("https://0.0.0.0:2380"))
        .with("metrics", Yaml::string("prometheus"))
        .with("name", Yaml::string(format!("etcd-{host}")))
        .with("peer-transport-security", peer_security);
    Ok(root.render())
}

/// Build one HAProxy edge's configuration.
///
/// # Errors
///
/// Returns a rule when a PostgreSQL member host is not declared. In-cluster
/// addresses are overlay aliases, never the host underlay address.
pub fn haproxy_cfg(descriptor: &Descriptor, _host: &str) -> Result<String, Error> {
    let mut servers = String::new();
    for member in &descriptor.stateful.postgres.nodes {
        host_by_name(descriptor, member, "stateful.postgres.nodes")?;
        servers.push_str(&format!(
            "  server patroni-{member} patroni-{member}:5432 check port 8008 \
             resolvers docker init-addr last,libc,none\n"
        ));
    }
    let mut queue_servers = String::new();
    for broker in &descriptor.stateful.rabbitmq.nodes {
        host_by_name(descriptor, broker, "stateful.rabbitmq.nodes")?;
        queue_servers.push_str(&format!(
            "  server rabbitmq-{broker} rabbitmq-{broker}:5671 check \
             resolvers docker init-addr last,libc,none\n"
        ));
    }
    let mut object_servers = String::new();
    for node in &descriptor.stateful.minio.nodes {
        host_by_name(descriptor, node, "stateful.minio.nodes")?;
        object_servers.push_str(&format!(
            "  server minio-{node} minio-{node}:{} check \
             resolvers docker init-addr last,libc,none\n",
            super::minio::MINIO_PORT
        ));
    }
    Ok(format!(
        "# Generated by qr-deploy; copy to /etc/quantrule/haproxy/haproxy.cfg.\n\
         # TCP passthrough: HAProxy never terminates the database, broker, or\n\
         # object-store TLS session.\n\
         # The unit reads patroni_rest_password and replaces the check header.\n\
         global\n\
         \x20 log stdout format raw local0\n\
         \x20 stats socket /tmp/haproxy.sock mode 600 level admin\n\
         \x20 maxconn 2048\n\
         \n\
         defaults\n\
         \x20 mode tcp\n\
         \x20 log global\n\
         \x20 option tcplog\n\
         \x20 timeout connect 5s\n\
         \x20 timeout client 30m\n\
         \x20 timeout server 30m\n\
         \x20 timeout check 5s\n\
         \x20 default-server inter 2s fastinter 1s downinter 2s fall 3 rise 2\n\
         \n\
         # Stateful containers are recreated with new overlay addresses. Resolve\n\
         # the aliases through Docker's embedded DNS so a restart does not leave\n\
         # HAProxy dialing the previous address until the next manual restart.\n\
         resolvers docker\n\
         \x20 nameserver dns 127.0.0.11:53\n\
         \x20 resolve_retries 3\n\
         \x20 timeout resolve 2s\n\
         \x20 timeout retry 1s\n\
         \x20 hold valid 10s\n\
         \n\
         frontend postgres\n\
         \x20 bind *:5432\n\
         \x20 mode tcp\n\
         \x20 option tcplog\n\
         \x20 default_backend postgres_primary\n\
         \n\
         backend postgres_primary\n\
         \x20 mode tcp\n\
         \x20 balance roundrobin\n\
         \x20 option httpchk GET /primary\n\
         \x20 http-check connect\n\
         \x20 http-check send hdr Authorization \"Basic {REST_AUTH_PLACEHOLDER}\"\n\
         \x20 http-check expect status 200\n\
         \x20 default-server on-marked-down shutdown-sessions\n\
         {servers}\
         \n\
         frontend rabbitmq\n\
         \x20 bind *:5671\n\
         \x20 mode tcp\n\
         \x20 option tcplog\n\
         \x20 default_backend rabbitmq_nodes\n\
         \n\
         backend rabbitmq_nodes\n\
         \x20 mode tcp\n\
         \x20 balance roundrobin\n\
         \x20 option tcp-check\n\
         \x20 tcp-check connect\n\
         \x20 default-server on-marked-down shutdown-sessions\n\
         {queue_servers}\
         \n\
         frontend minio\n\
         \x20 bind *:9000\n\
         \x20 mode tcp\n\
         \x20 option tcplog\n\
         \x20 default_backend minio_nodes\n\
         \n\
         backend minio_nodes\n\
         \x20 mode tcp\n\
         \x20 balance roundrobin\n\
         \x20 option tcp-check\n\
         \x20 tcp-check connect\n\
         \x20 default-server on-marked-down shutdown-sessions\n\
         {object_servers}\
         \n\
         listen stats\n\
         \x20 mode http\n\
         \x20 bind 0.0.0.0:8404\n\
         \x20 stats enable\n\
         \x20 stats uri /stats\n\
         \x20 stats refresh 10s\n\
         \x20 http-request use-service prometheus-exporter if {{ path /metrics }}\n"
    ))
}

/// Build the stateful file manifest.
///
/// Every entry names the hosts it belongs to. A broker file is never listed for
/// a Patroni or etcd host, and a database secret is never listed for a broker.
/// The copy step in `tools/stateful.sh` uses this selector.
///
/// # Errors
///
/// Returns [`Error::Invalid`] if the fixed manifest cannot be serialized.
pub fn stateful_manifest(descriptor: &Descriptor) -> Result<String, Error> {
    let postgres = &descriptor.stateful.postgres.nodes;
    let etcd = &descriptor.stateful.etcd.nodes;
    let haproxy = &descriptor.stateful.haproxy.nodes;
    let brokers = &descriptor.stateful.rabbitmq.nodes;
    let object_store = &descriptor.stateful.minio.nodes;
    let database_hosts = union(postgres, etcd);
    let rest_hosts = union(postgres, haproxy);
    let mut entries = Vec::new();
    for host in postgres {
        entries.push(entry(
            format!("patroni-{host}.yml"),
            "/etc/quantrule/patroni/patroni.yml",
            "600",
            "patroni",
            vec![host.clone()],
        ));
        entries.push(entry(
            super::backup::config_source(host),
            super::backup::CONFIG_TARGET,
            "644",
            "config",
            vec![host.clone()],
        ));
    }
    let backup_host = super::backup::script_host(descriptor)?;
    let mut backup_hosts = postgres.clone();
    if !backup_hosts.iter().any(|host| host == backup_host) {
        backup_hosts.push(backup_host.to_owned());
    }
    entries.push(entry(
        super::backup::SCRIPT_SOURCE,
        super::backup::SCRIPT_TARGET,
        "700",
        "script",
        vec![backup_host.to_owned()],
    ));
    for name in std::iter::once(BACKUP_CIPHER_SECRET).chain(BACKUP_S3_SECRETS.iter().copied()) {
        if descriptor.secrets.files.contains_key(name) {
            entries.push(entry(
                format!("secrets/{name}"),
                format!("/etc/quantrule/secrets/{name}"),
                "600",
                "secret",
                backup_hosts.clone(),
            ));
        }
    }
    for host in etcd {
        entries.push(entry(
            format!("etcd-{host}.conf.yml"),
            "/etc/quantrule/etcd/etcd.conf.yml",
            "600",
            "etcd",
            vec![host.clone()],
        ));
    }
    for host in haproxy {
        entries.push(entry(
            format!("haproxy-{host}.cfg"),
            "/etc/quantrule/haproxy/haproxy.cfg",
            "600",
            "haproxy",
            vec![host.clone()],
        ));
    }
    for host in &descriptor.ingress.hosts {
        entries.push(entry(
            format!("keepalived-{host}.conf"),
            "/etc/quantrule/keepalived.conf",
            "600",
            "config",
            vec![host.clone()],
        ));
    }
    for host in brokers {
        entries.push(entry(
            format!("rabbitmq-{host}.conf"),
            "/etc/quantrule/rabbitmq/rabbitmq.conf",
            "600",
            "config",
            vec![host.clone()],
        ));
    }
    entries.push(entry(
        "rabbitmq-enabled_plugins",
        "/etc/quantrule/rabbitmq/enabled_plugins",
        "600",
        "config",
        brokers.clone(),
    ));
    for host in object_store {
        entries.push(entry(
            format!("minio-{host}.conf"),
            super::minio::MINIO_CONFIG_HOST,
            "600",
            "config",
            vec![host.clone()],
        ));
    }
    entries.push(entry(
        "minio-policy.json",
        super::minio::MINIO_POLICY_HOST,
        "644",
        "config",
        object_store.clone(),
    ));
    entries.push(entry(
        "minio-archive-policy.json",
        super::minio::MINIO_ARCHIVE_POLICY_HOST,
        "644",
        "config",
        object_store.clone(),
    ));
    for name in STATEFUL_SECRETS {
        let (target, hosts) = match name {
            "rabbitmq_erlang_cookie" => (
                super::queue::RABBITMQ_COOKIE_TARGET.to_owned(),
                brokers.clone(),
            ),
            "patroni_rest_password" => {
                (format!("/etc/quantrule/secrets/{name}"), rest_hosts.clone())
            }
            _ => (format!("/etc/quantrule/secrets/{name}"), postgres.clone()),
        };
        entries.push(entry(
            format!("secrets/{name}"),
            target,
            "600",
            "secret",
            hosts,
        ));
    }
    for name in MINIO_SECRETS {
        entries.push(entry(
            format!("secrets/{name}"),
            format!("/etc/quantrule/secrets/{name}"),
            "600",
            "secret",
            object_store.clone(),
        ));
    }
    if descriptor
        .secrets
        .files
        .contains_key(OBJECT_ARCHIVE_READER_SECRET)
    {
        entries.push(entry(
            format!("secrets/{OBJECT_ARCHIVE_READER_SECRET}"),
            format!("/etc/quantrule/secrets/{OBJECT_ARCHIVE_READER_SECRET}"),
            "600",
            "secret",
            object_store.clone(),
        ));
    }
    for name in ["object_store_access_key", "object_store_secret_key"] {
        entries.push(entry(
            format!("secrets/{name}"),
            format!("/etc/quantrule/secrets/{name}"),
            "600",
            "secret",
            object_store.clone(),
        ));
    }
    entries.push(entry(
        "pki/database-ca.crt",
        "/etc/quantrule/pki/ca.crt",
        "644",
        "pki",
        database_hosts,
    ));
    for (source, target, mode, hosts) in [
        (
            "pki/postgres/server.crt",
            "/etc/quantrule/pki/postgres/server.crt",
            "644",
            postgres.clone(),
        ),
        (
            "pki/postgres/server.key",
            "/etc/quantrule/pki/postgres/server.key",
            "600",
            postgres.clone(),
        ),
        (
            "pki/etcd/server.crt",
            "/etc/quantrule/pki/etcd/server.crt",
            "644",
            etcd.clone(),
        ),
        (
            "pki/etcd/server.key",
            "/etc/quantrule/pki/etcd/server.key",
            "600",
            etcd.clone(),
        ),
        (
            "pki/etcd/peer.crt",
            "/etc/quantrule/pki/etcd/peer.crt",
            "644",
            etcd.clone(),
        ),
        (
            "pki/etcd/peer.key",
            "/etc/quantrule/pki/etcd/peer.key",
            "600",
            etcd.clone(),
        ),
        (
            "pki/etcd/client.crt",
            "/etc/quantrule/pki/etcd/client.crt",
            "644",
            etcd.clone(),
        ),
        (
            "pki/etcd/client.key",
            "/etc/quantrule/pki/etcd/client.key",
            "600",
            etcd.clone(),
        ),
        (
            "pki/rabbitmq/ca.crt",
            "/etc/quantrule/pki/rabbitmq/ca.crt",
            "644",
            brokers.clone(),
        ),
        (
            "pki/rabbitmq/server.crt",
            "/etc/quantrule/pki/rabbitmq/server.crt",
            "644",
            brokers.clone(),
        ),
        (
            "pki/rabbitmq/server.key",
            "/etc/quantrule/pki/rabbitmq/server.key",
            "600",
            brokers.clone(),
        ),
        (
            "pki/minio/public.crt",
            "/etc/quantrule/pki/minio/public.crt",
            "644",
            object_store.clone(),
        ),
        (
            "pki/minio/private.key",
            "/etc/quantrule/pki/minio/private.key",
            "600",
            object_store.clone(),
        ),
        (
            "pki/minio/CAs/ca.crt",
            "/etc/quantrule/pki/minio/CAs/ca.crt",
            "644",
            object_store.clone(),
        ),
    ] {
        entries.push(entry(source, target, mode, "pki", hosts));
    }
    let manifest = StatefulManifest {
        v: "quantrule.deploy/v3",
        note: "copy each source to its absolute target on the listed hosts; no secret value or fingerprint is listed",
        sans: stateful_sans(descriptor),
        files: entries,
    };
    let text = serde_json::to_string_pretty(&manifest).map_err(|error| Error::Invalid {
        field: "stateful-manifest.json".to_owned(),
        message: error.to_string(),
    })?;
    Ok(text + "\n")
}

/// The union of two host lists, preserving first-seen order.
fn union(first: &[String], second: &[String]) -> Vec<String> {
    let mut hosts = first.to_vec();
    for host in second {
        if !hosts.contains(host) {
            hosts.push(host.clone());
        }
    }
    hosts
}

fn entry(
    source: impl Into<String>,
    target: impl Into<String>,
    mode: &str,
    scope: &str,
    hosts: Vec<String>,
) -> Entry {
    Entry {
        source: source.into(),
        target: target.into(),
        mode: mode.to_owned(),
        owner: "root".to_owned(),
        scope: scope.to_owned(),
        hosts,
    }
}

fn host_by_name<'a>(
    descriptor: &'a Descriptor,
    host: &str,
    field: &str,
) -> Result<&'a crate::descriptor::v3::Host, Error> {
    descriptor.hosts.get(host).ok_or_else(|| {
        Error::rule(
            "deploy.host.undeclared",
            field,
            format!("{host} is not declared in hosts"),
        )
    })
}

fn archive_command() -> &'static str {
    "pgbackrest --stanza=quantrule archive-push %p"
}

fn restore_command() -> &'static str {
    "pgbackrest --stanza=quantrule archive-get %f \"%p\""
}

#[derive(Serialize)]
struct StatefulManifest<'a> {
    v: &'a str,
    note: &'a str,
    sans: Vec<String>,
    files: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    source: String,
    target: String,
    mode: String,
    owner: String,
    scope: String,
    hosts: Vec<String>,
}

/// The in-container path of the Patroni config.
pub(crate) const PATRONI_CONFIG_TARGET: &str = "/etc/patroni/patroni.yml";
/// The in-container path of the etcd config.
pub(crate) const ETCD_CONFIG_TARGET: &str = "/etc/etcd/etcd.conf.yml";
/// The in-container path of the HAProxy config.
pub(crate) const HAPROXY_CONFIG_TARGET: &str = "/usr/local/etc/haproxy/haproxy.cfg";

#[cfg(test)]
mod tests;
