# Client Conformance

- Status: Current
- Part of: [`README.md`](README.md)
- Claim type: Behaviour Claim
- Contract: [`contracts/client-surface.json`](../../contracts/client-surface.json)

The contract is the matrix. This page names the evidence that proves both
clients cover it; it does not restate the 111 commands, options, fields, errors,
or actions.

## Coverage

| Layer | Evidence |
|---|---|
| Command set, usage, output, notes | `qr-governance contract check`; `crates/quantrule-shell/src/command/generated.rs`; `apps/web/src/lib/generated/contract.ts` |
| Shell parser and help | `cargo test -p quantrule-shell`; `crates/quantrule-shell/tests/client_parity.rs`; `help all` is 111 commands |
| Browser screen binding | `apps/web/src/lib/screens.ts` is `Record<CommandId, ScreenBinding>`; `contractBinding.test.ts` proves every command id, section, component, and test id matches the generated `browser` block |
| Forms and options | `optionForm.test.ts`; `conformance.test.ts` loops every command and positional/option, including positional enum values |
| Record fields | `recordView.test.ts`; `conformance.test.ts` loops all 161 `ViewSpec` entries and every scalar, nested, and array field path through `detailRows`/`tableCells` |
| Server action ownership | `allowed_actions` on the record views; `ActionButton`/`actionState`; service state-matrix tests in the evidence, data, and simulation services; preview and send share ownership, verified-email, mail-configured, and attachment-planner checks |
| Cross-client values | The shared `tests/fixtures/client-parity/api.json`/`view.json`; both `clientParity.test.ts` and `client_parity.rs` build the same normalized view |
| Browser journeys | `apps/web/e2e/` Chromium and Firefox, including the three verified PDF download receipts, browser Print surfaces, email preview dialogs, and self-email receipts |
| Contract hash | `/version.client_contract` and the `X-QuantRule-Client-Contract` header on every API request; the gateway refuses a missing/stale header with `409 client.contract_mismatch`; the browser blocks app content and data calls on mismatch; `dispatch/version.rs` also refuses the shell's `version` report |
| Mutation | `crates/quantrule-governance/src/contract/tests.rs` rejects a fake command, option, field, route, error, action, binding, stale artifact, or waiver |

## Zero exceptions

The contract has no `exceptions` and no `waivers`. The only special category is
a typed `presentation-only` entry with an id, reason, approver, and date. The
current approved entries are `simulation.chart.svg_export`, `simulation.chart.gestures`, `backtest.chart.svg_export`, `backtest.chart.gestures`, `run.chart.svg_export`, `run.report.print`, `research.comparison.print`, and `simulation.review.print`; the underlying series fields and `chart`/`bar` inputs are contract
fields.

## Client-native integration boundaries

The contract distinguishes three categories:

| Category | Examples | Rule |
|---|---|---|
| Shared domain capability | Every contract command, gateway operation, view, error, and server-owned action | Reachable by both clients with the same parameters, defaults, validation, and result semantics |
| Client-native adapter | CLI local paths for upload/download targets; shell completion scripts; browser file pickers, downloads, and command-palette navigation | Platform-specific mechanism around the same shared operation; the gateway never receives a client filesystem path |
| Presentation-only | Approved chart SVG exports, chart pointer/keyboard gestures, and browser-native Print | A rendering of already-published values; underlying values remain available through contract commands and the server-generated PDF is the verified export |

A client-specific adapter is not a domain capability. No material rule may
exist in only one client, and any new client-native difference is recorded
here with its shared-operation counterpart.

## Contract enforcement

Every shell and browser API request sends `X-QuantRule-Client-Contract` with
the embedded generated hash. Gateway middleware compares it with the active
contract before authorization or any handler runs; a missing or stale header
returns `409 client.contract_mismatch` naming both hashes. `/health`, `/ready`,
and `/version` stay open for probes and diagnosis. This enforces compatibility
on every operation, not only on a `version` command.

## Token storage rationale

In `open` and `token` mode the browser keeps the bearer token in the origin's
`localStorage`; it sends it only as `Authorization: Bearer`, never in the URL,
body, or a cookie, and clears it through **Forget token**. A script running in
the same origin can read `localStorage`, so those modes remain same-host or
lab/reference single-principal modes. In `accounts` mode the browser stores no
token in script-accessible storage and uses the gateway's `HttpOnly`,
`SameSite=Lax`, `Secure`-on-HTTPS session cookie instead; this is the preferred
mode for a multi-user deployment. In token mode the shell stores no token in
state files. In accounts mode the shell stores the opaque session token in
`session.json` under `QUANTRULE_HOME`, mode 600 on Unix (Windows user-profile
ACL). The token-storage difference is a client-native transport adapter, not a
difference in gateway authorization.

## Limits

The browser gates app content and data calls on a contract mismatch; the shell
sends the contract header on every request and the gateway refuses a stale
header before any handler. The release gate embeds the same generated hash in
the shell and gateway, and the browser bundle checks `/version` on boot and on
Connection refresh. A shell that ignores a `client.contract_mismatch` error is
an operator defect, not an accepted path.
