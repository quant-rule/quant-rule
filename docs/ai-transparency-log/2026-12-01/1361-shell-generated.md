# AI Transparency Log — Shell Generated Surface

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1361 (shell generated surface)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)

## Intent and boundary

Wire the generated client contract into the shell. The hand-written 67-entry
help table and every per-command option/flag array in the parser are replaced by
the generated `COMMANDS`, `command`, `option_names`, and `flag_names` tables.
The `version` output gains `client_contract`, which #1364 now populates from
the generated API constant; an unreported hash still prints `none`. Help
rendering, the glossary and workflow topic content, parse behavior, positionals,
validation, and usage text are unchanged.

This session changed no browser, service, contract, or generator file.
Documentation changes are this log and one `CHANGELOG.md` Unreleased bullet. The
branch also carries two follow-up commits: `baa62ad2` points the governance
readers at the generated table, and `9826681e` generates the glossary and
workflow topics. No dependency was added. No command name, usage, output, or
behavior changed.

## Verification and evidence

- `cargo fmt --all -- --check` — clean (exit 0) after merging `origin/main` at
  `8e465c36`.
- `cargo test -p quantrule-shell` — 10 test binaries, 182 passed, 0 failed.
  New coverage: the generated table is the command set; the help registry reads
  the generated table; `help all` lists 67 commands; a source guard rejects a
  reintroduced hand-written table; every contract option and flag is accepted by
  `parse_line` and a required option cannot be omitted; the version output prints
  the generated hash, a reported hash, or `none`.
- `cargo clippy -p quantrule-shell --all-targets -- -D warnings` — clean.
- `cargo test -p quantrule-governance` — 211 passed, 0 failed.
- `qr-governance check --all` — `governance check ok`; the branch's reader fix
  (`baa62ad2`) now parses the generated command table, so the shell registry and
  the README, contract, and manual checkers share one source.
- Help parity: extracted name, usage, summary, output, and notes for all 67
  entries from the pre-change `help.rs` and from the generated table; the
  serialized entries are identical. `help glossary` is byte-identical; the
  generated workflow topic keeps the same content, with its two-sentence intro
  now rendered as one paragraph line.
- `git merge origin/main` (merge commit `0a7c5ec5` at `8e465c36`, no rebase, no
  conflicts) and every command above were rerun on the merged tree with the
  results recorded here.

## Learning, including rejected or corrected suggestions

- The generated table is the only command-name source. The old `COMMANDS` array
  and local `CommandHelp` struct were deleted rather than kept beside it, and a
  test reads `help.rs` to fail if either returns.
- `mod generated;` carries `#[allow(dead_code)]` at the module scope. This work
  item consumes the help and parser tables; the route and response tables are
  consumed by #1365. The attribute is the narrowest scope that keeps generated
  code compiled without editing the generated file.
- #1364 changed `VersionInfo::current` to populate `client_contract`, so the
  empty-value rendering is covered by clearing the field deliberately rather
  than assuming a new report starts empty.
- The contract's option `value_type` is currently null, so the parser acceptance
  test derives a valid sample from the declared enum values and the option name
  instead of a type. This is a #1360 contract gap, recorded here rather than
  changed in this work item.
- Empty `&[]` option lists remain only inside the generic `single` and `pair`
  helpers, which are not per-command tables; every command-specific call reads
  the generated names.
