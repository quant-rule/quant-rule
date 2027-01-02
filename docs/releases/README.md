# Releases and Tags

- Date: 2026-11-07 (UTC)
- Status: Current
- Scope: release notes, version tags, and the changelog alignment
- Contract: [`docs/workflows/release-operations.md`](../workflows/release-operations.md)
- Changelog: [`CHANGELOG.md`](../../CHANGELOG.md)
- Claim type: release and tag process; no model, strategy, or edge claim.
## 1. Purpose
A release has three linked records:
| Record | Answers |
|---|---|
| Git tag | Which commit is the release? |
| Release note | What is in it, how was it verified, and how is it recovered? |
| Changelog | What meaningful changes does a user or developer see? |
They are not duplicates. The tag is the Git identity; the release note is the detailed record; the changelog is the grouped release history. The GitHub Project tracks execution and is not a release record.
## 2. Location
```text
docs/releases/<YYYY-MM-DD>/<tag>.md
```
The date is the UTC release date. The tag is `vMAJOR.MINOR.PATCH`.
## 3. Tag rule

- A release tag uses `vMAJOR.MINOR.PATCH` and is annotated.
- Pre-1.0: `v0.MINOR.0` for a feature/release, `v0.MINOR.PATCH` for a fix.
  `v1.0.0` only when the human declares the product stable.
- The tag is created from `main` after the release PR merges.
- No date-based tags, no `latest`, and no tag per pull request.
- The tag message names the release note and the changelog section.

### Preconditions

- The full gate passes on the release commit.
- `CHANGELOG.md` has a `## [<version>] - YYYY-MM-DD` section.
- The release note exists and records the scope, verification, risks, rollback,
  tag, and changelog link.
- No Critical audit finding is open on the changed path.
- The human authorizes the tag.

### Immutability

- A published tag is never moved, deleted, or reused.
- A bad release gets a new tag and a release note that supersedes the old one.
- A local tag that was never pushed may be deleted before publication.
- Protect `v*` tags in GitHub if the repository settings allow it.

### Renumbering (2026-11-15 and 2026-11-16)

The release tags were renumbered on 2026-11-15 so the history reads `v0.1.0`
through `v1.0.0` without gaps. On 2026-11-16 the release-note filenames and
changelog headings were normalized to those current tags, and the next two
releases were cut as `v1.1.0` and `v1.2.0`. Commits, images, and published
artifacts are unchanged for the historical releases; each note keeps its
historical heading and records the prepared version in a tag note.

| Current tag | Commit | Was |
|---|---|---|
| `v0.1.0` | `42e00210` | `v0.2.0` |
| `v0.2.0` | `86bcb06a` | `audit-closure-2026-10-30` |
| `v0.3.0` | `2739a67f` | `v0.3.0` (unchanged) |
| `v0.4.0` | `42307b7e` | `v0.4.0-exp-baseline` |
| `v0.5.0` | `898881ee` | `v0.6.0` |
| `v0.6.0` | `b71c510f` | `v0.7.0` |
| `v0.7.0` | `29a647f3` | `v0.8.0` |
| `v0.8.0` | `57f5663f` | `v0.9.0` |
| `v0.9.0` | `748355f7` | `v1.0.0` |
| `v1.0.0` | `6373c293` | `v1.1.0` |
| `v1.1.0` | `a734e7fb` | new 2026-11-16 (current 1.1.0 tree) |
| `v1.2.0` | `231c1395` | new 2026-11-16 (version alignment) |
| `v1.3.0` | `a07def5c` | new 2026-11-17 (stage execution surface) |
| `v1.4.0` | `2b1f8abf` | new 2026-11-20 (withdrawn; workflow failed) |
| `v1.4.1` | `51c95392` | new 2026-11-20 (withdrawn; desktop package smoke failed) |
| `v1.4.2` | release merge | new 2026-11-20 (second release recovery) |
| `v1.5.0` | release merge | new 2026-11-21 (withdrawn; Windows CLI gate failed) |
| `v1.5.1` | release merge | new 2026-11-21 (withdrawn; Windows CLI gate failed) |
| `v1.5.2` | release merge | new 2026-11-21 (Windows fixture recovery) |
| `v1.6.0` | `8eaa44c1` | new 2026-11-26 (RA + HA edge research platform) |
| `v1.6.1` | `f80d3d8b` | new 2026-11-28 (remediation and evidence closure) |
| `v1.6.2` | `24f0e065` | new 2026-11-29 (signal replay and portfolio policy closure) |
| `v1.6.3` | release merge | new 2026-11-29 (programme closure) |
| `v1.7.0` | release merge | new 2026-12-01 (strict client parity) |
| `v1.8.0` | `780cfe07` | new 2026-12-02 (full audit closure) |
| `v1.9.0` | `4d29ddd0` | new 2026-12-04 (accounts release) |
| `v1.9.1` | `9fea48fc` | new 2026-12-05 (superseded; no image or GitHub release) |
| `v1.9.2` | `b74c1ab2` | new 2026-12-05 (accounts release) |
| `v1.9.3` | `2185dfd4` | new 2026-12-05 (accounts records) |
| `v1.9.4` | `346de4f9` | new 2026-12-08 (repository and development stack) |
| `v1.9.5` | `c5d01a63` | new 2026-12-08 (libc allowlist and GHCR recovery) |
| `v1.9.6` | `637f3e01` | new 2026-12-09 (preview terminology and full-run workflow) |
| `v1.9.7` | `a3b1465c` | new 2026-12-09 (streaming model materialisation) |
| `v2.0.0` | `25f71025` | new 2026-12-11 (research workstation) |
| `v2.0.1` | `a06f0056` | new 2026-12-11 (research workstation completion) |
| `v2.0.2` | `0b581c67` | new 2026-12-11 (research workstation gap closure) |
| `v2.0.3` | `42c9448e` | new 2026-12-11 (release CVE closure) |
| `v2.0.4` | `e48c16c6` | new 2026-12-11 (release perl CVE closure) |
| `v2.0.5` | `b4d14e65` | new 2026-12-11 (research workstation gap closure) |
| `v2.0.6` | `cba59d8f` | new 2026-12-11 (workstation verification patch) |
| `v2.0.7` | `70f00f28` | new 2026-12-11 (CLI and checklist patch) |
| `v2.1.0` | `3497813d` | new 2026-12-14 (withdrawn; release CVE gate) |
| `v2.1.1` | `1303bbc3` | new 2026-12-14 (ECDSA CVE closure; supersedes v2.1.0) |
| `v2.2.0` | `ab99dc4b` | new 2026-12-19 (withdrawn; release CVE gate) |
| `v2.2.1` | `aef35a4b` | new 2026-12-19 (release CVE gate closure; supersedes v2.2.0) |
| `v2.3.0` | `b427d6e4` | new 2026-12-21 (ELPM production integration and ten-premise research) |
| `v2.4.0` | `3680a953` | new 2026-12-22 (withdrawn; release workflow failed Windows CLI and composed tier) |
| `v2.4.1` | `fa88bd50` | new 2026-12-22 (release-workflow fix; supersedes v2.4.0) |
| `v2.5.0` | `3e0ff417` | new 2026-12-23 (withdrawn; release workflow failed GLIBC compatibility) |
| `v2.5.1` | `83d24cc6` | new 2026-12-23 (withdrawn; release workflow failed CVE gate) |
| `v2.5.2` | `78c9dbdf` | new 2026-12-23 (release CVE-gate closure; supersedes v2.5.1) |
| `v2.6.0` | `d87ccb45` | new 2026-12-31 (liquidity and ELPM unification) |
| `v2.7.0` | `913c2076` | new 2027-01-02 (audit remediation and CM0639 course compliance) |
| `v2.8.0` | release merge | new 2027-01-02 (course-teachings integration and verification closure) |
The GitHub release pages follow the current tag names; published asset and image names keep their original build versions. The `v1.0.0` desktop release was built as `1.1.0`, so its installers keep that name; its `v1.1.0` registry tag was reassigned to the 2026-11-16 release, and its digest is the stable reference.

The current release is `v2.8.0` (2027-01-02), the course-teachings integration and verification closure release ([note](2027-01-02/v2.8.0.md)); `v2.7.0` is the audit-remediation and CM0639 course-compliance release ([note](2027-01-02/v2.7.0.md)); `v2.6.0` is the liquidity and ELPM unification release ([note](2026-12-31/v2.6.0.md)); `v2.5.2` is the release CVE-gate closure for the document export/email sharing and evaluator statistical-validity remediation release ([note](2026-12-23/v2.5.2.md)); `v2.5.1` is withdrawn because its release workflow failed the CVE gate ([note](2026-12-23/v2.5.1.md)); `v2.5.0` is withdrawn because its release workflow failed GLIBC compatibility ([note](2026-12-23/v2.5.0.md)); `v2.4.1` is the release-workflow fix for the frontend UX evolution, whole-project audit remediation, and structural refactor release ([note](2026-12-22/v2.4.1.md)); `v2.4.0` is withdrawn because its release workflow failed the Windows CLI and composed-tier gates ([note](2026-12-22/v2.4.0.md)); `v2.3.0` is the ELPM production integration and ten-premise research release ([note](2026-12-21/v2.3.0.md)); `v2.2.1` is the release CVE gate closure for the multi-model domain portfolio release ([note](2026-12-19/v2.2.1.md)); `v2.2.0` is withdrawn because its release workflow failed the CVE gate ([note](2026-12-19/v2.2.0.md)); `v2.1.1` is the ECDSA CVE closure for the expert assessment workflow release ([note](2026-12-14/v2.1.1.md)); `v2.1.0` is withdrawn because its release workflow failed the CVE gate ([note](2026-12-14/v2.1.0.md)); `v2.0.7` is the CLI and checklist patch ([note](2026-12-11/v2.0.7.md)); `v2.0.6` is the workstation verification patch ([note](2026-12-11/v2.0.6.md)); `v2.0.5` is the research workstation gap closure ([note](2026-12-11/v2.0.5.md)); `v2.0.4` is the release CVE closure ([note](2026-12-11/v2.0.4.md)); `v2.0.3` is the first CVE-closure patch ([note](2026-12-11/v2.0.3.md)); `v2.0.2` is the research workstation gap-closure patch ([note](2026-12-11/v2.0.2.md)); `v2.0.1` is the completion patch ([note](2026-12-11/v2.0.1.md)); `v2.0.0` is the research workstation release ([note](2026-12-11/v2.0.0.md)); `v1.9.7` is the streaming model materialisation patch ([note](2026-12-09/v1.9.7.md)); `v1.9.6` is the preview terminology and full-run workflow patch ([note](2026-12-09/v1.9.6.md)); `v1.9.5` is the libc allowlist and GHCR recovery patch ([note](2026-12-08/v1.9.5.md)); `v1.9.4` is the repository and development-stack patch ([note](2026-12-08/v1.9.4.md)); `v1.9.3` is the accounts records patch ([note](2026-12-05/v1.9.3.md)); `v1.9.2` is the accounts release ([note](2026-12-05/v1.9.2.md)), and `v1.9.0`/`v1.9.1` are superseded tags with no image or GitHub release. The release before that is `v1.8.0` (2026-12-02), full audit closure ([note](2026-12-02/v1.8.0.md)); before that, `v1.7.0` (2026-12-01), strict client parity ([note](2026-12-01/v1.7.0.md)); before that, `v1.6.3` (2026-11-29), the programme closure ([note](2026-11-29/v1.6.3.md)).
`v1.6.2` (2026-11-29), the signal replay and portfolio policy patch; its note is [`v1.6.2`](2026-11-29/v1.6.2.md). The release before that is `v1.6.1` (2026-11-28), the remediation and evidence closure; its note is [`v1.6.1`](2026-11-28/v1.6.1.md). The release before that is `v1.6.0` (2026-11-26), the RA + HA edge research platform; its note is [`v1.6.0`](2026-11-26/v1.6.0.md). The release before that is `v1.5.2` (2026-11-21), the Windows fixture recovery; its note is [`v1.5.2`](2026-11-21/v1.5.2.md). `v1.5.0` and `v1.5.1` are withdrawn because their Windows CLI gate failed, and their notes record the supersession. The previous published release before that is `v1.4.2`, the second release recovery, whose note is [`v1.4.2`](2026-11-20/v1.4.2.md); `v1.4.1` and `v1.4.0` are withdrawn and their notes record the supersession. `v1.3.0` is the stage execution surface, `v1.2.0` is the version-alignment release, `v1.1.0` is the 1.1.0 alignment release, and `v1.0.0` is the desktop release.

The map below is authoritative: a current tag resolves to exactly one note, and the release workflow and `qr-governance release note --tag` both read it. Paths are relative to this directory. The map must name every tag in the renumbering table above; the checker fails when the two drift.

<!-- current-tags:start -->
```json
{
  "v0.1.0": "2026-10-28/v0.1.0.md",
  "v0.2.0": "2026-10-30/v0.3.0.md",
  "v0.3.0": "2026-10-30/v0.3.0.md",
  "v0.4.0": "2026-11-01/v0.4.0.md",
  "v0.5.0": "2026-11-07/v0.5.0.md",
  "v0.6.0": "2026-11-09/v0.6.0.md",
  "v0.7.0": "2026-11-11/v0.7.0.md",
  "v0.8.0": "2026-11-11/v0.8.0.md",
  "v0.9.0": "2026-11-15/v0.9.0.md",
  "v1.0.0": "2026-11-15/v1.0.0.md",
  "v1.1.0": "2026-11-16/v1.1.0.md",
  "v1.2.0": "2026-11-16/v1.2.0.md",
  "v1.3.0": "2026-11-17/v1.3.0.md",
  "v1.4.0": "2026-11-20/v1.4.0.md",
  "v1.4.1": "2026-11-20/v1.4.1.md",
  "v1.4.2": "2026-11-20/v1.4.2.md",
  "v1.5.0": "2026-11-21/v1.5.0.md",
  "v1.5.1": "2026-11-21/v1.5.1.md",
  "v1.5.2": "2026-11-21/v1.5.2.md",
  "v1.6.0": "2026-11-26/v1.6.0.md",
  "v1.6.1": "2026-11-28/v1.6.1.md",
  "v1.6.2": "2026-11-29/v1.6.2.md",
  "v1.6.3": "2026-11-29/v1.6.3.md",
  "v1.7.0": "2026-12-01/v1.7.0.md",
  "v1.8.0": "2026-12-02/v1.8.0.md",
  "v1.9.0": "2026-12-04/v1.9.0.md",
  "v1.9.1": "2026-12-05/v1.9.1.md",
  "v1.9.2": "2026-12-05/v1.9.2.md",
  "v1.9.3": "2026-12-05/v1.9.3.md",
  "v1.9.4": "2026-12-08/v1.9.4.md",
  "v1.9.5": "2026-12-08/v1.9.5.md",
  "v1.9.6": "2026-12-09/v1.9.6.md",
  "v1.9.7": "2026-12-09/v1.9.7.md",
  "v2.0.0": "2026-12-11/v2.0.0.md",
  "v2.0.1": "2026-12-11/v2.0.1.md",
  "v2.0.2": "2026-12-11/v2.0.2.md",
  "v2.0.3": "2026-12-11/v2.0.3.md",
  "v2.0.4": "2026-12-11/v2.0.4.md",
  "v2.0.5": "2026-12-11/v2.0.5.md",
  "v2.0.6": "2026-12-11/v2.0.6.md",
  "v2.0.7": "2026-12-11/v2.0.7.md",
  "v2.1.0": "2026-12-14/v2.1.0.md",
  "v2.1.1": "2026-12-14/v2.1.1.md",
  "v2.2.0": "2026-12-19/v2.2.0.md",
  "v2.2.1": "2026-12-19/v2.2.1.md",
  "v2.3.0": "2026-12-21/v2.3.0.md",
  "v2.4.0": "2026-12-22/v2.4.0.md",
  "v2.4.1": "2026-12-22/v2.4.1.md",
  "v2.5.0": "2026-12-23/v2.5.0.md",
  "v2.5.1": "2026-12-23/v2.5.1.md",
  "v2.5.2": "2026-12-23/v2.5.2.md",
  "v2.6.0": "2026-12-31/v2.6.0.md",
  "v2.7.0": "2027-01-02/v2.7.0.md",
  "v2.8.0": "2027-01-02/v2.8.0.md"
}
```
<!-- current-tags:end -->
`v0.2.0` is the 2026-10-30 audit-closure commit. No separate note was written for it, so it resolves to the `v0.3.0` note that records the release of that date. `v0.3.0` is the release commit itself and resolves to the same note.
### Release notes
The tag table above is the current release index. `notes.md` is a historical pre-v1.9 index retained for the old release records; it is not the current index.
## 4. Historical tags
The pre-renumbering markers `v0.4.0-exp-baseline`, the duplicate `v0.5.0`
commit marker, and `audit-closure-2026-10-30` were retired in the 2026-11-15
renumbering. Their evidence remains in Git history; the current tags are the
mapping in section 3.

The first post-baseline release note is [`v0.5.0`](2026-11-07/v0.5.0.md) on 2026-11-07. The 2026-11-16 normalization
renamed the note files and changelog headings to the current tags; each note
keeps its historical heading and states the prepared version in a tag note.
## 5. Changelog alignment

- `## [Unreleased]` accumulates entries until a release.
- At release time, `## [Unreleased]` becomes `## [<version>] - YYYY-MM-DD`.
- Every release tag after the 2026-11-07 baseline has a matching changelog
  section and a release note.
- Historical releases before the baseline are linked here and in
  [`CHANGELOG.md`](../../CHANGELOG.md); their changelog entries are not
  backfilled.
- A correction to a released section is a new release or a dated addendum in the
  next release.
- The current release section is `2.8.0`; the `2.x` sections are the current line, and `1.9.7` and earlier are historical. The full tag list is above.
## 6. Release note template
```markdown
# <Tag> — <Title>

- Date: <YYYY-MM-DD> (UTC)
- Tag: `<Tag>`
- Commit: `<commit>`
- Status: Prepared (change to Released only after the tag and assets are final)
- Previous release: `<previous tag>` (Git history)
- Image: `<registry>/<image>:<Tag>`, assembled from `release-binaries-<sha>`
- Image digest: `sha256:<64 lowercase hex>`
- Image signature: none (ADR-PC-001; unsigned by design)
- SBOM: `sbom-<Tag>.spdx.json sha256:<64 lowercase hex>` or `pending`
- CVE scan: `cve-report-<Tag>.json sha256:<64 lowercase hex> (<counts>)` or `pending`
- Changelog: [`CHANGELOG.md`](../../CHANGELOG.md#<version>)
- Claim type: release record; no model, strategy, or edge claim.
## Scope

- Included:
- Deliberately excluded:
- Infrastructure pins: 16 `images.*` keys; 13 deployable pins plus the Patroni
  base are resolved; the app, `minio`, `minio_client`, and the derived Patroni pgBackRest image remain blockers until an operator supplies real digests.
## Verification

| Check | Observed |
|---|---|
|  |  |
## Risks

## Rollback

## Changelog

- Section:
- Entries:
```

The five supply-chain fields are required for every release at or after
`v1.6.0`. `pending` is allowed only while `- Status:` is not `Released`; a
tag-time Prepared note therefore keeps `Commit` and `Image digest` pending,
the publish job checks the tag and any concrete value, and the post-release
record fills them. Releases at or after `v1.6.3` write `none (ADR-PC-001;
unsigned by design)`; the digest is the manifest digest and other values hash evidence.

## 7. Release pipeline

[`.github/workflows/release.yml`](../../.github/workflows/release.yml) builds the
release image and evidence. It creates no Git tag; the human creates and pushes
the annotated tag after the release PR merges.

| Trigger | Result |
|---|---|
| Annotated `vMAJOR.MINOR.PATCH` tag on `main` | Staging digest, SBOM, CVE gate, version image, GitHub release with SBOM and scan assets |
| `workflow_dispatch` with `release_tag: vX.Y.Z` | Manual recovery of an existing tag: same evidence and image push, release created or updated |
| `workflow_dispatch` with `publish_snapshot: true` | `snapshot-<sha>` image pushed and scanned; digest in the job summary; no release |
| `workflow_dispatch` | Local build only, never pushes; the recorded digest is a local image ID; no release |

The workflow fails a lightweight tag, a tag off `main`, and a tag whose release
note is missing. The tag check runs `git fetch --tags --force origin` before
`git cat-file -t "refs/tags/<tag>"`: `actions/checkout` fetches a tag push as
`+<commit>:refs/tags/<tag>` with `--no-tags`, which leaves a lightweight local
ref and made a valid annotated tag look lightweight. The explicit tag fetch
restores the tag object, and a genuinely lightweight tag still fails. Before it
publishes, the workflow reuses a successful CI run for the release commit
(including the workspace gate), then runs the image contract checks (`--version`
against `Cargo.toml`, no Python, no Bun), the composed tier, the SBOM, and the
CVE gate.

The image is built once for `linux/amd64`. A staging tag is pushed first; syft
writes the SBOM from that exact digest and Grype plus `cargo audit` gate it.
Only then is the version image tag pushed, and its digest must equal the staging
digest. A failed gate pushes no version tag and creates no release. The workflow
does not sign; the image is unsigned by design under ADR-PC-001, and the release
note records `none (ADR-PC-001; unsigned by design)`.

The default registry is GHCR, so a tag run needs no repository value: it pushes
`ghcr.io/<owner>/quantrule-platform` and logs in with `GITHUB_TOKEN` under the
image job's `packages: write` permission. The four values below are optional
overrides for another registry, and a custom registry then needs its own token.

| Name | Kind | Purpose |
|---|---|---|
| `QR_REGISTRY` | variable | Registry host; defaults to `ghcr.io` |
| `QR_IMAGE_NAME` | variable | Repository path; defaults to `<owner>/quantrule-platform` |
| `QR_REGISTRY_USERNAME` | secret | Registry user; defaults to the workflow actor |
| `QR_REGISTRY_TOKEN` | secret | Registry token with push scope; defaults to `GITHUB_TOKEN` on GHCR |

The image job uses `GITHUB_TOKEN`; the release job gets `contents: write` and
`actions: read` to create the release and read the uploaded evidence. Every
other job is read-only.

The workflow appends the image reference, digest, the unsigned-boundary line,
SBOM hash, scan hash/counts, and the PLAT-008 fixture-pin blocker to the GitHub
release body, and attaches `sbom-<tag>.spdx.json` and `cve-report-<tag>.json`.
Copy the final hashes into the five supply-chain fields; the signature field is
`none (ADR-PC-001; unsigned by design)`. A published tag is never moved.

The pre-tag proof is `gh workflow run release.yml --ref main -f
publish_snapshot=true`, or **Release** from the Actions tab with the input
checked. It pushes and scans a `snapshot-<sha>` image and records its manifest
digest without creating a release; that digest is the GHCR evidence the release
note may cite before the tag exists. A run without the input records the local
image ID only.

### Manual recovery

A published tag is never moved, deleted, or recreated, so a failed tag run is
recovered from the existing tag:

```bash
gh workflow run release.yml --ref main -f release_tag=v1.9.6
```

Every job checks out that tag, the gate repeats the tag check, and the image job
pushes the same version tag after the SBOM and scan pass. The release is created
with `gh release create --verify-tag`, so it cannot create, move, or delete a
tag. A rerun updates an existing release instead of creating a second one.
`release_tag` and `publish_snapshot` are mutually exclusive.

## 8. Checker
The release checker contract is in [checker.md](checker.md).

## 9. Related documents

- [`docs/workflows/release-operations.md`](../workflows/release-operations.md), [registry contract](../config/2026-11-24/registry.md)
- [`docs/workflows/recordkeeping.md`](../workflows/recordkeeping.md)
- [`CHANGELOG.md`](../../CHANGELOG.md)
- [`AGENTS.md`](../../AGENTS.md)
