#!/usr/bin/env bash
# Read the one-time code or link from the development mail sink.
#
# This script is development tooling. It reads Mailpit on loopback, or the
# file mailer directory, and never talks to the gateway. It is not installed in
# the product image.
#
# Usage:
#   tools/accounts/mail.sh code <email>
#   tools/accounts/mail.sh link <email>
#   tools/accounts/mail.sh wait <email>
set -euo pipefail

mailpit="${MAILPIT_URL:-http://127.0.0.1:8025}"
mail_dir="${QR_MAIL_DIR:-target/mail}"
action="${1:-}"
email="${2:-}"

[ -n "$action" ] && [ -n "$email" ] || {
  echo "usage: tools/accounts/mail.sh <code|link|wait> <email>" >&2
  exit 2
}

fail() {
  echo "accounts-mail: $*" >&2
  exit 1
}

message_text() {
  if [ "${QR_MAIL_MODE:-smtp}" = "file" ]; then
    local file
    file=$(find "$mail_dir" -maxdepth 1 -type f -name '*.eml' -print 2>/dev/null | sort | tail -n 50 | while read -r candidate; do
      if grep -q "^To: $email$" "$candidate" 2>/dev/null; then
        printf '%s\n' "$candidate"
      fi
    done | tail -n 1)
    [ -n "$file" ] || return 1
    sed -n '/^$/,$p' "$file" | tail -n +2
    return 0
  fi

  local id
  id=$(curl -fsS --max-time 5 "$mailpit/api/v1/messages?limit=100" 2>/dev/null \
    | jq -r --arg email "$email" '[.messages[] | select(any(.To[]?; .Address == $email))] | last | .ID // empty' 2>/dev/null) || return 1
  [ -n "$id" ] || return 1
  curl -fsS --max-time 5 "$mailpit/api/v1/message/$id" 2>/dev/null \
    | jq -r '.Text // .HTML // empty' 2>/dev/null
}

wait_for_text() {
  local attempt
  for attempt in $(seq 1 60); do
    if text=$(message_text) && [ -n "$text" ]; then
      printf '%s\n' "$text"
      return 0
    fi
    sleep 0.2
  done
  return 1
}

text=$(wait_for_text) || fail "no message for $email; is Mailpit running on $mailpit?"
case "$action" in
  wait)
    printf '%s\n' "$text"
    ;;
  code)
    code=$(printf '%s\n' "$text" | grep -oE 'Code: [A-Z0-9-]+' | head -n 1 | awk '{print $2}')
    [ -n "$code" ] || fail "the message has no Code line"
    printf '%s\n' "$code"
    ;;
  link)
    link=$(printf '%s\n' "$text" | grep -oE 'Link: https?://[^[:space:]]+' | head -n 1 | awk '{print $2}')
    [ -n "$link" ] || fail "the message has no Link line"
    printf '%s\n' "$link"
    ;;
  *)
    fail "unknown action $action"
    ;;
esac
