# v2.3.0 Release — Execution Plan

- Date: 2026-12-21 (UTC)
- Status: Verified
- Approved: Human instruction `aproved proceed with the full implementation` (2026-12-21 UTC) after the read-only release preflight
- Claim type: Behaviour Claim
- Workflow: [Release & Operations](../../workflows/release-operations.md) + [Execution Plan](../../workflows/execution-plan.md)
- Previous release: [v2.2.1](../../releases/2026-12-19/v2.2.1.md)
- Release note: [`docs/releases/2026-12-21/v2.3.0.md`](../../releases/2026-12-21/v2.3.0.md)
- AI log: `docs/ai-transparency-log/2026-12-21/v2-3-0-release.md`

## 1. Intent

Cut `v2.3.0` from the verified `main` state that contains the ELPM production
integration (16th executable diagnostic line, `quantrule.model/v5`, scoped
engine computation, artifact/bundle/canonical digest/reporting parity) and the
recorded ten-premise exploratory model campaign. Prepare the release records,
bump the product version across the workspace, client contract, generated
artifacts, and model-service oracle, run the full gate, merge the release PR,
and create the annotated tag from `main`.

## 2. Current state

- `main` at `d8586816` contains the merged ELPM production integration and the
  `PROGRAM-2026-12-20-01` ten-premise campaign evidence.
- The workspace, web package, and client contract versions are `2.2.1`;
  `CHANGELOG.md` holds the new work under `[Unreleased]`; no `v2.3.0` release
  note or tag exists.
- The ELPM production integration plan is `Verified` and the ten-premise
  campaign is closed `no_edge`; no ELPM claim or baseline is accepted and
  `ELPM-CPR-001` Record B remains incomplete.

## 3. Scope

### Included

- Bump the workspace, web package, client contract, generated contract hash and
  tables, and model-service version-string oracle to `2.3.0`.
- Move `CHANGELOG.md` `[Unreleased]` entries into `## [2.3.0] - 2026-12-21`.
- Add the prepared release note with scope, verification, risks, rollback,
  changelog link, and pending supply-chain fields; update the release index,
  current-tag map, living current-release statements, and assessment template
  release example.
- Run the full gate, merge the release PR, create and push the annotated
  `v2.3.0` tag from `main`, verify the release workflow, then record released
  evidence and clean up the task worktree and branches.

### Excluded

- Any model mathematics, configuration-schema, strategy, or baseline change.
- Accepting an ELPM claim or model baseline, opening `ELPM-CPR-001`, or
  touching validation/confirmatory partitions.
- Deployment to any environment.

## 4. Decisions

| ID | Decision | Consequence | Status |
|---|---|---|---|
| D1 | Release version `2.3.0` and tag `v2.3.0` | Minor release containing the ELPM production integration and ten-premise research record | Approved by human instruction |
| D2 | Prepared release note with `pending` supply-chain fields until the tag workflow finishes | Satisfies the release checker before the tag and records final hashes after | Approved within release workflow |
| D3 | Release note description `ELPM production integration and ten-premise research release` | Consistent current-release statement in README, architecture index, and release index | Approved within release workflow |

## 5. Work breakdown

1. **Release records.** Write this plan and the AI log, bump versions, regenerate
   the client contract, update the changelog, release note, release index, and
   living version references, and update the model-service oracle.
2. **Verification.** Run the contract check, the focused version/oracle tests,
   `qr-governance check --all`, the release-note resolver, and `tools/gate.sh`.
3. **Release candidate PR.** Commit, push the branch, open the release PR, wait
   for CI, and merge to `main`.
4. **Tag and release.** Create and push the annotated `v2.3.0` tag from `main`,
   verify the release workflow, and record the commit, image digest, SBOM/CVE
   hashes, and workflow run in the release note, plan, AI log, and index.
5. **Closure and cleanup.** Verify the evidence PR, remove the worktree, and
   delete the local and remote task branches.

## 6. Acceptance criteria

- Versions and generated contract artifacts agree on `2.3.0`; the model-service
  version-string oracle passes.
- `CHANGELOG.md` has `## [2.3.0] - 2026-12-21`, the release note resolves via
  `qr-governance release note --tag v2.3.0`, and current-release statements and
  the tag map agree.
- `tools/gate.sh` passes on the release commit; CI on `main` is green.
- `v2.3.0` is an annotated tag on `main`; the release workflow succeeds and its
  supply-chain evidence is recorded in the release note.
- The task worktree and local/remote branches are removed after merge.

## 7. Risks and recovery

- **Version blast radius:** the contract hash, generated tables, model-service
  digest oracle, and living current-release markers all change together; the
  contract generator and full gate catch drift.
- **Release artifact immutability:** after pushing `v2.3.0`, a bad release gets a
  new tag and superseding note; never move or delete a published tag.
- **Rollback:** redeploy the previous verified release `v2.2.1` image; no new
  database migration belongs to this release line beyond the already released
  `0036`–`0042` forward-only migrations, and no `price-core` artifact migration
  is required.
- **Verification limitation:** reviews remain sequential same-agent passes, not
  independent review; the ELPM validator record discloses its limitations.

## 8. Stop conditions

- A gate or CI check fails and cannot be fixed inside the release scope.
- A version or contract change alters an existing released artifact or baseline
  unexpectedly.
- A Critical audit finding is open on the changed path.
- The release workflow fails; stop and report rather than moving the tag.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Plan and AI log | Dedicated worktree/branch, plan, and AI log exist | `git worktree list`; files present | Present | Worktree `quant-rule--v2-3-0-release` on `chore/v2-3-0-release`; plan and AI log present | Pass | Sequential same-agent verifier (not independent) | 2026-12-21 |  |
| R-02 | Version alignment | Workspace, web package, client contract, generated artifacts, and oracle are `2.3.0` | `cargo run -q -p quantrule-governance -- contract generate --write`; focused tests | Pass | Contract generator rewrote generated tables and contract hash `sha256:a39ce9ed…`; `contract check` reported 104 commands, 157 views, 49 errors; model-service oracle updated to `sha256:dd61ea54…` and focused test passed | Pass | Sequential same-agent verifier (not independent) | 2026-12-21 |  |
| R-03 | Release records | Changelog section, release note, index map, current statements, and template example agree | `qr-governance check --all`; `qr-governance release note --tag v2.3.0` | Pass | `governance check ok`; release note resolves `docs/releases/2026-12-21/v2.3.0.md` | Pass | Sequential same-agent verifier (not independent) | 2026-12-21 |  |
| R-04 | Full gate | Workspace gate passes on the release commit | `tools/gate.sh` | `gate passed: full` | `gate passed: full` with worktree-local target; fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance check ok, svelte-check 0 errors/0 warnings, 336 web tests passed, Vite build succeeded | Pass | Sequential same-agent verifier (not independent) | 2026-12-21 |  |
| R-05 | Release PR | Release PR opens, CI is green, and the PR merges to `main` | GitHub PR/CI | Merged | PR #1759 opened, CI run `50694598119` green, merged as `b427d6e4`; main CI run `50695481583` green | Pass | Sequential same-agent verifier (not independent) | 2026-12-21 |  |
| R-06 | Tag and workflow | Annotated `v2.3.0` tag on `main`; release workflow succeeds | `git tag`; GitHub release workflow | Success | Annotated `v2.3.0` tag at `b427d6e4`; release run `50696419018` success with image digest `sha256:c0296ddc…`, SBOM `ed2d765f…`, CVE report `d473f3f3…` (0 Critical, 47 High, 38 Medium, 9 Low); composed tier and release record verified | Pass | Sequential same-agent verifier (not independent) | 2026-12-21 |  |
| R-07 | Released evidence and cleanup | Release note marked Released with supply-chain evidence; worktree and branches removed | release note; `git worktree list` | Complete | Release note marked Released with commit, image digest, SBOM/CVE hashes, and workflow evidence; evidence update PR/cleanup follow | Pass | Sequential same-agent verifier (not independent) | 2026-12-21 | Mandatory post-merge cleanup |
