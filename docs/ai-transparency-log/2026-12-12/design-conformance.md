# AI Transparency Log — Design Conformance — 2026-12-12

- Date: 2026-12-12 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1017)
- Work item: cross-interface design conformance
- Plan: [`docs/execution-plans/2026-12-12/design-conformance.md`](../../execution-plans/2026-12-12/design-conformance.md)
- Baseline: `7678c970`

## Intent and boundary

The human approved the conformance programme after a read-only gap audit. The
work is limited to the design contract, command metadata, GUI previews, shared
token vocabulary, the CLI overview strip, the structural parity checker, and the
representative feature sweep. It does not change model, strategy, execution,
portfolio, analytics, API, or data behavior.

## Work performed

- Added the approved deviations and per-feature conformance unit to
  `docs/design.md`.
- Added `effect` and `preview` to all 101 commands, the contract validator, the
  generated Rust/TypeScript artifacts, shell help text and JSON, and the browser
  Help table. `preview` is `none`, `form`, or `confirmation`.
- Added the pure `commandPreview` builder and `CommandPreview.svelte`, with unit
  tests. Integrated previews into the generated `OptionForm` and the custom
  dataset, config upload, run annotation, research create/decide/archive/erase,
  simulation, profile, account, pack, history, stage confirmation, and login
  paths.
- Added `contracts/design-tokens.json` and the `design-tokens` governance checker
  with fixture tests.
- Added the `design-conformance` governance checker: effect and preview
  classification, panel guide, browser component, example, docs, and a rendered
  preview surface for a form or confirmation, with eight fixture tests.
- Added the `overview` navigation strip and its ASCII/width test.
- Added e2e assertions for config upload, run annotation, login and verify,
  account notifications, stage cancel and delete, pack freeze and retire,
  research archive and erase, and simulation unmark previews.
- Updated the design contract, changelog, manual, plan, and this log.
- Regenerated the affected visual snapshots and the help fixtures.

## Verification and evidence

- `cargo test -p quantrule-governance`: 243 tests pass, including the contract
  and design-conformance fixtures.
- `cargo test -p quantrule-shell`: 96 unit tests and every integration suite
  pass.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 330 pass, 0 fail.
- `cd apps/web && bun run e2e`: 181 pass, 1 skipped; the 32 snapshots pass.
- `cargo run --quiet -p quantrule-governance -- check --all`: pass.
- `tools/gate.sh`: `gate passed: full` with the worktree-local
  `CARGO_TARGET_DIR=target/gate`.
- PR [#1632](https://github.com/quant-rule/quant-rule/pull/1632) opened with the
  verification table; plan_and_check, rust, web, web-e2e, web-cross-browser, and
  Gate pass.

## Learning

- The adapted `docs/design.md` is the working contract; the original brief is an
  input, not a second authority.
- Effect classification is a domain decision, not an HTTP-method inference:
  `research validate` and `simulation exit-lab` are read-only POSTs, and
  `profile use` changes local profile state after a GET. The validator allows
  read-only POSTs and does not force a mutation to be a non-GET when the command
  is a local selection.
- Command previews need context the generic form does not own: the run submit
  form needs the selected data/config, and the research form needs the structured
  criteria placeholder. `OptionForm` now accepts extra preview values.
- The governance checker change forces the full gate; the design-token checker is
  deliberately role-based, not an RGB-to-ANSI comparison.
- The CLI strip is useful on `overview` but would be noise on every command; the
  breadcrumb remains the per-command location.
- The preview classification is explicit because one-click actions (run email,
  run cancel, simulation check) have no form or confirmation to preview. A
  `form` or `confirmation` command must still show the equivalent command; a
  `none` command remains discoverable through Help and the command palette.
- The design-conformance checker proves the structural field and a preview
  surface exists in the component tree. It does not prove every control passes
  the right command; the e2e tests cover representative paths, and no claim is
  made of a 101-command manual audit.
- The research archive now uses the same confirmation and preview as the
  History screen, so `history archive` keeps one interaction pattern across the
  two surfaces that reach it.

## Proposed versus implemented

Proposed: the phases in the plan. Implemented: authority/deviations, effects and
preview classification, generated previews, token vocabulary and checker, CLI
overview strip, structural design-conformance checker, and the representative
feature sweep. The checker is structural, not a visual or research audit.
