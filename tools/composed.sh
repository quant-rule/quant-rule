#!/usr/bin/env bash
# Run the composed tier against a real Compose stack.
#
# This tier starts no Compose project. `make up` or the release workflow owns
# the stack, because a suite that silently starts a second project would test
# the wrong volumes and could pass against stale state. It starts one disposable
# RabbitMQ broker for the quorum/DLQ test, then checks the running gateway and
# submits two equivalent runs and compares their canonical artifacts: the
# distributed contract the fast tier exercises through the in-process transport
# fake.
#
# Usage:
#   make up
#   tools/test_tiers.sh composed
#
# Environment:
#   QUANTRULE_API_URL   Gateway base (default http://127.0.0.1:8080/api/v1)
#   QUANTRULE_TIMEOUT   Seconds per submitted run (default 300)
#   QUANTRULE_VERIFY    Override for the run-parity suite (tests only)
#   QUANTRULE_QUEUE_CHECK, QUANTRULE_POSTGRES_CHECK, QUANTRULE_QUORUM_CHECK
#                       Set to 0 to skip that composed check (tests only)
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

api_url="${QUANTRULE_API_URL:-http://127.0.0.1:8080/api/v1}"
timeout="${QUANTRULE_TIMEOUT:-300}"
verify="${QUANTRULE_VERIFY:-$root/tools/verify.sh}"

fail() {
  echo "composed: $*" >&2
  exit 1
}

health="$(curl -fsS --max-time 5 "$api_url/health" 2>/dev/null)" \
  || fail "the gateway is not reachable at $api_url; start the stack with 'make up'"

state="$(printf '%s' "$health" | sed -n 's/.*"state"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p')"
[ -n "$state" ] || fail "the /health response is not the expected JSON"
[ "$state" = "healthy" ] || fail "the gateway reports state '$state', not 'healthy'"

version="$(curl -fsS --max-time 5 "$api_url/version" 2>/dev/null)" \
  || fail "the gateway has no /version response"
api="$(printf '%s' "$version" | sed -n 's/.*"api"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p')"
product="$(printf '%s' "$version" | sed -n 's/.*"product"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p')"
[ "$api" = "quantrule.api/v1" ] \
  || fail "/version reports API '${api:-}', expected quantrule.api/v1"
[ -n "$product" ] || fail "/version reports no product version"

# The preflight tests stub these checks because they do not start a stack or a
# disposable database.
if [ "${QUANTRULE_QUEUE_CHECK:-1}" = "1" ]; then
  "$root/tools/check_queue_isolation.sh"
fi
if [ "${QUANTRULE_POSTGRES_CHECK:-1}" = "1" ]; then
  "$root/tools/postgres_composed.sh"
fi
if [ "${QUANTRULE_QUORUM_CHECK:-1}" = "1" ]; then
  "$root/tools/quorum_composed.sh"
fi

"$verify" --api-url "$api_url" --timeout "$timeout"
"$verify" --api-url "$api_url" --timeout "$timeout" \
  --config "$root/config/examples/verify-v5/run.json" \
  --replica "$root/config/examples/verify-v5-replica/run.json" \
  --data "$root/config/examples/verify-v5/candles.csv"
echo "composed: gateway healthy, product $product, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified"
