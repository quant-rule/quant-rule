# AI Transparency Log — Client Contract v2 and Generator

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1360 (client contract v2 and deterministic generator)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)

## Intent and boundary

Build the single client contract and the deterministic generator that both
clients consume. The contract covers the 67 registered commands, their options,
positionals, defaults, operations, response views, errors, actions, browser
bindings, help topics, and the two approved presentation-only entries. The
generator emits the Rust shell table, the TypeScript contract, the legacy
surface projection, the API contract hash, and the generated command tables in
README, the architecture document, and the manual.

No client screen was migrated in this work item; #1361 and #1362/#1363 consume
the generated artifacts. No command name, meaning, or route changed.

## Verification and evidence

- `cargo run -p quantrule-governance -- contract check` — `contract ok: 67 commands, 79 views, 37 errors`.
- `cargo run -p quantrule-governance -- contract generate --write` — writes the seven artifacts deterministically.
- `cargo test -p quantrule-governance` — 176 unit tests and all integration tests passed, including the contract mutation tests.
- `cargo test -p quantrule-shell` — all test binaries passed; the generated legacy surface still matches the shell help registry.
- `cargo clippy -p quantrule-governance --all-targets -- -D warnings` — clean.
- `cargo fmt --all -- --check` — clean.
- `rustc --edition 2021 --crate-type lib` on the generated Rust table — compiles standalone.
- `cd apps/web && bun run check` — 0 errors, 0 warnings.
- Merged `origin/main` after #1358, #1359, and the #1363 gap slice; the contract now carries `verdict`, simulation counts/created_at, research-comparison identity, version contracts, the signal limit default 50, neutral quality, arbitrary unmark, and the 50-row/history defaults.

## Learning, including rejected or corrected suggestions

- The contract is the source; the generated Rust and TypeScript are projections.
  A hand-written second field list or a second route table would recreate the
  original problem, so the generator owns both.
- The first cut uses explicit contract field specs plus fixture coverage instead
  of deriving every field through `schemars`. The ADR records `schemars` as an
  approved option if the fixture coverage proves insufficient; the generator's
  view/field validation and the conformance corpus are the current gate.
- The contract hash is computed over the canonical contract JSON and emitted to
  the API, shell, and web. It is not computed over the generated files that
  embed it, so there is no cycle.
- The generated Rust table is not wired into `help.rs` yet; #1361 replaces the
  hand-written registry and parser option sets. The generated TypeScript is not
  imported by screens yet; #1362/#1363 consume it.
- `HistoryRow` deliberately carries no `allowed_actions` yet; the history rows
  are projections of the summary records, which do carry them after #1364. D2
  will bind the row actions from the summary view rather than duplicate a
  predicate.

## Gate corrections during finish

- The generated Rust table is a deterministic data artifact, not a hand-maintained module. The
  file-size checker now exempts a file that starts with the exact generator header and still fails
  a hand-written file over 1,000 lines; the exemption has its own test. The validator was split
  into `validate/mod.rs` and `validate/reference.rs` to stay under the hand-written limit.
- The generated legacy surface emits `routes: ["local"]` only for `help`; a `LOCAL` dry-run step in
  `history archive`/`history erase` is not a legacy route and is omitted.
- `qr-governance check --all`, the contract check, the governance/shell/API tests, clippy, the web
  check, rustfmt, and the standalone generated-Rust compile all pass after these corrections.
