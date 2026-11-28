# AI Transparency — v1.6.1 Release Note and Changelog

- Date: 2026-11-28 (UTC)
- Work item: `REM-REL-003` ([#1221](https://github.com/quant-rule/quant-rule/issues/1221))
- Tool: OpenCode coding agent; model identifier reported by the harness is
  `DeepSeek V4.1 Flash 1017`.
- Claim type: Behaviour Claim evidence record; no model, strategy, or edge claim.

## 1. Intent and boundary

Prepare the v1.6.1 release note and changelog from the recorded evidence. The
image is local and unsigned; the annotated tag and GitHub release wait for
explicit human authorization.

## 2. Performed

- Added `docs/releases/2026-11-28/v1.6.1.md` with the candidate identity, local
  image digest, SBOM/CVE hashes, verification table, accepted risks, and rollback.
- Renamed the `Unreleased` changelog section to `[1.6.1] - 2026-11-28` and kept an
  empty `Unreleased` section.
- Marked plan V-REL-03 `Pending`: the note and changelog are prepared, the tag is
  not created.
- Did not create the tag, push an image, publish a GitHub release, or claim a
  signature.

## 3. Verification

- `qr-governance check --all` → `governance check ok`.
- `tools/gate.sh --changed main` → recorded in the pull request.
- `git tag --list v1.6.1` → empty; the tag does not exist.
- `qr-governance release note --tag v1.6.1` → `v1.6.1 is not in the current-tag
  map`; the map is updated after the tag, as expected.

## 4. Learning

- The release note can be prepared before the tag, but the current-tag map and
  the tag object/commit fields cannot be completed until the human authorizes
  and creates the tag.
- The `releases` checker allows a `pending` signature only while the note status
  is not `released`; the note is `Prepared`.
- The 48-hour soak, the Compose swap, and the local CVE evidence are the release
  verification; the absence of a registry push and a signature is explicit, not
  hidden.

## 5. Human decision

The annotated tag `v1.6.1` is a human gate. The agent has not created it and will
not create it without explicit authorization.
