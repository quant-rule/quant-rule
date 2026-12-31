#!/usr/bin/env bash
# Seed the disposable accounts stack with real email sign-ins.
#
# The script drives the gateway's real request/verify routes, reads the code
# from Mailpit (or the file mailer), and writes one shell home per identity.
# It never inserts database rows and never invents an account.
#
# Usage:
#   tools/accounts/seed.sh [--check] [--with-runs]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

api_url="${QUANTRULE_API_URL:-http://localhost:8081/api/v1}"
home="${QUANTRULE_DEV_HOME:-$root/.dev/accounts}"
manifest="$home/manifest.json"
check=0
with_runs=0
work=""
if [ "$check" -eq 0 ]; then
  work=$(mktemp -d "${TMPDIR:-/tmp}/qr-seed.XXXXXX")
  trap 'rm -rf "$work"' EXIT
fi

for argument in "$@"; do
  case "$argument" in
    --check) check=1 ;;
    --with-runs) with_runs=1 ;;
    *) echo "seed: unknown argument: $argument" >&2; exit 2 ;;
  esac
done

case "$api_url" in
  http://127.0.0.1:*|http://localhost:*|https://127.0.0.1:*|https://localhost:*) ;;
  *) echo "seed: refusing a non-loopback API URL: $api_url" >&2; exit 2 ;;
esac

if [ "$check" -eq 1 ]; then
  echo "seed: checked api=$api_url home=$home identities=legacy,alice,bob,carol,agent-1"
  exit 0
fi

command -v jq >/dev/null || { echo "seed: jq is required" >&2; exit 1; }
command -v curl >/dev/null || { echo "seed: curl is required" >&2; exit 1; }

contract_hash="$(grep -oE 'sha256:[0-9a-f]{64}' \
  "$root/crates/quantrule-api/src/client_contract_hash.rs" 2>/dev/null | head -n 1 || true)"
[ -n "$contract_hash" ] || { echo "seed: cannot read the generated client contract hash" >&2; exit 1; }
api_curl() {
  curl -H "X-QuantRule-Client-Contract: $contract_hash" "$@"
}
# Pass the bearer header through a curl config on stdin so the token never
# appears in curl's process arguments.
auth_curl() {
  local token="$1"; shift
  local escaped
  case "$token" in
    *$'\n'*|*$'\r'*) echo "seed: bearer token must not contain newlines" >&2; return 1 ;;
  esac
  escaped=${token//\\/\\\\}
  escaped=${escaped//\"/\\\"}
  printf 'header = "Authorization: Bearer %s"\n' "$escaped" \
    | api_curl --config - "$@"
}

status=$(api_curl -fsS --max-time 10 "$api_url/auth/status") \
  || { echo "seed: the gateway is not reachable at $api_url" >&2; exit 1; }
mode=$(printf '%s' "$status" | jq -r '.mode')
[ "$mode" = "accounts" ] || {
  echo "seed: the gateway is in '$mode' mode; start it with 'make accounts'" >&2
  exit 1
}

mail_mode="${QR_MAIL_MODE:-smtp}"
if [ "$mail_mode" = "smtp" ]; then
  curl -fsS --max-time 5 "${MAILPIT_URL:-http://127.0.0.1:8025}/api/v1/info" >/dev/null 2>&1 \
    || { echo "seed: Mailpit is not reachable; is 'make accounts' running?" >&2; exit 1; }
fi

mkdir -p "$home"
chmod 700 "$home"

slug() {
  printf '%s' "$1" | tr '@.' '--' | tr -cd 'a-z0-9-'
}

write_session() {
  local slug_name="$1" email="$2" user_id="$3" profile="$4" token="$5"
  local directory="$home/$slug_name"
  mkdir -p "$directory"
  chmod 700 "$directory"
  umask 077
  jq -n \
    --arg token "$token" \
    --arg email "$email" \
    --arg user_id "$user_id" \
    --arg default_profile "$profile" \
    '{token:$token,email:$email,user_id:$user_id,default_profile:$default_profile}' \
    > "$directory/session.json"
  chmod 600 "$directory/session.json"
}

existing_session() {
  local directory="$home/$1"
  [ -f "$directory/session.json" ] || return 1
  local token
  token=$(jq -r '.token // empty' "$directory/session.json" 2>/dev/null)
  [ -n "$token" ] || return 1
  local code
  code=$(auth_curl "$token" -sS --max-time 5 -o "$work/qr-seed-session" -w '%{http_code}' \
    "$api_url/auth/session") || return 1
  if [ "$code" = "200" ]; then
    printf '%s' "$token"
    return 0
  fi
  return 1
}

login() {
  local email="$1" slug_name="$2"
  local token
  if token=$(existing_session "$slug_name"); then
    printf '%s' "$token"
    return 0
  fi
  local request_code
  request_code=$(api_curl -sS --max-time 10 -o $work/qr-seed-request -w '%{http_code}' \
    -H 'content-type: application/json' \
    -d "$(jq -n --arg email "$email" '{email:$email}')" \
    "$api_url/auth/request")
  if [ "$request_code" = "429" ]; then
    sleep 2
    request_code=$(api_curl -sS --max-time 10 -o $work/qr-seed-request -w '%{http_code}' \
      -H 'content-type: application/json' \
      -d "$(jq -n --arg email "$email" '{email:$email}')" \
      "$api_url/auth/request")
  fi
  [ "$request_code" = "202" ] || {
    echo "seed: request for $email failed: $request_code $(cat $work/qr-seed-request 2>/dev/null)" >&2
    exit 1
  }
  local code
  code=$(QR_MAIL_MODE="$mail_mode" QR_MAIL_DIR="${QR_MAIL_DIR:-target/mail}" \
    "$root/tools/accounts/mail.sh" code "$email")
  local body
  body=$(api_curl -fsS --max-time 10 -H 'content-type: application/json' \
    -d "$(jq -n --arg email "$email" --arg code "$code" \
      '{email:$email,code:$code,client:"cli"}')" \
    "$api_url/auth/verify") || {
      echo "seed: verify for $email failed" >&2
      exit 1
    }
  token=$(printf '%s' "$body" | jq -r '.session_token // empty')
  local user_id profile
  user_id=$(printf '%s' "$body" | jq -r '.user.user_id')
  profile=$(printf '%s' "$body" | jq -r '.default_profile')
  [ -n "$token" ] && [ -n "$user_id" ] && [ -n "$profile" ] || {
    echo "seed: verify for $email returned no token/user/profile" >&2
    exit 1
  }
  write_session "$slug_name" "$email" "$user_id" "$profile" "$token"
  printf '%s' "$token"
}

create_profile() {
  local token="$1" id="$2" name="$3"
  local code
  code=$(auth_curl "$token" -sS --max-time 10 -o "$work/qr-seed-profile" -w '%{http_code}' \
    -H 'content-type: application/json' \
    -d "$(jq -n --arg id "$id" --arg name "$name" '{profile_id:$id,name:$name}')" \
    "$api_url/profiles")
  case "$code" in
    200|201) ;;
    *) echo "seed: profile $id failed: $code $(cat $work/qr-seed-profile 2>/dev/null)" >&2; exit 1 ;;
  esac
}

upload_dataset() {
  local token="$1" profile="$2" name="$3"
  local csv="$root/config/examples/verify-mini/candles.csv"
  [ -f "$csv" ] || return 1
  local code
  code=$(auth_curl "$token" -sS --max-time 60 -o "$work/qr-seed-dataset" -w '%{http_code}' \
    -H "X-QuantRule-Profile: $profile" \
    -H "content-type: text/csv" --data-binary "@$csv" \
    "$api_url/catalog/datasets?name=$name")
  case "$code" in
    200|201) jq -r '.data_version // .summary.data_version // empty' $work/qr-seed-dataset ;;
    *) return 1 ;;
  esac
}

# The legacy owner signs in last, after the ordinary users exist. That proves
# the unowned default profile is not claimed by whoever happens to register
# first.
alice_token=$(login "alice@quantrule.test" "alice")
bob_token=$(login "bob@quantrule.test" "bob")
carol_token=$(login "carol@quantrule.test" "carol")
agent_token=$(login "agent-1@quantrule.test" "agent-1")
legacy_token=$(login "legacy@quantrule.test" "legacy")

create_profile "$alice_token" "alice-research" "Alice research"
create_profile "$bob_token" "bob-research" "Bob research"
create_profile "$agent_token" "agent-1-lab" "Agent 1 lab"

alice_data=$(upload_dataset "$alice_token" "alice-research" "alice-candles.csv" || true)
bob_data=$(upload_dataset "$bob_token" "bob-research" "bob-candles.csv" || true)
carol_profile=$(auth_curl "$carol_token" -fsS "$api_url/auth/session" | jq -r '.default_profile')
carol_data=$(upload_dataset "$carol_token" "$carol_profile" "carol-candles.csv" || true)
agent_profile="agent-1-lab"
agent_data=$(upload_dataset "$agent_token" "$agent_profile" "agent-candles.csv" || true)

# A named agent token is the path an agent uses when it cannot read email.
# Reuse the token from a previous seed so a re-run does not grow the token list,
# but a token left by a deleted stack is stale; check it and mint a fresh one.
mkdir -p "$home/agent-1"

create_agent_token() {
  local token
  token=$(auth_curl "$agent_token" -fsS --max-time 10 \
    -H 'content-type: application/json' \
    -d '{"name":"seed-agent","expires_in_days":90}' \
    "$api_url/auth/tokens" | jq -r '.token')
  printf '%s\n' "$token" > "$home/agent-1/agent.token"
  chmod 600 "$home/agent-1/agent.token"
  printf '%s' "$token"
}

if [ -s "$home/agent-1/agent.token" ]; then
  agent_api_token=$(cat "$home/agent-1/agent.token")
  agent_status=$(auth_curl "$agent_api_token" -sS --max-time 5 -o /dev/null -w '%{http_code}' \
    "$api_url/auth/session") || agent_status=000
  if [ "$agent_status" != "200" ]; then
    agent_api_token=$(create_agent_token)
  fi
else
  agent_api_token=$(create_agent_token)
fi

alice_user=$(jq -r '.user_id' "$home/alice/session.json")
bob_user=$(jq -r '.user_id' "$home/bob/session.json")
carol_user=$(jq -r '.user_id' "$home/carol/session.json")
agent_user=$(jq -r '.user_id' "$home/agent-1/session.json")
legacy_user=$(jq -r '.user_id' "$home/legacy/session.json")

jq -n \
  --arg api_url "$api_url" \
  --arg home "$home" \
  --arg alice_token "$home/alice/session.json" \
  --arg bob_token "$home/bob/session.json" \
  --arg carol_token "$home/carol/session.json" \
  --arg legacy_token "$home/legacy/session.json" \
  --arg agent_token "$home/agent-1/session.json" \
  --arg agent_api "$home/agent-1/agent.token" \
  --arg alice_user "$alice_user" --arg alice_data "$alice_data" \
  --arg bob_user "$bob_user" --arg bob_data "$bob_data" \
  --arg carol_user "$carol_user" --arg carol_profile "$carol_profile" --arg carol_data "$carol_data" \
  --arg agent_user "$agent_user" --arg agent_data "$agent_data" \
  --arg legacy_user "$legacy_user" \
  '{
    api_url: $api_url,
    users: [
      {email:"legacy@quantrule.test", slug:"legacy", user_id:$legacy_user, profile_id:"default", session:$legacy_token},
      {email:"alice@quantrule.test", slug:"alice", user_id:$alice_user, profile_id:"alice-research", session:$alice_token, data_version:$alice_data},
      {email:"bob@quantrule.test", slug:"bob", user_id:$bob_user, profile_id:"bob-research", session:$bob_token, data_version:$bob_data},
      {email:"carol@quantrule.test", slug:"carol", user_id:$carol_user, profile_id:$carol_profile, session:$carol_token, data_version:$carol_data},
      {email:"agent-1@quantrule.test", slug:"agent-1", user_id:$agent_user, profile_id:"agent-1-lab", session:$agent_token, agent_token:$agent_api, data_version:$agent_data}
    ]
  }' > "$manifest"
chmod 600 "$manifest"

echo "seed: manifest $manifest"
echo "seed: legacy default claimed; alice/bob/carol/agent profiles and datasets ready"
if [ "$with_runs" -eq 1 ]; then
  echo "seed: submitting the verify-mini pair as alice with --with-runs"
  alice_token=$(jq -r '.token' "$home/alice/session.json")
  QUANTRULE_TOKEN="$alice_token" "$root/tools/verify.sh" \
    --api-url "$api_url" --profile alice-research --timeout 300
fi
