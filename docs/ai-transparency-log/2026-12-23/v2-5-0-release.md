# v2.5.0 Release — AI Transparency Log

- Date: 2026-12-23 (UTC)
- Tool: OpenCode coding agent (AI-assisted)
- Plan: [`docs/execution-plans/2026-12-23/v2-5-0-release.md`](../../execution-plans/2026-12-23/v2-5-0-release.md)

## 1. Intent and boundary

Prepare and cut the next minor release `v2.5.0` from `main` under the human
instruction `aproved proceed then if everyhgreen tag it as the next minor
release` (2026-12-23 UTC), after the assessment-closure plan and citation
normalization were merged in PR #1832. The release records the changes already
merged since `v2.4.1`; it adds no model, strategy, claim, baseline, data, or
runtime behavior beyond those merged changes, does not deploy, and does not
move or reuse any published tag.

## 2. Proposed versus implemented

- Proposed at plan creation: bump the workspace/web/contract/generated/oracle
  versions to `2.5.0`, move the changelog `Unreleased` section to
  `## [2.5.0] - 2026-12-23`, add the release note/index/map and living
  current-release statements, update the plan/AI log, verify locally and in CI,
  merge the release PR, tag `v2.5.0` from `main`, verify the Release workflow,
  record supply-chain evidence, and clean up.
- Implemented on the release branch: version bump to `2.5.0` across Cargo/web/contract/generated artifacts and model-service oracle; `Cargo.lock` updated; `CHANGELOG.md` moved to `## [2.5.0] - 2026-12-23`; release note added; release-index table/map/current release statements updated; living current-release markers updated across architecture, config, manual, tutorials, workflows template, `AGENTS.md`, and `README.md`; local contract/tests/gate verification recorded below.

## 3. Verification and evidence

- `contract generate --write` updated generated shell/web contract artifacts, parity fixture, README, command-surface/manual references, and contract hash `sha256:7c5e4abe44184d4c08f7c6bc20fb1cabd6cb33e3d3726b1c2196cfed4668033a`; `contract check` reported 111 commands, 161 views, 50 errors.
- Focused model-service oracle test passed 8/8 after updating the version-string oracle to `sha256:864769c030c3da5babeb6fff2b8fa23eca4074745066e5a7911068901dfd3ccb`; bytes remain 67,583.
- `qr-governance release note --tag v2.5.0` resolved `docs/releases/2026-12-23/v2.5.0.md`; `qr-governance check --all` and `--checker current-release` returned `governance check ok`; `cargo fmt --all -- --check` and `git diff --check` clean.
- `tools/gate.sh` returned `gate passed: full` with worktree-local target: fmt, workspace clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance `check --all`, svelte-check 0 errors/0 warnings, 364 web tests passed, Vite build succeeded.
- CI, tag, release workflow, and released-evidence results are recorded in the closure addendum after they run.

## Supersession — 2026-12-23

- Release workflow runs `51409140916` (tag push) and `51410657585` (manual recovery dispatch) both failed after the image build and contract checks at the composed suite: `simulation-migrate` exited 1. Local reproduction from the main CI release-binary artifact showed `qr-simulation: /lib/x86_64-linux-gnu/libm.so.6: version 'GLIBC_2.43' not found (required by qr-simulation)`; the pinned Debian trixie-slim runtime provides GLIBC 2.41. No staging push, SBOM, CVE gate, version image, or GitHub release was produced.
- The immutable `v2.5.0` tag on `3e0ff417` is retained; the release note is withdrawn; `v2.5.1` supersedes it with the release-binary CI job pinned to `ubuntu-24.04`.
