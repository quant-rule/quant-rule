#!/bin/sh
# Start dockerd inside the lab node. `deploy/v3/test.sh` uses this after a
# simulated manager power-off; it is not a systemd unit.
set -eu

if docker info >/dev/null 2>&1; then
    exit 0
fi

registry=${QR_LAB_REGISTRY:-10.10.0.2:5000}
mkdir -p /etc/docker
if [ ! -f /etc/docker/daemon.json ]; then
    cat >/etc/docker/daemon.json <<JSON
{
  "insecure-registries": ["$registry"],
  "log-driver": "json-file",
  "log-opts": { "max-size": "20m", "max-file": "2" }
}
JSON
fi

nohup /usr/local/bin/dockerd-entrypoint.sh >>/var/log/dockerd.log 2>&1 &

i=0
while ! docker info >/dev/null 2>&1; do
    i=$((i + 1))
    if [ "$i" -ge 60 ]; then
        echo "dockerd did not start" >&2
        cat /var/log/dockerd.log >&2 || true
        exit 1
    fi
    sleep 1
done

# A daemon stop can leave a standalone container with a stale containerd shim
# directory. Compose recreates the host's stateful/observability units after the
# daemon is back; the Swarm app tasks are restored by the orchestrator.
host=$(hostname)
unit="/etc/quantrule/infra/$host.yaml"
if [ -f "$unit" ]; then
    (cd /etc/quantrule/infra && docker compose -f "$host.yaml" up -d) >/dev/null 2>&1 || \
        echo "lab-start-docker: compose up for $host failed; inspect the host units" >&2
    # The daemon stop can leave etcd/Patroni with a stale shim or lock. Recreate
    # just those two units; their bind-mounted data stays in /srv.
    (cd /etc/quantrule/infra && docker compose -f "$host.yaml" up -d --force-recreate etcd patroni "rabbitmq-broker-$host") >/dev/null 2>&1 || \
        echo "lab-start-docker: etcd/patroni recreation failed on $host" >&2
fi
