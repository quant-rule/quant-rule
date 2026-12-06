# ADR — Browser Rebuild Boundary and Capability Split

- Date: 2026-12-06 (UTC)
- Status: Accepted
- Owner: Human
- Claim type: ADR (Architecture Decision)
- Related: [`2026-11-21/992-browser-cli-boundary.md`](../2026-11-21/992-browser-cli-boundary.md),
  [`2026-12-01/1358-one-contract-two-hosts.md`](../2026-12-01/1358-one-contract-two-hosts.md)

## Context

The browser client renders the generated contract through two generic primitives.
`RecordTable` and `RecordDetail` flatten a `ViewSpec` into columns and numbered
key-value rows, so a run record is a 4,000-pixel wall, a configuration is six blocks
of JSON, and a metric without a contract format prints six decimals. The design system
is 74 lines of CSS with ten tokens, 21 hardcoded colours, an inverted heading scale,
and no designed focus state. Parity with the shell is nominal: the suite proves a
`data-testid` substring exists in a component file, not that an option reaches a
request, and 15 commands are partial.

Three capabilities the operator needs do not exist in either client: a PDF, an
on-demand report email, and the simulation exit lab, which is implemented in
`quantrule-simulation` and named in the module map but has no route and no command.

## Decision

| Concern | Decision |
|---|---|
| Boundary | Replace the presentation layer only. The stores, the transport, the generated contract, `screens.ts`, the 261 test ids, and the `data-field`/`data-value` seam stay. |
| Coverage | Every declared `ViewSpec` field stays reachable; a screen hides a column through `visibleColumns`, never by editing the view. |
| Computation | The client formats published values and aggregates nothing. Labels come from the generated table; `allowed_actions` is the only source of action availability. |
| Design system | One token layer with dark and light palettes, spacing, radius, type, focus, elevation, and motion; purpose-built primitives replace the two generic renderers. |
| Client-only capabilities | Print-to-PDF reports and verified artifact bundles. Neither adds a command and neither adds a dependency. |
| Server-side capabilities | Published per-run metrics on `GET /overview`, the simulation exit lab, and an on-demand report email. Each is a contract change with a shell handler and a browser binding. |
| Dependencies | None. Charts stay hand-written SVG and the primitives stay in-repo. |
| Governance | The contract `browser` bindings, `docs/architecture/client.md`, `docs/manual/10-gui-reference.md`, and the two checkers that read the screen table and the workbench tabs move with the rename. |

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Rewrite the stores and transport too | The stores already enforce profile scope, generation counters, and the evidence boundary; rewriting them risks the guarantees the rebuild is meant to keep. |
| Patch only the worst defects | The defect list is structural, not cosmetic: the generic renderer, the missing design system, and the nominal parity suite would all survive. |
| Add a component kit and a chart library | A dependency is a decision reserved to the human; it also enlarges the release image and the gate. |
| Server-side PDF renderer | Adds a renderer, a route, and a command for a document the browser can already print with a stylesheet. |
| Keep the current component names | The screen table, the GUI reference, and two checkers are coupled to them; the rename is cheaper than the drift. |

## Consequences

- The 25 e2e specs and the four parity suites are migrated, never deleted; #1535
  adds the option-level test that fails when an option stops reaching a request.
- The command count moves from 94 to 96 with the exit lab and the report email, so
  the generated docs and the count checkers are updated in the same change.
- Hand-rolled charts and primitives cost more implementation time than a library
  would, and the cost is carried per issue.
- The evidence boundary stays visible: a diagnostic stage is never rendered as
  evidence, a pack is a definition, and a signal is computed alpha.
- The exit lab needs no new port-parity evidence: PORT-001 already covers
  `exit_lab` with a golden fixture and a comparison test.

## Verification

- `qr-governance contract check` and `qr-governance check --all` pass on the final tree.
- `conformance.test.ts` and `contractBinding.test.ts` pass against the new primitives.
- The option-level parity test fails when a contract option stops reaching a request.
- No component declares an off-token colour, and no published metric prints six decimals.
