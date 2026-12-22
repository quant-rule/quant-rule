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
- PR #1823 opened with green CI run `51068944107`, merged as
  `fa88bd505fd9e4e35a96ede9f2ab252f890afbe1`; main CI run `51071106726` passed.
- Annotated tag `v2.4.1` was created on `fa88bd50`; release workflow run
  `51072985819` succeeded: tag gate, CLI Linux/Windows (Windows Markdown test
  passed), browser/tooling including e2e/Firefox, image contract/no-Python,
  composed tier on the local image, SBOM, CVE gate (0 Critical, 47 High, 38
  Medium, 9 Low), verified image digest and `/health` digest check, and GitHub
  release record. Image digest
  `sha256:2257bcd5f4e896bae49fff25dfa86f7ec76b0809764827e5302658fd38681b6e`;
  SBOM sha256
  `8d3a7253452b0eba9038508533915ddd3266f711d8fe76ecd472f6cc61f4b8de`;
  CVE report sha256
  `db3483b198beeb5a6dd73ff5ed419faa2607cabc5c3543c4b38b197a678a8b81`.
- The release note and index were updated with the released evidence; the
  `v2.4.0` worktree/branch were removed and `v2.4.1` cleanup follows the
  evidence merge.

## 4. Learning

- The release workflow builds each tool as the tag commit; a fix must be in
  the release commit, and a published tag is superseded rather than moved.
- The shared Markdown fixture check must normalize checkout line endings; the
  shell output itself remains deterministic LF.
- The gateway contract gate also applies to raw-curl verification and tooling
  scripts, so shell tools read the generated contract hash instead of assuming
  only the shell/browser clients carry it.
