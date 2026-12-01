# ADR-1358: One Contract, Two Generated Hosts

- Date: 2026-12-01 (UTC)
- Status: Accepted
- Owner: Human
- Claim type: ADR (Architecture Decision)
- Issue: [#1358](https://github.com/quant-rule/quant-rule/issues/1358)
- Plan: [`1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)
- Related: [browser and CLI boundary](../2026-11-21/992-browser-cli-boundary.md), [Svelte-only web client](../2026-11-12/05-svelte-only-web-client.md)

## Context

QuantRule has one gateway contract and two clients: a Svelte browser GUI and a
Rust command shell. Each client currently maintains its own surface by hand: the
command registry and renderers in Rust, and `capabilities.ts`, command forms,
tables, and detail views in TypeScript. A shared fixture compares normalized
views, but it cannot see a field or option that a client never renders.

The result is observable drift. The browser drops `verdict` from
`simulation check`, omits `created_at` and `counts` from `simulation show`, has
no `signal list --limit`, and cannot record a `neutral` mark or delete an
arbitrary mark. `version`, `research compare`, and default list limits also
differ. The parity test checks command-name uniqueness, not control uniqueness,
so `simulation check` and `simulation check show` share one browser control.

More assertions cannot prove that a missing field is absent, because the tests
are built from the same hand-maintained lists they check. The superseded #1332
plan and the review of #1357 reached the same conclusion: the surface needs one
source of truth.

## Decision

**One machine-readable client contract, and both clients generated from it.**

1. `contracts/client-surface.json` (`quantrule.client-contract/v2`) is the only
   declaration of every command, option, positional, default, route, response
   field, error, action, browser binding, test id, help topic, and approved
   presentation-only entry. No client keeps a second hand-written surface.
2. A Rust generator in `qr-governance` emits both hosts from that contract: the
   shell's command enum, parser tables, help, labels, and view renderers, and the
   browser's types, route builders, `COMMANDS`, forms, tables, detail views,
   action buttons, and label table. The contract's explicit field specs are the
   single declaration; a fixture-based coverage check proves every serialized
   field is declared and every declared field is present. `schemars` remains an
   approved option for the API graph but is not required for the first cut.
3. Action availability is server-owned. Conditional record responses carry
   `allowed_actions`, and both clients enable controls only from that list. The
   server remains authoritative; neither client duplicates the predicate.
4. `contract_version` and `contract_hash` are added to `/version`. Both clients
   embed the same hash and check it on connect; a mismatch blocks the client with
   `client.contract_mismatch` rather than rendering a possibly stale surface.
5. A conformance corpus runs every command against the same mock gateway through
   the shell's `--json` view and the browser's DOM `data-field`/`data-value` map.
   The comparison covers success, options, defaults, errors, preconditions,
   empty and null values, unauthorized, and 503.
6. Zero exceptions and zero waivers. The only permitted special category is a
   typed `presentation-only` entry with an id, reason, approver, and date; adding
   one requires a new human decision.
7. Generation is deterministic and checked in the gate. A stale generated file,
   a missing field, option, route, error, action, binding, or waiver fails
   `qr-governance contract check` and the workspace gate.

## Alternatives considered

| Alternative | Consequence | Rejected because |
|---|---|---|
| Status quo plus stricter tests | Keeps the current clients and adds assertions | The tests are built from the same hand-maintained lists, so a never-rendered field or option is invisible |
| Shared Rust client core compiled to WASM | One implementation for both hosts | Larger toolchain and bundle, and it moves browser presentation into Rust; generated clients plus a shared `ViewSpec` already achieve content and behaviour parity |
| Server-rendered canonical view | The gateway renders the one true view | Moves presentation logic into the gateway, contradicts the thin-client boundary, and gives up the static SPA and offline build |

## Consequences

- Positive: a missing option, field, route, error, or action becomes a build or
  gate failure instead of a review finding; one contract entry replaces two
  hand-maintained surfaces; action availability is computed once on the server.
- Positive: the command set keeps its names and meaning, so the agent interface
  stays stable while both clients render the same content and behaviour.
- Negative: the shell and browser surfaces are rewritten, and the generator plus
  the contract become critical build infrastructure that needs its own mutation
  tests.
- Negative: every contract change requires regeneration, and the browser bundle
  grows by the generated tables and views.
- Neutral: no model, indicator, event, strategy, execution, portfolio, or
  analytics behaviour changes. No new product service, engine crate, or Python
  is introduced.
- Neutral: historical plans, audits, ADRs, release notes, released changelog
  sections, and board items are retained. Current duplicate parity tests,
  fixtures, and hand-written surfaces are deleted only after their replacements
  are green.

## Verification

Verified when the plan's implementation rows pass; this ADR claims no result:

- `qr-governance contract check` rejects a fake command, option, field, route,
  error, action, binding, default, stale artifact, or waiver.
- Two `qr-governance contract generate --write` runs are byte-identical, and the
  contract contains no clock or random value.
- The conformance corpus reports zero differences between the browser DOM map
  and the shell `--json` view.
- `/version` returns `client_contract`; a stale client blocks with
  `client.contract_mismatch`.
- `tools/gate.sh` passes and both clients build from the generated artifacts.
- Observed results and evidence live in the plan's verification table.

## Revisit trigger

Revisit if a required client interaction cannot be expressed in the contract, if
the fixture-based field coverage proves insufficient and `schemars` is needed for
the API graph, if a client cannot consume the generated surface without a new
architecture decision, or if a shared WASM core becomes justified by a measured
duplication or bundle problem.
