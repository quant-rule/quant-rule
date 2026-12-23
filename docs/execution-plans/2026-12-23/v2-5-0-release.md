# v2.5.0 Release — Document Export/Email Sharing and Evaluator Statistical-Validity Remediation

- Date: 2026-12-23 (UTC)
- Status: In Progress
- Approved: Human instruction `aproved proceed then if everyhgreen tag it as the next minor release` (2026-12-23 UTC) authorizing the next minor release after the assessment-closure record was completed
- Claim type: Behaviour Claim
- Workflow: [Release & Operations](../../workflows/release-operations.md) + [Execution Plan](../../workflows/execution-plan.md)
- Previous release: [v2.4.1](../../releases/2026-12-22/v2.4.1.md)
- Release note: [`docs/releases/2026-12-23/v2.5.0.md`](../../releases/2026-12-23/v2.5.0.md)
- AI log: `docs/ai-transparency-log/2026-12-23/v2-5-0-release.md`

## 1. Intent

Cut the next minor release `v2.5.0` from `main` containing all `Unreleased` changes since `v2.4.1`: the deterministic document/PDF engine, server and shell/browser PDF export/email sharing surfaces and UX refinement, and the evaluator statistical-validity remediation with assessment/audit/governance closure. Update version alignment, release notes, index/map, changelog, and living current-release statements; run the full gate and CI; create and push the annotated `v2.5.0` tag; verify the release workflow; record supply-chain evidence; and clean up task worktrees and branches.

## 2. Current state

- `main` is at `6c952c16` (assessment-closure plan and citation normalization merged in PR #1832).
- Current tag is `v2.4.1` (`fa88bd50`), release note `docs/releases/2026-12-22/v2.4.1.md`.
- `CHANGELOG.md` has the complete `## [Unreleased]` section since `v2.4.1`.
- No Critical or Major audit finding is open on the changed path; `AUD-2026-12-23-01..07` and the previously recorded findings are `Verified`; the two named security-review records are `Verified` for closed High/Major items.
- The model contracts `model:price-core@2026-12-13` and accepted baseline `MODEL-2026-12-15-01` remain frozen; no claim or baseline is accepted by this release.

## 3. Scope

### Included

- Bump workspace, web package, client contract, generated contract hash/tables, and model-service version-string oracle to `2.5.0`; update `Cargo.lock`.
- Move `CHANGELOG.md` `Unreleased` entries to `## [2.5.0] - 2026-12-23`; add the release note, release-index table row, current-tag map entry, and current-release statements across living documentation.
- Record the release plan and AI transparency log; update living current-release markers for architecture, config, manual, tutorials, workflows/templates, `AGENTS.md`, and `README.md`.
- Run targeted checks, `qr-governance release note --tag v2.5.0`, `qr-governance check --all`, and the full gate; open/merge the release PR after green CI.
- Create and push an annotated `v2.5.0` tag from `main`; verify the Release workflow; update the release note with `Status: Released`, commit, image digest, SBOM/CVE hashes, and workflow evidence; merge the evidence update; clean up worktrees/branches.

### Excluded

- New model, strategy, portfolio, or evaluator behavior beyond the already-merged `v2.4.1..main` changes.
- Accepting/rejecting any claim or baseline, opening validation/confirmation partitions, or changing `model:price-core@2026-12-13` or `MODEL-2026-12-15-01`.
- Deployment, release rollback, new architecture decisions, or moving/deleting/reusing any published tag.

## 4. Work breakdown

1. **Release prep.** Version bump and generated artifacts, release note/index/changelog, living current-release markers, plan and AI log.
2. **Local verification.** Focused oracle/contract tests, release note resolution, governance checks, full `tools/gate.sh`.
3. **Release PR.** Commit, push `chore/v2-5-0-release`, open PR, wait for green CI, merge to `main`.
4. **Tag and workflow.** Create/push annotated `v2.5.0` from `main`; wait for Release workflow; record digest, SBOM, CVE, and workflow evidence in the release note.
5. **Closure and cleanup.** Merge evidence update; update plan/AI log; remove task worktrees and local/remote branches.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Preflight and records | Dedicated branch/worktree, approved plan, AI log, and preserved main state | `git worktree list`; branch/status; file checks | Present | Worktree `quant-rule--v2-5-0-release` on `chore/v2-5-0-release` from `main` `6c952c16`; plan and AI log created | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-02 | Version alignment | Workspace/web/contract/generated artifacts/oracle agree on `2.5.0`; lockfile updated | `contract generate --write`; `contract check`; focused model-service oracle test; `cargo check --workspace` | All agree; tests pass | `contract generate --write` updated generated contract artifacts; `contract check` returned 111 commands, 161 views, 50 errors; focused oracle test passed 8/8 with `sha256:864769c030c3da5babeb6fff2b8fa23eca4074745066e5a7911068901dfd3ccb`; `Cargo.lock` updated to 2.5.0 | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-03 | Release records | `CHANGELOG.md` has `## [2.5.0] - 2026-12-23`; release note/index/map resolve; living markers equal `2.5.0` | `release note --tag v2.5.0`; `check --all`; `check --checker current-release`; `git diff --check` | `governance check ok`; note resolves; all markers current | `release note --tag v2.5.0` resolved `docs/releases/2026-12-23/v2.5.0.md`; `check --all` and `check --checker current-release` returned `governance check ok`; `cargo fmt --all -- --check` and `git diff --check` clean | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-04 | Full gate | Workspace gate passes on release branch | `tools/gate.sh` | `gate passed: full` | `tools/gate.sh` returned `gate passed: full` with worktree-local `target/gate`: fmt, workspace clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance `check --all` ok, svelte-check 0 errors/0 warnings, 364 web tests passed, Vite build succeeded | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-05 | Release PR | PR opens, CI green, merges to `main` | GitHub PR/CI | Merged | Pending | Pending | Reviewer |  |  |
| R-06 | Tag and workflow | Annotated `v2.5.0` tag on `main`; Release workflow succeeds | `git tag`; GitHub Release workflow | Annotated tag on main; workflow success; evidence returned | Pending | Pending | Reviewer |  |  |
| R-07 | Released evidence | Release note `Released` with commit, image digest, SBOM/CVE hashes, workflow run; evidence update merged | release note read; `check --all`; GitHub release view | Recorded and merged | Pending | Pending | Reviewer |  |  |
| R-08 | Cleanup | Release worktrees and local/remote branches removed; main clean | `qr-governance worktree check`; `git worktree list`; `git branch -a`; `git status` | Clean; branches removed | Pending | Pending | Reviewer |  |  |

## 6. Risks and recovery

- **Release note/version drift:** update all living markers and generated contract artifacts; checker and gate catch drift before tag.
- **Tag immutability:** `v2.4.1` and all historical tags remain untouched; if the tag workflow fails, publish a superseding patch/minor tag only under separate human authorization, never move/reuse the published tag.
- **Model contract:** no model/strategy/baseline change is introduced by release records; `price-core` and `MODEL-2026-12-15-01` remain frozen.
- **Rollback:** previous verified image `v2.4.1` remains available by digest; migrations `0043`–`0044` are additive and forward-only; no new migration is introduced by this release.
- **Unsigned image:** `Image signature: none (ADR-PC-001)` remains the accepted boundary; no signing key or signed artifact is produced.

## 7. Stop conditions

- Full gate, release checker, release workflow, or CI fails outside release-record scope.
- The release note does not resolve, version drift remains, or a Critical/Major finding is open on the changed path.
- The tag workflow fails after pushing the immutable tag; report and stop rather than moving/deleting/reusing it.
- Any request to accept a claim/baseline, modify model behavior, or deploy production appears.
