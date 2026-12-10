# 11. Glossary

- Status: Current
- Audience: any reader who needs one term, not a second contract

One term per concept. A term is not a synonym for its neighbour; the distinction
is the point.

| Term | One-sentence meaning |
|---|---|
| Data version | The content identity of a normalized OHLCV dataset, written as `data_version`. |
| Config id | The content identity of one run configuration bundle, written as `config_id`. |
| Config hash | The SHA-256 of the config bundle that a run records as provenance. |
| Stage | One diagnostic engine execution over one input, never a coupled evidence run. |
| Stage artifact | The content-addressed file bundle a stage publishes, with no canonical digest. |
| Backtest | The coupled evidence path: one run of data, model, strategy, execution, portfolio, and evidence. |
| Run | One coupled execution of data, model, strategy, execution, portfolio, and evidence. |
| Run id | The content identity of a run, derived from data, config, model version, and image digest, plus the frozen model artifact id for a promoted run. |
| Canonical digest | The SHA-256 over the sorted `(path, sha256)` list for the legacy `results.json` when present, `*.csv`, every `metrics.json`, and `*.ndjson`. |
| Canonical artifact set | The result files a canonical digest covers, excluding provenance, manifests, logs, and timestamps. |
| Evidence | A succeeded coupled run whose artifacts and canonical digest are intact. |
| Result | The published numbers and artifact bytes of one run, before the evidence check is complete. |
| Report | A human-readable rendering of published numbers; it is not the evidence. |
| Email | A delivery copy of a report and its attachments; it is not the evidence. |
| Artifact | One file in a run or stage bundle; it is evidence only as part of a verified run. |
| Diagnostic | A stage artifact or read-only inspection used for diagnosis, never evidence. |
| Governed evidence | A pre-registered improvement run whose coupled result and human decision are recorded. |
| Simulation | A chart-first research run over a recorded bundle, with human marks and an oracle; never evidence. |
| Research plane | The simulation service and its records; synchronous, interactive, and hindsight by design. |
| Mark | A human judgment placed on a simulation bar; not a model reading. |
| Oracle | The deterministic mark set a simulation publishes for comparison with human marks. |
| Check | The rule check table and verdict over a simulation's marks. |
| Exit lab | A descriptive exit report over a simulation's marks, horizon, and cost proxy; not an edge. |
| Research artifact | A pack definition or a computed signal; neither is evidence. |
| Lab | A retired local backtest bundle; historical only, never a current run path. |
| Run workspace | A local directory holding fetched artifacts, status, and command output; not evidence. |
| Deployment lab | The three-VM Swarm reference environment; not a research record. |
| Baseline | An accepted improvement result for one tier, stored append-only with its run and scope. |
| Invalidation | An append-only tombstone that records a baseline or scope removed from use. |
| Improvement id | The server-assigned identity of one v3 improvement-run pre-registration. |
| Partition | A named date range a tier uses for development, validation, or holdout. |
| Holdout | The one-shot portfolio partition used after a candidate is frozen. |
| Promoted run | A coupled run that reuses a succeeded model artifact and recomputes the rest. |
| Model artifact | The content-addressed model bundle a succeeded model stage publishes. |
| Decisions artifact | The content-addressed decisions bundle a succeeded strategy stage publishes. |
| Profile | A user-owned organisational scope for records; never a tenant. |
| User | A verified email identity; the security boundary in accounts mode. |
| Token | The bearer secret a gated gateway requires; it is a network gate, not an account. |
| Retention | The configured days before diagnostic stage artifacts expire; evidence is permanent. |
| Preview | A tooling mode that prints or validates the intended sequence and executes nothing; it is never evidence. |
| Preview-only | A run that invokes only preview commands and therefore claims no execution or verification. |

## Terms that are not synonyms

| Pair | Distinction |
|---|---|
| Stage / run | A stage is one diagnostic engine; a run is the coupled evidence path. |
| Stage artifact / canonical artifact set | A stage artifact is diagnostic; the canonical set is the run result the digest covers. |
| Run id / canonical digest | The run id identifies the execution; the digest identifies the result artifact bytes. |
| Evidence / governed evidence | Evidence is a coupled run; governed evidence also has a pre-registration and a human decision. |
| Result / evidence / report | A result is the published output; evidence is the succeeded run with a verified digest and artifacts; a report presents the numbers. |
| Evidence / email | Evidence is the canonical run record and bytes; an email is a delivery copy. |
| Backtest / run / stage | A backtest is the coupled evidence path; a run is one execution of it; a stage is one diagnostic engine. |
| Simulation / backtest | A simulation is hindsight research over a recorded bundle; a backtest is the forward coupled evidence path. |
| Lab / run workspace / deployment lab | A lab is a retired local bundle; a run workspace is current fetched output; a deployment lab is the three-VM Swarm environment. |
| Research / improvement / simulation | Research is the general activity; an improvement run is pre-registered governed evidence; a simulation is chart-first exploration. |
| Baseline / invalidation | A baseline is accepted for use; an invalidation is a tombstone that removes a baseline or scope. |
| Profile / token | A profile organises records; a token gates network access. |
| Retention / deletion | Retention expires diagnostic stage artifacts; it never deletes a run or research record. |
| Preview / Execution Plan | A preview is a non-executing CLI mode (`--preview`); an Execution Plan is an approved development document under `docs/execution-plans/`. |
| Preview / verification | A preview shows intended actions; verification is evidence from an executed, checked run. |

## How to read a record

| Field | Read it as |
|---|---|
| `data_version` | Which candles |
| `config_hash` | Which configuration bundle |
| `model_version` | Which model identity the config names |
| `image_digest` | Which build executed the run |
| `run_id` | Which execution, derived from the four values above |
| `digest` | Which result bytes, independent of provenance and time |

A missing value is `null` or `none`, never zero. A valid zero is a value.

The contract and the stored record are authoritative; this glossary only names
the concept.

