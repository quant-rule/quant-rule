# Execution Plan — Strict Client Parity v2 and Release v1.7.0

- Status: **Verified**
- Proposed: 2026-12-01 (UTC)
- Approved: 2026-12-01 (UTC); human approved the plan and the five decisions
- In Review: 2026-12-01 (UTC); implementation and conformance merged; release note and tag preparation in review
- Verified: 2026-12-01 (UTC); every row is Pass or covered by closure evidence; the implementer self-check is recorded, the Quant Validator pass is sequential, and the human authorized the release and tag
- Claim type: Behaviour Claim
- Owner: Human
- Workflow: [Requirements & Design](../../workflows/requirements-design.md), [Execution Plan](../../workflows/execution-plan.md), [Release & Operations](../../workflows/release-operations.md)
- Records: #1357 (parent), #1358–#1367 (children); ADR; `AUD-2026-11-29-48`
- Baseline: `main` at `4718cc64` (clean review baseline; each wave starts from the current `main` and records its base commit)
- Branch / worktree: parent `docs/1357-strict-parity-plan` in `../quant-rule--1357-strict-parity-plan`; each child gets its own branch and worktree after P0
- Issue numbers: parent #1357; children #1358–#1367
- AI log: `docs/ai-transparency-log/2026-12-01/1357-strict-client-parity.md` plus one per child
- Changelog: `## [Unreleased]` during the work; `## [1.7.0] - <release-date>` at release
- Quant roles: the parity work changes no model, strategy, execution, portfolio, or analytics behaviour. The v1.7.0 version bump changes the model object's embedded version string, so a Quant Validator record proves the object diff is metadata-only and no reading, event, or report value changed.
- Security: no new trust boundary, secret, token, or credential path. The contract hash is public build metadata.
- Dependency: `schemars` (schema derive) is approved. No Python, no new product service, no new engine crate.

## 1. Intent

Make 100 percent content and behaviour parity between the Svelte browser GUI and the Rust
command shell a generated, enforced invariant, then release it as v1.7.0.

The outcome is one machine-readable client contract. Both clients are generated from it.
A missing option, field, route, default, error, precondition, or action is a build or gate
failure, not a review finding. The current hand-maintained `surface.json`, `capabilities.ts`,
`commandHelp.generated.ts`, shell help/parse/output modules, and per-screen forms and tables
are replaced. The obsolete test and doc artifacts are deleted after their replacements are
green. Historical plans, audits, ADRs, release notes, and board items are retained.

The plan makes no model, strategy, edge, or profitability claim. The only model-facing change
is the release version string in the model object, verified as metadata-only.

## 2. Current state

- The command registry has 67 commands in `crates/quantrule-shell/src/command/help.rs`, 67 in
  `tests/fixtures/client-parity/surface.json`, 67 in `apps/web/src/lib/capabilities.ts`, and a
  generated-looking `apps/web/src/lib/commandHelp.generated.ts` with no generator in the tree.
- The shared parity fixture compares a hand-built normalized view for 50 browser requests and
  52 shell requests. It does not cover the simulation surface, history, `version`, `operations`,
  `dataset upload`, `run submit`, or `run cancel`; those are only exercised for reachability.
- `qr-governance check --checker client-parity` verifies names, option arrays, route syntax, and
  that a component contains a `data-testid` string. It does not verify that a control exposes an
  option or renders a field.
- The browser test named “every shell command has exactly one browser control” checks command
  name uniqueness, not control uniqueness. `simulation check` and `simulation check show` both
  map to `sim-check`.
- Observed differences at the review baseline:
  - `simulation unmark` deletes any mark in the shell; the browser only undoes the last mark
    posted in the current session (`SimulationChart.svelte`, `chart/marks.ts`).
  - `simulation check` prints the top-level verdict in the shell; the browser renders
    `passed ? "passed" : "failed"` and drops `verdict`, so `underpowered` displays as failed
    (`SimulationCheckPanel.svelte`, `simulation.ts`; open `AUD-2026-11-29-48`).
  - `simulation show` prints `created_at` and `counts`; the browser detail does not render them.
  - `research compare` prints candidate/baseline ids and digests; the browser panel does not.
  - `version` prints one line per contract; the browser prints product, API, and image digest only.
  - `signal list --limit` has no browser control.
  - `simulation mark --quality neutral` is accepted by the shell; the browser has eight
    good/bad classes only.
  - Browser list defaults are 100 and history includes archived by default; the shell omits
    `--limit` (server default 50) and history excludes archived by default.
  - `apps/web/package.json` is `1.5.2` while the workspace is `1.6.3`; the release must align them.
- Verified at `4718cc64`: `bun test` 199 passed; `bun run check` 0 errors and 0 warnings;
  `bun run build` passed; Chromium E2E 70 passed; `cargo test -p quantrule-shell` all passed;
  `qr-governance check --checker client-parity` and `command-surface` printed `governance check ok`.
  The full workspace gate, Firefox, and the composed tier are run by this plan, not inferred.
- The model-service oracle is pinned for `1.6.3`; the workspace version bump changes the embedded
  model version and therefore the model object hash. The plan regenerates it and proves the diff
  is metadata-only.

## 3. Scope

Included:

- One `contracts/client-surface.json` v2 contract with every command, option, positional,
  default, route plan, response field, error, action availability, browser binding, and help topic.
- The `schemars` derive on the `quantrule-api` request/response types and a Rust generator in
  `qr-governance` that emits both clients' surfaces, types, route builders, labels, Help, README,
  command-surface docs, and `surface.json`.
- A deterministic generation check, a field/option coverage check, a contract hash, and a stale
  client mismatch block.
- Server-owned `allowed_actions` on record responses; both clients enable controls from that list.
- A conformance corpus with a browser DOM `data-field`/`data-value` map and the shell `--json`
  view; success, option, default, error, precondition, empty/null, unauthorized, and 503 cases.
- Gate mutation tests proving a fake command, option, field, route, error, binding, or waiver fails.
- Closing every observed gap, including the open `AUD-2026-11-29-48` behaviour.
- Deleting the current duplicate parity tests, fixtures, and docs after their replacements pass.
- Regenerating the model-service oracle for `1.7.0` and proving no model output changed.
- The v1.7.0 changelog, release note, readiness record, annotated tag, and GitHub release.
- Board lifecycle, reviews, AI logs, worktrees, PRs, and cleanup.

Explicit non-goals:

- No model, indicator, event, strategy, execution, portfolio, or analytics behaviour change.
- No change to a command's meaning or name. A new command is a separate human decision.
- No pixel-identical or byte-identical terminal/DOM requirement. Content and behaviour only.
- No desktop app, browser console, third client, new service, new queue, or schema migration.
- No cloud, multi-host, HA, macOS, or deployment work.
- No deletion or rewrite of historical plans, audits, ADRs, release notes, released changelog
  sections, or board items.
- No `Won't fix`, `Deferred`, or waiver for a parity difference. A difference is implemented or
  the command is removed by a separate human decision.

## 4. Assumptions and uncertainty

- `schemars` can derive a schema for every `quantrule-api` request/response type used by a
  command. A custom serialization may need `#[schemars(with = ...)]`; if a type cannot be
  represented, stop and request a fallback decision. No `ts-rs` second source is added.
- `allowed_actions` can be computed from existing state in each service; no persistence or
  migration is needed. If a service cannot compute an action without a new read, the plan stops
  and requests a decision.
- The browser chart remains a custom visual layout. It consumes a generated series view and
  declares every field it uses; the standard record view renders the remaining fields.
- The generated bundle and parser stay within a measured budget; the plan records the baseline
  and a budget, and a regression is a failed row.
- Docker is available for the composed tier. If it is not, the release row is `Blocked`, not
  `Pass`; the plan is not `Verified`.
- `v1.7.0` is free at the baseline; the release verifies this before tagging.
- The full gate and Firefox run on the release commit; a green unit suite is not a substitute.
- The current `main` may advance. Each wave starts from the latest `main` after the previous wave
  merges and records its base commit in the PR. No branch is force-pushed or rebased after review.

## 5. Decisions

| ID | Decision | Recommendation | Approval |
|---|---|---|---|
| D1 | #1362 | Adopt contract-first architecture: one contract, two generated hosts | Approved by the human on 2026-12-01 | Approved |
| D2 | #1363 | Derive field schemas from `quantrule-api` with `schemars`; emit TypeScript and Rust from one generator; no `ts-rs` | Approved; `schemars` is the only new dependency | Approved |
| D3 | Parity means content and behaviour parity, not pixel/byte-identical output | Approved | Approved |
| D4 | Chart SVG export and chart gestures are a typed `presentation-only` category; the underlying series data and mark inputs are contracted | Approved; no other presentation-only entry may be added without a new decision | Approved |
| D5 | Zero exceptions and zero waivers; a difference fails the gate | Approved | Approved |
| D6 | Add `allowed_actions` to record responses; both clients enable from it; no migration | Approved | Approved |
| D7 | Add `client_contract` hash to `/version`; both clients embed and check it | Approved | Approved |
| D8 | Delete current duplicate parity tests/fixtures/docs after the replacement passes; retain historical records | Approved | Approved |
| D9 | Parallel execution is authorized for the waves in section 8.3; one agent and one worktree per leaf; no overlapping writes | Approved for this plan | Approved |
| D10 | Release as v1.7.0 after the full gate, composed tier, release note, and human tag authorization | Approved by the instruction of 2026-12-01 | Approved |
| D11 | No Quant Validator for the parity work; a Quant Validator record is required for the metadata-only model oracle regeneration | Approved | Approved |
| D12 | No new product service, no Python, no new engine crate; generator lives in `qr-governance` | Approved | Approved |

The human instruction of 2026-12-01 authorizes the commits, pushes, pull requests, merges, and
the annotated `v1.7.0` tag described in this plan. Each PR still requires green checks; the
author merges after checks. No deployment is authorized.

## 6. Acceptance criteria

A. **One command exists once.** Every command id, option, positional, default, route, response
   field, error, action, browser control, test id, and help topic is declared in the contract;
   the generated artifacts are the only client surface implementations.

B. **Input parity.** Both clients expose the same option names, types, requiredness, defaults,
   enum values, conflicts, and positionals. A generated form and the generated parser accept the
   same valid input and reject the same invalid input.

C. **Output parity.** Every response field is rendered by both clients, or is a typed internal
   field approved in the contract. Values, nullability, and error codes match. Formatting may
   differ, but the raw `data-value` and `--json` value match.

D. **Behaviour parity.** Both clients derive enabled/disabled actions from the same
   `allowed_actions` response. The conformance corpus covers every state transition and
   precondition, including lock-after-decision, archive-before-erase, and absent checks.

E. **Addressability parity.** Every record type opens by id in both clients; the browser deep
   links and open-by-id controls are generated from the contract.

F. **Contract hash.** The shell and web bundle embed the same contract hash the gateway reports;
   a mismatch blocks the client with `client.contract_mismatch` and fails the release gate.

G. **Zero exceptions.** The contract has no `exceptions` or `waivers` arrays. The only special
   category is `presentation-only`, with an explicit id, reason, approver, and date.

H. **Gate self-test.** Mutation tests prove a missing option, field, route, error, binding, or
   `allowed_actions` entry fails the gate.

I. **Cleanup.** The obsolete parity tests, fixtures, hand-written surfaces, and stale docs are
   deleted; historical records are retained. The worktree and branches are removed after merge.

J. **Release.** v1.7.0 has a matching changelog section, release note, readiness record, full
   gate, composed tier, no open Critical finding, and an annotated tag created from `main`.

## 7. Target architecture

### 7.1 The contract

`contracts/client-surface.json` has schema `quantrule.client-contract/v2` and one entry per
command:

```jsonc
{
  "id": "simulation.check",
  "usage": "simulation check <sim_id>",
  "args": [{ "name": "sim_id", "type": "sim_id", "required": true }],
  "options": [],
  "ops": [{
    "id": "check",
    "method": "POST",
    "path": "/simulation/runs/{sim_id}/check",
    "body": null,
    "query": []
  }],
  "response": "CheckView",
  "view": { "mode": "all" },
  "actions": [],
  "errors": ["simulation.not_found", "simulation.check_absent"],
  "browser": { "section": "simulation", "control": "check", "test_id": "sim-check" },
  "presentation": null
}
```

`response` names a Rust type. The generator resolves the type through the `schemars` schema
registry and expands every field, including nested objects and arrays. `view.mode` is `all` by
default; an `internal` field is a typed, approved list and is normally empty.

The contract also carries:

- `action_specs`: the ids and labels for `allowed_actions`.
- `error_specs`: code, status, message, hint, and whether both clients display it.
- `help_topics`: glossary and workflow text, generated to both clients.
- `presentation_only`: the approved chart export/gesture entries.
- `contract_version` and `contract_hash`: the canonical SHA-256 over the contract and the API
  schema, not over the generated files that embed it.

### 7.2 The generator

`qr-governance contract generate --write` emits:

| Artifact | Purpose |
|---|---|
| `crates/quantrule-shell/src/command/generated/*.rs` | `Command` enum, parser tables, help entries, view renderers, error map, label table, help topics |
| `apps/web/src/lib/generated/contract.ts` | `CommandId`, `COMMANDS`, `OptionSpec[]`, `FieldSpec[]`, `ActionSpec[]`, `ErrorSpec`, route builders, response types, label table |
| `apps/web/src/lib/generated/*.svelte` | `CommandForm`, `RecordTable`, `RecordDetail`, `ActionButton`, `RawJson` |
| `tests/fixtures/client-parity/surface.json` | The machine-readable surface, generated |
| `README.md` command section, `docs/architecture/command-surface.md` table, `docs/manual/09-command-reference.md` table | The same contract, generated between markers |
| `apps/web/src/lib/generated/contract-hash.ts` and `crates/quantrule-runtime/src/contract_hash.rs` | The embedded contract hash |

`qr-governance contract check` regenerates into memory and fails on any byte difference. It also
validates the contract itself:

- every command has a unique id, usage, ops, response, browser binding, and test id;
- every option maps to an argument, query, or body field;
- every response field is in the view or in the typed internal list;
- every action is in `action_specs`; every error is in `error_specs`;
- every route is claimed by exactly one command; no orphan route;
- every browser binding names an existing component and a unique test id;
- no exceptions or waivers; `presentation_only` entries are approved;
- the contract is deterministic and contains no clock or random value.

### 7.3 Enforcement layers

| Layer | Mechanism | Failure it prevents |
|---|---|---|
| Source | One contract; generated artifacts; no hand-maintained surface | A second source of truth |
| Build | Rust exhaustive `match Command`; TS `Record<CommandId, ScreenBinding>` | A command with a shell handler and no browser binding, or vice versa |
| Input | Generated forms and parser from `OptionSpec[]` | A GUI that omits an option, default, or enum value |
| Output | Generated `RecordTable`/`RecordDetail` from `FieldSpec[]`; `data-field` and `data-value` on every field | A GUI that never renders a field |
| Behaviour | `allowed_actions` from the server; generated `ActionButton` | A button enabled in a state the server refuses |
| Error | Generated `ErrorSpec`; server message shown verbatim; shared hint | A rewritten or dropped error |
| Runtime | Contract hash in `/version`; shell and web embed it; mismatch blocks | A stale client or half-deployed image |
| Test | Conformance corpus; DOM field/value map; shell `--json`; mutation tests | A difference that a test cannot see |
| Process | Zero exceptions; one contract entry plus two exhaustive handlers | A difference hidden behind prose |

### 7.4 `allowed_actions`

Add `allowed_actions: Vec<ActionId>` to the record responses that have conditional actions:

| Record | Actions |
|---|---|
| `RunDetail` | `cancel` (queued/running), `archive` (not archived, not protected), `erase` (archived), `fetch` (succeeded) |
| `StageRunDetail` | `cancel` (queued/running), `delete`, `fetch` (succeeded) |
| `ImprovementRunDetail` | `submit` (created), `decide` (not decided), `archive`, `erase` (archived) |
| `PackRecord` | `validate` (draft), `freeze` (validated), `retire` (frozen), `fetch` |
| `SimulationRun` | `mark`/`unmark` (not decided), `oracle` (not decided), `check` (always; stored check readable after a decision), `decide` (not decided) |
| `DatasetRecord` | `archive` (not archived), `erase` (archived) |
| History rows | `archive`, `erase` according to the record state |

The owning service computes the list from the same state it already enforces. The CLI may check
the list before sending; the server remains authoritative. The browser enables controls only from
the list. No predicate is duplicated in either client.

### 7.5 Contract hash

`contract_version` is `1.7.0`. `contract_hash` is the canonical SHA-256 of the contract JSON and
the `quantrule-api` schema version, computed before the generated files are written. The hash is
emitted into both clients and added to `VersionInfo.client_contract`. The shell and browser check
`/version` on connect. A mismatch renders a blocking `client.contract_mismatch` error and the
release gate fails. The hash does not include generated files that embed it, so there is no cycle.

### 7.6 Presentation-only

The only approved entries are:

| Id | Reason | Approver | Date |
|---|---|---|---|
| `simulation.chart.svg_export` | Renders the `simulation series` data the client already has; no server capability | Human | 2026-12-01 |
| `simulation.chart.gestures` | Pointer/keyboard affordance for the contracted `chart` and `bar` options; the form still exposes the options | Human | 2026-12-01 |

The conformance corpus asserts the underlying `simulation series` fields and the `simulation mark`
options exist in both clients. Any new presentation-only entry requires a new human decision.

## 8. Work breakdown

### 8.1 Issue tree

The parent is a container. Claim types: parent `Behaviour Claim`; ADR child
`ADR (Architecture Decision)`; every other child `Behaviour Claim`.

| ID | Issue | Title | Claim | Deliverable | Depends on |
|---|---|---|---|---|---|
| P | #1357 | Strict client parity v2: one contract, two generated hosts | Behaviour | Plan, issue tree, board, final verification, cleanup | — |
| A | #1358 | ADR: one contract, two generated hosts | ADR | The decision, alternatives, consequences, verification | P |
| E1 | #1359 | API parity fields: `allowed_actions` and `client_contract` | Behaviour | Additive fields in `quantrule-api`; no population | P |
| B | #1360 | Client contract v2 and deterministic generator | Behaviour | Contract, schema derive, generator, generated artifacts, contract check | A, E1 |
| C | #1361 | Shell generated surface | Behaviour | Generated parser/help/renderers/labels; exhaustive enum | B |
| D1 | #1362 | Browser generated foundation | Behaviour | Generated API/types/COMMANDS/routes; generic form/table/detail; first screens | B |
| D2 | #1363 | Browser screens and gap closure | Behaviour | Remaining screens, chart layout, all eight gaps, raw JSON, preview, help topics | D1 |
| E2 | #1364 | Server action availability and contract hash | Behaviour | Populate `allowed_actions`; `/version` hash; mismatch tests | E1 |
| F | #1365 | Conformance corpus and gate mutation tests | Behaviour | DOM field maps, shell `--json` corpus, mutation tests, old parity test replacement | B |
| G | #1366 | Delete obsolete artifacts, regenerate docs, bump 1.7.0 | Behaviour | Deletions, docs, changelog, version consistency, release note draft | C, D2, E2, F |
| H | #1367 | Release v1.7.0 | Behaviour | Readiness, release PR, release note, annotated tag, GitHub release, cleanup | G |

### 8.2 Issue bodies

Each issue body follows the AGENTS §8 format and is under roughly 15 lines:

```text
Goal: two or three sentences.
Scope: short bullet list.
Done when: short bullet list of observable conditions.
Claim type: Behaviour Claim | ADR (Architecture Decision).
```

P0 writes the exact bodies from this table. The parent body:

```text
Goal: Make 100% content and behaviour parity between the browser GUI and the CLI a generated, enforced invariant, then release it as v1.7.0.
Scope:
- One client contract; generated Rust and TypeScript surfaces; server-owned action availability; contract hash; conformance corpus; docs; deletion of obsolete parity artifacts.
Done when:
- A difference fails the gate; every child is Done; the full gate and composed tier pass; v1.7.0 is tagged.
Claim type: Behaviour Claim.
```

Child bodies use the deliverable and acceptance criteria in section 8.4.

### 8.3 Waves, branches, and parallel ownership

One agent and one worktree per leaf. No two agents write the same file. The human authorizes
parallel execution for waves 3–5 under D9. Every wave starts from the current `main` after the
previous wave merges; the PR records the base commit.

| Wave | Issues | Parallel | Branch pattern | Worktree pattern | File ownership |
|---|---|---|---|---|---|
| 0 | P | serial | `docs/1357-strict-parity-plan` | `quant-rule--1357-strict-parity-plan` | `docs/execution-plans/2026-12-01/`, AI log, issue/board records |
| 1 | A, E1 | parallel | `arch/1358-one-contract-two-hosts`, `feat/1359-api-parity-fields` | sibling worktrees | A: `docs/adr/2026-12-01/`; E1: `crates/quantrule-api/src/` |
| 2 | B | serial | `feat/1360-client-contract-generator` | sibling worktree | `contracts/`, `crates/quantrule-governance/src/contract/`, `crates/quantrule-governance/src/checks/`, generated outputs, `surface.json` |
| 3 | C, D1, E2, F-scaffold | parallel | `feat/1361-shell-generated`, `feat/1362-browser-foundation`, `feat/1364-actions-contract-hash`, `test/1365-conformance-corpus` | sibling worktrees | C: `crates/quantrule-shell/`; D1: `apps/web/`; E2: `crates/quantrule-*-service/`; F: `tests/conformance/`, `crates/quantrule-governance/src/checks/client_parity.rs` |
| 4 | D2, F-final | D2 serial; F final after C/D2/E2 | `feat/1363-browser-screens-parity`, `test/1365-conformance-corpus` | sibling worktrees | D2: `apps/web/`; F: `tests/conformance/`, governance checks, `tools/gate.sh` |
| 5 | G | serial | `docs/1366-parity-cleanup-v1.7.0` | sibling worktree | `docs/`, `CHANGELOG.md`, `Cargo.toml`, `apps/web/package.json`, release note draft |
| 6 | H | serial | `chore/1367-release-v1.7.0` | sibling worktree | `CHANGELOG.md`, `docs/releases/`, release readiness record |

The parent P stays in `In Progress` while any child is `Todo` or `In Progress`; `In Review` when
all open children are `In Review` or `Done` and at least one is `In Review`; `Done` only when every
child is `Done`.

### 8.4 Per-issue acceptance

| ID | Done when |
|---|---|
| P | #1357 | Plan committed; issues created with claim types; board fields set; all children Done; v1.7.0 tagged; worktrees/branches removed; historical records retained |
| A | #1358 | ADR merged and indexed; decision, alternatives (generated clients, shared WASM core, stricter tests), consequences, and verification recorded; under 110 lines |
| E1 | #1359 | `allowed_actions: Vec<ActionId>` on the record types; `VersionInfo.client_contract`; `ActionId`/`ErrorSpec`/`ViewSpec`/`CommandSpec` types; schema derives; unit tests; no service behaviour changed |
| B | #1360 | Contract covers all 67 commands; generation deterministic; `qr-governance contract check` passes; generated artifacts compile; contract hash stable; schema validation rejects a fake command/option/field/route/error; `surface.json` generated |
| C | #1361 | Generated `Command`/parser/help/renderers/labels; exhaustive `match`; shell text and `--json` cover every `FieldSpec`; all shell tests pass; no hand-written command names/options/routes |
| D1 | #1362 | Generated `CommandId`, `COMMANDS`, types, route builders; `CommandForm`, `RecordTable`, `RecordDetail`, `ActionButton`, `RawJson`; `Record<CommandId, ScreenBinding>` exhaustive; `svelte-check` clean; at least datasets/configs migrated |
| D2 | #1363 | All remaining screens migrated; chart is a layout over generated series fields; `simulation unmark` any mark; check `verdict` exact; `simulation show` created_at/counts; `research compare` ids/digests; version contracts; signal limit; neutral mark; list defaults; raw JSON; preview/dry-run; help topics; profile scope; accessibility; E2E green |
| E2 | #1364 | `allowed_actions` populated in runs, stages, research, packs, simulations, datasets, history; `/version` returns `client_contract`; shell and browser block on mismatch; state matrix tests |
| F | #1365 | Conformance corpus covers every command, option, default, error, precondition, empty/null, unauthorized, 503; browser DOM `data-field`/`data-value` equals shell `--json`; mutation tests fail on a fake difference; old parity tests deleted/replaced; no orphan routes; zero exceptions |
| G | #1366 | Obsolete current tests/fixtures/docs deleted; historical records retained; generated command tables current; README/manual/architecture updated; `Cargo.toml` and `apps/web/package.json` are 1.7.0 with a consistency check; changelog `[Unreleased]` and release-note draft; record map updated |
| H | #1367 | Readiness record; full gate and composed tier; Firefox and Chromium; no open Critical finding; release PR merged; annotated `v1.7.0` tag pushed; GitHub release; `qr-governance release note --tag v1.7.0`; verification; cleanup |

### 8.5 Pull requests

Each child has one PR with the AGENTS §8 fields:

```text
Summary: two or three sentences.
Closes #<issue>
Workflow: <workflow> + <document>
Records: <IDs>
Changes: short bullets
Verification: table with command and observed result
Changelog: entry or reason none is needed
Risks: relevant or "None"
Claim type: ...
Quant validation: not applicable for parity; metadata-only record for H
AI transparency: docs/ai-transparency-log/2026-12-01/<issue>-<slug>.md
```

Review roles: Architect for A/B, Test Engineer for C/D/F, Code Reviewer for every PR, Release /
Operations Verifier for G/H, Security and Privacy Reviewer not required (no new trust boundary or
secret), Quant Validator for the model oracle metadata check in H. If independent agents are not
available, the orchestrator discloses the sequential role passes; no claim of independent review
is made.

### 8.6 Board lifecycle

- P0 opens the parent and children in `Todo`, each with exactly one claim type.
- Before the first change, move the leaf to `In Progress`, set `Start date` to the UTC date, create
  the worktree/branch.
- When the PR is open and checks are green, move to `In Review`.
- After human acceptance, merge, acceptance-criteria verification, and worktree/branch cleanup,
  move to `Done` and set `Closed date`.
- The board is append-only. No item is deleted, archived, removed, or bulk-cleaned. `Done` items
  stay. PR items are labelled `Item type = Pull request` and carry the claim type.
- Parallel authorization: D9 permits the wave 3–5 leaves to be `In Progress` at the same time, one
  agent per leaf and one worktree per leaf. No two agents write the same file.

## 9. Verification

### 9.1 Commands

Run in each affected worktree; the full gate uses a target directory inside that worktree:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo test -p quantrule-shell
cargo test -p quantrule-governance
qr-governance check --all
qr-governance contract check
cd apps/web && bun install --frozen-lockfile && bun run check && bun test && bun run build && bun run e2e
cd apps/web && bunx playwright test --project=firefox
tools/gate.sh
make up && tools/test_tiers.sh composed && make down
```

The release also runs `qr-governance release note --tag v1.7.0`, the image digest/SBOM/CVE
readiness check, and the no-Critical-finding check.

### 9.2 Conformance corpus

For every command, the corpus has a case for:

- the minimal success and the full success with every option;
- each option default and each enum value;
- each positional and each invalid value;
- each `allowed_actions` state, including locked, archived, absent, unauthorized, degraded, 503;
- each error code and message;
- an empty list, a null measurement, and a recorded zero;
- a repeat run proving deterministic output.

Each case runs the shell with `--json` and the browser through Playwright against the same mock
gateway. The comparison is `(command, options, method, path, status, error_code, field, raw value)`
plus the ordered rendered field list. The browser exposes `data-field` and `data-value` for every
field, including chart series fields and table rows. The shell `--json` is the canonical raw view.

### 9.3 Gate mutation tests

The gate must reject, with a clear message:

- a new command with no shell handler or no browser binding;
- a new option with no form control or no parser flag;
- a new response field with no view or an unapproved internal entry;
- a new route with no command, or a command route with no operation;
- a new error code with no client mapping;
- a new action with no server population;
- a changed default, usage, or test id;
- a stale generated artifact;
- an exception or waiver;
- a contract hash mismatch;
- a presentation-only entry without approval.

Each mutation test adds the difference in a temporary copy, runs the checker, asserts failure, and
removes the copy. A green mutation test suite is the proof that the gate is real.

### 9.4 Docs

`qr-governance check --all` includes the existing doc-length, links, command-surface, manual,
labels, and client-parity checkers. The contract generator owns the command tables in README,
`docs/architecture/command-surface.md`, and `docs/manual/09-command-reference.md`; the prose is
updated in G. `docs/architecture/client.md` describes the generated surface, the contract hash,
and the conformance tier. `docs/architecture/README.md` lists the ADR. The record map is updated.

### 9.5 Release

The release readiness record is `docs/reports/<release-date>/v1.7.0-readiness.md`. It records the
full gate, composed tier, Firefox/Chromium, governance, port parity, image digest, SBOM hash, CVE
summary, `Image signature: none (ADR-PC-001)`, the model oracle metadata diff, the rollback
(revert to v1.6.3; the v1.7.0 tag is immutable), and the tag/changelog links.

## 10. Risks and recovery

| Risk | Mitigation | Recovery |
|---|---|---|
| Generator is complex and becomes a new source of truth | One contract; deterministic output; schema-derived fields; mutation tests | Revert B; the old clients remain on `main`; no partial generated surface is released |
| `schemars` cannot represent a type | Try `#[schemars(with = ...)]`; if impossible, stop and request a fallback | Keep the old hand-written type for that command behind a stop; do not add a silent exception |
| Generated UI loses the bespoke workbench/chart UX | Keep layouts and the chart as custom compositions; generate fields/inputs, not the whole page | Adjust the layout in D2; the contract stays |
| `allowed_actions` needs a new read or migration | Compute from existing state; if not possible, stop | Add the read behind the service trait only with a new approval |
| Version bump changes the model object | Regenerate the oracle; prove the diff is only the version string | If any reading/event/report value changes, stop and route to the Quant roles |
| Deleting old tests loses coverage | Delete only after the conformance corpus covers the command; compare coverage | Restore the file from Git and keep it until the gap is closed |
| Parallel writes conflict | File ownership table; contract/generator frozen by B; one agent per worktree | Stop the conflicting worktree; rebase the other; re-run the gate |
| Contract hash cycle | Hash the contract and schema, not the generated files that embed it | Recompute the hash in B; both clients embed the same constant |
| Composed tier unavailable | Docker required; the row is `Blocked` | Do not claim Verified; the human decides whether to wait |
| Tag already exists or cannot be pushed | Check `git tag` and remote before H | Stop; do not move or reuse a tag; request a new version decision |
| Board item deletion pressure | The board is append-only | Keep the item; record the history; never bulk-clean |

## 11. Stop conditions

Stop and request human direction when:

- a command's name or meaning must change (reserved to the human);
- a new dependency beyond `schemars` is needed;
- `schemars` cannot represent a response type and a fallback is required;
- `allowed_actions` needs a schema migration or a new service read;
- a generated UI cannot preserve a required interaction without a new architecture decision;
- the model oracle diff is not metadata-only;
- the full gate or composed tier is unavailable or fails in a way that expands scope;
- a verification row fails and the fix changes the approved scope;
- a worktree or branch cannot be cleaned safely;
- the `v1.7.0` tag exists, or a published tag would need to be moved;
- a board item would need to be deleted, archived, or reopened;
- a historical record would need to be rewritten.

## 12. Deletion and retention

Delete only current duplicates after their replacement is green:

- `apps/web/src/lib/clientParity.test.ts` and `crates/quantrule-shell/tests/client_parity.rs`
  (replaced by F; delete after the conformance corpus is green).
- `tests/fixtures/client-parity/view.json`, `view-49.json`, and `simulation-create.json` if no
  longer referenced; keep `api.json` if it becomes a conformance case. Update the fixture README.
- `apps/web/src/lib/capabilities.ts` and `apps/web/src/lib/commandHelp.generated.ts` (replaced by
  generated `COMMANDS`/`COMMAND_HELP`; keep the generated path if the Help panel imports it).
- `apps/web/src/lib/types.ts`, `api.ts`, and the hand-written route/path functions (replaced by
  generated types and route builders; keep the module path if imports remain).
- `crates/quantrule-shell/src/command/help.rs`, `parse/*`, and the hand-written `output/*`
  renderers (replaced by generated tables and generic renderers; keep the dispatch handlers).
- The `exceptions` and `waivers` arrays and the test-id-counting parity tests.
- The hand-maintained command table rows in `docs/architecture/command-surface.md`,
  `docs/manual/09-command-reference.md`, and the README command table, replaced by generated
  markers and prose that does not duplicate the table.
- Any stale reference to `1.5.2`, `1.6.3`, 62 commands, 49 commands, or the old 67-command
  hand-maintained count in current docs and current tests.

Retain:

- Every historical execution plan, audit, ADR, release note, released changelog section, and
  board item. Do not rewrite `docs/execution-plans/2026-11-30/1332-strict-client-parity.md`; mark
  it superseded by the new ADR and plan in the record map.
- The E2E user-journey tests; adapt them to the generated components, do not delete them.
- The `Done` board items; cleanup removes worktrees and branches only.

## 13. Release v1.7.0

1. G bumps the workspace version to `1.7.0` in `Cargo.toml`, `apps/web/package.json`, and
   `Cargo.lock`; it adds a version-consistency check that the Cargo version, the web package
   version, and the release note tag agree.
2. G updates `CHANGELOG.md` under `## [Unreleased]`; H creates `## [1.7.0] - <release-date>`.
3. G drafts `docs/releases/<release-date>/v1.7.0.md`; H finalizes it with scope, verification,
   risks, rollback, tag, and changelog link, and updates `docs/releases/README.md` and the current
   tag note in the changelog preamble.
4. H regenerates the model-service oracle for the embedded `1.7.0` string; the Quant Validator
   proves the object diff is the version string only and no reading, event, or report value
   changed; the release note records the model object identity change.
5. H runs the readiness: full gate, composed tier, Firefox and Chromium, governance, port parity,
   no open Critical finding, release note check, version consistency, docs current.
6. H opens the release PR, gets green checks and review, merges to `main`.
7. From `main`, H creates the annotated tag `v1.7.0` and pushes it; it creates the GitHub release
   from the release note if the repository uses one. The tag is never moved, deleted, or reused.
8. H verifies the tag, release note, changelog, and version; cleans the worktree and branches;
   moves the issues to `Done` and keeps the board items.

The release tag is authorized by the human instruction of 2026-12-01 and the plan approval. If any
readiness row is not `Pass` or human `Accepted risk`, H stops and does not tag.

### Closure evidence

| ID | Evidence |
|---|---|
| CE-01 | Issue tree #1357–#1367 with one claim type per issue (ADR for #1358, Behaviour otherwise); PRs #1368–#1382; each leaf in its own worktree and branch; final `git worktree list` is `main` only. |
| CE-02 | ADR `docs/adr/2026-12-01/1358-one-contract-two-hosts.md`; 110 lines; merged in #1369; indexed in `docs/architecture/README.md`. |
| CE-03 | `allowed_actions`, `ActionId`, `VersionInfo.client_contract`, `CommandSpec`, `ViewSpec`, and `ErrorSpec` merged in #1370; schema and unit tests pass in CI. |
| CE-04 | `contracts/client-surface.json` v2; `qr-governance contract check` reports `contract ok: 67 commands, 78 views, 37 errors`; generation, staleness, hash, and mutation tests merged in #1372. |
| CE-05 | Generated shell table, parser sets, help, labels, and topics merged in #1374; `cargo test -p quantrule-shell` passes; no hand-written command registry remains. |
| CE-06 | Generated TypeScript bindings, forms, tables, actions, and raw JSON merged in #1375; exhaustive `Record<CommandId, ScreenBinding>`; `bun run check` reports 0 errors and 0 warnings. |
| CE-07 | D2 slices #1377 and #1378 plus gap slice #1371; all 67 screens bound; E2E covers check verdict, show counts, research compare, version, signal limit, neutral mark, mark deletion, and list defaults. |
| CE-08 | Server-owned action matrices in the evidence, data, and simulation services; `/version` carries `client_contract`; shell and browser block on mismatch; state-matrix tests merged in #1373. |
| CE-09 | Conformance suite and gate mutations merged in #1380: 246 web tests, 88 Chromium E2E, 88 Firefox E2E, zero exceptions, two presentation-only entries, no orphan route. |
| CE-10 | Docs, version, deletion, and release records merged in #1376 and #1381; `qr-governance check --all` reports `governance check ok`; Cargo, web package, and contract are 1.7.0; the stale scan leaves only historical records; the release index names v1.7.0. |
| CE-11 | Main CI on `3345c28b` passed (run 46577523225); the tag Release workflow `Gate` passed; local `cargo fmt --all -- --check` is clean, clippy reports 0 warnings, workspace tests report 0 failed, and rustdoc reports 0 warnings; the readiness record carries the result. |
| CE-12 | Tag `v1.7.0` is an annotated tag at `3345c28b7e1a05bb5da937f7ff1ad96077cab33e` with object `2d99a0ad44875a05883abe9fde9588e36696ba5e`, pushed and resolved by `qr-governance release note --tag v1.7.0`. Release workflow 46577585705 passed Gate, both CLI jobs, Browser and tooling, Image/SBOM/CVE, and Publish; image `ghcr.io/quant-rule/quantrule-platform:v1.7.0` digest `sha256:d4cbcc9e…`; SBOM `53a117ea…`; CVE `27497b8c…` (0 Critical); `/health` reported the digest; composed printed `up=0 composed=0` with equal v4/v5 digests; the published GitHub release body is the final note. |
| CE-13 | `git worktree list` is `main` only; task branches are deleted locally and remotely; #1357 and #1367 are Done with Closed date 2026-12-01; all 26 parity issue/PR items carry `Item type`, `State`, `Claim Type`, and `Status`; the two merged PRs whose state lagged (`#1373`, `#1380`) are Closed with Closed date 2026-12-01; every retained item keeps its history. |
| CE-14 | 14 AI transparency logs under `docs/ai-transparency-log/2026-12-01/`, covering #1357–#1367 (three slices for #1363), each with intent, verification, and learning. |

## Verification table

`Observed`, `Status`, `Reviewer`, and `Date` are filled during execution and review. `Status` is
`Pass`, `Fail`, `Blocked`, `Pending`, or `Accepted risk`. A plan is not `Verified` while any row
is `Pending`, `Fail`, or `Blocked`.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | P plan | Plan approved and committed; parent and children created with one claim type | Plan file; issue list; board | Approved; parent + 9 children | CE-01 — plan approved; #1357–#1367 created with a claim type | Pass | Planner | 2026-12-01 | Implementer self-check |
| V02 | P worktrees | One branch and worktree per leaf; base commit recorded | `git worktree list`; PR base | No shared worktree; clean base | CE-01 — one worktree and branch per leaf; all removed | Pass | Implementer | 2026-12-01 | Implementer self-check |
| V03 | A ADR | Contract-first decision, alternatives, consequences, verification recorded and indexed | ADR file; `docs/architecture/README.md` | Merged; under 110 lines | CE-02 — ADR 110 lines, merged in #1369 | Pass | Architect | 2026-12-01 | Implementer self-check |
| V04 | E1 API fields | `allowed_actions`, `ActionId`, `client_contract`, `CommandSpec`, `ViewSpec`, `ErrorSpec` derive and serialize | `cargo test -p quantrule-api` | Compiles; schema derived; no service change | CE-03 — API fields and schema merged in #1370 | Pass | Architect | 2026-12-01 | Implementer self-check |
| V05 | B contract | All 67 commands with options, positionals, defaults, ops, fields, actions, errors, browser binding | `qr-governance contract check` | No missing or duplicate entry | CE-04 — 67 commands, 78 views, 37 errors; contract check ok | Pass | Architect | 2026-12-01 | Implementer self-check |
| V06 | B generation | Two generations are byte-identical; no clock or random input | `qr-governance contract generate --write` twice; `git diff` | Empty second diff | CE-04 — generation and staleness tests green | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V07 | B staleness | Hand edit or stale generated file fails | Mutation test | Gate fails | CE-04 — mutation tests reject a fake or stale artifact | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V08 | B surface/docs | `surface.json`, README, command-surface, manual table generated | Generator; `qr-governance check --all` | No hand-maintained duplicate | CE-04 — surface and docs generated; governance ok | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V09 | B hash | Contract hash is stable and not cyclic | Hash value; build twice | Same hash; both clients embed it | CE-04 — one hash embedded in API, shell, and web | Pass | Architect | 2026-12-01 | Implementer self-check |
| V10 | C shell | Generated `Command`, parser, help, labels, renderers; exhaustive match | `cargo test -p quantrule-shell`; `cargo clippy` | Compiles; no hand-written names/options | CE-05 — generated shell table, help, options, topics; tests green | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V11 | C input | Every option, positional, default, and enum accepted/rejected identically | Shell cases in the conformance corpus | Same valid/invalid set | CE-09 — conformance options, defaults, and enums match | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V12 | C output | Shell text and `--json` cover every `FieldSpec` | Conformance corpus; golden text | No missing field | CE-09 — DOM `data-field`/`data-value` equals shell `--json` | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V13 | D1 foundation | Generated `CommandId`, `COMMANDS`, types, routes; `Record<CommandId, ScreenBinding>` exhaustive | `bun run check` | 0 errors; new command fails type-check | CE-06 — exhaustive binding; `bun run check` 0/0 | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V14 | D1 renderers | `CommandForm`, `RecordTable`, `RecordDetail`, `ActionButton`, `RawJson` generated | Unit + Playwright | Every option/field/action rendered | CE-09 — generated form, table, detail, action, raw JSON tests | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V15 | D2 screens | All screens migrated; chart is a layout over generated series fields | Playwright; `data-field` map | No hand-written field list | CE-07 — all 67 screens bound; chart layout only | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V16 | D2 unmark | Browser can delete any mark by id; locked after decision | Playwright; shell `simulation unmark` | Same route and state | CE-07 — arbitrary mark deletion; locked after decision | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V17 | D2 check | Browser renders `verdict` (`underpowered`, `no_pattern`, `survives`), `passed`, failures, sides | Conformance case | Same words as shell | CE-07 — exact verdict words | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V18 | D2 simulation show | Browser renders `created_at` and `counts` | Conformance case | Same values as shell | CE-07 — `created_at` and counts rendered | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V19 | D2 research compare | Browser renders candidate/baseline ids and digests | Conformance case | Same values as shell | CE-07 — candidate/baseline ids and digests rendered | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V20 | D2 version | Browser renders every contract line | Conformance case | Same values as shell | CE-07 — every version contract line rendered | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V21 | D2 signal limit | Browser exposes `signal list --limit` | Playwright; route query | Same option and default | CE-07 — signal limit option and default | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V22 | D2 neutral mark | Browser can record `quality=neutral` | Playwright; route body | Accepted; shell parity | CE-07 — neutral quality accepted | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V23 | D2 defaults | List limits 50 and history excludes archived by default in both | Conformance case | Same rows and defaults | CE-07 — list 50; history excludes archived | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V24 | D2 JSON/preview/topics | Raw JSON, dry-run preview, glossary/workflows reachable in both | Playwright; shell output | Same content | CE-07 — raw JSON, preview, glossary, workflows reachable | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V25 | E2 actions | Every record publishes `allowed_actions` from its state | State matrix tests | Same actions in both clients | CE-08 — server-owned action matrix; state tests green | Pass | Architect | 2026-12-01 | Implementer self-check |
| V26 | E2 hash | `/version` returns the contract hash; mismatch blocks the client | Integration test; Playwright | `client.contract_mismatch` | CE-08 — `client.contract_mismatch` blocks a stale client | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V27 | F corpus | Every command, option, default, error, precondition, empty/null, unauthorized, 503 | `tools/test_tiers.sh` or conformance runner | All cases present and green | CE-09 — corpus covers commands, options, errors, preconditions | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V28 | F DOM map | Browser `data-field`/`data-value` equals shell `--json` | Conformance runner | Zero differences | CE-09 — zero DOM/JSON differences | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V29 | F mutation | Fake command/option/field/route/error/action/binding/default/waiver fails | Mutation suite | Every mutation rejected | CE-09 — every mutation rejected | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V30 | F zero exceptions | No `exceptions` or `waivers`; only approved presentation-only entries | Contract check | Zero; two approved entries | CE-09 — zero exceptions; two presentation-only entries | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V31 | F old tests | Old parity tests/fixtures removed after replacement | `git grep`; test suite | No references; no coverage gap | CE-09 — old parity tests and `view-49` removed | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V32 | F routes | Every browser fetch is generated; no orphan route | Route inventory test | Zero orphans | CE-09 — generated routes; no orphan fetch | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V33 | F addressability | Every record opens by id in both clients; deep links work | Playwright; shell cases | Same record | CE-09 — record-by-id and deep links tested | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V34 | F profile scope | Generated calls carry the profile; a switch clears stale rows | Playwright profile tests | No stale row | CE-09 — profile switch clears stale rows | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V35 | F accessibility | Generated forms/controls have labels, keyboard access, and the chart remains accessible | Playwright/a11y checks | No regression | CE-09 — labels, keyboard, and chart accessibility tested | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V36 | Web unit | `bun test` | `cd apps/web && bun test` | 0 failed | CE-09 — `bun test`: 246 passed | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V37 | Web check | `bun run check` | `cd apps/web && bun run check` | 0 errors, 0 warnings | CE-09 — `bun run check`: 0 errors, 0 warnings | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V38 | Web build | `bun run build`; bundle budget | Build output | Build passes; budget met | CE-09 — `bun run build` passed | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V39 | Chromium | `bun run e2e` | Playwright | All pass | CE-09 — 88 passed Chromium | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V40 | Firefox | `bunx playwright test --project=firefox` | Playwright | All pass | CE-09 — 88 passed Firefox | Pass | Test Engineer | 2026-12-01 | Implementer self-check |
| V41 | Rust fmt | `cargo fmt --all -- --check` | Command | Clean | CE-11 — `cargo fmt --all -- --check` clean | Pass | Code Reviewer | 2026-12-01 | Local run 2026-12-01 |
| V42 | Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | Command | No warnings | CE-11 — clippy no warnings | Pass | Code Reviewer | 2026-12-01 | Local run 2026-12-01 |
| V43 | Workspace tests | `cargo test --workspace --no-fail-fast` | Command | 0 failed | CE-11 — workspace tests: 0 failed | Pass | Test Engineer | 2026-12-01 | Local run 2026-12-01 |
| V44 | Rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | Command | No warnings | CE-11 — rustdoc: 0 warnings | Pass | Code Reviewer | 2026-12-01 | Local run 2026-12-01 |
| V45 | Governance | `qr-governance check --all` | Command | `governance check ok` | CE-10 — `governance check ok` | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V46 | Full gate | `tools/gate.sh` | Command | `gate passed: full` | CE-11 — main CI Gate on `3345c28b` passed | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V47 | Composed | `make up && tools/test_tiers.sh composed && make down` | Command | Pass; digest equal | CE-12 — `up=0 composed=0`; v4/v5 digests equal | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V48 | Port parity | `qr-governance check --checker port-parity` | Command | ok; no engine change | CE-10 — port-parity check passed; no engine change | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V49 | G docs | Architecture, README, manual, command surface, record map current | Doc review; `qr-governance check --all` | No stale duplicate | CE-10 — README, architecture, manual, and surface aligned | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V50 | G deletion | Obsolete current tests/fixtures/docs deleted; historical retained | `git status`; `git grep` | No obsolete reference; history intact | CE-10 — obsolete artifacts deleted; history retained | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V51 | G changelog | `## [Unreleased]` entries and release note draft | `CHANGELOG.md`; `docs/releases/` | Present; grouped by type | CE-10 — changelog `1.7.0` section present | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V52 | G version | Cargo, web package, and release tag agree at 1.7.0 | Version check | All 1.7.0 | CE-10 — Cargo, web, and contract all 1.7.0 | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V53 | G model oracle | `1.7.0` oracle regeneration changes only the version string | `cargo test -p quantrule-model-service`; JSON diff | No reading/event/report change | CE-10 — oracle metadata-only; hash `fbc424…`; key unchanged | Pass | Quant Validator | 2026-12-01 | Sequential Quant Validator pass; not independent |
| V54 | H readiness | Full gate, composed, browsers, governance, no Critical finding | Readiness record | All pass | CE-12 — readiness record `Released` | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V55 | H release PR | Changelog, release note, version, docs merged | PR | Merged | CE-12 — release records merged in #1381 | Pass | Human | 2026-12-01 | Human-authorized merge |
| V56 | H tag | Annotated `v1.7.0` created from `main` after merge and pushed | `git tag -v`; `git ls-remote` | Tag present; never moved | CE-12 — tag target `3345c28b`; object `2d99a0ad`; pushed | Pass | Release Verifier | 2026-12-01 | Human-authorized annotated tag; unsigned by design |
| V57 | H release note | `qr-governance release note --tag v1.7.0` resolves; index updated | Command | Note resolved | CE-12 — `release note --tag v1.7.0` resolved the note | Pass | Release Verifier | 2026-12-01 | Implementer self-check |
| V58 | H cleanup | Worktrees and local/remote branches removed; board Done; items retained | `git worktree list`; `git branch -a`; board | Clean; history retained | CE-13 — main only; task branches deleted; #1357/#1367 Done | Pass | Implementer | 2026-12-01 | Record PR branch removed after merge |
| V59 | AI logs | One log per work item with material AI use, verification, rejected suggestions | `docs/ai-transparency-log/2026-12-01/` | Present | CE-14 — 14 logs present | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V60 | PR/board format | Every issue/PR has a claim type, required fields, and board item | Issue/PR review | No defect | CE-13 — 26 parity items carry Claim Type; issues and PRs have required fields | Pass | Planner | 2026-12-01 | Board Claim Type, Status, Start date, and Closed date set |
| V61 | No stale version | No current reference to 1.5.2, 1.6.3, 62/49 commands, or old parity count | `git grep` | Only historical records | CE-10 — only historical references remain | Pass | Code Reviewer | 2026-12-01 | Implementer self-check |
| V62 | Release index | `docs/releases/README.md` current tag and row updated | Doc review | v1.7.0 | CE-10 — release index and current-tag map updated | Pass | Release Verifier | 2026-12-01 | Implementer self-check |

## 15. Closure

After each child merges: run `qr-governance worktree check`, archive local data if present, remove
the worktree, delete the local and remote task branches, move the issue to `Done`, and keep the
board item. Do not remove the parent until every child is `Done` and v1.7.0 is tagged and verified.
After H: confirm the tag, release note, changelog, version check, and cleanup; the parent is
`Done`; the board keeps the full history. The plan is `Verified` only when every row is `Pass` or a
human-recorded `Accepted risk`.
