# AI Transparency Log — v1.7.0 Tag and Release

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1367 (release v1.7.0)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)
- Release note: [`docs/releases/2026-12-01/v1.7.0.md`](../../releases/2026-12-01/v1.7.0.md)

## Intent and boundary

Create the annotated `v1.7.0` tag on the verified `main` commit, run the release
workflow, record the image/SBOM/CVE evidence, and close the parity plan. The
release makes no model, strategy, edge, or profitability claim.

## Verification and evidence

- Tag `v1.7.0` target: `3345c28b7e1a05bb5da937f7ff1ad96077cab33e`; tag object
  `2d99a0ad44875a05883abe9fde9588e36696ba5e`.
- Main CI for `3345c28b` passed.
- Release workflow `46577585705`: Gate, CLI (Ubuntu and Windows), Browser and
  tooling, Image/SBOM/CVE, and Publish the release all passed on re-run.
- Image: `ghcr.io/quant-rule/quantrule-platform:v1.7.0` at
  `sha256:d4cbcc9e77f2f2ad58ca01583270c6c12b44e64e26209b164636c58699fc45d4`.
- SBOM `sbom-v1.7.0.spdx.json` sha256:
  `53a117ea6f5111a4d6e2926591fe242754684248ea9ad2baadf5ca0b173c9b82`.
- CVE report `cve-report-v1.7.0.json` sha256:
  `27497b8cd75b9582a31fccefc9a406f07cbd3795b8a8cb850b015042c0ef579c`
  (0 Critical, 72 High, 60 Medium, 10 Low; gate pass).
- The release workflow's composed suite passed on the local image; the earlier
  local composed pre-check printed `up=0 composed=0` and product 1.7.0.
- The release note and readiness record carry the final evidence; the GitHub
  release body is updated from the same note.

## Learning and corrections

- The first Release run stopped at its Gate because the main CI for the tag
  commit was still running. The tag was **not** moved or deleted; the same
  Release workflow was re-run after main CI succeeded, and it passed.
- The prepared release note in the tag target intentionally carried pending
  supply-chain fields; the published release note on main records the final
  image digest, SBOM, CVE, tag object, and Released status.
- The model-oracle validation is a sequential Quant Validator pass, not an
  independent model judgment; the release note records that limitation.
- The shell contract-hash check runs on `version`, not on every invocation; this
  remains a recorded release-configuration risk, not a hidden exception.
