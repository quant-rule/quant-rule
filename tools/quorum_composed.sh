#!/usr/bin/env bash
# Run the RabbitMQ quorum/DLQ integration test in the composed tier.
#
# The test is ignored in the fast gate because it needs a broker. The composed
# stack's broker is not published to the host, so this script starts a
# disposable RabbitMQ 4 broker on an ephemeral loopback port, runs the ignored
# test against it, and removes the container. It fails when the publish, ack,
# delivery-limit exhaustion, or dead-letter assertion regresses.
#
# Usage:
#   tools/test_tiers.sh composed
#
# Environment:
#   QR_RABBITMQ_IMAGE   Broker image (default pinned rabbitmq@sha256:...)
#   QR_QUORUM_TIMEOUT   Broker readiness timeout in seconds (default 120)
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

image="${QR_RABBITMQ_IMAGE:-rabbitmq@sha256:753099a19b577c322117f793f864b3129cbba96d40317221a69d73976e3c843c}"
timeout="${QR_QUORUM_TIMEOUT:-120}"
name="qr-quorum-test-$$"

command -v docker >/dev/null || {
  echo "quorum composed: docker is required on the composed host" >&2
  exit 1
}

cleanup() {
  docker rm -f "$name" >/dev/null 2>&1 || true
}
trap cleanup EXIT

docker run --rm -d --name "$name" \
  -p "127.0.0.1::5672" \
  -e RABBITMQ_DEFAULT_USER=quantrule \
  -e RABBITMQ_DEFAULT_PASS=quantrule \
  "$image" >/dev/null

# Let the entrypoint create the Erlang cookie before the first diagnostics
# exec; a probe that races the cookie write can fail the broker's own prelaunch.
sleep 5

ready=0
for _ in $(seq 1 "$timeout"); do
  running="$(docker inspect -f '{{.State.Running}}' "$name" 2>/dev/null || true)"
  if [ "$running" = "true" ] \
    && docker exec "$name" rabbitmq-diagnostics -q ping >/dev/null 2>&1; then
    ready=1
    break
  fi
  sleep 1
done
if [ "$ready" != "1" ]; then
  echo "quorum composed: the disposable broker did not become ready" >&2
  docker logs "$name" 2>&1 | tail -20 >&2 || true
  exit 1
fi

mapped="$(docker port "$name" 5672/tcp | head -n 1)"
port="${mapped##*:}"
[ -n "$port" ] || {
  echo "quorum composed: the disposable broker has no loopback port" >&2
  exit 1
}

QR_RABBITMQ_TEST_URL="amqp://quantrule:quantrule@127.0.0.1:${port}/%2f" \
  cargo test -p quantrule-runtime --test rabbitmq_quorum -- --ignored --nocapture
