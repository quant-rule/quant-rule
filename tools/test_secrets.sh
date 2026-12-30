#!/usr/bin/env bash
# Self-test for tools/secrets.sh and the safe compose.env reader.
#
# Uses temporary directories only. It proves that operator passwords with
# spaces, quotes, dollar signs, and backticks round-trip through compose.env
# without shell execution, that raw and URL-encoded credentials agree, that
# legacy unquoted files are normalized, and that unsupported control
# characters are refused before publishing the file.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
# shellcheck source=env_file.sh
. "$root/tools/env_file.sh"

work="$(mktemp -d "${TMPDIR:-/tmp}/quantrule-secrets-test.XXXXXX")"
trap 'rm -rf "$work"' EXIT

fail() {
  printf 'test_secrets: %s\n' "$*" >&2
  exit 1
}

postgres_value="abc def's \$HOME \"q\""
rabbit_value="correct horse"
object_value="tick \`touch $work/pwned\` \$var"
secrets_dir="$work/secrets"

QR_POSTGRES_PASSWORD="$postgres_value" \
  QR_RABBITMQ_PASSWORD="$rabbit_value" \
  QR_OBJECT_STORE_PASSWORD="$object_value" \
  bash "$root/tools/secrets.sh" --out "$secrets_dir" >/dev/null \
  || fail "secrets.sh failed for special-character passwords"

[ ! -e "$work/pwned" ] || fail "a backtick in a password executed shell syntax"

env_file="$secrets_dir/compose.env"
[ "$(qr_env_get "$env_file" QR_POSTGRES_PASSWORD)" = "$postgres_value" ] \
  || fail "postgres password did not round-trip through the decoder"
[ "$(qr_env_get "$env_file" QR_RABBITMQ_PASSWORD)" = "$rabbit_value" ] \
  || fail "rabbitmq password did not round-trip through the decoder"
[ "$(qr_env_get "$env_file" QR_OBJECT_STORE_PASSWORD)" = "$object_value" ] \
  || fail "object-store password did not round-trip through the decoder"

# The file must also be safe for a plain shell source without executing syntax.
(
  set -a
  # shellcheck disable=SC1090
  . "$env_file"
  set +a
  [ "$QR_POSTGRES_PASSWORD" = "$postgres_value" ]
  [ "$QR_RABBITMQ_PASSWORD" = "$rabbit_value" ]
  [ "$QR_OBJECT_STORE_PASSWORD" = "$object_value" ]
) || fail "compose.env did not source to the original passwords"
[ ! -e "$work/pwned" ] || fail "sourcing compose.env executed shell syntax"

grep -Fq 'qr_gateway_app:abc%20def%27s%20%24HOME%20%22q%22@postgres:5432/qr_gateway?sslmode=verify-full' \
  "$secrets_dir/qr_gateway_database_url" \
  || fail "postgres URL did not percent-encode the raw password"
grep -Fq 'amqps://quantrule:correct%20horse@rabbitmq:5671/%2f' \
  "$secrets_dir/queue_url" \
  || fail "queue URL did not percent-encode the raw password"
[ "$(cat "$secrets_dir/object_store_secret_key")" = "$object_value" ] \
  || fail "object-store secret file did not keep the raw password"

# Docker Compose dotenv parsing must accept the same quoting without executing.
if command -v docker >/dev/null 2>&1; then
  cat > "$work/compose.yaml" <<'EOF'
services:
  probe:
    image: busybox:latest
    environment:
      QR_POSTGRES_PASSWORD: ${QR_POSTGRES_PASSWORD}
      QR_RABBITMQ_PASSWORD: ${QR_RABBITMQ_PASSWORD}
      QR_OBJECT_STORE_PASSWORD: ${QR_OBJECT_STORE_PASSWORD}
EOF
  docker compose --env-file "$env_file" -f "$work/compose.yaml" config -q \
    || fail "docker compose rejected the generated compose.env"
fi

# A second run without --force reads the quoted file and keeps the same values.
QR_POSTGRES_PASSWORD="$postgres_value" \
  QR_RABBITMQ_PASSWORD="$rabbit_value" \
  QR_OBJECT_STORE_PASSWORD="$object_value" \
  bash "$root/tools/secrets.sh" --out "$secrets_dir" >/dev/null \
  || fail "idempotent secrets.sh run failed"
[ "$(qr_env_get "$env_file" QR_OBJECT_STORE_PASSWORD)" = "$object_value" ] \
  || fail "idempotent run changed the object-store password"
grep -Fq 'abc%20def%27s%20%24HOME%20%22q%22' "$secrets_dir/qr_gateway_database_url" \
  || fail "idempotent run changed the postgres URL"

# A legacy unquoted file with spaces is read safely and normalized on disk.
legacy="$work/legacy"
mkdir -p "$legacy"
: > "$legacy/.quantrule-secrets"
printf '%s\n' \
  'QR_POSTGRES_PASSWORD=abc def' \
  'QR_RABBITMQ_PASSWORD=correct horse' \
  'QR_OBJECT_STORE_PASSWORD=battery staple' > "$legacy/compose.env"
bash "$root/tools/secrets.sh" --out "$legacy" >/dev/null \
  || fail "secrets.sh failed to read a legacy unquoted file"
grep -Fq "QR_POSTGRES_PASSWORD='abc def'" "$legacy/compose.env" \
  || fail "legacy compose.env was not normalized with safe quoting"
grep -Fq 'qr_gateway_app:abc%20def@postgres:5432/qr_gateway?sslmode=verify-full' \
  "$legacy/qr_gateway_database_url" \
  || fail "legacy password did not carry into the database URL"

# Newlines/control characters are refused and leave no compose.env behind.
control_dir="$work/control"
if QR_POSTGRES_PASSWORD=$'line1\nline2' \
  bash "$root/tools/secrets.sh" --out "$control_dir" >"$work/out" 2>"$work/err"; then
  fail "a newline password was accepted"
fi
grep -q 'control characters or newlines' "$work/err" \
  || fail "newline refusal did not name the rule"
[ ! -e "$control_dir/compose.env" ] || fail "a refused value wrote compose.env"

quote_dir="$work/quote"
if QR_POSTGRES_PASSWORD="a'b\`c" \
  bash "$root/tools/secrets.sh" --out "$quote_dir" >"$work/out" 2>"$work/err"; then
  fail "a quote-plus-backtick password was accepted"
fi
grep -q 'single quote and a backtick' "$work/err" \
  || fail "quote-plus-backtick refusal did not name the rule"
[ ! -e "$quote_dir/compose.env" ] || fail "a refused quote combination wrote compose.env"

# Token and secret writers must refuse symlink targets rather than follow them.
token_target="$work/token-target"
token_link="$work/token-link"
printf 'original-token-target\n' > "$token_target"
ln -s "$token_target" "$token_link"
if bash "$root/tools/token.sh" --out "$token_link" >"$work/out" 2>"$work/err"; then
  fail "token.sh followed a symlink write target"
fi
[ "$(cat "$token_target")" = "original-token-target" ] \
  || fail "token.sh overwrote the target behind a symlink"
[ -L "$token_link" ] || fail "token.sh replaced the symlink target"

token_out="$work/token-out"
bash "$root/tools/token.sh" --out "$token_out" >"$work/out" \
  || fail "token.sh failed on a normal regular-file target"
[ -f "$token_out" ] && [ ! -L "$token_out" ] || fail "token.sh did not write a regular file"
case "$(cat "$token_out")" in
  *[!0-9a-f]* | '') fail "token.sh wrote a malformed token" ;;
esac
[ "${#token_out}" -gt 0 ] && [ "$(wc -c < "$token_out")" -eq 65 ] \
  || fail "token.sh wrote an unexpected token file length"
token_mode=$(stat -c '%a' "$token_out" 2>/dev/null || stat -f '%Lp' "$token_out" 2>/dev/null || true)
[ "$token_mode" = "600" ] || fail "token.sh wrote mode ${token_mode:-unknown}, expected 600"

secret_link_dir="$work/secret-link"
mkdir -p "$secret_link_dir"
: > "$secret_link_dir/.quantrule-secrets"
secret_target="$work/secret-target"
printf 'original-secret-target\n' > "$secret_target"
ln -s "$secret_target" "$secret_link_dir/qr_gateway_database_url"
if QR_POSTGRES_PASSWORD=postgres \
  QR_RABBITMQ_PASSWORD=rabbit \
  QR_OBJECT_STORE_PASSWORD=object \
  bash "$root/tools/secrets.sh" --out "$secret_link_dir" >"$work/out" 2>"$work/err"; then
  fail "secrets.sh followed a symlinked secret target"
fi
[ "$(cat "$secret_target")" = "original-secret-target" ] \
  || fail "secrets.sh overwrote the target behind a secret symlink"

printf 'secrets self-test ok\n'
