# AI Transparency Log — v2.7.0 Release Preparation

- Date: 2027-01-02 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Work item: `v2.7.0` release preparation
- Plan: [`docs/execution-plans/2027-01-02/v2-7-0-release.md`](../../execution-plans/2027-01-02/v2-7-0-release.md)
- Claim type: Behaviour Claim

## Intent and boundary

The human approved release extraction and verification for the next minor tag
`v2.7.0` after the CM0639 compliance verification. The work prepares the
release on a dedicated worktree and branch: version alignment to `2.7.0`,
generated contract refresh, changelog and release-index updates, a prepared
release note, living release markers, and the release verification record.

Boundary: release metadata and generated contract artifacts only. No product
behavior, model/strategy/execution/portfolio logic, schema, migration,
dependency, command-set, or contract-shape change is introduced. The verified
CM0639 course package remains at its `v2.6.0` snapshot and its PDFs are not
regenerated.

## Verification and evidence

Observed in the release worktree:

- Version alignment: `Cargo.toml`, `Cargo.lock`, `apps/web/package.json`,
  `contracts/client-surface.json`, generated contract hash/TypeScript, and the
  living release markers advance to `2.7.0`; `qr-governance contract check`
  reports `contract ok: 111 commands, 161 views, 51 errors`.
- Release records: `qr-governance release note --tag v2.7.0` resolves
  `docs/releases/2027-01-02/v2.7.0.md`; `qr-governance check --all` reports
  `governance check ok`; the prepared release note records scope, verification,
  risks, rollback, changelog, audit status, and both security review paths.
- Full gate: `tools/gate.sh` initially failed only the model-service oracle
  hash because the `2.7.0` version string changes the object hash without
  changing bytes or readings; the expected hash was regenerated in
  `crates/quantrule-model-service/tests/model.rs` and the full gate then passed:
  `gate passed: full`, 248 test binaries, 5,390 passed, 0 failed, 70 ignored,
  400 Bun tests passed, governance and tooling checks passed.
- Diff: `git diff --check` clean; changes are limited to version alignment,
  generated contract artifacts, the model oracle hash, release records, the
  plan, this log, and the prepared release note.

Pending at the initial log update: PR/merge, annotated tag, release workflow,
and post-release evidence.

## Addendum — release execution and evidence (2027-01-02)

- Release prep PR #1873 merged into `main` as
  `913c207608def61a35920ce3d6e53e41e366aad6`; main CI run `53261502999`
  completed `success`. The release-prep branch/worktree were removed after the
  worktree check passed.
- Annotated tag `v2.7.0` was created on the merge commit and pushed; the
  Release workflow run `53262613447` completed `success` across Gate, Browser
  and tooling, CLI Linux/Windows, Image/SBOM/CVE gate, and Publish the release.
  The GitHub release `https://github.com/quant-rule/quant-rule/releases/tag/v2.7.0`
  published image digest
  `sha256:0be0612a218d1a3c627a55af51de0f4fe67a8030964518b3624a4a536a84c11a`,
  SBOM sha256 `ad88b21a553eff3b2c8392cdbabf141ead82e40d1edb7f6a31fd389b3fe3f2f0`,
  and CVE scan sha256
  `9e0eb1fb8c8a30583506745c592e355a92d56b24662c100c06b9068b09f6bf64`
  (0 Critical, 47 High, 34 Medium, 9 Low); downloaded release assets were
  hashed and matched the published values.
- This evidence branch records the released commit, digest, SBOM, CVE report,
  workflow run, release-index commit, and `Released` note status; the execution
  plan is updated to `Verified` with the observed evidence.
- Limits remain as recorded in the release note: the CM0639 course package is
  retained at its verified v2.6.0 snapshot, the image is unsigned by design, and
  cross-machine determinism remains reviewer-executed.

## Learning

- Version alignment must update the workspace, web package, client contract,
  generated contract hash, parity fixtures, and all living release markers;
  governance checks catch marker drift.
- The model-service regression oracle includes the product version string in
  its object hash; a release bump must regenerate the hash expected value while
  confirming the object bytes and reading/event values are unchanged.
- The release note must remain `Prepared` with pending supply-chain fields until
  the tag workflow supplies the image digest, SBOM, and CVE evidence; the
  post-release evidence record then fills the concrete values and marks the note
  `Released` without moving the tag.
- The tag-time `Prepared` note is what the release workflow verifies and
  publishes into the GitHub release body; the repository note is completed by
  the post-release evidence commit.
