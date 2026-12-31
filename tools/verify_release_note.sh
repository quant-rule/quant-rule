#!/usr/bin/env bash
# Verify a release note against the resolved tag commit and built image digest.
#
# A tag-time Prepared note keeps Commit and Image digest pending until the
# post-release record fills the final evidence; concrete values must match. A
# Released note must carry both concrete values. The tag line must name the tag.
set -euo pipefail

if [ "$#" -ne 4 ]; then
  echo "usage: tools/verify_release_note.sh <note> <tag> <commit> <digest>" >&2
  exit 2
fi

note=$1
tag=$2
commit=$3
digest=$4

die() {
  echo "verify_release_note: $*" >&2
  exit 1
}

[ -f "$note" ] || die "$note does not exist"

field() {
  sed -n "s/^- $1:[[:space:]]*//p" "$note" | head -n 1 | tr -d '`' | awk '{print $1}'
}

status="$(field Status | tr '[:upper:]' '[:lower:]')"
note_tag="$(field Tag)"
note_commit="$(field Commit)"
note_digest="$(field 'Image digest')"

[ "$note_tag" = "$tag" ] || die "$note Tag ${note_tag:-missing} does not match $tag"

case "$status" in
  ""|*released*) final=1 ;;
  *) final=0 ;;
esac

case "$note_commit" in
  ""|pending)
    [ "$final" -eq 0 ] || die "$note has no concrete Commit line in a Released note"
    ;;
  *)
    case "$commit" in
      "$note_commit"*) ;;
      *) die "$note Commit $note_commit does not match the tag commit $commit" ;;
    esac
    ;;
esac

case "$note_digest" in
  ""|pending)
    [ "$final" -eq 0 ] || die "$note has no concrete Image digest in a Released note"
    ;;
  *)
    [ "$note_digest" = "$digest" ] || die "$note Image digest $note_digest does not match the built digest $digest"
    ;;
esac
