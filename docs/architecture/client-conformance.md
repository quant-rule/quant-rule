# Client Conformance

- Status: Current
- Part of: [`README.md`](README.md)
- Claim type: Behaviour Claim
- Contract: [`contracts/client-surface.json`](../../contracts/client-surface.json)

The contract is the matrix. This page names the evidence that proves both
clients cover it; it does not restate the 104 commands, options, fields, errors,
or actions.

## Coverage

| Layer | Evidence |
|---|---|
| Command set, usage, output, notes | `qr-governance contract check`; `crates/quantrule-shell/src/command/generated.rs`; `apps/web/src/lib/generated/contract.ts` |
| Shell parser and help | `cargo test -p quantrule-shell`; `crates/quantrule-shell/tests/client_parity.rs`; `help all` is 104 commands |
| Browser screen binding | `apps/web/src/lib/screens.ts` is `Record<CommandId, ScreenBinding>`; `contractBinding.test.ts` proves every command id, section, component, and test id matches the generated `browser` block |
| Forms and options | `optionForm.test.ts`; `conformance.test.ts` loops every command and positional/option, including positional enum values |
| Record fields | `recordView.test.ts`; `conformance.test.ts` loops all 158 `ViewSpec` entries and every scalar, nested, and array field path through `detailRows`/`tableCells` |
| Server action ownership | `allowed_actions` on the record views; `ActionButton`/`actionState`; service state-matrix tests in the evidence, data, and simulation services |
| Cross-client values | The shared `tests/fixtures/client-parity/api.json`/`view.json`; both `clientParity.test.ts` and `client_parity.rs` build the same normalized view |
| Browser journeys | `apps/web/e2e/` Chromium and Firefox |
| Contract hash | `/version.client_contract`; `connection.ts` blocks browser app content and data calls on `mismatch`/`contract_mismatch`; `command/dispatch/version.rs` refuses the shell with `client.contract_mismatch` |
| Mutation | `crates/quantrule-governance/src/contract/tests.rs` rejects a fake command, option, field, route, error, action, binding, stale artifact, or waiver |

## Zero exceptions

The contract has no `exceptions` and no `waivers`. The only special category is
a typed `presentation-only` entry with an id, reason, approver, and date. The
current approved entries are the chart SVG export and the chart pointer/keyboard
gestures; the underlying series fields and `chart`/`bar` inputs are contract
fields.

## Limits

The shell checks the contract hash on `version`, not on every invocation. The
release gate embeds the same hash in the shell and gateway and the browser
blocks app content and data calls on mismatch. A stale shell that never calls
`version` is a release-configuration risk, recorded rather than hidden.
