# v2.4.0 Release — AI Transparency Log

- Date: 2026-12-22 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214)
- Plan: [`docs/execution-plans/2026-12-22/v2-4-0-release.md`](../../execution-plans/2026-12-22/v2-4-0-release.md)

## 1. Intent and boundary

Prepare and cut the `v2.4.0` release from `main` at `f2eb1f49` under the human
instruction `make everything done then tag is as v2.4.0` (2026-12-22 UTC). The
work is release bookkeeping and version alignment only: close the last board
item to `Done`, bump the product version, regenerate the client contract
artifacts, move the unreleased changelog entries into `2.4.0`, add the prepared
release note and index entries, run the full gate, merge the release PR, create
the annotated tag, and record the released supply-chain evidence. No new model
or strategy claim, baseline, hypothesis, or production deployment is added.

## 2. Proposed versus implemented

- Proposed in the release plan: board closure for #1804, version bump across
  workspace, web package, client contract, generated hash/tables, and
  model-service oracle; changelog section; release note and index map; full
  gate; annotated tag from `main`; released-evidence follow-up; cleanup.
- Implemented so far: moved the only non-Done Project item #1804 to `Done`
  (issue already closed with 4/4 sub-issues complete); created the release
  worktree and branch; updated versions and regenerated contract artifacts;
  moved `CHANGELOG.md` into `## [2.4.0] - 2026-12-22`; added the prepared
  release note and release index entries; updated living current-release
  statements and the assessment template release example; updated the
  model-service version-string oracle.

## 3. Verification and evidence

- Preflight: clean `main` at `f2eb1f49`, no `v2.4.0` tag, versions `2.3.0` in
  `Cargo.toml`, `apps/web/package.json`, and `contracts/client-surface.json`;
  Board item #1804 was `In Progress` while the issue was `CLOSED` with all four
  sub-issues completed. After the GraphQL field update the project item list
  returned no item with status other than `Done`.
- Contract generator rewrote the generated tables, hash, and parity fixture;
  contract hash moved to
  `sha256:17e4303d58dd2695e8b5c914faf718c26b77fa92207f1d6f163b1e41af0129cb`;
  `contract check` returned 104 commands, 158 views, 50 errors.
- Model-service oracle focused test
  `cargo test -q -p quantrule-model-service --test model the_full_ladder_is_stored_and_reused`
  passed with hash
  `sha256:e9b889011fe0d01fcc745cf650cfd2ee0baeea1cb139eead3dceb76d4798e6ec`.
- `qr-governance check --all` returned `governance check ok`, and
  `qr-governance release note --tag v2.4.0` resolved
  `docs/releases/2026-12-22/v2.4.0.md`; `docs/releases/README.md` is 329 lines
  within the 330-line cap.
- `tools/gate.sh` returned `gate passed: full` with worktree-local target:
  fmt, clippy `-D warnings`, workspace tests, rustdoc `-D warnings`, governance
  check ok, svelte-check 0 errors/0 warnings, 353 web tests, and Vite build.
- CI, tag, release workflow, and released-evidence results are recorded below
  after they run.

## 4. Learning

- The release checker resolves the current tag through the map in
  `docs/releases/README.md`; the note, changelog section date, current-tag map,
  and living current-release statements must move together.
- The model-service test oracle is sensitive to the workspace version string,
  so its expected hash must be regenerated deliberately after the bump.
- The release includes the already-merged choppiness contract restoration
  (`AUD-2026-12-22-01`) and migrations `0043`–`0044`; no new claim or baseline
  is accepted by the release.

## 5. Outcome and supersession

- PR #1822 was merged as `3680a953310901178977d3afde5fbaac07e03be7`; main CI
  passed on that commit; annotated tag `v2.4.0` was created and pushed.
- Release workflow run `51022199179` failed: the Windows CLI test
  `run_export_prints_markdown_and_csv_from_the_published_report` compared the
  shell's LF Markdown output against a CRLF checkout fixture, and the composed
  tier failed because `tools/verify.sh` uploaded a config without the required
  `X-QuantRule-Client-Contract` header (`409 client.contract_mismatch`). The
  image job stopped before pushing an image or publishing a GitHub release.
- The immutable `v2.4.0` tag is retained, the release note is marked Withdrawn,
  and `v2.4.1` supersedes it with the fixture/tooling fixes.
