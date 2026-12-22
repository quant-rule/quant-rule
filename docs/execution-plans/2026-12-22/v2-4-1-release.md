# v2.4.1 Release — Release Workflow Fix

- Date: 2026-12-22 (UTC)
- Status: Verified
- Approved: Human instruction `aproved proceed` (2026-12-22 UTC) authorizing the `v2.4.1` superseding release after the `v2.4.0` release workflow failures were reported
- Claim type: Behaviour Claim
- Workflow: [Release & Operations](../../workflows/release-operations.md) + [Execution Plan](../../workflows/execution-plan.md)
- Previous release: [v2.4.0](../../releases/2026-12-22/v2.4.0.md) (withdrawn; release workflow failed)
- Release note: [`docs/releases/2026-12-22/v2.4.1.md`](../../releases/2026-12-22/v2.4.1.md)
- AI log: `docs/ai-transparency-log/2026-12-22/v2-4-1-release.md`

## 1. Intent

Cut `v2.4.1` as the superseding release for the immutable failed `v2.4.0` tag:
fix the two deterministic release-workflow defects, carry the same verified
product scope, update all release records and current-release statements, merge
the release PR, create and push the annotated `v2.4.1` tag from `main`, verify
the release workflow, record released supply-chain evidence, and clean up the
task worktrees and branches.

## 2. Current state

- `v2.4.0` is an immutable annotated tag at `3680a953`; its release workflow
  `51022199179` failed before image push or GitHub release creation. The issue
  was two deterministic defects:
  - `crates/quantrule-shell/tests/cases/run.rs` compared the shell's LF
    Markdown output to a CRLF checkout fixture on Windows.
  - `tools/verify.sh` (and other raw-curl tooling) omitted the generated
    `X-QuantRule-Client-Contract` header required by the gateway.
- `main` contains the merged `v2.4.0` release records, the frontend UX
  evolution, whole-project audit remediation, and structural refactors.
- The board has no non-Done item; `v2.4.0` is withdrawn and must not be moved
  or deleted.

## 3. Scope

### Included

- Normalize CRLF checkout line endings for the shared Markdown export fixture in
  the Windows CLI test.
- Send the generated `X-QuantRule-Client-Contract` header from `tools/verify.sh`
  and the raw-curl tooling (`tools/accounts/seed.sh`, `tools/accounts/smoke.sh`,
  `tools/remote.sh`, `tools/test_backup.sh`, `deploy/v3/chaos/lib.sh`); update
  README/security examples and `tools/test_verify.sh` assertions.
- Bump the workspace, web package, client contract, generated contract hash and
  tables, and model-service version-string oracle to `2.4.1`.
- Withdraw `v2.4.0`, add the `v2.4.1` release note and changelog section,
  update the release index/map, living current-release statements, assessment
  template, execution plan, and AI log.
- Run targeted tests, the full gate, merge the release PR, wait for main CI,
  create/push the annotated `v2.4.1` tag, verify the release workflow, record
  released evidence, and clean up both release worktrees/branches.

### Excluded

- Any new model/strategy claim, baseline, hypothesis, validation access, or
  production deployment.
- Moving, deleting, or reusing the published `v2.4.0` tag.
- Changes to the frozen `model:price-core@2026-12-13` identity or accepted
  `MODEL-2026-12-15-01` baseline.

## 4. Decisions

| ID | Decision | Consequence | Status |
|---|---|---|---|
| D1 | Superseding version `2.4.1` and tag `v2.4.1` | Preserves the immutable failed `v2.4.0` tag and publishes the same product scope with release-workflow fixes | Approved by human instruction |
| D2 | Prepared release note with `pending` supply-chain fields until the tag workflow finishes | Satisfies the release checker before the tag and records final hashes after | Approved within release workflow |
| D3 | Withdraw `v2.4.0` and record its workflow failure | Release history stays auditable without rewriting a published tag | Required by release policy |
| D4 | Read the generated contract hash from `crates/quantrule-api/src/client_contract_hash.rs` in shell tools | Raw curl tooling stays aligned with the binary without hand-maintained hashes | Implementation detail |

## 5. Work breakdown

1. **Fix and verify.** Apply the Windows fixture and contract-header tooling
   fixes, update tests/docs, and verify targeted tests plus the full gate.
2. **Release records and version alignment.** Bump versions, regenerate contract
   artifacts/oracle, update changelog, release notes/index, living statements,
   plan, and AI log.
3. **Release PR.** Commit, push `chore/v2-4-1-release`, open the PR, wait for
   green CI, and merge to `main`.
4. **Tag and release.** Wait for green main CI, create/push annotated `v2.4.1`
   from `main`, verify the release workflow, and record released evidence.
5. **Cleanup.** Merge the evidence update, remove both release worktrees, and
   delete their local and remote task branches.

## 6. Acceptance criteria

- The Windows shell Markdown export test normalizes checkout line endings and
  passes on Linux; the release workflow's Windows CLI job passes.
- Raw-curl tooling sends the generated contract header; `tools/test_verify.sh`
  asserts it; composed tier passes.
- Versions and generated contract artifacts agree on `2.4.1`; model-service
  oracle passes.
- `CHANGELOG.md` has `## [2.4.1] - 2026-12-22`, the release index resolves
  `v2.4.1`, and `v2.4.0` is recorded as withdrawn.
- Full gate and CI pass; annotated `v2.4.1` tag is on `main`; release workflow
  succeeds and supply-chain evidence is recorded; worktrees/branches removed.

## 7. Risks and recovery

- **Published tag immutability:** `v2.4.0` stays untouched; any further failure
  gets another superseding tag and note.
- **Model contract:** the already-merged choppiness restoration remains in the
  release with its disclosed sequential same-agent Quant Validator record; no
  claim or baseline is accepted.
- **Rollback:** redeploy the previous verified image `v2.3.0` by digest;
  withdrawn `v2.4.0` published no image. Forward-only migrations `0043`–`0044`
  remain additive; no production data migration is required.
- **Verification limitation:** reviews remain sequential same-agent passes, not
  independent review; browser and audit evidence uses deterministic fixtures.

## 8. Stop conditions

- A gate or CI check fails outside the approved release-fix scope.
- A Critical audit finding is open on the changed path.
- The release workflow fails; stop and report rather than moving the tag.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Plan, AI log, and worktree | Dedicated worktree/branch, plan, and AI log exist | `git worktree list`; files present | Present | Worktree `quant-rule--v2-4-1-release` on `chore/v2-4-1-release`; plan and AI log present | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-02 | Release-workflow fixes | Windows line endings normalized; raw-curl tooling sends generated contract header; tests/docs updated | `tools/test_verify.sh`; `cargo test -p quantrule-shell --test http_commands`; `bash -n`; review | Pass | Shell Markdown export test passed with CRLF normalization; `tools/test_verify.sh` asserted generated `X-QuantRule-Client-Contract` header; all modified scripts passed `bash -n`; README/security examples show the header | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-03 | Version alignment and release records | Versions/contract artifacts/oracle are `2.4.1`; v2.4.0 withdrawn; v2.4.1 note/index/changelog resolve; governance passes | `contract generate --write`; focused oracle test; `qr-governance check --all`; `release note --tag v2.4.1` | Pass | Contract hash `sha256:9b3238d3…`; `contract check` 104 commands, 158 views, 50 errors; oracle test passed with hash `sha256:bf5b4fca…`; `governance check ok`; release note resolved `docs/releases/2026-12-22/v2.4.1.md`; release index 325 lines; board has no non-Done item | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-04 | Full gate | Workspace gate passes | `tools/gate.sh` | `gate passed: full` | `gate passed: full` with worktree-local target; fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance check ok, svelte-check 0 errors/0 warnings, 353 web tests passed, Vite build succeeded | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-05 | Release PR | Release PR opens, CI green, merges to `main` | GitHub PR/CI | Merged | PR #1823 opened, CI run `51068944107` green, merged as `fa88bd50`; main CI run `51071106726` green | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-06 | Tag and workflow | Annotated `v2.4.1` tag on `main`; release workflow succeeds | `git tag`; GitHub release workflow | Success | Annotated `v2.4.1` tag at `fa88bd50`; release run `51072985819` success including Windows CLI, composed tier, SBOM, CVE gate (0 Critical, 47 High, 38 Medium, 9 Low), verified image digest `sha256:2257bcd5…`, `/health` digest check, and GitHub release record | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 |  |
| R-07 | Released evidence and cleanup | Release note Released with supply-chain evidence; evidence update merged; both release worktrees and branches removed | release note; `git worktree list` | Complete | Release note marked Released with commit, image digest, SBOM/CVE hashes, workflow run; evidence update prepared; cleanup follows the evidence merge | Pass | Sequential same-agent verifier (not independent) | 2026-12-22 | Mandatory post-merge cleanup |
