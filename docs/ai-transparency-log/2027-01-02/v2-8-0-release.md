# AI Transparency Log — v2.8.0 Release Preparation

- Date: 2027-01-02 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Work item: `v2.8.0` release preparation
- Plan: [`docs/execution-plans/2027-01-02/v2-8-0-release.md`](../../execution-plans/2027-01-02/v2-8-0-release.md)
- Claim type: Behaviour Claim

## Task contract

- Outcome: prepare, verify, and release the next minor tag `v2.8.0` after the
  course-teachings integration and verification closure merged to `main`.
- Context: `main` at `0675e3d0` (PR #1879); current release `v2.7.0`; closure
  full gate passed with 5,481 passed, 0 failed, 70 ignored, Bun 404 pass;
  course inventory 5,551 Rust / 70 ignored / 404 Bun / 250 e2e, 13 PDFs.
- Boundary: release metadata, generated contract artifacts, living release
  markers, course markers/PDF refresh, release records; no product behavior,
  model/strategy/execution/portfolio, schema, migration, dependency, command,
  or contract-shape change; no moved tag.
- Permissions and tools: local reads/builds/tests in the release worktree; no
  secrets; branch/commits/PR/merge/tag under the human's explicit conditional
  release instruction and `aprove proceed`.
- Evidence and oracle: version/contract/release checkers, full gate, inventory
  and PDF reconciliation, release workflow evidence.
- Approach: release-preparation workflow with deterministic checks and exact
  evidence recording; no product behavior change.

## Intent and boundary

The human's standing instruction was to tag the next minor version after the
course-teachings verification closure passed, and they approved merging the
closure branch with `aprove proceed`. This work prepares and verifies `v2.8.0`
from the merged closure commit without changing product behavior.

## Work performed

Implemented in the release worktree:

- WP1: added release plan and this AI log.
- WP2: aligned workspace, web package, client contract, lockfile, generated
  contract artifacts, and model-service oracle hash to `2.8.0`.
- WP3: moved `[Unreleased]` entries to `## [2.8.0] - 2027-01-02`, added the
  Prepared `v2.8.0` release note and release-index/tag-map entry, updated
  living release markers, and refreshed course release markers/PDFs.
- WP4: ran version/contract/governance checks, full gate, inventory/PDF checks.
- WP5: opened/merged the release PR, created/pushed the annotated `v2.8.0` tag,
  verified the release workflow, recorded post-release evidence, and cleaned up.

## Verification and evidence

Observed in the release worktree on 2027-01-02:

- `cargo run -q -p quantrule-governance -- contract generate --write` wrote generated shell/TypeScript/parity/hash command artifacts; `contract check` reported `contract ok: 111 commands, 161 views, 51 errors`.
- `cargo run -q -p quantrule-governance -- check --all` reported `governance check ok`; `release note --tag v2.8.0` resolved `docs/releases/2027-01-02/v2.8.0.md`.
- `cargo test -p quantrule-model-service --test model the_full_ladder_is_stored_and_reused` initially reported the version-string hash move `sha256:1a11d3bf337759ae6d583437966880fdb8e79f672728bf70ef7e078f9c9ac758`; the oracle hash was updated and the full gate passed.
- `tools/gate.sh` reported `gate passed: full` with worktree-local `target/gate`: 5,481 passed, 0 failed, 70 ignored; 404 Bun tests passed; governance, tooling, secret, and release-contract self-tests passed.
- `tools/course/build_pdfs.sh` rebuilt 13 PDFs; page counts match (architecture 1/6/5/3/4; methodology General Notes 3, overview 1, Checkpoints A–E 2/3/3/5/5, security self-check 6); refreshed sources/PDFs name `v2.8.0`; inventory remains 5,551 Rust test cases (70 ignored), 404 Bun tests, and 250 e2e source titles.
- `git diff --check` was clean; changed paths are limited to version/contract/generated artifacts, the model-service oracle hash/comment, release records and living release markers, and course source/PDF release markers.
- PR/merge, annotated tag, release workflow, post-release evidence, and cleanup evidence are recorded in the release plan's verification table and will be filled in WP5.

## Review evidence

- Reviewer / decision: sequential same-agent release verification; human merge
  and release authorization recorded; not independent review.
- Independent oracle / contract checked: version/current-release/contract
  checkers, release-note resolution, full gate, inventory/PDF reconciliation.
- Bias and limitation check: release markers and course counts checked against
  commands; no hosted production/composed-tier claim on this docs/release pass.
- Follow-up / residual owner: D5/D6 residual risks remain human-owned; shared
  supply-chain evidence recorded in the release note after tag workflow.

## Risk and residual control

| Risk | Control | Effort | Residual risk | Owner | Review point |
|---|---|---|---|---|---|
| Version marker drift | `check --all`, contract regeneration | Medium | None if green | Release verifier | WP2/WP3 |
| Course marker/PDF drift | Rebuild 13 PDFs and verify content/counts | Low | Docker build dependency | Release verifier | WP3 |
| Tag workflow failure | Only tagged after main CI green; recovery via `release_tag` dispatch | Medium | CI/CVE gate recovery possible | Release verifier | WP5 |

## Rejected or corrected

No product or model change was introduced for a release metadata task; release
source/PDF refresh was limited to current-release markers and counts, leaving
the `v2.6.0` submission baseline and historical release notes untouched.

## Limits

No hosted production traffic, signed image, Real HA, or compiled composed-tier
run is claimed by this release-prep pass; the release workflow records its own
gates. Historical released notes remain immutable.

## Learning

Release version alignment touches workspace, lockfile, web package, contract
generation, generated client artifacts, model-service oracle hash, living
markers, release index/tag map, changelog, course markers/PDFs, and the
prepared release note; governance checkers catch most drift before the gate.
