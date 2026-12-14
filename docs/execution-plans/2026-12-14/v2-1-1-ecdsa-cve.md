# v2.1.1 ECDSA CVE Closure

- Date: 2026-12-14 (UTC)
- Status: Verified
- Claim type: Behaviour Claim
- Scope: update the lockfile to patched `ecdsa 0.17.1`, release the fix as
  `v2.1.1`, and complete the release workflow that `v2.1.0` failed at the CVE
  gate
- AI log: [`docs/ai-transparency-log/2026-12-14/v2-1-1-ecdsa-cve.md`](../../ai-transparency-log/2026-12-14/v2-1-1-ecdsa-cve.md)
- Workflow: [Release & Operations](../../workflows/release-operations.md)
- Records: `RUSTSEC-2026-0675`; `v2.1.1`; supersedes `v2.1.0`

## 1. Intent

The v2.1.0 tag-triggered release workflow built the image, passed the composed
suite, and generated the SBOM, then failed the CVE gate on one fixable High:
`RUSTSEC-2026-0675` in `ecdsa 0.17.0`. The advisory is patched in `ecdsa
0.17.1`; `p256 0.14.0` already accepts `^0.17`, so a lockfile-only update picks
up the fix without adding or changing a direct dependency. The human instruction
"aprove proceed until all is fix" authorizes this closure and release recovery.

## 2. Current state

- `v2.1.0` is tagged at `3497813d` and was published as a tag; its release
  workflow run `49406932535` failed with
  `critical=0 high=58 fixable_high=1 medium=50 low=11 allowlisted=57 violations=1`.
- The only violation is `RUSTSEC-2026-0675 ecdsa 0.17.0`; it is pulled in through
  `aws-sigv4` and `p256` and is not on a P-521 prehash signing path, but the gate
  blocks fixable High advisories.
- A published tag is immutable; the fix therefore ships as `v2.1.1`, which
  supersedes `v2.1.0`.

## 3. Scope

Included:

- `cargo update -p ecdsa --precise 0.17.1` lockfile update.
- Version markers `2.1.1` across Cargo, web package, client contract, and living
  status docs; model-service oracle hash update for the version string only.
- `CHANGELOG.md` `## [2.1.1] - 2026-12-14`, release note
  `docs/releases/2026-12-14/v2.1.1.md`, release index, and `v2.1.0` withdrawal
  note.
- Full gate, governance checks, main CI wait, annotated `v2.1.1` tag, release
  workflow completion, and post-release evidence record.

Excluded:

- No allowlist weakening; no new dependency; no model, strategy, execution,
  portfolio, data, or runtime logic change.
- No change to the immutable `v2.1.0` tag.

## 4. Assumptions and uncertainty

- `ecdsa 0.17.1` is the only lockfile change required and no other dependency
  update changes the build contract.
- The release workflow needs a green main CI run for the tag commit before the
  tag is pushed; we will wait for that CI before pushing the `v2.1.1` tag.
- The remaining CVE counts may stay within the allowlist; if a second fixable
  High appears, stop and report it rather than adding an allowlist exception.

## 5. Decisions

| ID | Decision | Result |
|---|---|---|
| D1 | Update `ecdsa` to `0.17.1` in `Cargo.lock` | Removes `RUSTSEC-2026-0675`; no new direct dependency and no allowlist change |
| D2 | Release the fix as `v2.1.1`; `v2.1.0` remains an immutable withdrawn tag | Follows the release rule for a failed release |
| D3 | Wait for green main CI before pushing the tag | Avoids the tag-release gate race seen on `v2.1.0` |

## 6. Acceptance criteria

- [ ] `Cargo.lock` resolves `ecdsa 0.17.1`; no CVE allowlist entry is added.
- [ ] Full gate and `qr-governance check --all` pass.
- [ ] `v2.1.1` release note, changelog section, and version markers agree.
- [ ] Main CI is green for the release commit, and annotated `v2.1.1` tag is
  pushed.
- [ ] Release workflow publishes the image, SBOM, and CVE report; release notes,
  release index, plan, and AI log record the evidence.
- [ ] Worktree and local/remote branches are removed after merge.

## 7. Work breakdown

1. Record this plan and the AI log.
2. Run `cargo update -p ecdsa --precise 0.17.1` and inspect `Cargo.lock`.
3. Add `v2.1.1` version markers, changelog, release note, release index, and
   `v2.1.0` withdrawal note; update the model-service oracle hash for the version
   string.
4. Run the full gate and governance checks; fill the verification table.
5. Commit, push, open/merge PR, wait for green main CI, create and push the
   annotated `v2.1.1` tag; wait for the release workflow.
6. Record release evidence in a follow-up docs PR; clean worktree and branches.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| E1 | Lockfile | `ecdsa` resolves `0.17.1` and no allowlist entry is added | `cargo tree -i ecdsa`; `git diff Cargo.lock` | `0.17.0` gone | `cargo tree -i ecdsa`: 0.17.1; diff changes only ecdsa lock entry and workspace versions | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E2 | CVE scan | `RUSTSEC-2026-0675` is not reported | `cargo audit` or release CVE gate | no `ecdsa` violation | `cargo audit`: no vulnerabilities; only yanked-package warnings | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E3 | Version markers | Cargo, web package, client contract, and living status docs agree on `2.1.1` | `qr-governance check --all` | ok | `qr-governance check --all`: ok; version 2.1.1 across Cargo/web/contract/living docs | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E4 | Release records | Changelog `2.1.1`, release note, release index, and `v2.1.0` supersession are present | `qr-governance check --checker changes`/`releases`/`changelog` | ok | Changelog 2.1.1, v2.1.1 note, release index, and v2.1.0 withdrawal note present; `check --all` ok | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E5 | Full gate | Workspace gate and governance pass | `tools/gate.sh`; `qr-governance check --all` | pass | `tools/gate.sh`: gate passed full; `qr-governance check --all`: ok | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E6 | Main CI | CI is green for the `v2.1.1` release commit before tag push | GitHub CI run | success | GitHub CI run 49416387314 success on main 1303bbc3 | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E7 | Tag | Annotated `v2.1.1` tag targets the merged main commit | `git tag -n3 v2.1.1`; `git ls-remote --tags origin v2.1.1` | tag present | annotated tag v2.1.1 -> 1303bbc3700ec927ce8237b57263351f0d241e84 pushed to origin | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E8 | Release workflow | Release workflow publishes image, SBOM, and CVE report | GitHub release run | success; no fixable High | Release workflow run 49417910841 success; image sha256:006cdd67…; SBOM and CVE report attached; 0 Critical, 57 High, 50 Medium, 11 Low | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E9 | Evidence record | Release note, release index, plan, and AI log carry actual digest/hashes/results | follow-up docs PR and `gh release view` | complete | v2.1.1 release note Status Released with digest/SBOM/CVE hashes; release index commit updated; GitHub release verified | Pass | OpenCode sequential self-check | 2026-12-14 |  |
| E10 | Cleanup | Worktree and local/remote branch removed after merge | `qr-governance worktree check`; `git worktree list`; `git branch -a` | clean; branches gone | v2-1-1-ecdsa-cve worktree and local/remote branch removed; follow-up evidence branch cleaned after merge | Pass | OpenCode sequential self-check | 2026-12-14 |  |

## 8. Risks and recovery

- The dependency update changes `ecdsa` only; full gate and composed tier in
  release workflow cover the build and runtime contract.
- If the release workflow finds another fixable High, stop and report rather
  than add a new allowlist entry.
- Rollback is the previous published image `v2.0.7`; `v2.1.0` has no published
  image. No database migration or data change is involved.

## 9. Stop conditions

- A new allowlist decision or new dependency is required.
- A second fixable High or Critical appears in the release scan.
- Full gate or main CI fails outside this scope.
- The release workflow fails after the fix.
