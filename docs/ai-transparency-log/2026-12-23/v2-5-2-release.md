# v2.5.2 Release — AI Transparency Log

- Date: 2026-12-23 (UTC)
- Tool: OpenCode coding agent (AI-assisted)
- Plan: [`docs/execution-plans/2026-12-23/v2-5-2-release.md`](../../execution-plans/2026-12-23/v2-5-2-release.md)

## 1. Intent and boundary

Cut the superseding `v2.5.2` release under the human instruction `continue untul
no action remains` (2026-12-23 UTC) after `v2.5.1` release workflow run
`51424641695` passed the GLIBC fix, composed suite, staging push, and SBOM but
failed the CVE gate on unfixed High `CVE-2026-120664` in `libssl3t64` and
`openssl-provider-legacy`. `v2.5.2` removes the unused OpenSSL/apt packages from
the runtime image without adding allowlist waivers, preserves the `ubuntu-24.04`
release-binary pin, carries the same verified product scope, updates release
records/version alignment to `2.5.2`, verifies the gate/tag/workflow, records
supply-chain evidence, and cleans up. The immutable `v2.5.0` and `v2.5.1` tags
remain untouched and published no image or GitHub release.

## 2. Proposed versus implemented

- Proposed at creation: withdraw `v2.5.1`, purge unused OpenSSL/apt packages in
  `Dockerfile.release`, bump workspace/web/contract/generated/oracle to `2.5.2`,
  add release note/index/map/changelog/current markers, verify locally and in CI,
  merge release PR, tag `v2.5.2`, verify workflow/supply-chain evidence, clean up.
- Implemented on release branch: `v2.5.1` withdrawn/superseded; `Dockerfile.release` runtime purge added; workspace/web/contract/generated/oracle bumped to `2.5.2`; release note/index/map/changelog/living markers updated; contract generate/check, oracle test (8/8, hash `sha256:4f50edfd...`), release-note resolution, and `check --all` passed.

## 3. Verification and evidence

- `v2.5.1` tag workflow run `51424641695` failed at CVE gate:
  `CVE-2026-120664 libssl3t64 3.5.10-1~deb13u1` and
  `openssl-provider-legacy 3.5.10-1~deb13u1` unfixed High without allowlist;
  `critical=0 high=49 fixable_high=0 medium=38 low=9 allowlisted=47 violations=2`.
  Staging push/SBOM succeeded; release evidence upload/version image push/`/health`/release skipped.
- Security review (sequential same-agent, not independent): release binaries
  have no OpenSSL linkage; base runtime commands and entrypoint do not require
  `apt`, `libapt-pkg7.0`, `libssl3t64`, or `openssl-provider-legacy`. Local
  image build and package inspection verify the purge; no allowlist entry added.
- `tools/gate.sh` returned `gate passed: full` with worktree-local target: fmt, workspace clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance `check --all`, svelte-check 0 errors/0 warnings, 364 web tests passed, Vite build succeeded.
- CI, tag, release workflow, and released-evidence results are recorded in the closure addendum after they run.
