# v2.4.0 Release — Execution Plan

> Superseded: release workflow run `51022199179` failed the Windows CLI test
> (`run_export_prints_markdown_and_csv_from_the_published_report` compared LF
> shell output against a CRLF checkout fixture) and the composed tier
> (`tools/verify.sh` omitted the required `X-QuantRule-Client-Contract`
> header). The immutable `v2.4.0` tag was retained and the release was
> superseded by [`v2.4.1`](v2-4-1-release.md).

- Date: 2026-12-22 (UTC)
- Status: Superseded
- Approved: Human instruction `make everything done then tag is as v2.4.0` (2026-12-22 UTC) after the board showed the last In Progress item and the release preflight
- Claim type: Behaviour Claim
- Workflow: [Release & Operations](../../workflows/release-operations.md) + [Execution Plan](../../workflows/execution-plan.md)
- Previous release: [v2.3.0](../../releases/2026-12-21/v2.3.0.md)
- Release note: [`docs/releases/2026-12-22/v2.4.0.md`](../../releases/2026-12-22/v2.4.0.md)
- AI log: `docs/ai-transparency-log/2026-12-22/v2-4-0-release.md`

## 1. Intent

Cut `v2.4.0` from the verified `main` state at `f2eb1f49` containing the
frontend workstation remediation and UX evolution (`ASSESS-2026-12-22-01`),
the whole-project audit remediation (including the choppiness availability and
formula restoration), and the whole-project structural refactor campaigns 1–5.
Make the project board fully Done, prepare the release records, bump the
product version across the workspace, client contract, generated artifacts, and
model-service oracle, run the full gate, merge the release PR, create the
annotated `v2.4.0` tag from `main`, verify the release workflow, record released
evidence, and clean up the task worktree and branches.

## 2. Current state

- `main` at `f2eb1f49` contains the merged frontend UX evolution, whole-project
  audit remediation, and refactor campaigns; the working tree is clean.
- GitHub Project item #1804 was the only non-Done item and was moved to `Done`
  under the human instruction after its issue closed and all four sub-issues
  completed; the board now has no open item.
- The workspace, web package, and client contract versions were `2.3.0`;
  `CHANGELOG.md` holds the new work under `[Unreleased]`; no `v2.4.0` release
  note or tag exists.
- The release includes forward-only migrations `0043` and `0044`, the
  sequential Quant Validator record for `AUD-2026-12-22-01`, and no accepted
  claim, baseline, or strategy/portfolio research change.

## 3. Scope

### Included

- Bump the workspace, web package, client contract, generated contract hash and
  tables, and model-service version-string oracle to `2.4.0`.
- Move `CHANGELOG.md` `[Unreleased]` entries into `## [2.4.0] - 2026-12-22`.
- Add the prepared release note with scope, verification, risks, rollback,
  changelog link, and pending supply-chain fields; update the release index,
  current-tag map, living current-release statements, and assessment template
  release example.
- Run the full gate, merge the release PR, create and push the annotated
  `v2.4.0` tag from `main`, verify the release workflow, then record released
  evidence and clean up the task worktree and branches.
- Record the board closure for #1804 in the task report and AI log.

### Excluded

- Any new model or strategy hypothesis, claim or baseline acceptance, strategy
  or portfolio research, or validation/confirmatory partition access.
- Changes to the frozen `model:price-core@2026-12-13` identity or accepted
  `MODEL-2026-12-15-01` baseline beyond the already-merged registry-contract
  restoration recorded in `AUD-2026-12-22-01`.
- Production deployment, rollback execution, or any move of a published tag.

## 4. Decisions

| ID | Decision | Consequence | Status |
|---|---|---|---|
| D1 | Release version `2.4.0` and tag `v2.4.0` | Minor release containing the frontend UX evolution, audit remediation, and structural refactor | Approved by human instruction |
| D2 | Prepared release note with `pending` supply-chain fields until the tag workflow finishes | Satisfies the release checker before the tag and records final hashes after | Approved within release workflow |
| D3 | Release note description `frontend UX evolution, whole-project audit remediation, and structural refactor release` | Consistent current-release statement in README, architecture index, and release index | Approved within release workflow |
| D4 | Move board item #1804 to `Done` before tagging | Matches the closed issue with 4/4 completed sub-issues and the board readme rule that every item is Done | Approved by human instruction |

## 5. Work breakdown

1. **Release records.** Write this plan, the AI log, the prepared release note,
   version bump, contract regeneration, changelog section, release index, and
   living current-release statements; update the model-service oracle.
2. **Verification.** Run the contract check, focused model-service test,
   `qr-governance check --all`, the release-note resolver, and `tools/gate.sh`.
3. **Release candidate PR.** Commit, push the branch, open the release PR, wait
   for CI, and merge to `main`.
4. **Tag and release.** Wait for main CI on the release commit, create and push
   the annotated `v2.4.0` tag from `main`, verify the release workflow, and
   record the commit, image digest, SBOM/CVE hashes, and workflow run in the
   release note, plan, AI log, and index.
5. **Closure and cleanup.** Merge the released-evidence update, remove the task
   worktree, and delete the local and remote task branches.

## 6. Acceptance criteria

- Versions and generated contract artifacts agree on `2.4.0`; the model-service
  version-string oracle passes.
- `CHANGELOG.md` has `## [2.4.0] - 2026-12-22`, the release note resolves via
  `qr-governance release note --tag v2.4.0`, and current-release statements and
  the tag map agree.
- `tools/gate.sh` passes on the release commit; CI on `main` is green.
- `v2.4.0` is an annotated tag on `main`; the release workflow succeeds and its
  supply-chain evidence is recorded in the release note.
- No board item remains non-Done; the task worktree and local/remote branches are
  removed after merge.

## 7. Risks and recovery

- **Version blast radius:** the contract hash, generated tables, model-service
  digest oracle, and living current-release markers all change together; the
  contract generator and full gate catch drift.
- **Model contract change:** the already-merged choppiness restoration changes
  published values from bar 13 and the golden fixture; it has a disclosed
  sequential same-agent Quant Validator record, no claim or baseline is
  accepted, and any model artifact consuming the reading must be recomputed.
- **Release artifact immutability:** after pushing `v2.4.0`, a bad release gets a
  new tag and superseding note; never move or delete a published tag.
- **Rollback:** redeploy the previous verified release `v2.3.0` image by digest.
  Migrations `0043` (additive profile-scoped reconciliation marks) and `0044`
  (idempotent baseline seed) are forward-only; the previous version tolerates the
  additive schema.
- **Verification limitation:** reviews remain sequential same-agent passes, not
  independent review; browser and audit evidence uses deterministic fixtures.

## 8. Stop conditions

- A gate or CI check fails and cannot be fixed inside the release scope.
- A version or contract change alters an existing released artifact or baseline
  unexpectedly.
- A Critical audit finding is open on the changed path.
- The release workflow fails; stop and report rather than moving the tag.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Plan and AI log | Dedicated worktree/branch, plan, and AI log exist | `git worktree list`; files present | Present | Worktree `quant-rule--v2-4-0-release` on `chore/v2-4-0-release`; release plan and AI log present | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-02 | Board closure | GitHub Project has no non-Done item; #1804 is Done with closed issue and completed sub-issues | `gh project item-list`; GraphQL item state | No non-Done item | Board item #1804 moved from `In Progress` to `Done` via GraphQL; issue #1804 was `CLOSED` with 4/4 sub-issues complete; subsequent item-list filter for status != Done returned no items | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-03 | Version alignment | Workspace, web package, client contract, generated artifacts, and oracle are `2.4.0` | `contract generate --write`; focused model-service test | Pass | Contract generator updated generated tables, contract hash `sha256:17e4303d…`, and parity fixture; `contract check` reported 104 commands, 158 views, 50 errors; focused model-service oracle test passed with hash `sha256:e9b88901…` for `2.4.0` | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-04 | Release records | Changelog section, release note, index map, current statements, and template example agree | `qr-governance check --all`; `qr-governance release note --tag v2.4.0` | Pass | `governance check ok`; release note resolved `docs/releases/2026-12-22/v2.4.0.md`; docs/releases/README.md 329 lines within the 330-line cap | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-05 | Full gate | Workspace gate passes on the release commit | `tools/gate.sh` | `gate passed: full` | `gate passed: full` with worktree-local target; fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance check ok, svelte-check 0 errors/0 warnings, 353 web tests passed, Vite build succeeded | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-06 | Release PR | Release PR opens, CI is green, and the PR merges to `main` | GitHub PR/CI | Merged | PR #1822 opened, CI green, merged as `3680a953`; main CI green | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-07 | Tag and workflow | Annotated `v2.4.0` tag on `main`; release workflow succeeds | `git tag`; GitHub release workflow | Success | Annotated tag pushed at `3680a953`; release run `51022199179` failed on Windows CLI and composed tier; no image or release published | Fail | Sequential same-agent verifier (not independent) | 2026-12-22 | Withdrawn; superseded by v2.4.1 |
| R-08 | Released evidence and cleanup | Release note marked Released with supply-chain evidence; evidence update merged; worktree and branches removed | release note; `git worktree list` | Complete | Not completed; release withdrawn and superseded by v2.4.1 | Blocked | Sequential same-agent verifier (not independent) | 2026-12-22 | Superseded |
