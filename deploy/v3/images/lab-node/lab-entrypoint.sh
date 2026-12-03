#!/bin/sh
# Lab node supervisor: keep sshd alive independently of dockerd so the
# manager-loss case can stop and restart Docker without losing SSH access.
set -eu

mkdir -p /run/sshd /var/log
/usr/sbin/sshd

mkdir -p /etc/docker
cat >/etc/docker/daemon.json <<'JSON'
{
  "insecure-registries": ["10.10.0.2:5000"],
  "log-driver": "json-file",
  "log-opts": { "max-size": "20m", "max-file": "2" }
}
JSON

nohup /usr/local/bin/dockerd-entrypoint.sh >>/var/log/dockerd.log 2>&1 &

while :; do
  sleep 3600
done
