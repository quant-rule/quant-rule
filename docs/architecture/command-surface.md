# Command Surface — the Gateway Client

- Status: Current in the working tree; 111 commands generated from `contracts/client-surface.json`. The v1.9.3 tag shipped 92 commands. The gateway-client surface was formerly released as v0.9.0 (prepared as v1.0.0); the stage, research, operations, research-artifact, accounts, simulation, and document export slices were added later.
- Document exports are server-generated tagged PDFs shared by browser download, shell export, and document email: `GET /runs/{id}/report.pdf`, `GET /research/runs/{id}/comparison.pdf[?baseline=<id>]`, and `GET /simulation/runs/{id}/review.pdf`. The browser verifies media type, schema, renderer, filename, and SHA-256 before saving and shows a server-derived receipt; the shell writes `--out` atomically and never renders a PDF. Browser Print is a separate browser-native action registered in `presentation_only`. Document email has read-only preview commands and self-email commands for run report, research comparison, and simulation review; no arbitrary recipient option exists.
- Owner: Human
- Part of: [`docs/architecture/README.md`](README.md)
- Claim type: Behaviour Claim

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

The command-first rationale, stage contract, output and identity rules, discovery contract, qualification boundary, command-addition checklist, sequence, and retirement record are in [`command-surface-reference.md`](command-surface-reference.md).
