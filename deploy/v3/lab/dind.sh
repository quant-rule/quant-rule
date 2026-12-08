#!/usr/bin/env bash
# Reproducible single-host Docker-in-Docker lab for the v3 profile.
#
# This is the lab that the 2026-11-25 evidence used: three Docker-in-Docker
# nodes on one physical host, not three VMs. It exists so a clean checkout can
# reproduce the failure matrix without libvirt, VM images, or host sudo.
#
# Usage:
#   deploy/v3/lab/dind.sh --preview
#   deploy/v3/lab/dind.sh --up
#   deploy/v3/lab/dind.sh --status
#   deploy/v3/lab/dind.sh --measure
#   deploy/v3/lab/dind.sh --images
#   deploy/v3/lab/dind.sh --pki
#   deploy/v3/lab/dind.sh --descriptor
#   deploy/v3/lab/dind.sh --reset
#   deploy/v3/lab/dind.sh --down [--purge]
#
# The script never prints a token, secret, or private key. It does not change
# the host Docker daemon. The nodes use the lab SSH key and root login inside
# the disposable containers.
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../.." && pwd)
cd "$root"

assets=${QR_DIND_ASSETS:-$root/target/v1.8.1-lab}
key=${QR_DIND_KEY:-$assets/ssh/id_ed25519}
network=${QR_DIND_NETWORK:-quantrule-lab}
subnet=${QR_DIND_SUBNET:-10.10.0.0/24}
registry_ip=${QR_DIND_REGISTRY_IP:-10.10.0.2}
registry_port=${QR_DIND_REGISTRY_PORT:-5000}
node_image=${QR_DIND_NODE_IMAGE:-quantrule-lab-node:local}
node_names=(qr-lab-1 qr-lab-2 qr-lab-3)
node_hosts=(lab-1 lab-2 lab-3)
node_ips=(10.10.0.11 10.10.0.12 10.10.0.13)
registry_name=qr-lab-registry
purge=0

say() { printf 'dind: %s\n' "$*"; }
die() { printf 'dind: %s\n' "$*" >&2; exit 1; }

ssh_node() {
  local host=$1
  shift
  ssh -F "$(dirname "$key")/config" -i "$key" \
    -o User=root \
    -o IdentitiesOnly=yes \
    -o StrictHostKeyChecking=no \
    -o UserKnownHostsFile=/dev/null \
    -o ConnectTimeout=5 \
    -o LogLevel=ERROR \
    "$host" "$@"
}

ssh_bin_string() {
  printf 'ssh -F %s -i %s -o User=root -o IdentitiesOnly=yes -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o ConnectTimeout=5' "$(dirname "$key")/config" "$key"
}

ensure_key() {
  mkdir -p "$(dirname "$key")"
  if [ ! -f "$key" ]; then
    ssh-keygen -q -t ed25519 -N '' -f "$key"
    say "created lab SSH key $key"
  fi
  chmod 600 "$key"
  chmod 644 "$key.pub"
  mkdir -p "$(dirname "$key")"
  cat >"$(dirname "$key")/config" <<EOF
Host lab-1 lab-2 lab-3
  User root
  IdentityFile $key
  IdentitiesOnly yes
  StrictHostKeyChecking no
  UserKnownHostsFile /dev/null
  LogLevel ERROR
  ConnectTimeout 5

Host lab-1
  HostName 10.10.0.11
Host lab-2
  HostName 10.10.0.12
Host lab-3
  HostName 10.10.0.13
EOF
  chmod 600 "$(dirname "$key")/config"
}

image_specs=(
  "app|quantrule-platform:lab|10.10.0.2:5000/quantrule/app:lab"
  "patroni|127.0.0.1:5000/quantrule/patroni:lab|10.10.0.2:5000/quantrule/patroni:lab"
  "minio|127.0.0.1:5000/quantrule/minio:lab|10.10.0.2:5000/quantrule/minio:lab"
  "minio_client|127.0.0.1:5000/quantrule/minio_client:lab|10.10.0.2:5000/quantrule/minio_client:lab"
)

ensure_builder() {
  if docker container inspect qr-lab-builder >/dev/null 2>&1; then
    if [ "$(docker inspect -f '{{.State.Running}}' qr-lab-builder)" != "true" ]; then
      docker start qr-lab-builder >/dev/null
    fi
  else
    say "starting image builder qr-lab-builder"
    mkdir -p "$assets/images"
    docker run -d --name qr-lab-builder \
      --network "$network" --ip 10.10.0.3 \
      --privileged \
      -v qr-lab-builder-docker:/var/lib/docker \
      -v "$assets/images:/images:ro" \
      "$node_image" >/dev/null
  fi
  local attempt=0
  while ! docker exec qr-lab-builder docker info >/dev/null 2>&1; do
    attempt=$((attempt + 1))
    [ "$attempt" -lt 60 ] || die "builder Docker did not become ready"
    sleep 2
  done
}

images() {
  ensure_network
  ensure_registry
  ensure_builder
  mkdir -p "$assets/images"
  : >"$assets/images/digests.env"
  local spec name source target tar digest
  for spec in "${image_specs[@]}"; do
    IFS='|' read -r name source target <<<"$spec"
    docker image inspect "$source" >/dev/null 2>&1 \
      || die "source image $source is missing; build or load it first"
    tar="$assets/images/$name.tar"
    if [ ! -f "$tar" ]; then
      say "saving $source"
      docker save "$source" -o "$tar"
    fi
    say "loading $name into builder"
    docker exec qr-lab-builder docker load -i "/images/$name.tar" >/dev/null
    docker exec qr-lab-builder docker tag "$source" "$target"
    say "pushing $target"
    docker exec qr-lab-builder docker push "$target" >/dev/null
    digest=$(docker exec qr-lab-builder docker inspect --format '{{index .RepoDigests 0}}' "$target" | sed 's/.*@//')
    [ -n "$digest" ] || die "no registry digest for $target"
    printf '%s_REF=%s\n' "$(printf '%s' "$name" | tr '[:lower:]' '[:upper:]')" "$target" >>"$assets/images/digests.env"
    printf '%s_DIGEST=%s\n' "$(printf '%s' "$name" | tr '[:lower:]' '[:upper:]')" "$digest" >>"$assets/images/digests.env"
    say "$name $target $digest"
  done
  say "wrote $assets/images/digests.env"
}

ensure_image() {
  if docker image inspect "$node_image" >/dev/null 2>&1; then
    return
  fi
  say "building $node_image"
  docker build -t "$node_image" deploy/v3/images/lab-node
}

pki() {
  local base="$assets/etc/quantrule" pki_dir="$assets/etc/quantrule/pki" secrets_dir="$assets/etc/quantrule/secrets"
  mkdir -p "$secrets_dir"
  say "generating stateful PKI in $pki_dir"
  PKI_EXTRA_SANS="patroni-lab-1,patroni-lab-2,patroni-lab-3,etcd-lab-1,etcd-lab-2,etcd-lab-3,rabbitmq-lab-1,rabbitmq-lab-2,rabbitmq-lab-3,minio-lab-1,minio-lab-2,minio-lab-3,10.10.0.11,10.10.0.12,10.10.0.13,10.10.0.20" \
    tools/pki.sh --out "$pki_dir" --force >/dev/null
  say "copying fixture secrets to $secrets_dir"
  cp deploy/v3/secrets/* "$secrets_dir/"
  chmod 600 "$secrets_dir"/*
  local work
  work=$(mktemp -d)
  openssl genrsa -out "$pki_dir/ingress.key" 2048 >/dev/null 2>&1
  chmod 600 "$pki_dir/ingress.key"
  openssl req -new -sha256 -key "$pki_dir/ingress.key" \
    -subj "/CN=quantrule.dev" -out "$work/ingress.csr" >/dev/null 2>&1
  cat >"$work/ingress.ext" <<'EOF'
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature,keyEncipherment
extendedKeyUsage=serverAuth
subjectAltName=@alt

[alt]
DNS.1=quantrule.dev
DNS.2=localhost
IP.1=10.10.0.20
IP.2=10.10.0.11
IP.3=10.10.0.12
IP.4=127.0.0.1
EOF
  openssl x509 -req -sha256 -in "$work/ingress.csr" \
    -CA "$pki_dir/ca/intermediate.crt" -CAkey "$pki_dir/ca/intermediate.key" \
    -CAcreateserial -days 180 -extfile "$work/ingress.ext" \
    -out "$pki_dir/ingress.crt" >/dev/null 2>&1
  chmod 644 "$pki_dir/ingress.crt"
  rm -rf "$work"
  say "PKI and secrets ready under $base"
}

descriptor() {
  local source=deploy/v3/deploy.lab.json
  local pki_dir="$assets/etc/quantrule/pki"
  local secrets_dir="$assets/etc/quantrule/secrets"
  [ -f "$assets/images/digests.env" ] || die "run --images first"
  # shellcheck disable=SC1090
  . "$assets/images/digests.env"
  [ -f "$pki_dir/ingress.crt" ] || die "run --pki first"
  mkdir -p "$assets"
  jq \
    --arg app_ref "$APP_REF" --arg app_digest "$APP_DIGEST" \
    --arg patroni_ref "$PATRONI_REF" --arg patroni_digest "$PATRONI_DIGEST" \
    --arg minio_ref "$MINIO_REF" --arg minio_digest "$MINIO_DIGEST" \
    --arg mc_ref "$MINIO_CLIENT_REF" --arg mc_digest "$MINIO_CLIENT_DIGEST" \
    --arg pki "$pki_dir" --arg secrets "$secrets_dir" \
    '
      .image.reference = $app_ref
      | .image.digest = $app_digest
      | .images.patroni.reference = $patroni_ref
      | .images.patroni.digest = $patroni_digest
      | .images.minio.reference = $minio_ref
      | .images.minio.digest = $minio_digest
      | .images.minio_client.reference = $mc_ref
      | .images.minio_client.digest = $mc_digest
      | .ingress.files.certificate = ($pki + "/ingress.crt")
      | .ingress.files.key = ($pki + "/ingress.key")
      | .endpoints.database.tls_ca = ($pki + "/ca.crt")
      | .endpoints.queue.tls_ca = ($pki + "/ca.crt")
      | .endpoints.object_store.tls_ca = ($pki + "/ca.crt")
      | .secrets.files |= with_entries(.value = ($secrets + "/" + .key))
    ' "$source" >"$assets/deploy.json"
  say "wrote $assets/deploy.json"
}


ensure_network() {
  if docker network inspect "$network" >/dev/null 2>&1; then
    local actual
    actual=$(docker network inspect "$network" --format '{{range .IPAM.Config}}{{.Subnet}}{{end}}')
    [ "$actual" = "$subnet" ] || die "network $network has subnet $actual, expected $subnet"
    return
  fi
  say "creating network $network ($subnet)"
  docker network create --driver bridge --subnet "$subnet" --gateway 10.10.0.1 "$network" >/dev/null
}

ensure_registry() {
  if docker container inspect "$registry_name" >/dev/null 2>&1; then
    if [ "$(docker inspect -f '{{.State.Running}}' "$registry_name")" != "true" ]; then
      docker start "$registry_name" >/dev/null
    fi
    return
  fi
  say "starting local registry $registry_ip:$registry_port"
  docker run -d --name "$registry_name" \
    --network "$network" --ip "$registry_ip" \
    -v qr-lab-registry:/var/lib/registry \
    registry:2 >/dev/null
}

start_node() {
  local index=$1 name=${node_names[$1]} host=${node_hosts[$1]} ip=${node_ips[$1]}
  if docker container inspect "$name" >/dev/null 2>&1; then
    if [ "$(docker inspect -f '{{.State.Running}}' "$name")" != "true" ]; then
      docker start "$name" >/dev/null
    fi
    return
  fi
  say "starting $name ($host $ip)"
  docker run -d --name "$name" \
    --hostname "$host" \
    --network "$network" --ip "$ip" \
    --privileged \
    --add-host quantrule.dev:10.10.0.20 \
    -v "qr-lab-dind-$((index + 1)):/var/lib/docker" \
    -v "$key.pub:/root/.ssh/authorized_keys:ro" \
    "$node_image" >/dev/null
}

wait_ssh() {
  local ip=$1 attempt=0
  while ! ssh_node "$ip" true >/dev/null 2>&1; do
    attempt=$((attempt + 1))
    if [ "$attempt" -ge 60 ]; then
      die "SSH to $ip did not become ready"
    fi
    sleep 2
  done
}

wait_docker() {
  local ip=$1 attempt=0
  while ! ssh_node "$ip" "docker info" >/dev/null 2>&1; do
    attempt=$((attempt + 1))
    if [ "$attempt" -ge 60 ]; then
      die "Docker inside $ip did not become ready"
    fi
    sleep 2
  done
}

swarm_state() {
  ssh_node "$1" "docker info --format '{{.Swarm.LocalNodeState}}'" 2>/dev/null || true
}

init_swarm() {
  if [ "$(swarm_state lab-1)" != "active" ]; then
    say "initializing Swarm on lab-1"
    ssh_node 10.10.0.11 "docker swarm init --advertise-addr 10.10.0.11" >/dev/null
  fi
  local token
  token=$(ssh_node 10.10.0.11 "docker swarm join-token -q manager")
  local index
  for index in 1 2; do
    if [ "$(swarm_state "${node_hosts[$index]}")" != "active" ]; then
      say "joining ${node_hosts[$index]} as manager"
      ssh_node "${node_ips[$index]}" "docker swarm join --advertise-addr ${node_ips[$index]} --token $token 10.10.0.11:2377" >/dev/null
    fi
  done
}

preview() {
  cat <<PREVIEW
dind: preview (no Docker, SSH, or secret file is read)
dind: topology: three DinD nodes on one host, one Swarm manager per node
dind: network: $network $subnet; registry $registry_ip:$registry_port
dind: nodes: ${node_hosts[0]} ${node_ips[0]}, ${node_hosts[1]} ${node_ips[1]}, ${node_hosts[2]} ${node_ips[2]}
dind: node image: $node_image (deploy/v3/images/lab-node)
dind: ssh key: $key (generated on first --up; public key mounted read-only)
dind: lifecycle: --up, --status, --measure, --images, --pki, --descriptor, --reset, --down [--purge]
dind: boundary: Simulated HA at most; Real HA and real power loss are Unverified
PREVIEW
}

up() {
  command -v docker >/dev/null 2>&1 || die "docker is required"
  docker info >/dev/null 2>&1 || die "cannot reach the Docker daemon"
  command -v ssh >/dev/null 2>&1 || die "ssh is required"
  command -v ssh-keygen >/dev/null 2>&1 || die "ssh-keygen is required"
  ensure_key
  ensure_image
  ensure_network
  ensure_registry
  local index
  for index in 0 1 2; do
    start_node "$index"
  done
  for index in 0 1 2; do
    wait_ssh "${node_ips[$index]}"
    wait_docker "${node_ips[$index]}"
  done
  init_swarm
  # The production edge relies on the host firewall to keep the direct edge
  # closed and expose only the VIP. The disposable DinD lab has no external
  # firewall, so drop 443 on the two edge node addresses; the VIP is a
  # different address and keeps answering.
  local edge_ip
  for index in 0 1; do
    edge_ip=${node_ips[$index]}
    ssh_node "$edge_ip" "iptables -t raw -C PREROUTING -d $edge_ip -p tcp --dport 443 -j DROP >/dev/null 2>&1 || iptables -t raw -I PREROUTING -d $edge_ip -p tcp --dport 443 -j DROP" >/dev/null
  done
  say "lab is up; export the lab environment with:"
  printf 'export QR_SWARM_SSH="%s"\n' "$(ssh_bin_string)"
  printf 'export QR_STATEFUL_SSH="$QR_SWARM_SSH"\n'
  printf 'export QR_OBSERVABILITY_SSH="$QR_SWARM_SSH"\n'
  printf 'export QR_SWARM_STOP_CMD="sudo /usr/local/bin/lab-stop-docker"\n'
  printf 'export QR_SWARM_START_CMD="sudo /usr/local/bin/lab-start-docker"\n'
  printf 'export QR_STATEFUL_RELAX_PERMISSIONS=1\n'
  printf 'export DESCRIPTOR="%s/deploy.json"\n' "$assets"
  printf 'export OUT="%s/out"\n' "$assets"
  status
}

down() {
  local index
  for index in 0 1 2; do
    docker rm -f "${node_names[$index]}" >/dev/null 2>&1 || true
  done
  docker rm -f qr-lab-builder "$registry_name" >/dev/null 2>&1 || true
  docker network rm "$network" >/dev/null 2>&1 || true
  if [ "$purge" -eq 1 ]; then
    for index in 0 1 2; do
      docker volume rm "qr-lab-dind-$((index + 1))" >/dev/null 2>&1 || true
    done
    docker volume rm qr-lab-builder-docker qr-lab-registry >/dev/null 2>&1 || true
  fi
  say "lab containers and network removed; volumes kept unless --purge"
}

reset_lab() {
  local index
  for index in 0 1 2; do
    docker rm -f "${node_names[$index]}" >/dev/null 2>&1 || true
    docker volume rm "qr-lab-dind-$((index + 1))" >/dev/null 2>&1 || true
  done
  docker rm -f qr-lab-builder >/dev/null 2>&1 || true
  docker volume rm qr-lab-builder-docker >/dev/null 2>&1 || true
  say "node state reset; registry volume kept"
}

status() {
  docker ps --filter "name=qr-lab-" --format 'table {{.Names}}\t{{.Status}}\t{{.Image}}'
  if ssh_node 10.10.0.11 true >/dev/null 2>&1; then
    ssh_node 10.10.0.11 "docker node ls"
  fi
}

measure() {
  local stamp path
  stamp=$(date -u +%Y-%m-%dT%H%M%SZ)
  path="$assets/measure-$stamp.json"
  mkdir -p "$assets"
  say "host memory"
  free -m
  say "node containers"
  docker stats --no-stream --format 'table {{.Name}}\t{{.MemUsage}}\t{{.MemPerc}}\t{{.CPUPerc}}' \
    "${node_names[@]}" 2>/dev/null || true
  {
    printf '{\n'
    printf '  "schema": "quantrule.dind-measure/v1",\n'
    printf '  "recorded_at": "%s",\n' "$stamp"
    printf '  "host_mem_mb": %s,\n' "$(awk '/MemTotal/ {printf "%d", $2/1024}' /proc/meminfo)"
    printf '  "host_mem_available_mb": %s,\n' "$(awk '/MemAvailable/ {printf "%d", $2/1024}' /proc/meminfo)"
    printf '  "host_cpus": %s,\n' "$(nproc)"
    printf '  "nodes": ['
    local first=1 index
    for index in 0 1 2; do
      local name=${node_names[$index]}
      local state usage
      state=$(docker inspect -f '{{.State.Status}}' "$name" 2>/dev/null || printf 'absent')
      usage=$(docker stats --no-stream --format '{{.MemUsage}}' "$name" 2>/dev/null | head -n 1 || true)
      [ "$first" -eq 1 ] || printf ','
      first=0
      printf '{"name":"%s","status":"%s","mem_usage":"%s"}' "$name" "$state" "$usage"
    done
    printf ']\n}\n'
  } >"$path"
  say "wrote $path"
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --preview) preview; exit 0 ;;
    --up) up; exit 0 ;;
    --down) down; exit 0 ;;
    --status) status; exit 0 ;;
    --measure) measure; exit 0 ;;
    --images) images; exit 0 ;;
    --pki) pki; exit 0 ;;
    --descriptor) descriptor; exit 0 ;;
    --reset) reset_lab; exit 0 ;;
    --purge) purge=1; shift ;;
    -h | --help | help)
      sed -n '2,20p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) die "unknown argument: $1; use --preview" ;;
  esac
done

die "one of --preview, --up, --status, --measure, or --down is required"
