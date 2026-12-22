# v2.4.1 Release — AI Transparency Log

- Date: 2026-12-22 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214)
- Plan: [`docs/execution-plans/2026-12-22/v2-4-1-release.md`](../../execution-plans/2026-12-22/v2-4-1-release.md)

## 1. Intent and boundary

Prepare and cut the `v2.4.1` superseding release after the `v2.4.0` tag's
release workflow failed, under the human instruction `aproved proceed`
(2026-12-22 UTC) authorizing the `v2.4.1` superseding release. The work fixes
two deterministic release-workflow defects, updates release records and version
alignment, runs verification, merges the release PR, tags from `main`, records
supply-chain evidence, and cleans up. No model/strategy hypothesis, claim,
baseline, validation access, or production deployment is added.

## 2. Proposed versus implemented

- Proposed in the release plan: repair the Windows CRLF fixture comparison and
  the raw-curl client contract header handling; update regression checks and
  docs; withdraw `v2.4.0`; add `v2.4.1` record and version alignment; full gate;
  release PR; annotated tag; release workflow; evidence and cleanup.
- Implemented so far: normalized expected Markdown fixture line endings in
  `crates/quantrule-shell/tests/cases/run.rs`; added generated
  `X-QuantRule-Client-Contract` headers to `tools/verify.sh` and raw-curl
  tooling (`tools/accounts/seed.sh`, `tools/accounts/smoke.sh`,
  `tools/remote.sh`, `tools/test_backup.sh`, `deploy/v3/chaos/lib.sh`);
  updated README/security curl examples and `tools/test_verify.sh`; bumped
  versions/contract artifacts/oracle to `2.4.1`; marked `v2.4.0` withdrawn;
  added `v2.4.1` release note, changelog, index/map, plan, and living
  current-release statements.

## 3. Verification and evidence

- Preflight: `v2.4.0` release workflow `51022199179` failed the Windows CLI
  test on CRLF fixture line endings and the composed tier on missing
  `X-QuantRule-Client-Contract` header; no image or GitHub release was created.
- Contract generator rewrote generated tables/hash/parity fixture; contract
  hash moved to
  `sha256:9b3238d3b37c10a243944dfa8b446a81bd7f6872571927fd860a173b8ab91a9b`;
  `contract check` returned 104 commands, 158 views, 50 errors.
- Model-service oracle focused test passed with
  `sha256:bf5b4fcad75dc38e2aeb4d296b70c0f39e00acd69a1b16292a32b957d13b3906`.
- Shell test `run_export_prints_markdown_and_csv_from_the_published_report`
  passed with CRLF normalization; `./tools/test_verify.sh` returned
  `verify self-test ok` and asserted the generated contract header; all
  modified shell scripts passed `bash -n`.
- `qr-governance check --all` returned `governance check ok`, and
  `qr-governance release note --tag v2.4.1` resolved
  `docs/releases/2026-12-22/v2.4.1.md`; release index 325 lines.
- `tools/gate.sh` returned `gate passed: full` with worktree-local target:
  fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance
  check ok, svelte-check 0 errors/0 warnings, 353 web tests, and Vite build.
- CI, tag, release workflow, and released-evidence results are recorded below
  after they run.

## 4. Learning

- The release workflow builds each tool as the tag commit; a fix must be in
  the release commit, and a published tag is superseded rather than moved.
- The shared Markdown fixture check must normalize checkout line endings; the
  shell output itself remains deterministic LF.
- The gateway contract gate also applies to raw-curl verification and tooling
  scripts, so shell tools read the generated contract hash instead of assuming
  only the shell/browser clients carry it.
