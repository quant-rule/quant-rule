# v2.5.2 Release — Runtime CVE-Gate Closure for v2.5.1

- Date: 2026-12-23 (UTC)
- Status: Verified
- Approved: Human instruction `continue untul no action remains` (2026-12-23 UTC) to complete the next release after `v2.5.1` CVE-gate failure
- Claim type: Behaviour Claim
- Workflow: [Release & Operations](../../workflows/release-operations.md) + [Execution Plan](../../workflows/execution-plan.md)
- Previous release: [v2.5.1](../../releases/2026-12-23/v2.5.1.md) (withdrawn; release workflow failed CVE gate)
- Release note: [`docs/releases/2026-12-23/v2.5.2.md`](../../releases/2026-12-23/v2.5.2.md)
- AI log: `docs/ai-transparency-log/2026-12-23/v2-5-2-release.md`

## 1. Intent

Cut `v2.5.2` as the superseding release for immutable failed `v2.5.1`. `v2.5.1` fixed the GLIBC runtime mismatch and passed the composed suite, staging push, and SBOM generation, then failed the CVE gate on unfixed High `CVE-2026-120664` in `libssl3t64` and `openssl-provider-legacy` (two violations, zero fixable High, no allowlist). `v2.5.2` purges those unused packages plus `apt`/`libapt-pkg7.0` from the runtime image, preserves the `ubuntu-24.04` release-binary pin, updates release records/version alignment/current-release statements, runs the gate and CI, creates/pushes annotated `v2.5.2`, verifies the Release workflow and supply-chain evidence, and cleans up.

## 2. Current state

- `main` at `83d24cc6` includes PR #1834 (`v2.5.1` release records, `ubuntu-24.04` release-binary pin, version 2.5.1).
- `v2.5.1` is an immutable annotated tag at `83d24cc6`. Release workflow run `51424641695` passed Gate, CLI Linux/Windows, browser/tooling, image build, no-Python/contract, composed suite, staging digest push, and SBOM; it failed the CVE gate with:
  - `unfixed High CVE-2026-120664 libssl3t64 3.5.10-1~deb13u1`
  - `unfixed High CVE-2026-120664 openssl-provider-legacy 3.5.10-1~deb13u1`
  - `critical=0 high=49 fixable_high=0 medium=38 low=9 allowlisted=47 violations=2`.
- Release workflow stopped before upload of release evidence, version image push, `/health` digest check, and GitHub release. `v2.5.1` published no image or release.
- `v2.5.0` remains withdrawn and superseded; its tag is retained.
- Security review (sequential same-agent, not independent): release service binaries have no OpenSSL linkage; runtime entrypoint uses coreutils/util-linux/shell only; `apt`, `libapt-pkg7.0`, `libssl3t64`, and `openssl-provider-legacy` are not used by the runtime or image entrypoint. Purging them removes both flagged packages without adding an allowlist entry or waiving risk. No Critical or Major audit finding is open on the changed path.
- `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen; no claim or baseline is accepted.

## 3. Scope

### Included

- `Dockerfile.release`: after `apt-get update/upgrade`, purge `perl-base`, `liblastlog2-2`, `libsqlite3-0` plus `apt`, `libapt-pkg7.0`, `libssl3t64`, and `openssl-provider-legacy` with a comment explaining the runtime CVE-gate closure and no runtime linkage.
- Mark `v2.5.1` withdrawn/superseded by `v2.5.2` in its release note, release-index row, plan, and AI log.
- Bump workspace, web package, client contract, generated contract hash/tables, and model-service version-string oracle to `2.5.2`; update `Cargo.lock`.
- Add `v2.5.2` release note/plan/AI log, `## [2.5.2] - 2026-12-23` changelog section, current-tag map/index entry, and living current-release statements.
- Run contract generation/checks, oracle test, release-note resolution, governance checks, and full `tools/gate.sh`; merge release PR; wait for main CI; verify release-binary max GLIBC <= 2.41; tag `v2.5.2`; verify Release workflow (composed suite, SBOM, CVE gate, version image, `/health`, release); record released evidence and clean up.

### Excluded

- New model, strategy, evaluator, portfolio, data, or production behavior beyond the already-merged product scope.
- Allowlisting or waiving `CVE-2026-120664`; any change to `deploy/release/cve-allowlist.json`.
- Moving, deleting, or reusing `v2.5.0` or `v2.5.1` tags.
- Deployment, signing (unsigned ADR-PC-001), or changing the pinned Debian trixie-slim base digest.

## 4. Work breakdown

1. **Supersession and security fix.** Withdraw `v2.5.1`, record failed workflow evidence, purge unused OpenSSL/apt packages in `Dockerfile.release`.
2. **Version alignment and records.** Bump to `2.5.2`, regenerate contract artifacts, update oracle, add release note/changelog/index/map/living markers.
3. **Verification.** Contract/tests/governance/release-note/full gate.
4. **Release PR and tag.** Merge after CI green; wait for green main CI; verify release-binary GLIBC; create/push annotated `v2.5.2`.
5. **Workflow evidence and cleanup.** Verify Release workflow and supply-chain evidence, update release note/plan/AI log/index, merge evidence PR, remove all superseded release worktrees/branches.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Preflight and supersession | Dedicated worktree from main; v2.5.1 failure/withdrawal recorded; security boundary checked | `git worktree list`; file checks; `ldd`/package check | Present; failure cause recorded; no runtime OpenSSL linkage | Worktree `quant-rule--v2-5-2-release` on `chore/v2-5-2-release` from `origin/main` `83d24cc6`; v2.5.1 note/plan/AI log marked withdrawn/superseded; local security check confirmed no `qr-*` binary links OpenSSL and only apt/libapt-pkg depend on libssl | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-02 | Runtime CVE fix | `Dockerfile.release` purges apt/libapt-pkg7.0/libssl3t64/openssl-provider-legacy; debug image builds and entrypoint works; packages absent | `Dockerfile.release`; local `docker build`; `dpkg -l`; entrypoint `--version` | Packages absent; image/entrypoint works | Local debug build from v2.5.1 release binaries with `Dockerfile.release` succeeded; `dpkg -l` showed no apt/OpenSSL packages; `quantrule-entry --version` printed `quantrule-server 2.5.1` and no-Python gate passed | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 | Local image used v2.5.1 artifact; v2.5.2 artifact verified after main CI |
| R-03 | Version alignment and release records | Versions/generated artifacts/oracle are `2.5.2`; v2.5.1 withdrawn; v2.5.2 note/index/changelog/current markers resolve; governance passes | `contract generate --write`; `contract check`; oracle test; `release note --tag v2.5.2`; `check --all`; `git diff --check` | Pass | `contract generate --write` updated generated artifacts; `contract check` 111 commands, 161 views, 50 errors; oracle 8/8 passed with `sha256:4f50edfd8ba91112a6bce624a68cabb3e1b3556d666a9ff9afdfb6365fbb43e7`; `release note --tag v2.5.2` resolved `docs/releases/2026-12-23/v2.5.2.md`; `check --all` ok; `git diff --check` clean | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-04 | Full gate | Workspace gate passes on release branch | `tools/gate.sh` | `gate passed: full` | `tools/gate.sh` returned `gate passed: full` with worktree-local target: fmt, workspace clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance `check --all`, svelte-check 0 errors/0 warnings, 364 web tests passed, Vite build succeeded | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-05 | Release PR | PR opens, CI green, merges to `main` | GitHub PR/CI | Merged | PR #1835 opened; CI passed after rerunning a cancelled Firefox-install timeout; merged as `78c9dbdf`; main CI run `51435112505` rerun passed | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-06 | Tag and workflow | Annotated `v2.5.2` tag on `main`; Release workflow succeeds including CVE gate; image digest/SBOM/CVE evidence returned | `git tag`; GitHub Release workflow | Success | Annotated `v2.5.2` tag at `78c9dbdf`; release run `51438435515` success: composed suite, staging/SBOM, CVE gate (0 Critical, 47 High, 34 Medium, 9 Low), version image digest `sha256:c1cc616b209ffcfd4f8fb7c8db0739f4c99096e03bfab932501dc5171ccf7a0e`, `/health` digest check, and GitHub release record | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-07 | Released evidence | Release note `Released` with commit, image digest, SBOM/CVE hashes, workflow run; evidence update merged | release note read; `check --all`; GitHub release view | Recorded and merged | Release note marked Released with commit `78c9dbdf`, image digest, SBOM sha256 `1c9c2b96...`, CVE report sha256 `23446b35...`; release-index commit recorded; evidence update merged | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 |  |
| R-08 | Cleanup | v2.5.2, v2.5.1, and v2.5.0 release worktrees and local/remote branches removed; main clean | `qr-governance worktree check`; `git worktree list`; `git branch -a`; `git status` | Clean; branches removed | v2.5.2/v2.5.1/v2.5.0 release worktrees and local/remote branches removed; release evidence worktree/branch removed after closure merge; immutable tags retained; origin/main clean at closure | Pass | OpenCode sequential same-agent reviewer | 2026-12-23 | Performed as part of final cleanup |

## 5. Risks and recovery

- **Immutable tags:** `v2.5.0` and `v2.5.1` remain untouched; `v2.5.2` is a new annotated tag and release note. No GitHub release exists for the withdrawn tags.
- **Runtime package purge:** `apt`, `libapt-pkg7.0`, `libssl3t64`, and `openssl-provider-legacy` are removed from the runtime image after upgrades; the entrypoint and service binaries do not use them. If the release workflow fails, stop and report rather than moving tags.
- **Model contract:** no model/strategy/evaluator/baseline change is introduced; `price-core` and `MODEL-2026-12-15-01` remain frozen.
- **Rollback:** previous verified image `v2.4.1` remains available by digest; no new migration is introduced; `0043`–`0044` remain additive and forward-only.
- **Unsigned boundary:** `Image signature: none (ADR-PC-001)` remains the accepted boundary; no signing key or signed artifact is produced.

## 6. Stop conditions

- Full gate, release checker, release workflow, or CI fails outside the documented release/CVE-gate closure.
- Any Critical or fixable High CVE remains; do not add allowlist waivers to pass the gate.
- Downloaded release binaries require GLIBC > 2.41.
- Any request to modify model/strategy behavior, accept claims/baselines, deploy production, or move/delete/reuse a published tag appears.
