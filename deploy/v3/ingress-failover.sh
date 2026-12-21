#!/usr/bin/env bash
# Ingress VIP loss and negative-control helpers for the v3 HA lab.
#
# Sourced by `deploy/v3/test.sh`. The functions share the harness globals
# (descriptor, docker_bin, ssh_bin, ingress_hosts, vip, dns) and define no
# top-level state.

ingress_preflight() {
  local holder count host address expected replicas
  resolve_cacert
  ingress_hosts=$(jq -r '.ingress.hosts[]' "$descriptor") \
    || unverified "cannot read the ingress hosts"
  [ -n "$ingress_hosts" ] || unverified "the descriptor declares no ingress hosts"
  for host in $ingress_hosts; do
    address=$(host_address "$host")
    $ssh_bin "$address" true >/dev/null 2>&1 \
      || unverified "cannot SSH to ingress host $host ($address); set QR_SWARM_SSH"
    remote "$host" "command -v nc" >/dev/null 2>&1 \
      || unverified "nc is not available on ingress host $host"
    remote "$host" "command -v curl" >/dev/null 2>&1 \
      || unverified "curl is not available on ingress host $host"
  done
  "$docker_bin" config inspect quantrule_traefik >/dev/null 2>&1 \
    || unverified "config quantrule_traefik is missing; bootstrap the ingress first"
  wait_converged
  holder=$(ingress_holder)
  [ -n "$holder" ] || unverified "no ingress host holds the VIP $vip"
  count=0
  for host in $ingress_hosts; do
    if [ -n "$(vip_on_host "$host")" ]; then
      count=$((count + 1))
    fi
  done
  [ "$count" -eq 1 ] \
    || unverified "the VIP $vip is held by $count ingress hosts; expected exactly one"
  expected=$(jq -r '.ingress.replicas' "$descriptor")
  replicas=$("$docker_bin" service ls --filter "name=${stack}_ingress" --format '{{.Replicas}}' 2>/dev/null | sed 's/ (.*//' || true)
  [ "$replicas" = "$expected/$expected" ] \
    || unverified "the ingress is $replicas; expected $expected/$expected"
  vip_holder=$holder
  say "ingress preflight: VIP $vip on $vip_holder; ingress $replicas; CA $cacert"
}

vip_on_host() {
  local host=$1 address output
  address=$(host_address "$host")
  output=$(remote "$host" "ip -4 -o addr show dev $ingress_iface" 2>/dev/null || true)
  if printf '%s\n' "$output" | grep -Fq "inet $vip/"; then
    printf '%s' "$host"
  fi
}

negative_closed_http() {
  local label=$1 url=$2 code
  code=$(curl -sS -o /dev/null -w '%{http_code}' --max-time 10 "$url" 2>/dev/null || true)
  [ -n "$code" ] || code=000
  [ "$code" = "000" ] || unverified "$label answered HTTP $code; it must not answer"
  say "negative control: $label closed"
}

negative_closed_tcp() {
  local label=$1 host=$2 port=$3 source=${4:-}
  if [ -n "$source" ]; then
    if remote "$source" "nc -z -w 5 $host $port" >/dev/null 2>&1; then
      unverified "$label is reachable from outside"
    fi
  elif nc -z -w 5 "$host" "$port" >/dev/null 2>&1; then
    unverified "$label is reachable from outside"
  fi
  say "negative control: $label closed"
}

negative_controls() {
  local host address port
  negative_closed_http "port 80" "http://$dns/"
  for host in $ingress_hosts; do
    address=$(public_address "$host")
    [ -n "$address" ] \
      || unverified "ingress host $host has no public_address; the direct-edge control cannot run"
    source=""
    if [ "$host" = "$(hostname)" ]; then
      source=$(printf '%s\n' "$ingress_hosts" | grep -vx "$host" | head -n 1)
    fi
    negative_closed_tcp "direct edge public $host:443" "$address" 443 "$source"
    for port in 8404 5432 8080 9000 5671 15692 15672; do
      negative_closed_tcp "direct edge public $host:$port" "$address" "$port" "$source"
    done
  done
  nc -z -w 5 "$vip" 443 >/dev/null 2>&1 \
    || unverified "the VIP $vip does not answer 443"
  curl_ingress -fsS --max-time 10 --resolve "$dns:443:$vip" "https://$dns/health" >/dev/null 2>&1 \
    || unverified "https://$dns/health does not answer through VIP $vip"
  say "negative control: VIP $vip:443 answers"
  for port in 8404 5432 8080 9000 5671 15692 15672; do
    negative_closed_tcp "VIP $port" "$vip" "$port"
  done
}

ingress_loss() {
  local baseline holder other holder_id
  local failures server_errors unexpected window probe_dir probe_log probe_stop probe_pid
  targeted_check "ingress baseline"
  verify_run "ingress baseline"
  baseline=$last_digest
  holder=$(ingress_holder)
  [ -n "$holder" ] || unverified "the ingress baseline has no VIP holder"
  vip_holder=$holder
  say "ingress baseline: VIP $vip on $vip_holder; digest sha256:$baseline"

  probe_dir=$(mktemp -d "${TMPDIR:-/tmp}/quantrule-ingress-probe.XXXXXX")
  probe_log=$probe_dir/health.log
  probe_stop=$probe_dir/stop
  probe_pid=""
  cleanup_probe() {
    : > "${probe_stop:-/dev/null}"
    if [ -n "${probe_pid:-}" ]; then
      wait "$probe_pid" 2>/dev/null || true
    fi
    if [ -n "${probe_log:-}" ] && [ -f "$probe_log" ]; then
      cp "$probe_log" /tmp/quantrule-ingress-probe.log 2>/dev/null || true
    fi
    if [ -n "${probe_dir:-}" ]; then
      rm -rf "$probe_dir"
    fi
  }
  trap cleanup_probe EXIT
  : > "$probe_log"
  (
    tick=0
    while [ ! -e "$probe_stop" ]; do
      tick=$((tick + 1))
      code=$(curl_ingress -sS -o /dev/null -w '%{http_code}' --max-time 2 \
        "https://$dns/health" 2>/dev/null || true)
      [ -n "$code" ] || code=000
      printf '%s %s\n' "$tick" "$code" >> "$probe_log"
      sleep 1
    done
  ) &
  probe_pid=$!

  holder_id=$(node_id_for_host "$holder") \
    || unverified "cannot map the VIP holder $holder to a Swarm node"
  say "ingress loss: drain the VIP holder $holder ($holder_id)"
  "$docker_bin" node update --availability drain "$holder_id" >/dev/null
  other=$(wait_vip "$holder")
  : > "$probe_stop"
  wait "$probe_pid" || true
  [ -n "$other" ] && [ "$other" != "$holder" ] \
    || unverified "the VIP did not move from $holder"
  say "ingress loss: VIP moved from $holder to $other"
  if [ "$skip_observability" -eq 0 ]; then
    obs_ingress_loss
  fi

  failures=$(awk '$2 == "000" { n++ } END { print n + 0 }' "$probe_log")
  server_errors=$(awk '$2 ~ /^5/ { n++ } END { print n + 0 }' "$probe_log")
  unexpected=$(awk '$2 != "000" && $2 != "200" { n++ } END { print n + 0 }' "$probe_log")
  if [ "$server_errors" -ne 0 ]; then
    awk '$2 ~ /^5/ { print "ingress probe 5xx: tick " $1 " code " $2 }' "$probe_log" >&2
  fi
  [ "$server_errors" -eq 0 ] \
    || unverified "the move produced $server_errors HTTP 5xx response(s)"
  [ "$unexpected" -eq 0 ] \
    || unverified "the move produced $unexpected unexpected HTTP response(s)"
  window=$(awk '
    $2 == "000" && !failed { first = $1; failed = 1 }
    failed && $2 == "200" && !done { window = $1 - first; done = 1 }
    END {
      if (!failed) print 0
      else if (!done) print -1
      else print window
    }
  ' "$probe_log")
  [ "$window" -ge 0 ] \
    || unverified "the 1 Hz HTTPS probe never recovered after the VIP moved"
  say "ingress loss: $failures failed probe(s), outage window ${window}s, no 5xx"

  targeted_check "after ingress move"
  verify_run "after ingress move"
  [ "$last_digest" = "$baseline" ] \
    || unverified "the digest changed after the ingress move"
  stateful_check_all
  stateful_no_move
  negative_controls

  say "restore: activate the ingress holder $holder"
  "$docker_bin" node update --availability active "$holder_id" >/dev/null
  wait_converged
  wait_vip >/dev/null
  targeted_check "after ingress restore"
  verify_run "after ingress restore"
  [ "$last_digest" = "$baseline" ] \
    || unverified "the digest changed after the ingress restore"
  cleanup_probe
  probe_dir=""
  probe_pid=""
  trap - EXIT
}
