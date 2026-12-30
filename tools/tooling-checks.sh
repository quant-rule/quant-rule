#!/usr/bin/env bash
# Shared repository tooling checks invoked by CI and tools/gate.sh.
#
# The shell self-tests and the Compose parse for the base, remote, and accounts
# overlays live here so CI plan-and-check, tools/gate.sh, and make compose-check
# cannot drift apart. It creates disposable secrets and PKI in a temporary
# directory and never contacts a host or starts a container.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

compose_value="${COMPOSE:-docker compose}"
read -r -a compose_cmd <<<"$compose_value"
[ "${#compose_cmd[@]}" -gt 0 ] || {
  echo "tooling-checks: COMPOSE must name a Compose command" >&2
  exit 1
}
command -v "${compose_cmd[0]}" >/dev/null 2>&1 || {
  echo "tooling-checks: '${compose_cmd[0]}' is required to validate the Compose files" >&2
  exit 1
}

while IFS= read -r script; do
  [ -f "$script" ] || continue
  shebang="$(head -n 1 "$script" || true)"
  case "$shebang" in
    *bash*) bash -n "$script" ;;
    *) sh -n "$script" ;;
  esac
done < <(git ls-files '*.sh')
bash tools/test_project_sync.sh
bash tools/test_verify.sh
bash tools/test_secrets.sh
bash tools/test_release_contract.sh

tmp="$(mktemp -d "${TMPDIR:-/tmp}/quantrule-tooling.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
secrets_dir="$tmp/secrets"
pki_dir="$tmp/pki"
bash tools/secrets.sh --out "$secrets_dir" >/dev/null
bash tools/pki.sh --out "$pki_dir" >/dev/null
env_file="$secrets_dir/compose.env"
export QR_SECRETS_DIR="$secrets_dir" QR_PKI_DIR="$pki_dir"
"${compose_cmd[@]}" --env-file "$env_file" \
  -f compose.yaml -f compose.remote.yaml config -q
QR_ACCOUNTS_PORT="${QR_ACCOUNTS_PORT:-8081}" "${compose_cmd[@]}" \
  -p quantrule-accounts --env-file "$env_file" \
  -f compose.yaml -f compose.accounts.yaml config -q

echo "tooling checks ok"
