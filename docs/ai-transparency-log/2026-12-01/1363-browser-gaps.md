# AI Transparency Log — Browser Screens and Gap Closure

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1363 (first web-only slice; the generated-contract migration is a later slice)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)
- Audit: `AUD-2026-11-29-48`

## Intent and boundary

Close the eight observed browser/CLI differences in `apps/web` without changing
a command name, meaning, route, service, contract, generated file, or Rust
crate. The slice adds the simulation check verdict, run `created_at` and counts,
research comparison ids and digests, the version contract table, the signal
list limit, an explicit neutral mark, deletion of a server-loaded human mark,
and the shell's list defaults. Fields touched for the later conformance corpus
carry additive `data-field`/`data-value` markup; the old parity tests and
fixtures are retained for #1365.

## Verification and evidence

- `cd apps/web && bun run check` — 0 errors, 0 warnings.
- `cd apps/web && bun test` — 202 passed, 0 failed, 2010 expectations.
- `cd apps/web && bun run build` — 208 modules transformed; build passed.
- `cd apps/web && bun run e2e` — 78 passed, 0 failed (Chromium).
- The first E2E run exposed a regression in the quick-mark status text: the
  refactor used the title-cased display label where the existing test pins the
  lowercase quick-class label. The status string now keeps the quick-class
  label and uses the title-cased label only for the explicit form; the focused
  test and the full suite then passed.
- No Rust gate was run: the change is web-only, as the work item instructs.

## Learning, including rejected or corrected suggestions

- The check `verdict` is a top-level word, not a boolean qualifier of `passed`.
  Styling treats `underpowered` as a warning and only `no_pattern` as red; the
  `passed` boolean stays visible beside it.
- Deleting a loaded human mark re-reads the marks and the run instead of only
  splicing the client list, so the row and the run counts agree with the server.
- The chart's session undo remains unchanged; the marks table is the path for
  any mark the server returned, and oracle marks never show Delete.
- The history limit control is shown on the stage tab because the shell accepts
  `--limit` there; the archive filter remains hidden because a stage cannot be
  archived.
