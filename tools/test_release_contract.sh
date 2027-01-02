#!/usr/bin/env bash
# Release image-pin/blocker prose guard.
#
# Derives the `images.*` key count from the checked-in reference descriptors and
# checks that the release workflow body and the two config/release indexes state
# the same count and blocker boundary as the registry/reference-topology
# contract. Uses grep/awk only so the gate needs no additional parser.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

count_images() {
  awk '
    /"images": \{/ { inside = 1; next }
    inside && /^  \},?$/ { inside = 0 }
    inside && /"reference":/ { count++ }
    END { print count + 0 }
  ' "$1"
}

count="$(count_images deploy/v3/deploy.example.json)"
[ "$count" -eq 16 ] || {
  echo "test_release_contract: deploy/v3/deploy.example.json has $count images.* keys, expected 16" >&2
  exit 1
}
for descriptor in \
  deploy/v3/deploy.lab.json \
  deploy/v3/reference/single-az.json \
  deploy/v3/reference/three-az.json; do
  other="$(count_images "$descriptor")"
  [ "$other" -eq "$count" ] || {
    echo "test_release_contract: $descriptor has $other images.* keys, expected $count" >&2
    exit 1
  }
done

grep -Fq 'The '"$count"' \`images.*\` infrastructure keys' .github/workflows/release.yml || {
  echo "test_release_contract: release workflow body does not name $count images.* keys" >&2
  exit 1
}
grep -Fq '13 deployable pins plus the Patroni base are resolved' .github/workflows/release.yml || {
  echo "test_release_contract: release workflow body does not name the resolved pin count" >&2
  exit 1
}
for blocker in 'the app' '\`minio\`' '\`minio_client\`' 'derived Patroni'; do
  grep -Fq "$blocker" .github/workflows/release.yml || {
    echo "test_release_contract: release workflow body omits blocker $blocker" >&2
    exit 1
  }
done
grep -Fq 'remain fixtures (release blockers)' .github/workflows/release.yml || {
  echo "test_release_contract: release workflow body does not label the four blockers" >&2
  exit 1
}

grep -Fq ''"$count"' `images.*` keys' docs/releases/README.md || {
  echo "test_release_contract: releases README does not name $count images.* keys" >&2
  exit 1
}
grep -Fq '13 deployable pins plus the Patroni' docs/releases/README.md || {
  echo "test_release_contract: releases README does not name the resolved pin count" >&2
  exit 1
}
grep -Fq 'derived Patroni pgBackRest image remain blockers' docs/releases/README.md || {
  echo "test_release_contract: releases README omits a blocker" >&2
  exit 1
}

grep -Fq ''"$count"' `images.*` keys' docs/config/README.md || {
  echo "test_release_contract: config README does not name $count images.* keys" >&2
  exit 1
}
grep -Fq 'four blockers' docs/config/README.md || {
  echo "test_release_contract: config README does not name four blockers" >&2
  exit 1
}


note_tmp="$(mktemp -d "${TMPDIR:-/tmp}/quantrule-release-note.XXXXXX")"
trap 'rm -rf "$note_tmp"' EXIT
digest="sha256:$(printf 'a%.0s' $(seq 1 64))"
commit="0123456789abcdef0123456789abcdef01234567"
write_note() {
  local path=$1 status=$2 tag=$3 note_commit=$4 note_digest=$5
  cat >"$path" <<NOTE
# v2.6.0 — Test

- Status: $status
- Tag: \`$tag\`
- Commit: $note_commit
- Image digest: $note_digest
NOTE
}
prepare_pending="$note_tmp/prepared-pending.md"
write_note "$prepare_pending" Prepared v2.6.0 pending pending
bash tools/verify_release_note.sh "$prepare_pending" v2.6.0 "$commit" "$digest" || {
  echo "test_release_contract: Prepared pending note failed" >&2
  exit 1
}
released_match="$note_tmp/released-match.md"
write_note "$released_match" Released v2.6.0 "$commit" "$digest"
bash tools/verify_release_note.sh "$released_match" v2.6.0 "$commit" "$digest" || {
  echo "test_release_contract: Released matching note failed" >&2
  exit 1
}
for case_name in wrong_commit wrong_digest released_pending wrong_tag; do
  path="$note_tmp/$case_name.md"
  case "$case_name" in
    wrong_commit) write_note "$path" Prepared v2.6.0 ffffffffffffffffffffffffffffffffffffffff "$digest" ;;
    wrong_digest) write_note "$path" Prepared v2.6.0 pending "sha256:$(printf 'b%.0s' $(seq 1 64))" ;;
    released_pending) write_note "$path" Released v2.6.0 pending "$digest" ;;
    wrong_tag) write_note "$path" Prepared v2.5.9 pending pending ;;
  esac
  if bash tools/verify_release_note.sh "$path" v2.6.0 "$commit" "$digest" >/dev/null 2>&1; then
    echo "test_release_contract: $case_name note unexpectedly passed" >&2
    exit 1
  fi
done

sbom_old="$note_tmp/old.spdx.json"
sbom_new="$note_tmp/new.spdx.json"
cat >"$sbom_old" <<'JSON'
{"packages":[{"name":"alpha","versionInfo":"1.0"},{"name":"beta","versionInfo":"1.0"},{"name":"gamma","versionInfo":"1.0"}]}
JSON
cat >"$sbom_new" <<'JSON'
{"packages":[{"name":"alpha","versionInfo":"1.1"},{"name":"gamma","versionInfo":"1.0"},{"name":"delta","versionInfo":"2.0"}]}
JSON
diff_out=$(bash tools/release.sh sbom-diff "$sbom_old" "$sbom_new")
printf '%s\n' "$diff_out" | grep -Fq $'changed\talpha\t1.0 -> 1.1' || {
  echo "test_release_contract: sbom-diff missed changed package" >&2
  exit 1
}
printf '%s\n' "$diff_out" | grep -Fq $'removed\tbeta\t1.0' || {
  echo "test_release_contract: sbom-diff missed removed package" >&2
  exit 1
}
printf '%s\n' "$diff_out" | grep -Fq $'added\tdelta\t2.0' || {
  echo "test_release_contract: sbom-diff missed added package" >&2
  exit 1
}

allowlist_file="$note_tmp/allowlist.json"
cat >"$allowlist_file" <<'JSON'
{"v":"quantrule.cve-allowlist/v1","entries":[{"id":"CVE-TEST-1","package":"pkg","version":"1.0","severity":"High","reason":"fixture","owner":"release","expires":"2027-02-28","ticket":"#1"}]}
JSON
QR_RELEASE_ALLOWLIST="$allowlist_file" QR_RELEASE_TODAY=2027-01-02 \
  bash tools/release.sh allowlist-check >/dev/null || {
  echo "test_release_contract: valid allowlist failed" >&2
  exit 1
}
if QR_RELEASE_ALLOWLIST="$allowlist_file" QR_RELEASE_TODAY=2027-03-01 \
  bash tools/release.sh allowlist-check >/dev/null 2>&1; then
  echo "test_release_contract: expired allowlist unexpectedly passed" >&2
  exit 1
fi
sed 's/"owner":"release",//' "$allowlist_file" >"$note_tmp/missing-owner.json"
if QR_RELEASE_ALLOWLIST="$note_tmp/missing-owner.json" QR_RELEASE_TODAY=2027-01-02 \
  bash tools/release.sh allowlist-check >/dev/null 2>&1; then
  echo "test_release_contract: allowlist missing owner unexpectedly passed" >&2
  exit 1
fi
sed 's/"v":"quantrule.cve-allowlist\/v1"/"v":"wrong"/' "$allowlist_file" >"$note_tmp/malformed.json"
if QR_RELEASE_ALLOWLIST="$note_tmp/malformed.json" QR_RELEASE_TODAY=2027-01-02 \
  bash tools/release.sh allowlist-check >/dev/null 2>&1; then
  echo "test_release_contract: malformed allowlist unexpectedly passed" >&2
  exit 1
fi

printf 'release contract test ok\n'
