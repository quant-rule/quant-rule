# AI Transparency — v1.6.0 Addendum and Old-Plan Closure

- Date: 2026-11-28 (UTC)
- Work item: `REM-GOV-002` ([#1224](https://github.com/quant-rule/quant-rule/issues/1224))
- Tool: OpenCode coding agent; model identifier reported by the harness is
  `DeepSeek V4.1 Flash 1017`.
- Claim type: Behaviour Claim evidence record; no model, strategy, or edge claim.

## 1. Intent and boundary

Close the four open verification rows in the v1.6.0 plan with the v1.6.1
evidence, without moving the `v1.6.0` tag, changing a v1.6.0 asset, or rewriting
the released note. The addendum is a dated section on the existing v1.6.0
release note.

## 2. Performed

- Added a 2026-11-28 addendum to `docs/releases/2026-11-26/v1.6.0.md` recording
  the V09/V18/V20/V21 closure, the 48-hour soak, the Compose upgrade, S-02, and
  the accepted risks.
- Updated the old plan header to `Verified with accepted exceptions` and the four
  verification rows to `Pass`/`Pass/Accepted` with the v1.6.1 evidence.
- Did not change the v1.6.0 image, digest, tag object, release URL, SBOM, CVE
  report, or changelog.

## 3. Verification

- `qr-governance check --all` → `governance check ok`.
- `tools/gate.sh --changed main` → recorded in the pull request.
- The v1.6.0 tag object remains `8be23c38…`; the release note still carries the
  original tag, commit, image digest, SBOM, and CVE hashes.

## 4. Learning

- A released note can receive a dated addendum without rewriting its released
  sections; the addendum is the honest place to record later evidence.
- The old plan's V20 row named a 72-hour soak. The v1.6.1 human-approved gate is
  48 hours, so the addendum records the actual gate rather than rewriting the
  original acceptance text.
- The v1.6.0 signature remains pending; the v1.6.1 remediation records it as
  REL-002 accepted risk and makes no signed-image claim.
