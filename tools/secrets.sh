#!/usr/bin/env bash
# Create the local deployment secret files.
#
# The application services receive every secret as a mounted file under
# `/run/secrets`; only `<NAME>_FILE` and non-secret values reach the container
# environment. This script creates the values once and never overwrites them on
# a normal `make up`: rotating a live database password without a coordinated
# restart is a deliberate operation, not a side effect of starting the stack.
#
# Usage:
#   tools/secrets.sh                 create missing files under ./secrets
#   tools/secrets.sh --out DIR       write to DIR instead
#   tools/secrets.sh --force         rotate every value (explicit operation)
#
# The files are mode 600 and the directory is mode 700. No value is printed.
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd -- "$script_dir/.." && pwd)"
# shellcheck source=env_file.sh
. "$script_dir/env_file.sh"
out="${QR_SECRETS_DIR:-$root/secrets}"
force=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --out)
      [ "$#" -ge 2 ] || { echo "secrets: --out needs a directory" >&2; exit 2; }
      out="$2"
      shift 2
      ;;
    --force)
      force=1
      shift
      ;;
    -h | --help)
      sed -n '2,15p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "secrets: unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

if [ -z "$out" ]; then
  echo "secrets: --out must not be empty" >&2
  exit 2
fi
canonical_out="$(realpath -m -- "$out" 2>/dev/null || printf '%s' "$out")"
if [ "$canonical_out" = "/" ]; then
  echo "secrets: refusing --out /; choose a dedicated secrets directory" >&2
  exit 1
fi
if [ -n "${HOME:-}" ]; then
  canonical_home="$(realpath -m -- "$HOME" 2>/dev/null || printf '%s' "$HOME")"
  if [ "$canonical_out" = "$canonical_home" ]; then
    echo "secrets: refusing --out $out; choose a dedicated secrets directory, not the home directory" >&2
    exit 1
  fi
fi
if [ -e "$out" ] || [ -L "$out" ]; then
  if [ -L "$out" ] || [ ! -d "$out" ]; then
    echo "secrets: refusing --out $out: not a real directory" >&2
    exit 1
  fi
  if [ ! -f "$out/.quantrule-secrets" ] && [ -n "$(ls -A "$out" 2>/dev/null)" ]; then
    echo "secrets: refusing --out $out: unmarked non-empty directory (missing .quantrule-secrets marker)" >&2
    exit 1
  fi
fi

umask 077
mkdir -p "$out"
chmod 700 "$out"
: > "$out/.quantrule-secrets"
chmod 600 "$out/.quantrule-secrets"

env_file="$out/compose.env"
if [ "$force" -eq 0 ] && [ -f "$env_file" ]; then
  # Read the existing raw infrastructure passwords through the safe decoder so
  # the generated role URLs and the running containers keep one identity. The
  # file is never sourced: operator values are data, not shell syntax.
  QR_POSTGRES_PASSWORD="$(qr_env_get "$env_file" QR_POSTGRES_PASSWORD)" || {
    echo "secrets: cannot read QR_POSTGRES_PASSWORD from $env_file" >&2
    exit 1
  }
  QR_RABBITMQ_PASSWORD="$(qr_env_get "$env_file" QR_RABBITMQ_PASSWORD)" || {
    echo "secrets: cannot read QR_RABBITMQ_PASSWORD from $env_file" >&2
    exit 1
  }
  QR_OBJECT_STORE_PASSWORD="$(qr_env_get "$env_file" QR_OBJECT_STORE_PASSWORD)" || {
    echo "secrets: cannot read QR_OBJECT_STORE_PASSWORD from $env_file" >&2
    exit 1
  }
elif [ "$force" -eq 0 ]; then
  if find "$out" -maxdepth 1 -type f ! -name compose.env ! -name bearer_token ! -name .quantrule-secrets -print -quit | grep -q .; then
    echo "secrets: $out has secret files but no compose.env; remove the directory or rerun with --force" >&2
    exit 1
  fi
fi

random_hex() {
  if command -v openssl >/dev/null 2>&1; then
    openssl rand -hex "$1"
  else
    od -An -N"$1" -tx1 /dev/urandom | tr -d ' \n'
  fi
}

# Percent-encode URL userinfo bytes so reserved characters in an operator
# override (`/`, `?`, `#`, `@`, `:`, `%`, ...) round-trip through the generated
# database and queue URLs. RFC 3986 unreserved characters stay literal.
urlencode_userinfo() {
  local LC_ALL=C
  local value=$1 out="" char code i
  for ((i = 0; i < ${#value}; i++)); do
    char=${value:i:1}
    case "$char" in
      [A-Za-z0-9._~-]) out+="$char" ;;
      *)
        printf -v code '%d' "'$char"
        printf -v char '%%%02X' "$code"
        out+="$char"
        ;;
    esac
  done
  printf '%s' "$out"
}

if [ "$force" -eq 1 ] || [ ! -f "$env_file" ]; then
  QR_POSTGRES_PASSWORD="${QR_POSTGRES_PASSWORD:-$(random_hex 32)}"
  QR_RABBITMQ_PASSWORD="${QR_RABBITMQ_PASSWORD:-$(random_hex 32)}"
  QR_OBJECT_STORE_PASSWORD="${QR_OBJECT_STORE_PASSWORD:-$(random_hex 32)}"
fi

# Compose and shell-compatible quoting: safe values stay unquoted, values
# without a single quote use single quotes, and the remaining values use double
# quotes with backslash, double-quote, and dollar escapes. Control characters,
# newlines, and the single-quote-plus-backtick combination are refused.
format_env_value() {
  local LC_ALL=C
  local value=$1 out="" char i
  case "$value" in
    *[[:cntrl:]]*)
      echo "secrets: passwords must not contain control characters or newlines" >&2
      return 1
      ;;
  esac
  case "$value" in
    *[!A-Za-z0-9._~/:?#@%+=-]* | '~'*)
      ;;
    *)
      printf '%s' "$value"
      return 0
      ;;
  esac
  if [[ "$value" != *"'"* ]]; then
    printf "'%s'" "$value"
    return 0
  fi
  case "$value" in
    *'`'*)
      echo "secrets: passwords cannot combine a single quote and a backtick; choose a value without one of them" >&2
      return 1
      ;;
  esac
  for ((i = 0; i < ${#value}; i++)); do
    char=${value:i:1}
    case "$char" in
      '\') out+='\\' ;;
      '"') out+='\"' ;;
      '$') out+='\$' ;;
      *) out+="$char" ;;
    esac
  done
  printf '"%s"' "$out"
}

encoded_postgres="$(format_env_value "$QR_POSTGRES_PASSWORD")" || exit 1
encoded_rabbitmq="$(format_env_value "$QR_RABBITMQ_PASSWORD")" || exit 1
encoded_object="$(format_env_value "$QR_OBJECT_STORE_PASSWORD")" || exit 1
env_tmp="$env_file.tmp.$$"
trap 'rm -f -- "$env_tmp"' EXIT
{
  printf 'QR_POSTGRES_PASSWORD=%s\n' "$encoded_postgres"
  printf 'QR_RABBITMQ_PASSWORD=%s\n' "$encoded_rabbitmq"
  printf 'QR_OBJECT_STORE_PASSWORD=%s\n' "$encoded_object"
} > "$env_tmp"
chmod 600 "$env_tmp"
for pair in \
  "QR_POSTGRES_PASSWORD=$QR_POSTGRES_PASSWORD" \
  "QR_RABBITMQ_PASSWORD=$QR_RABBITMQ_PASSWORD" \
  "QR_OBJECT_STORE_PASSWORD=$QR_OBJECT_STORE_PASSWORD"; do
  key=${pair%%=*}
  want=${pair#*=}
  got="$(qr_env_get "$env_tmp" "$key")" || {
    echo "secrets: generated $key is not parseable" >&2
    exit 1
  }
  if [ "$got" != "$want" ]; then
    echo "secrets: generated $key did not round-trip through the parser" >&2
    exit 1
  fi
done
qr_write_file_mode600 "$env_file" < "$env_tmp" || {
  echo "secrets: cannot write $env_file safely" >&2
  exit 1
}
rm -f -- "$env_tmp"
trap - EXIT

# compose.env keeps the raw container passwords; only URL userinfo is encoded.
QR_POSTGRES_PASSWORD=$(urlencode_userinfo "$QR_POSTGRES_PASSWORD")
QR_RABBITMQ_PASSWORD=$(urlencode_userinfo "$QR_RABBITMQ_PASSWORD")

write_secret() {
  local name="$1" value="$2" target="$out/$1"
  if [ -L "$target" ] || { [ -e "$target" ] && [ ! -f "$target" ]; }; then
    echo "secrets: refusing $target: not a regular file" >&2
    exit 1
  fi
  if [ "$force" -eq 0 ] && [ -f "$target" ]; then
    return 0
  fi
  printf '%s\n' "$value" | qr_write_file_mode600 "$target" || {
    echo "secrets: cannot write $target safely" >&2
    exit 1
  }
}

write_secret qr_gateway_database_url \
  "postgres://qr_gateway_app:$QR_POSTGRES_PASSWORD@postgres:5432/qr_gateway?sslmode=verify-full"
write_secret qr_catalog_database_url \
  "postgres://qr_catalog_app:$QR_POSTGRES_PASSWORD@postgres:5432/qr_catalog?sslmode=verify-full"
write_secret qr_evidence_database_url \
  "postgres://qr_evidence_app:$QR_POSTGRES_PASSWORD@postgres:5432/qr_evidence?sslmode=verify-full"
write_secret qr_simulation_database_url \
  "postgres://qr_simulation_app:$QR_POSTGRES_PASSWORD@postgres:5432/qr_simulation?sslmode=verify-full"
write_secret qr_gateway_owner_database_url \
  "postgres://qr_gateway_owner:$QR_POSTGRES_PASSWORD@postgres:5432/qr_gateway?sslmode=verify-full"
write_secret qr_catalog_owner_database_url \
  "postgres://qr_catalog_owner:$QR_POSTGRES_PASSWORD@postgres:5432/qr_catalog?sslmode=verify-full"
write_secret qr_evidence_owner_database_url \
  "postgres://qr_evidence_owner:$QR_POSTGRES_PASSWORD@postgres:5432/qr_evidence?sslmode=verify-full"
write_secret qr_simulation_owner_database_url \
  "postgres://qr_simulation_owner:$QR_POSTGRES_PASSWORD@postgres:5432/qr_simulation?sslmode=verify-full"
write_secret queue_url \
  "amqps://quantrule:$QR_RABBITMQ_PASSWORD@rabbitmq:5671/%2f"
# The accounts development overlay points this at the loopback Mailpit sink.
# A production deployment replaces it with its SMTP relay URL.
write_secret smtp_url "smtp://mailpit:1025"
write_secret code_pepper "$(random_hex 32)"
write_secret object_store_access_key "quantrule"
write_secret object_store_secret_key "$QR_OBJECT_STORE_PASSWORD"

echo "secrets: ready in $out (mode 700, files mode 600)"
if [ ! -f "$out/bearer_token" ]; then
  echo "secrets: the local stack stays unauthenticated; 'make remote' writes a token file"
fi
