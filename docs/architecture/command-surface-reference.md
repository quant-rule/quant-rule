# Command Surface — Contract and Operations

- Status: Current in the working tree; 111 commands generated from `contracts/client-surface.json`. The v1.9.3 tag shipped 92 commands. The gateway-client surface was formerly released as v0.9.0 (prepared as v1.0.0); the stage, research, operations, research-artifact, accounts, simulation, and document export slices were added later.
- Continuation of: [`command-surface.md`](command-surface.md)
- Owner: Human
- Part of: [`docs/architecture/README.md`](README.md)
- Claim type: Behaviour Claim

## 1. Why the surface is command-first

QuantRule has one client contract and two clients. The browser client and the
command shell both speak `quantrule.api/v1` through the gateway
([`http-api.md`](http-api.md)). The shell is primarily for agents and remains the
stable command interface; the browser client is the human workstation. Feature
parity is required, and a capability that only one client can reach is a parity
gap, not a completed capability.

The shell is a thin client. It parses one command, usually makes one gateway
call, and renders the contract type that comes back; `run fetch`, `stage fetch`,
`stage explain`, and `stage events` read more than one operation. It has no engine dependency, opens no
local database, and executes no pipeline stage. Every capability is a server
capability; the shell is one way to type it.

The surface follows six rules:

1. **Command-first.** Every command has a stable name, its arguments, its output
   shape, and its error behavior.
2. **Reference-first.** A gateway operation names an identifier — `data_version`,
   `config_id`, `run_id`, `sim_id` — never a server filesystem path. Local paths
   are client-native import/export arguments only (`dataset upload <csv-path>`,
   `config upload <directory>`, fetch/download targets): the client reads or
   writes those bytes locally and never sends the path to the gateway. The
   server owns its filesystem.
3. **One call, with named exceptions.** A command makes one gateway operation and prints its result.
   `run fetch`, `stage fetch`, `stage explain`, and `stage events` read more than
   one operation because the contract exposes their parts separately.
4. **No stubs.** A command appears in `help`, the README, and a tutorial only
   when it is implemented and tested.
5. **Deterministic output.** The same response prints the same bytes. Lists are
   sorted where the gateway order is not part of the contract; no command reads
   the local clock or renders a timestamp the server did not send.
6. **Human acceptance.** The server measures, decides, fills, accounts, and
   evaluates. The shell displays. No command declares an edge or accepts a
   strategy.

## 2. Stage contract

The pipeline stages still exist; the shell no longer runs them. A run is the
full pipeline, and inspection is read-only.

| Stage | Engine | Reached through |
|---:|---|---|
| 1 | Data Engine | `dataset upload`, `inspect candles`, `inspect timeframes` |
| 2 | Model Engine | `run submit`, `inspect events` |
| 3 | Strategy Engine | `run submit` |
| 4 | Execution Engine | `run submit` |
| 5 | Portfolio Engine | `run submit` |
| 6 | Qualification Engine | the run's evidence artifact set |
| 7 | Analytics Engine | the run's result artifact set |
| — | Backtest orchestration | `run submit`, `run status`, `run fetch` |

The stage names are fixed. Model "predictions" are measurements; strategy
"edge" is a research verdict about decisions, not an engine output;
qualification "verdict" is evidence status, not acceptance.

## 4. Output and identity rule

- The shell prints the values the gateway sent. It does not average, relabel, or
  derive a measurement. A missing value is `none` or a null in the JSON view,
  never zero.
- `run fetch` verifies each downloaded artifact against the record's size and
  SHA-256 before writing it, and refuses an artifact name that is not a safe
  relative path.
- A failed call prints the envelope's stable code and message, for example
  `error: run.not_found: run is unknown`. The shell never turns a refused profile
  into a silent default.
- The shell stores the local default profile, `session.json` (the CLI session
  token, email, user id, and default profile), and `pending-login.json` (the
  email awaiting a code) under `QUANTRULE_HOME` (default `$HOME/.quantrule`,
  then `$USERPROFILE/.quantrule`, then `$HOMEDRIVE$HOMEPATH/.quantrule`).
  The credential files are mode 600 on Unix; Windows uses the user-profile ACL.
  It stores no result and no data.

The gateway base comes from `QUANTRULE_API_URL`; the default is
`http://127.0.0.1:8080/api/v1`. A relative, malformed, or non-HTTP(S) value is
a usage error before any request. A malformed stored `session.json` is parsed
only when no explicit or environment token is present; `auth login`,
`auth verify`, `auth logout`, and `auth status` remain available to replace or
clear it.

## 5. Discovery contract

A command exists only when all five surfaces agree:

| Surface | What it carries |
|---|---|
| `contracts/client-surface.json` | The command, options, positionals, routes, views, errors, actions, browser binding, and help topics. |
| `crates/quantrule-shell/src/command/generated.rs` | The shell command table, option/flag sets, help, and topics. |
| `apps/web/src/lib/generated/contract.ts` and `screens.ts` | The browser command/field specs and the exhaustive screen binding. |
| Generated docs | README, this registry, and the manual command table, all from the contract. |
| Checker and conformance | `qr-governance contract check`, the command-surface checker, and the client conformance tests. |

The checker reads the contract, the generated artifacts, the README table, the
registry table, the manual, and the fenced code blocks under `docs/tutorials/`.
It fails when a command is missing from any surface, when a row names a command
the contract does not have, when a tutorial invokes an unimplemented command, or
when a generated artifact is stale.

## 6. Qualification Engine boundary

The Qualification Engine is stage 6. It answers one question: **does the
evidence satisfy the human-owned acceptance criteria?** It does not answer
whether the strategy is profitable in general, and it does not accept the
strategy.

- The **human owns** the account objective, risk envelope, universe, thresholds,
  partitions, costs, and pass/fail rules. They are recorded before the run.
- The engine **evaluates** the evidence bundle and emits a verdict of `pass`,
  `fail`, or `insufficient evidence`, with reasons and evidence references.
- The engine **never** declares an edge, chooses a threshold after seeing the
  result, drops a failing criterion, or writes the human's acceptance.
- The **human makes the final acceptance decision** in a separate record. A
  `pass` may still be rejected for residual risk; a `fail` cannot be accepted as
  an edge.

The criteria contract is in
[`docs/config/2026-11-06/qualification-criteria.md`](../config/2026-11-06/qualification-criteria.md).

## 7. Adding a command

A new command lands as one coherent change:

1. Add the server capability and its contract route; the shell gains no engine.
2. Add the command to `contracts/client-surface.json` with usage, options,
   positionals, routes, views, errors, actions, browser binding, and notes.
3. Run `qr-governance contract generate --write`; it emits the shell table,
   browser contract, legacy surface, hash, and command docs.
4. Add the shell handler (the enum is exhaustive) and the browser screen binding.
5. Add the printed-output and conformance cases; run `qr-governance contract check`,
   `qr-governance check --all`, and the full gate.

A change to an existing command's meaning is not part of this checklist. It is a
contract change reserved to the human.

## 8. Sequence

| Phase | Deliverable | Status |
|---:|---|---|
| 1 | Command and artifact contracts, qualification criteria, drift checker | Merged |
| 2 | Strategy commands and decisions artifact | Merged |
| 3 | Execution command and fills artifact | Merged |
| 4 | Portfolio command and performance artifact | Merged |
| 5 | Backtest orchestration command | Merged |
| 6 | Qualification command and record | Merged |
| 7 | Analytics evaluation command | Merged |
| 8 | Independent stage verification and closure | Merged and verified locally; human acceptance pending |
| 9 | Gateway client released as v1.4.2; the gateway-client surface was first released as v0.9.0 (prepared as v1.0.0) | Implemented; parity and server dependencies tracked |
| 10 | Research artifact pack, signal and lineage surface (RA-009) | Implemented; additive to the v1.6.0 contract |

## 9. Removed in the distributed release (v0.9.0, prepared as v1.0.0)

`candles`, `candles-tolerant`, `timeframes`, `fetch`, `events`, `report model`,
`strategy explain`, `strategy run`, `execution run`, `portfolio replay`,
`backtest run`, `qualify`, `analytics evaluate`, `run check`, and `memory` are
removed from the shell. Their capability moves into the run and into read-only
inspection. Direct local data ingestion and local stage execution are gone; the shell has
no engine dependency. The retirement is recorded by `DIST-018`.
