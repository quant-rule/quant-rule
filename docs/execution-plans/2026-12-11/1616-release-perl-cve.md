# Release Perl-Base CVE Closure

- Date: 2026-12-11 (UTC)
- Status: Approved
- Claim type: Behaviour Claim
- Scope: complete the v2.0.3 release by accepting the remaining unfixed Debian
  `perl-base` CVE in the release allowlist; release the closure as `v2.0.4`
- AI log: [`docs/ai-transparency-log/2026-12-11/1616-release-perl-cve.md`](../../ai-transparency-log/2026-12-11/1616-release-perl-cve.md)
- Workflow: [Release & Operations](../../workflows/release-operations.md)
- Records: issue #1616; release `v2.0.4`

## 1. Intent

The v2.0.3 release workflow passed the lettre and libc checks but failed on one
remaining unfixed High: `CVE-2026-148636` in `perl-base 5.40.1-6+deb13u1`. The
human instruction "fix everything now" authorizes this release closure.

## 2. Current state

- v2.0.3 is tagged at `42c9448e`; its release workflow failed at the CVE gate
  with `high=57 fixable_high=0 allowlisted=56 violations=1`.
- The only violation is `CVE-2026-148636` in `perl-base`.
- Debian trixie publishes no fixed candidate for this version.

## 3. Scope

Included:

- Add the `perl-base` allowlist entry with owner, expiry `2027-02-28`, and
  ticket #1616.
- Add the v2.0.4 version markers, changelog, release note, and release index.
- Run the full gate, web checks, and audit; rerun the release workflow.

Excluded:

- No dependency, model, strategy, execution, portfolio, or analytics change.
- No base digest change; no fixed perl-base candidate exists.

## 4. Assumptions and uncertainty

- The allowlist is the only remaining gate input for this image.
- Debian will publish a fixed perl-base package before the expiry; the next base
  refresh re-reviews the entry.

## 5. Decisions

| ID | Decision | Result |
|---|---|---|
| D1 | Allowlist the one unfixed perl-base CVE with an expiry and ticket | Approved by the fix instruction; residual risk recorded |
| D2 | Release as `v2.0.4`; v2.0.3 remains immutable | Approved |
| D3 | No base digest change until Debian publishes a fixed candidate | Approved |

## 6. Acceptance criteria

- The allowlist validates and has no expired entry.
- The full gate and web checks pass.
- The release workflow publishes the image, SBOM, and CVE report for `v2.0.4`.

## 7. Work breakdown

1. Create the issue, worktree, plan, and AI log.
2. Add the perl-base allowlist entry.
3. Add the v2.0.4 records and version markers.
4. Run the gate, web checks, audit, and allowlist validation.
5. Commit, push, PR, merge, tag `v2.0.4`, and run the release workflow.
6. Verify the release assets, close the board item, and clean the worktrees.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| E1 | Allowlist | The perl entry validates and is not expired | `jq` structure and expiry check | 79 valid entries | 79 valid entries | Pass | AI sequential | 2026-12-11 | — |
| E2 | Full gate | Workspace gate and governance pass | `tools/gate.sh`; `qr-governance check --all` | Pass | `gate passed: full`; governance ok | Pass | AI sequential | 2026-12-11 | — |
| E3 | Web | Check, unit, and e2e pass | `bun run check`; `bun test`; `bun run e2e` | Pass | 0 errors; 311 pass; 179 pass, 1 skipped | Pass | AI sequential | 2026-12-11 | Contract version changed |
| E4 | Release | The release workflow publishes image, SBOM, and CVE report | Release workflow for `v2.0.4` | Success | run `48779473358` success; image `sha256:169bbd4c…`; SBOM and CVE report attached | Pass | AI sequential | 2026-12-11 | — |

## 8. Risks and recovery

- The perl-base advisory is unfixed in the current base; the allowlist records
  the accepted residual risk until `2027-02-28`.
- Rollback is v2.0.3; no migration is involved.

## 9. Stop conditions

- The allowlist is rejected or the expiry is invalid.
- The release workflow fails for a reason outside this scope.
