# AI Transparency Log — #1462 Accounts Records and v1.9.3

- Date: 2026-12-05 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: #1462
- Execution plan: `docs/execution-plans/2026-12-05/1462-accounts-records.md`

## Intent and boundary

The human approved closing the residual accounts recordkeeping gaps and shipping
the matching v1.9.3 patch. AI performed the code, tests, records, release
preparation, and verification. The tag and final release remain human-gated.

## Implemented

- Reconciled the #1438 plan, AI log, stale release-status lines, board fields,
  and the 13 parent/sub-issue links.
- `last_used_at` refreshes on use at most once per second; the shell and Account
  screen show it.
- Personal-profile creation errors now fail sign-in; personal profile ids use
  the full user id. The old ten-hex prefix collided for ids sharing a prefix,
  and the previous error swallowing hid it.
- Version, contract, model oracle, changelog, release note, and release index
  move to 1.9.3.

## Verification and evidence

- Gateway accounts tests: 18 passed, including the profile-create failure and
  route matrix.
- Gateway auth unit tests: 17 passed, including session last-use refresh and
  personal-id collision.
- Shell auth tests: 3 passed, including last-use output.
- Web: 274 unit tests, 124 fixture e2e, 2 auth e2e passed; type check clean.
- Governance check: ok.
- Full gate: passed on the clean target. The first attempt failed in the linker
  with `No space left on device`; cleaning `target/gate` and `target/debug`
  removed the stale artifacts.
- Accounts stack (rebuilt 1.9.3 image): smoke 17/17; fixture auth e2e 2/2; live
  Alice/Bob e2e 1/1.
- Composed tier: product 1.9.3; v4 digest `sha256:d15bc64f…`, v5 digest
  `sha256:312e5ab0…`.

## Learning

The swallowed profile-create error was hiding a collision, not just a transient
failure. The ten-hex personal id prefix is not unique for sequential or
timestamp-prefixed ids; the full user id fits the 64-character profile limit and
is unique. The fix needs both the error propagation and the id change, otherwise
the failure returns as a 500.

The client contract text changed, so the contract hash changed. A patch release
is required; merging without a release would leave deployed v1.9.2 clients
unable to connect to the new gateway.

## Release

- v1.9.3 was tagged from `2185dfd4` and released on 2026-12-05.
- Image `sha256:33f622ab8ae3e6e80c7947bd9860dc468a6c0e247e8288d5688e412973d588ef`.
- SBOM `65f9e0ee682c297ff05d32bcf76c95e0d78a9e5ce98cf9f55362ab2a4df21458`.
- CVE report `26cc8cd32d6f633f92453403c17698a24860665dbaa63b47ba4773b6eaeebd93`;
  0 Critical, 54 High (all allowlisted), 0 fixable High, 0 violations.
- Main CI 47539282788 and release 47541082346 passed; the pre-tag snapshot
  47540049884 also passed.

## Follow-up

The worktree and branch cleanup and the final board transition remain.
