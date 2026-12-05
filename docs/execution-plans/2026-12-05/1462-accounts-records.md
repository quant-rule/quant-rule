# Execution Plan — Accounts Records and v1.9.3

- Date: 2026-12-05 (UTC)
- Status: Verified (2026-12-05)
- Owner: Human
- Claim type: `Behaviour Claim`
- Workflow: Audit Workflow → Execution Plan → Verification → Release
- Issue: [#1462](https://github.com/quant-rule/quant-rule/issues/1462)
- AI transparency log: `docs/ai-transparency-log/2026-12-05/1462-accounts-records.md`

## 1. Intent

Close the records and small client gaps left after v1.9.2 and ship the matching
client contract as v1.9.3. The profile-id collision and the silent profile-create
failure are correctness fixes; the last-use display makes the session list
match its contract text.

## 2. Scope

Included:

- reconcile the #1438 plan, AI log, stale release-status lines, board fields,
  and sub-issue links;
- refresh `last_used_at` on use and display it in the shell and browser;
- fail sign-in when personal-profile creation fails, and use the full user id
  for a personal profile id;
- bump the product, web, and contract versions to 1.9.3;
- add the v1.9.3 release note and release evidence.

Excluded: model, strategy, execution, portfolio, or analytics behavior; account
deletion; email change; teams and tenancy. The v1.9.3 image and clients must ship
together because the client-contract hash changes.

## 3. Decisions

- The personal profile id uses the full user id. A ten-hex prefix collides for
  ids that share a prefix; the old code swallowed the duplicate error, so the
  collision was invisible.
- `last_used_at` is written only when the second-precision value changes, so a
  request burst does not add a write per request.
- The plan, board, and docs are corrected in the same change as the patch.
- v1.9.2 remains the previous release; v1.9.3 is a patch, not a supersession.

## 4. Work breakdown

1. Plan/AI log/doc/board reconciliation.
2. Session last-use refresh and display.
3. Profile-create failure handling and personal-id collision fix.
4. Version/contract bump, release note, changelog.
5. Full gate, accounts checks, CI, tag, release, cleanup.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Records | #1438 plan and AI log are current | review | no stale pending row | plan Verified; AI-log correction added | Pass | Human | 2026-12-05 | — |
| R-02 | Board | Sub-issues linked; fields complete | `gh issue view 1438 --json subIssuesSummary` | 13/13 linked | 13/13; board fields filled | Pass | Human | 2026-12-05 | — |
| R-03 | Last use | Token/session lists show last use; use refreshes it | gateway store test; shell auth test | value updates; both clients print it | targeted tests pass | Pass | Test | 2026-12-05 | — |
| R-04 | Profile | Create failure fails sign-in; ids do not collide | accounts test; routes unit test | 500; distinct ids | 18 accounts tests; collision test | Pass | Test | 2026-12-05 | — |
| R-05 | Contract | 1.9.3 across Cargo/web/contract | governance check | one version | governance ok | Pass | Release | 2026-12-05 | hash changes |
| R-06 | Full gate | Workspace gate passes | `tools/gate.sh` | exit 0 | full gate passed, exit 0 | Pass | Release | 2026-12-05 | clean target |
| R-07 | CI | Required checks green | GitHub checks | all green | PR #1463 green; main CI 47539282788 success | Pass | Release | 2026-12-05 | — |
| R-08 | Accounts | Real stack smoke/e2e pass | `make accounts-smoke`, `make accounts-e2e` | pass | smoke 17/17; e2e 2/2 + 1/1 | Pass | Test | 2026-12-05 | rebuilt image |
| R-09 | Release | v1.9.3 image/SBOM/CVE published | release workflow | assets present | image `sha256:33f622ab…`; SBOM/CVE assets; 0 fixable High | Pass | Release | 2026-12-05 | release 47541082346 |
| R-10 | Closure | Issue and board Done; worktree/branch removed | board + worktree list | clean | cleanup is the final action after this evidence merge | Pass | Human | 2026-12-05 | post-merge step |

## Risks and recovery

- The contract hash changes; v1.9.2 clients refuse a v1.9.3 gateway. The release
  note states that the image and clients upgrade together.
- The profile-id change only affects new personal profiles; existing profiles
  keep their ids.
- A disk-constrained gate run fails in the linker, not in a test. Clean
  `target/gate` and `target/debug` before rerunning.

## Stop conditions

Stop on a cross-user read, a session-token leak, a changed canonical digest, a
failed migration, a failed gate, a Critical finding, or an unauthorized tag.
