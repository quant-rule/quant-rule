# Command Surface — the Gateway Client

- Status: Current in the working tree; 111 commands generated from `contracts/client-surface.json`. The v1.9.3 tag shipped 92 commands. The gateway-client surface was formerly released as v0.9.0 (prepared as v1.0.0); the stage, research, operations, research-artifact, accounts, simulation, and document export slices were added later.
- Document exports are server-generated tagged PDFs shared by browser download, shell export, and document email: `GET /runs/{id}/report.pdf`, `GET /research/runs/{id}/comparison.pdf[?baseline=<id>]`, and `GET /simulation/runs/{id}/review.pdf`. The browser verifies media type, schema, renderer, filename, and SHA-256 before saving and shows a server-derived receipt; the shell writes `--out` atomically and never renders a PDF. Browser Print is a separate browser-native action registered in `presentation_only`. Document email has read-only preview commands and self-email commands for run report, research comparison, and simulation review; no arbitrary recipient option exists.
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

## 3. Command registry

A command is **Implemented** only when it has a `CommandHelp` entry in the
generated table
[`crates/quantrule-shell/src/command/generated.rs`](../../crates/quantrule-shell/src/command/generated.rs),
a row in the README command table, and a runnable example in a tutorial. The
checker `qr-governance check --checker command-surface`
enforces the distinction.

<!-- BEGIN GENERATED COMMAND TABLE -->
| Command | Status | Input | Output |
|---|---|---|---|
| `overview` | Implemented | — | counts and the latest rows for each section |
| `programme` | Implemented | — | programme identity, status, premise, tier, frozen inputs, partitions, budget, cells, charter, iterations_used, and profile-scoped links |
| `models` | Implemented | — | registry version, models with indicators, owned events, computation inputs, claim grades, eligible claims, and accepted baselines |
| `model selection` | Implemented | `config_id` | strategy id, selection digest, selected model identities, baseline references, referenced claims, and claim grades |
| `model elpm` | Implemented | `data_version`, `config_id`, `--timeframe <text>`; optional `--bar <integer>` | as-of bar, model/timeframe/grid metadata, reference close, availability, coverage, out-of-range accounting, and in-grid distribution rows |
| `health` | Implemented | — | api version, aggregate state, queue depth, worker count, image digest, and one line per service |
| `dataset list` | Implemented | — | one line per dataset: data_version, name, candles, first_bar, last_bar, bytes |
| `dataset show` | Implemented | `data_version` | data_version, name, coverage, bytes, object_key, sha256, quality, created_at |
| `dataset upload` | Implemented | `csv-path`; optional `--name <text>`, `--tolerant` | created flag, then the dataset record with data_version, coverage, quality, and created_at |
| `config list` | Implemented | — | one line per config: config_id, name, origin, validity, hash |
| `config show` | Implemented | `config_id` | config_id, name, origin, valid, message, config_hash |
| `config inspect` | Implemented | `config_id` | config identity, validity, created time, run/data/model/execution/portfolio/strategy sections, and references |
| `config upload` | Implemented | `directory`; optional `--name <text>` | the configuration summary the gateway created or reused |
| `run submit` | Implemented | `data_version`, `config_id`; optional `--model-artifact <digest>` | run_id, status, created |
| `run status` | Implemented | `run_id` | run identity, optional frozen model artifact reference, stage lines, artifact lines, canonical digest, error |
| `run watch` | Implemented | `run_id`; optional `--interval <integer>`, `--timeout <integer>` | run id, status changes, and stage state/elapsed changes; --json prints one RunDetail snapshot per change |
| `run report` | Implemented | `run_id` | run identity, availability, note, portfolio metrics, and monthly returns |
| `run analysis` | Implemented | `run_id`; optional `--section <enum>` | trade, return, risk, risk-adjusted, benchmark, cost, statistical, exposure, regime, and robustness rows, each with status and reason |
| `run charts` | Implemented | `run_id`, `directory` | the run id, the target directory, and one line per written file |
| `run email` | Implemented | `run_id` | whether the configured mail transport accepted the message, the recipient, the email id, the send time, the encoded message bytes, and the included and omitted attachment candidates |
| `run export` | Implemented | `run_id`, `--format <enum>`; optional `--out <file>` | the Markdown or CSV document on stdout, or the server-generated PDF saved locally; --json prints the raw RunReport for Markdown/CSV and the DocumentExport receipt for PDF |
| `run trades` | Implemented | `run_id`; optional `--limit <integer>` | run identity, availability, note, total trade count, limit, and trade rows |
| `run equity` | Implemented | `run_id` | run identity, availability, note, and equity points |
| `run compare` | Implemented | `candidate_run_id`, `baseline_run_id` | candidate and baseline ids and statuses, availability, note, and metric rows |
| `run annotate` | Implemented | `run_id`; optional `--note <text>`, `--tags <text>` | the new version, owner, note, tags, and creation time |
| `run annotations` | Implemented | `run_id` | one line per version, newest first |
| `run list` | Implemented | `--status <enum>`, `--limit <integer>` | one line per run: run_id, status, config, data_version, submitted_at, elapsed |
| `run fetch` | Implemented | `run_id`, `directory` | the run id, the target directory, and one line per artifact |
| `run cancel` | Implemented | `run_id` | the run detail after the transition |
| `stage run model` | Implemented | `data_version`, `config_id` | stage_run_id, state, created |
| `stage run strategy` | Implemented | `model_artifact_id`, `config_id` | stage_run_id, state, created |
| `stage run portfolio` | Implemented | `decisions_artifact_id`, `config_id` | stage_run_id, state, created |
| `stage explain` | Implemented | `stage_run_id`, `--bar <integer>` | decision, side, reason, position before/after, and the published evidence fields |
| `stage list` | Implemented | `--kind <enum>`, `--status <enum>`, `--limit <integer>` | one line per stage: stage_run_id, kind, state, config, submitted_at, artifact, cited |
| `stage show` | Implemented | `stage_run_id` | identity, state, owner, config, input, provenance, attempts, error, artifact files, cited |
| `stage events` | Implemented | `stage_run_id`, `--timeframe <text>` | the event table for the timeframe and one coverage line per report timeframe |
| `stage fetch` | Implemented | `stage_run_id`, `directory` | the stage id, the target directory, and one line per artifact |
| `stage cancel` | Implemented | `stage_run_id` | the stage detail after the transition |
| `stage delete` | Implemented | `stage_run_id` | the deleted stage_run_id |
| `research create` | Implemented | `--tier <enum>`, `--hypothesis <text>`, `--partition <enum>`, `--data-version <digest>`, `--config <text>`, `--green-criteria <json>`, `--code-commit <text>`; optional `--criteria <text>`, `--baseline <text>`, `--seed <integer>`, `--analytics <boolean>`, `--confirm-holdout` | improvement_id, tier, state, manifest fields, and timestamps |
| `research validate` | Implemented | `--tier <enum>`, `--hypothesis <text>`, `--partition <enum>`, `--data-version <digest>`, `--config <text>`, `--green-criteria <json>`, `--code-commit <text>`; optional `--criteria <text>`, `--baseline <text>`, `--seed <integer>`, `--analytics <boolean>`, `--confirm-holdout` | valid, tier, partition, holdout, config and dataset windows, costs, and one check per rule |
| `research submit` | Implemented | `improvement_id` | the improvement detail with pipeline_run_id and state=submitted |
| `research list` | Implemented | `--tier <enum>`, `--state <enum>`, `--limit <integer>` | one line per run: improvement_id, tier, state, decision, created_at, submitted_at, decided_at |
| `research show` | Implemented | `improvement_id` | state, decision, note, manifest, pipeline run, canonical digest, and timestamps |
| `research compare` | Implemented | `improvement_id`; optional `--baseline <text>` | candidate and baseline ids and digests, metric rows, and an unavailability note |
| `research export` | Implemented | `improvement_id`, `--format <enum>`, `--out <file>`; optional `--baseline <text>` | the server-generated PDF saved locally with its DocumentExport receipt; --json prints the receipt |
| `research decide` | Implemented | `improvement_id`, `--decision <enum>`, `--note <text>`; optional `--confirm-consequence` | the decided improvement detail |
| `baseline list` | Implemented | — | one line per baseline: baseline_id, tier, model_version, run_id, improvement_id, accepted_by, accepted_on, scope, supersedes |
| `baseline show` | Implemented | `tier` | the baseline row, including model_version |
| `invalidation list` | Implemented | — | one line per tombstone: invalidation_id, date, commit, removed, reason, superseded_by |
| `inspect candles` | Implemented | `data_version` | data_version, name, candles, first_bar, last_bar, bytes |
| `inspect timeframes` | Implemented | `data_version` | one line per timeframe: code, bars, partial_buckets, gaps, missing, first_bar, last_bar |
| `inspect coverage` | Implemented | `data_version` | first/last bar, per-timeframe coverage share, partition overlap, holdout and 2023-exclusion flags |
| `inspect events` | Implemented | `data_version`, `--timeframe <text>` | one JSON event record per line, in the gateway's availability order |
| `verify` | Implemented | `run_id` | run_id and digest |
| `profile list` | Implemented | — | the active profile and one line per profile: id, name, datasets, runs, simulations |
| `profile create` | Implemented | `name`; optional `--id <text>` | created flag, then profile_id, name, datasets, runs, simulations |
| `profile use` | Implemented | `profile_id` | the active profile |
| `simulation list` | Implemented | `--status <enum>`, `--limit <integer>` | one line per simulation: sim_id, status, windows, marks, premise |
| `simulation create` | Implemented | `--premise <text>`, `--bundle <digest>`, `--seed <integer>`, `--criteria <text>`; optional `--inputs <text>` | the server-assigned sim_id |
| `simulation windows` | Implemented | `sim_id` | the window selection the gateway returns |
| `simulation mark` | Implemented | `sim_id`, `--chart <text>`, `--bar <integer>`, `--action <enum>`, `--quality <enum>`, `--side <enum>`; optional `--note <text>` | the server-assigned mark identity |
| `simulation marks` | Implemented | `sim_id`; optional `--origin <enum>` | one JSON mark record per line |
| `simulation review` | Implemented | `sim_id` | the review document |
| `simulation export` | Implemented | `sim_id`, `--format <enum>`, `--out <file>` | the server-generated PDF saved locally with its DocumentExport receipt; --json prints the receipt |
| `simulation oracle` | Implemented | `sim_id` | one JSON mark record per line |
| `simulation check` | Implemented | `sim_id` | the check table and verdict |
| `simulation decide` | Implemented | `sim_id`, `decision`; optional `--note <text>` | the decision record |
| `history list` | Implemented | `--kind <enum>`; optional `--include-archived`, `--limit <integer>` | one header and one deterministic line per record, including its archived state |
| `history archive` | Implemented | `--kind <enum>`, `--id <text>`; optional `--dry-run` | archived <kind> <id> |
| `history erase` | Implemented | `--kind <enum>`, `--id <text>`, `--confirm <text>`; optional `--dry-run` | erased <kind> <id> bytes=<n\|none> |
| `help` | Implemented | `topic` | plain text |
| `completion` | Implemented | `shell` | a completion script for the selected shell |
| `pack create` | Implemented | `pack.json` | the pack record with its content id, lifecycle state, object key, and hash |
| `pack list` | Implemented | `--kind <enum>`, `--state <enum>` | one line per pack: pack_id, kind, state, name, version, owner, bytes, created_at |
| `pack show` | Implemented | `pack_id` | pack identity, object key, hash, validation attempts, lifecycle events |
| `pack validate` | Implemented | `pack_id` | the updated pack record |
| `pack freeze` | Implemented | `pack_id` | the updated pack record |
| `pack retire` | Implemented | `pack_id` | the updated pack record |
| `pack fetch` | Implemented | `pack_id`, `file` | the pack id, target file, byte count, and verified hash |
| `signal create` | Implemented | `--model-artifact <digest>`, `--data-version <digest>`, `--config <text>`, `--strategy-pack <digest>` | the response schema, signal_id, artifact metadata, and created |
| `signal list` | Implemented | `--limit <integer>` | one line per signal: signal_id kind=... bytes=... created=... |
| `signal show` | Implemented | `signal_id` | signal_id, kind, bytes, created_at, object_key, sha256 |
| `signal fetch` | Implemented | `signal_id`, `file` | the signal id, target file, byte count, and verified hash |
| `run lineage` | Implemented | `run_id` | run_id, recorded_at, and one line per reference with kind, id, hash, and pack provenance |
| `simulation show` | Implemented | `sim_id` | sim_id, status, premise, bundle, inputs, inputs_digest, seed, criteria, data_version, model_version, registry_version, partition, timeframe_secs, created_at, counts, decision |
| `version` | Implemented | — | product, api, image_digest, client_contract, and one line per contract |
| `operations` | Implemented | — | stage_retention_days, stage_store, and the last cleanup or none |
| `simulation series` | Implemented | `sim_id`, `--chart <integer>`; optional `--candles <integer>`, `--context-bars <integer>` | the continuous candle slice with context, plus timeframe, marking/context ranges, candles, moving averages, panel, events, and levels |
| `simulation unmark` | Implemented | `sim_id`, `mark_id` | the simulation id and the deleted mark id |
| `simulation check show` | Implemented | `sim_id` | the stored check table and verdict |
| `simulation exit-lab` | Implemented | `sim_id`; optional `--horizon-bars <integer>`, `--target-atr <number>`, `--stop-atr <number>`, `--partial-atr <number>`, `--cost-bps <number>` | the label and check exit tables, the windows, the horizon, the cost proxy, and the claim |
| `simulation chart` | Implemented | `sim_id`, `--chart <integer>`; optional `--candles <integer>`, `--context-bars <integer>`, `--origin <enum>`, `--out <file>`, `--stdout` | the written path, byte count, timeframe, marking range, and context range; --stdout prints the SVG text |
| `simulation meta` | Implemented | `sim_id`; optional `--origin <enum>` | the label and check windows, rows with forward paths, cells, candidate, check, unmatched count, and claim |
| `auth status` | Implemented | — | mode, registration, and whether mail is configured |
| `auth login` | Implemented | `email` | requested, then the email to check |
| `auth verify` | Implemented | `code` | the signed-in user, owned profiles, and default profile |
| `auth logout` | Implemented | — | signed out |
| `auth whoami` | Implemented | — | email, user id, active profile, and one line per profile |
| `auth session list` | Implemented | — | one line per session: session id, kind, label, created, expires, last used, status |
| `auth session revoke` | Implemented | `session_id` | the revoked session id |
| `auth token create` | Implemented | `name`; optional `--expires-days <integer>` | the one-time token, session id, label, and expiry |
| `auth token list` | Implemented | — | one line per token: session id, label, expiry, last used, status |
| `auth token revoke` | Implemented | `session_id` | the revoked session id |
| `account show` | Implemented | — | email, user id, profiles, and the three notification preferences |
| `account notify` | Implemented | `--run-succeeded <enum>`, `--run-failed <enum>`, `--research-decided <enum>` | the updated notification preferences |
| `run email preview` | Implemented | `run_id` | the recipient, subject, body text, encoded message size, attachment audit, and whether an earlier send was already accepted |
| `research email` | Implemented | `improvement_id`; optional `--baseline <text>` | whether the configured mail transport accepted the message, the recipient, the email id, the send time, the encoded message bytes, and the included and omitted attachment candidates |
| `research email preview` | Implemented | `improvement_id`; optional `--baseline <text>` | the recipient, subject, body text, encoded message size, attachment audit, and whether an earlier send was already accepted |
| `simulation email` | Implemented | `sim_id` | whether the configured mail transport accepted the message, the recipient, the email id, the send time, the encoded message bytes, and the included and omitted attachment candidates |
| `simulation email preview` | Implemented | `sim_id` | the recipient, subject, body text, encoded message size, attachment audit, and whether an earlier send was already accepted |
<!-- END GENERATED COMMAND TABLE -->

The research commands are the governed improvement surface. An improvement run is a
coupled pipeline run: the config must carry a strategy, and a model-tier run still freezes
strategy and portfolio. `research show` links a succeeded canonical digest
lazily; `research decide` is the only command that records a human decision, and
an accepted decision requires the digest. A stage artifact is never a pipeline
run or a baseline.

Every command accepts `--profile <id>`, which sets `X-QuantRule-Profile`,
`--token <token>`, which sets `Authorization: Bearer` and falls back to
`QUANTRULE_TOKEN`, `QUANTRULE_TOKEN_FILE`, or the stored session in accounts
mode, and `--json`, which prints the gateway JSON instead of the human
rendering. `profile use` is the one exception: it refuses an explicit
`--profile` because the flag is a one-off selection and the command writes the
local default. With no profile flag, the shell uses the stored default and then
`default`. With no explicit, environment, or stored session token, it sends no
`Authorization` header. `QUANTRULE_CA_CERT` names a private CA bundle for an
HTTPS gateway; unset keeps the default roots.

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
inspection. Local source fetch and local stage execution are gone; the shell has
no engine dependency. The retirement is recorded by `DIST-018`.
