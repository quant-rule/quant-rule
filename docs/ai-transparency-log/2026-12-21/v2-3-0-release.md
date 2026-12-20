# v2.3.0 Release — AI Transparency Log

- Date: 2026-12-21 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214)
- Plan: [`docs/execution-plans/2026-12-21/v2-3-0-release.md`](../../execution-plans/2026-12-21/v2-3-0-release.md)

## 1. Intent and boundary

Prepare and cut the `v2.3.0` release from `main` at `d8586816` under the human
instruction `aproved proceed with the full implementation` (2026-12-21 UTC).
The work is release bookkeeping and version alignment only: bump the product
version, regenerate the client contract artifacts, move the unreleased changelog
entries into `2.3.0`, add the prepared release note and index entries, run the
full gate, merge the release PR, create the annotated tag, and record the
released supply-chain evidence. No model mathematics, claims, baselines,
strategy eligibility, or production deployments are changed.

## 2. Proposed versus implemented

- Proposed in the Plan-mode preflight: version bump across workspace, web
  package, client contract, generated hash/tables, and model-service oracle;
  changelog section; release note and index map; full gate; annotated tag from
  `main`; released-evidence follow-up; cleanup.
- Implemented: release records and version alignment completed in worktree
  `quant-rule--v2-3-0-release` on branch `chore/v2-3-0-release` and merged as PR
  #1759 at `b427d6e4`: workspace, web package, and client contract bumped to
  `2.3.0`; contract artifacts regenerated (`sha256:a39ce9ed…` contract hash);
  `CHANGELOG.md` moved `[Unreleased]` entries into `## [2.3.0] - 2026-12-21`;
  release note, release index map, living current-release statements, and
  assessment template updated; model-service oracle moved to
  `sha256:dd61ea54…`. Annotated tag `v2.3.0` was created on `main` at
  `b427d6e4`; release run `50696419018` succeeded. The release note and index
  were then updated with released evidence on branch
  `docs/v2-3-0-release-evidence`.

## 3. Verification and evidence

- Read-only preflight observed clean `main` at `d8586816`, no `v2.3.0` tag, and
  version `2.2.1` across `Cargo.toml`, `apps/web/package.json`, and
  `contracts/client-surface.json`.
- `cargo run -q -p quantrule-governance -- check --all` returned
  `governance check ok`; `qr-governance contract check` returned 104 commands,
  157 views, 49 errors; `qr-governance release note --tag v2.3.0` resolved
  `docs/releases/2026-12-21/v2.3.0.md`.
- `cargo test -q -p quantrule-model-service --test model the_full_ladder_is_stored_and_reused`
  passed after updating the version-string oracle.
- `tools/gate.sh` returned `gate passed: full` with worktree-local target:
  fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance
  check ok, svelte-check 0 errors/0 warnings, 336 web tests, and Vite build.
- PR #1759 CI run `50694598119` passed and merged as `b427d6e4`; main CI run
  `50695481583` passed on that commit.
- Release workflow run `50696419018` succeeded: tag gate, release binaries,
  browser/tooling and e2e/Firefox, CLI Linux/Windows, image contract and
  no-Python checks, composed tier on the local image, SBOM, CVE gate (0 Critical,
  47 High, 38 Medium, 9 Low), verified image digest (`sha256:c0296ddc…`), `/health`
  digest check, and published release record. SBOM sha256 `ed2d765f…` and CVE
  report sha256 `d473f3f3…` were recorded in the release note.

## 4. Learning

- The release checker resolves the current tag through the map in
  `docs/releases/README.md`; the note, changelog section date, current-tag map,
  and living `current-release` statements must move together.
- The model-service test oracle is sensitive to the workspace version string,
  so its expected hash must be regenerated deliberately after the bump.
- The ELPM production integration and ten-premise campaign evidence were already
  merged and verified on 2026-12-20; this release records them without reopening
  claim or baseline acceptance.
