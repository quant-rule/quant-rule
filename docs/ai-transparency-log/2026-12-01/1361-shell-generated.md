# AI Transparency Log — Shell Generated Surface

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1361 (shell generated surface)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)

## Intent and boundary

Wire the generated client contract into the shell. The hand-written 67-entry
help table and every per-command option/flag array in the parser are replaced by
the generated `COMMANDS`, `command`, `option_names`, and `flag_names` tables.
The `version` output gains `client_contract` (the field is empty until #1364
wires the generated API constant). Help rendering, the glossary and workflow
topics, parse behavior, positionals, validation, and usage text are unchanged.

No browser, service, contract, or generator file changed; documentation changes
are this log and one `CHANGELOG.md` Unreleased bullet. No dependency was added.
No command name, usage, output, or behavior changed.

## Verification and evidence

- `cargo fmt --all -- --check` — clean (exit 0) before and after merging
  `origin/main` at `2e329dd6`.
- `cargo test -p quantrule-shell` — 10 test binaries, 181 passed, 0 failed.
  New coverage: the generated table is the command set; the help registry reads
  the generated table; `help all` lists 67 commands; a source guard rejects a
  reintroduced hand-written table; every contract option and flag is accepted by
  `parse_line` and a required option cannot be omitted; the version output prints
  the hash or `none`.
- `cargo clippy -p quantrule-shell --all-targets -- -D warnings` — clean.
- Help parity: extracted name, usage, summary, output, and notes for all 67
  entries from the pre-change `help.rs` and from the generated table; the
  serialized entries are identical.
- `git merge origin/main` (merge commit `66fd6df3`, no rebase, no conflicts) and
  the three commands above were rerun on the merged tree with the same results.

## Learning, including rejected or corrected suggestions

- The generated table is the only command-name source. The old `COMMANDS` array
  and local `CommandHelp` struct were deleted rather than kept beside it, and a
  test reads `help.rs` to fail if either returns.
- `mod generated;` carries `#[allow(dead_code)]` at the module scope. This work
  item consumes the help and parser tables; the route, response, and contract
  hash tables are consumed by #1364/#1365. The attribute is the narrowest scope
  that keeps generated code compiled without editing the generated file.
- The contract's option `value_type` is currently null, so the parser acceptance
  test derives a valid sample from the declared enum values and the option name
  instead of a type. This is a #1360 contract gap, recorded here rather than
  changed in this work item.
- Empty `&[]` option lists remain only inside the generic `single` and `pair`
  helpers, which are not per-command tables; every command-specific call reads
  the generated names.
