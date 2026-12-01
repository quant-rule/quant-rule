# AI Transparency Log — Browser Migration Contract Gaps

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1363 (the D2 migration exposed these gaps)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)

## Intent and boundary

Close three contract gaps found while migrating the D2 browser screens:
1. `PositionalSpec` carried no enum values, so `simulation decide` kept a local
   `test|refine|stop` list.
2. `VersionInfo.contracts` was declared as an array of `ContractEntry` objects,
   but the gateway sends an array of `[name, version]` tuples.
3. The shell printed the client contract hash but did not refuse a mismatch.

No browser screen was changed; the D2 branches consume the corrected generated
surface.

## Verification and evidence

- `qr-governance contract check` — 67 commands, 78 views, 37 errors.
- `qr-governance check --all` — `governance check ok`.
- `cargo test -p quantrule-shell -p quantrule-governance` — all test binaries
  passed, including the new `client.contract_mismatch` test.
- `cargo clippy -p quantrule-shell -p quantrule-governance --all-targets -- -D warnings` — clean.
- `cd apps/web && bun run check` — 0 errors, 0 warnings; `bun test` — 230 passed.
- The shell fixture `/version` now carries the generated `client_contract`; the
  shell `version` command verifies it before printing.

## Learning and rejected suggestions

- The `simulation decide` radio group is a presentation of the contract's
  positional values; the values are now declared, so the browser can replace the
  local list in D2 without a contract change.
- The `VersionInfo.contracts` tuple is the wire shape; declaring object fields
  made the generated view lie. The view is now `json` and the custom tuple table
  stays the renderer.
- The shell has no per-invocation preflight; `version` is the explicit check,
  and the release gate embeds the same hash in the shell and gateway. A stale
  shell that never calls `version` is still a release-configuration risk, which
  is recorded rather than hidden.
