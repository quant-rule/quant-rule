# v2.5.1 Release — GLIBC-Compatible Release Binaries Superseding v2.5.0

> Superseded: release workflow run `51424641695` passed the GLIBC fix,
> composed suite, staging push, and SBOM, then failed the CVE gate on unfixed
> High `CVE-2026-120664` in `libssl3t64` and `openssl-provider-legacy`. The
> immutable tag is retained and superseded by [`v2.5.2`](v2-5-2-release.md).

- Date: 2026-12-23 (UTC)
- Status: Superseded
- Approved: Human instruction `aproved proceeed` (2026-12-23 UTC) authorizing a superseding `v2.5.1` release after `v2.5.0` release workflow failures were diagnosed
- Claim type: Behaviour Claim
- Workflow: [Release & Operations](../../workflows/release-operations.md) + [Execution Plan](../../workflows/execution-plan.md)
- Previous release: [v2.5.0](../../releases/2026-12-23/v2.5.0.md) (withdrawn; release workflow failed GLIBC compatibility)
- Release note: [`docs/releases/2026-12-23/v2.5.1.md`](../../releases/2026-12-23/v2.5.1.md)
- AI log: `docs/ai-transparency-log/2026-12-23/v2-5-1-release.md`

## 1. Intent

Cut `v2.5.1` as the superseding release for the immutable failed `v2.5.0` tag. Pin the release-binary CI build to an older glibc-compatible runner (`ubuntu-24.04`) so binaries run on the pinned Debian trixie-slim runtime (GLIBC 2.41), carry the same verified product scope as `v2.5.0`, update release records/version alignment/current-release statements, run the full gate and CI, create/push annotated `v2.5.1`, verify the Release workflow, record supply-chain evidence, and clean up task worktrees/branches.

## 2. Current state

- `main` is at `3e0ff417` (merge of PR #1833 `chore/v2-5-0-release`); the working tree is clean.
- `v2.5.0` is an immutable annotated tag on `3e0ff417`; release workflow runs `51409140916` (push) and `51410657585` (manual recovery dispatch) both failed at the composed-suite step: `simulation-migrate` exited 1.
- Local reproduction using the CI release-binaries artifact and the built release image shows the root cause: `qr-simulation: /lib/x86_64-linux-gnu/libm.so.6: version 'GLIBC_2.43' not found (required by qr-simulation)`. The `release-binaries` CI job built on `ubuntu-latest` (GLIBC 2.43), while the pinned release runtime `debian:trixie-slim` provides GLIBC 2.41.
- `v2.5.0` published no image and no GitHub release; its tag is retained.
- No Critical or Major audit finding is open on the changed path; `AUD-2026-12-23-01..07` and the previously recorded findings are `Verified`; named security reviews are `Verified` for closed High/Major items.
- `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen; no claim or baseline is accepted.

## 3. Scope

### Included

- Pin `.github/workflows/ci.yml` `release-binaries` job to `ubuntu-24.04` and record the runtime-glibc compatibility reason.
- Mark `v2.5.0` withdrawn and superseded by `v2.5.1` in its release note/index row/plan/AI log.
- Bump workspace, web package, client contract, generated contract hash/tables, and model-service version-string oracle to `2.5.1`; update `Cargo.lock`.
- Add `docs/releases/2026-12-23/v2.5.1.md`, release plan/AI log, `## [2.5.1] - 2026-12-23` changelog section, current-tag map entry, and living current-release statements.
- Run contract generation/checks, focused oracle test, release note resolution, governance checks, and full `tools/gate.sh`; merge release PR after green CI.
- Create/push annotated `v2.5.1` from `main`; verify release binaries require glibc <= runtime and Release workflow succeeds; record released supply-chain evidence and clean up.

### Excluded

- New model, strategy, evaluator, portfolio, or OS/feature behavior beyond the already-merged `v2.4.1..main` scope.
- Claim/baseline acceptance, validation/confirmation access, deployment, or moving/deleting/reusing `v2.5.0`.
- Changing the pinned Debian trixie-slim runtime base digest.

## 4. Work breakdown

1. **Record supersession + fix CI runner pin.** Withdraw `v2.5.0`, create plan/AI log, pin `release-binaries` to `ubuntu-24.04`.
2. **Version alignment and records.** Bump to `2.5.1`, regenerate contract artifacts, update oracle, add release note/changelog/index/map and living markers.
3. **Verification.** Contract/tests/governance/release-note/full gate.
4. **Release PR and tag.** Merge PR after CI green; wait for main CI green; verify downloaded release binaries' maximum GLIBC requirement <= 2.41; create/push annotated `v2.5.1`.
5. **Workflow evidence and cleanup.** Verify Release workflow, update release note/plan/AI log/index with released evidence, merge evidence PR, remove release worktrees/branches.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Preflight and supersession | Dedicated worktree/branch from main; v2.5.0 withdrawn and failure cause recorded | `git worktree list`; file checks; CI pin diff | Present | Worktree `quant-rule--v2-5-1-release` on `chore/v2-5-1-release` from `main` `3e0ff417`; plan/log created; v2.5.0 note/plan/AI log marked withdrawn/superseded; failure cause recorded | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-02 | GLIBC compatibility fix | Release binary CI build runs on glibc <= runtime; local/compat verification proves max required GLIBC <= 2.41 | `.github/workflows/ci.yml`; `objdump -T release-binaries/qr-*` | `ubuntu-24.04` pinned; max GLIBC <= 2.41 | `.github/workflows/ci.yml` release-binaries job pinned to `ubuntu-24.04` with runtime compatibility comment; artifact verification pending merge/main CI | Pending | Reviewer |  |  |
| R-03 | Version alignment and release records | Versions/generated artifacts/oracle are `2.5.1`; v2.5.0 withdrawn; v2.5.1 note/index/changelog/current markers resolve; governance passes | `contract generate --write`; `contract check`; oracle test; `release note --tag v2.5.1`; `check --all`; `git diff --check` | Pass | `contract generate --write` updated generated artifacts; `contract check` 111 commands, 161 views, 50 errors; oracle 8/8 passed with `sha256:0859ae979495daf16bf4457072074ff9642d927dabe2e15fafad596188a3dcdb`; release note resolved `docs/releases/2026-12-23/v2.5.1.md`; `check --all` ok; `git diff --check` clean | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-04 | Full gate | Workspace gate passes on release branch | `tools/gate.sh` | `gate passed: full` | `tools/gate.sh` returned `gate passed: full` with worktree-local `target/gate`: fmt, workspace clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance `check --all` ok, svelte-check 0 errors/0 warnings, 364 web tests passed, Vite build succeeded | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-05 | Release PR | PR opens, CI green, merges to `main` | GitHub PR/CI | Merged | PR #1834 opened, CI green, merged as `83d24cc6`; main CI rerun `51420001429` green after cancellation | Pass | OpenCode sequential same-agent verifier | 2026-12-23 |  |
| R-06 | Tag and workflow | Annotated `v2.5.1` tag on `main`; Release workflow succeeds; image digest/SBOM/CVE evidence returned | `git tag`; GitHub Release workflow | Success | Tag pushed at `83d24cc6`; Release run `51424641695` passed composed suite, staging push and SBOM, failed CVE gate with 2 unfixed High violations (`CVE-2026-120664` libssl3t64/openssl-provider-legacy); no image/release | Fail | OpenCode sequential same-agent verifier | 2026-12-23 | Superseded by v2.5.2 |
| R-07 | Released evidence | Release note `Released` with commit, image digest, SBOM/CVE hashes, workflow run; evidence update merged | release note read; `check --all`; GitHub release view | Recorded and merged | Blocked: no version image or release; note marked Withdrawn; v2.5.2 carries evidence | Blocked | OpenCode sequential same-agent verifier | 2026-12-23 |  |
| R-08 | Cleanup | v2.5.1 and superseded v2.5.0 release worktrees and local/remote branches removed; main clean | `qr-governance worktree check`; `git worktree list`; `git branch -a`; `git status` | Clean; branches removed | Cleanup deferred to v2.5.2 closure; tags remain immutable | Pending | Reviewer |  | Pending v2.5.2 closure |

## 5. Risks and recovery

- **Immutable tags:** `v2.5.0` and all prior tags remain untouched; `v2.5.1` is a new annotated tag and new release note. A `v2.5.0` GitHub release is never created.
- **Binary/runtime compatibility:** pinning the release-binary build runner to `ubuntu-24.04` keeps required glibc below the Debian trixie-slim runtime's GLIBC 2.41; release workflow verifies the composed stack before publishing.
- **Model contract:** no model/strategy/evaluator/baseline change is introduced by the release record; `price-core` and `MODEL-2026-12-15-01` remain frozen.
- **Rollback:** previous verified image `v2.4.1` remains available by digest; no new migration is introduced; `0043`–`0044` remain additive and forward-only.
- **Unsigned boundary:** `Image signature: none (ADR-PC-001)` remains the accepted boundary; no signing key or signed artifact is produced.

## 6. Stop conditions

- Full gate, release checker, release workflow, or CI fails outside the documented release-workflow fix scope.
- Downloaded release binaries still require GLIBC > 2.41 on the pinned Debian trixie-slim runtime.
- Release note resolution, version alignment, or required checks fail.
- Any request to modify model/strategy behavior, accept claims/baselines, deploy production, or move/delete/reuse a published tag appears.

## Outcome and supersession

- PR #1834 merged to `origin/main` at `83d24cc6`; tag `v2.5.1` created and pushed; main CI rerun `51420001429` passed after a cancelled attempt; downloaded release binaries had max GLIBC_2.38 and passed the composed suite.
- Release workflow run `51424641695` failed at CVE gate with `critical=0 high=49 fixable_high=0 medium=38 low=9 allowlisted=47 violations=2`: unfixed High `CVE-2026-120664` in `libssl3t64` and `openssl-provider-legacy` at `3.5.10-1~deb13u1` without allowlist. Staging push and SBOM succeeded; release evidence upload/version push/`/health`/release skipped.
- The immutable tag is retained; the note is `Withdrawn; superseded by v2.5.2`. `v2.5.2` purges unused apt/OpenSSL packages from the runtime image and carries the same product scope.
