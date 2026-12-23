# v2.5.1 Release — AI Transparency Log

- Date: 2026-12-23 (UTC)
- Tool: OpenCode coding agent (AI-assisted)
- Plan: [`docs/execution-plans/2026-12-23/v2-5-1-release.md`](../../execution-plans/2026-12-23/v2-5-1-release.md)

## 1. Intent and boundary

Cut the superseding `v2.5.1` release under the human instruction `aproved proceeed`
(2026-12-23 UTC) after `v2.5.0` release workflow runs `51409140916` and
`51410657585` both failed the composed suite. The immutable `v2.5.0` tag remains
untouched; it published no image or GitHub release. The work repairs the release
build runtime compatibility by pinning the release-binary CI build to
`ubuntu-24.04`, carries the same verified product scope, updates release records
and version alignment to `2.5.1`, verifies the gate/tag/workflow, records
supply-chain evidence, and cleans up. No model, strategy, evaluator, claim,
baseline, data, or production-deployment change is added.

## 2. Proposed versus implemented

- Proposed at creation: withdraw `v2.5.0`, pin `release-binaries` to
  `ubuntu-24.04`, bump workspace/web/contract/generated/oracle versions to
  `2.5.1`, add release note/index/map/changelog/current markers, verify locally
  and in CI, merge release PR, tag `v2.5.1`, verify workflow and supply-chain
  evidence, and clean up.
- Implemented on the release branch: `v2.5.0` note/plan/AI log marked withdrawn/superseded; `.github/workflows/ci.yml` `release-binaries` pinned to `ubuntu-24.04`; workspace/web/contract/generated artifacts/oracle bumped to `2.5.1`; release note/index/map/changelog/living markers updated; contract generation, oracle test (8/8, hash `sha256:0859ae97...`), release-note resolution, and `check --all` passed.

## 3. Verification and evidence

- Failure diagnosis: both `v2.5.0` workflow runs passed gate/CLI/browser/image
  contract checks, then failed the composed suite at `simulation-migrate` exit 1.
  Local reproduction from main CI release-binaries artifact `51407294305`
  (`release-binaries-3e0ff417...`) showed
  `qr-simulation: /lib/x86_64-linux-gnu/libm.so.6: version 'GLIBC_2.43' not found
  (required by qr-simulation)`; runtime base `debian:trixie-slim` has GLIBC
  2.41. Release workflow runs stopped before staging push/SBOM/CVE/image/release.
- `tools/gate.sh` returned `gate passed: full` with worktree-local target: fmt, workspace clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance `check --all`, svelte-check 0 errors/0 warnings, 364 web tests passed, Vite build succeeded.
- CI, tag, release workflow, and released-evidence results are recorded in the closure addendum after they run.

## Supersession — 2026-12-23

- PR #1834 merged to `origin/main` as `83d24cc6`; full gate/PR CI/main CI rerun passed; release binaries downloaded from `51420001429` had max GLIBC_2.38 (runtime provides 2.41).
- Release workflow run `51424641695` passed Gate, CLI Linux/Windows, browser/tooling, image contract, composed suite, staging push, and SBOM, then failed the CVE gate with `CVE-2026-120664` unfixed High in `libssl3t64` and `openssl-provider-legacy` (`critical=0 high=49 fixable_high=0 violations=2`, no allowlist waiver). No version image or GitHub release was published.
- Immutable tag retained; note marked `Withdrawn; superseded by v2.5.2`. `v2.5.2` removes unused apt/OpenSSL packages from the runtime image.
