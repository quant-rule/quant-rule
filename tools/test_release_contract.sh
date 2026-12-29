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

printf 'release contract test ok\n'
