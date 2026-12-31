#!/usr/bin/env bash
# Prove the account boundary against the running seeded stack.
#
# Usage:
#   tools/accounts/smoke.sh [--preview]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"
manifest="${QUANTRULE_DEV_HOME:-$root/.dev/accounts}/manifest.json"

case "${1:-}" in
  --preview)
    cat <<'PREVIEW'
smoke: preview
  1. each identity reads only its own /profiles
  2. alice's profile is refused to bob and carol
  3. the legacy owner sees default; other users do not
  4. the agent token reads only its own profile
  5. a fresh agent token is accepted, then refused after revocation
PREVIEW
    exit 0
    ;;
  "")
    ;;
  -h | --help)
    sed -n '2,5p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
    exit 0
    ;;
  *)
    printf 'smoke: unknown argument %s; use --preview\n' "$1" >&2
    exit 2
    ;;
esac

[ -f "$manifest" ] || {
  echo "smoke: no manifest at $manifest; run make accounts-seed first" >&2
  exit 1
}
command -v jq >/dev/null || { echo "smoke: jq is required" >&2; exit 1; }

api=$(jq -r '.api_url' "$manifest")
contract_hash="$(grep -oE 'sha256:[0-9a-f]{64}' \
  "$root/crates/quantrule-api/src/client_contract_hash.rs" 2>/dev/null | head -n 1 || true)"
if [ -z "$contract_hash" ]; then
  echo "smoke: cannot read the generated client contract hash" >&2
  exit 1
fi
api_curl() {
  curl -H "X-QuantRule-Client-Contract: $contract_hash" "$@"
}
# Pass the bearer header through a curl config on stdin so the token never
# appears in curl's process arguments.
auth_curl() {
  local token="$1"; shift
  local escaped
  case "$token" in
    *$'\n'*|*$'\r'*) echo "smoke: bearer token must not contain newlines" >&2; return 1 ;;
  esac
  escaped=${token//\\/\\\\}
  escaped=${escaped//\"/\\\"}
  printf 'header = "Authorization: Bearer %s"\n' "$escaped" \
    | api_curl --config - "$@"
}
token_of() {
  local file
  file=$(jq -r --arg slug "$1" '.users[] | select(.slug == $slug) | .session' "$manifest")
  jq -r '.token' "$file"
}
profile_of() {
  jq -r --arg slug "$1" '.users[] | select(.slug == $slug) | .profile_id' "$manifest"
}

pass=0
fail=0
check() {
  local label="$1" status="$2" expected="$3"
  if [ "$status" = "$expected" ]; then
    printf '  PASS  %s\n' "$label"
    pass=$((pass + 1))
  else
    printf '  FAIL  %s (got %s, expected %s)\n' "$label" "$status" "$expected"
    fail=$((fail + 1))
  fi
}

get_status() {
  local token="$1" profile="$2" path="$3"
  auth_curl "$token" -sS --max-time 10 -o /dev/null -w '%{http_code}' \
    -H "X-QuantRule-Profile: $profile" \
    "$api$path"
}

alice=$(token_of alice)
bob=$(token_of bob)
carol=$(token_of carol)
legacy=$(token_of legacy)
agent=$(token_of agent-1)
alice_profile=$(profile_of alice)
bob_profile=$(profile_of bob)
legacy_profile=$(profile_of legacy)
agent_profile=$(profile_of agent-1)

# 1. Each user's profile list contains its own profile.
for slug in alice bob carol legacy agent-1; do
  token=$(token_of "$slug")
  expected=$(profile_of "$slug")
  body=$(auth_curl "$token" -fsS --max-time 10 "$api/profiles")
  if printf '%s' "$body" | jq -e --arg id "$expected" 'any(.[]; .profile_id == $id)' >/dev/null; then
    printf '  PASS  %s sees %s\n' "$slug" "$expected"
    pass=$((pass + 1))
  else
    printf '  FAIL  %s does not see %s\n' "$slug" "$expected"
    fail=$((fail + 1))
  fi
  for other in alice bob carol agent-1; do
    other_profile=$(profile_of "$other")
    if [ "$slug" != "$other" ] && [ "$other_profile" != "$expected" ]; then
      if printf '%s' "$body" | jq -e --arg id "$other_profile" 'any(.[]; .profile_id == $id)' >/dev/null; then
        printf '  FAIL  %s sees %s owned by %s\n' "$slug" "$other_profile" "$other"
        fail=$((fail + 1))
      fi
    fi
  done
done

# 2. Cross-user profile header is refused before the upstream.
check "bob cannot open alice's profile" "$(get_status "$bob" "$alice_profile" "/catalog/datasets")" "404"
check "carol cannot open alice's profile" "$(get_status "$carol" "$alice_profile" "/runs")" "404"
check "alice cannot open bob's profile" "$(get_status "$alice" "$bob_profile" "/catalog/datasets")" "404"

# 3. Legacy default is visible only to the legacy owner.
legacy_body=$(auth_curl "$legacy" -fsS --max-time 10 "$api/profiles")
if printf '%s' "$legacy_body" | jq -e 'any(.[]; .profile_id == "default")' >/dev/null; then
  printf '  PASS  legacy owns default\n'
  pass=$((pass + 1))
else
  printf '  FAIL  legacy does not own default\n'
  fail=$((fail + 1))
fi
for slug in alice bob carol agent-1; do
  token=$(token_of "$slug")
  if auth_curl "$token" -fsS "$api/profiles" | jq -e 'any(.[]; .profile_id == "default")' >/dev/null; then
    printf '  FAIL  %s sees default\n' "$slug"
    fail=$((fail + 1))
  else
    printf '  PASS  %s cannot see default\n' "$slug"
    pass=$((pass + 1))
  fi
done

# 4. The named agent token works without email.
agent_token_file=$(jq -r '.users[] | select(.slug == "agent-1") | .agent_token' "$manifest")
if [ -n "$agent_token_file" ] && [ -f "$agent_token_file" ]; then
  agent_api=$(cat "$agent_token_file")
  check "agent token opens its own profile" "$(get_status "$agent_api" "$agent_profile" "/catalog/datasets")" "200"
  check "agent token cannot open alice's profile" "$(get_status "$agent_api" "$alice_profile" "/catalog/datasets")" "404"
else
  printf '  FAIL  agent token file is missing\n'
  fail=$((fail + 1))
fi

# 5. A fresh token is accepted and then refused after revocation.
new_token=$(auth_curl "$agent" -fsS --max-time 10 \
  -H 'content-type: application/json' -d '{"name":"smoke-token","expires_in_days":1}' \
  "$api/auth/tokens")
raw=$(printf '%s' "$new_token" | jq -r '.token')
id=$(printf '%s' "$new_token" | jq -r '.session.session_id')
check "fresh agent token is accepted" "$(get_status "$raw" "$agent_profile" "/profiles")" "200"
auth_curl "$agent" -fsS --max-time 10 -o /dev/null -X DELETE "$api/auth/tokens/$id"
check "revoked agent token is refused" "$(get_status "$raw" "$agent_profile" "/profiles")" "401"

echo "smoke: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
