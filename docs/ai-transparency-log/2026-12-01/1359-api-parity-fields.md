# AI Transparency Log — API Parity Fields

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1359 (API parity fields)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)

## Intent and boundary

Add the additive API fields the generated clients need: a closed `ActionId`,
`allowed_actions` on the record views, a `client_contract` hash on `VersionInfo`,
and typed simulation record views. No service population, no model or strategy
behavior, and no wire change to existing fields.

## Verification and evidence

- `cargo test -p quantrule-api` — 92 passed, 0 failed.
- `cargo clippy -p quantrule-api --all-targets -- -D warnings` — clean.
- `cargo fmt --all -- --check` — clean.
- The view types flatten the record fields at the top level and add
  `allowed_actions`; a run view test asserts the flattened fields and the action
  tokens.

## Learning, including rejected or corrected suggestions

- `#[serde(deny_unknown_fields)]` on `StageRunDetail` and `ImprovementRunDetail`
  conflicts with the additive view. Both are response types, so the attribute is
  removed; request types keep it. The stage test now asserts that an additive
  response field is ignored rather than rejected.
- The ADR/plan allow a small emitter as the schema source. The first cut uses the
  generated contract's explicit field specs plus fixture-based coverage; schema
  derivation for service-owned views is deferred to the contract generator so the
  API crate does not gain a derive on the whole response graph. This does not
  change the enforcement: a field the contract does not declare or a client does
  not render fails the contract/conformance gate.
