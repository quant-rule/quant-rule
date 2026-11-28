# AI Transparency — Architecture and Manual Currency Pass

- Date: 2026-11-28 (UTC)
- Work item: `REM-GOV-003` ([#1225](https://github.com/quant-rule/quant-rule/issues/1225))
- Tool: OpenCode coding agent; model identifier reported by the harness is
  `DeepSeek V4.1 Flash 1017`.
- Claim type: Behaviour Claim evidence record; no model, strategy, or edge claim.

## 1. Intent and boundary

Bring the living architecture index, the service/data/control/API/deployment/HA
status lines, and manual chapter 15 up to the latest published release, and add
the 48-hour soak and accepted-risk boundaries. The v1.6.1 tag does not exist yet,
so the living documents must not name it as current.

## 2. Performed

- Updated `docs/architecture/README.md`: status line, product/release-tag and
  changelog rows, and the document status table to v1.6.0 with the 1.6.1
  candidate noted.
- Updated the status lines in `services.md`, `data-plane.md`, `control-plane.md`,
  `http-api.md`, `deployment.md`, `ha.md`, and `research-artifacts.md`.
- Added the 2026-11-28 48-hour soak and the accepted-risk boundaries to `ha.md`,
  the README HA row, and manual chapter 15.
- Kept `v1.6.1` out of the living documents: the release checker rejects a
  living document that names a version without a current tag.

## 3. Verification

- `qr-governance check --all` → `governance check ok`.
- `tools/gate.sh --changed main` → recorded in the pull request.
- `wc -l docs/architecture/ha.md` → 169, within the 170-line architecture cap.

## 4. Learning

- The `releases` checker enforces tag order: a living document may name only a
  version in the current-tag map. The post-tag flip to v1.6.1 is a separate
  change after REL-003 creates the tag.
- The README status table had drifted to v1.5.2 and still called v1.5.2 the
  latest release even though v1.6.0 is published; the pass corrects the index,
  not only the individual documents.
- The 48-hour soak and accepted-risk boundaries belong in the HA documents even
  while the tag is pending; they describe evidence, not a tag.
