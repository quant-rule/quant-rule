# Runtime History Retention

- Status: Current; implemented for #937
- Scope: runtime history for runs, stages, research, simulation, and datasets
- Claim type: Behaviour Claim

## 1. Boundary

Runtime history is service-owned product data reached by both clients.
Repository evidence (`config/research`, `config/sr*`, docs records) is source
control and stays in `qr-governance history`; it is not a product capability.

## 2. Kinds and owners

| Kind | Owner | Archive | Erase |
|---|---|---|---|
| run | evidence | Yes | Unprotected states only; successful runs refuse |
| stage | evidence | No | Existing `stage delete`, with confirmation |
| research record | evidence | Yes | Open records only; decided records refuse |
| simulation run | simulation | Yes | Draft/marking only; checked and decided refuse |
| dataset | data | Yes | Yes, after archive and zero registered references |
| pack | data | No | No; retire is not delete and a pack is never erased |
| signal artifact | data | No | Unreferenced only, after the retention window, with a tombstone |
| config | data | No | No; repository evidence |

A dataset erase is a catalog operation, not a cross-service read. A consumer
registers a reference before use and releases it before its own row is erased.

## 3. States

A runtime record is `active` or `archived`. An archived record is hidden from a
default list and stays readable with `--include-archived`; erase removes it and
its bytes after a tombstone is written.

Protected states:

- run: `succeeded` with a canonical digest; `queued` and `running` are never
  erasable; a succeeded run cited by research or a baseline is protected.
- research: `decided` is protected.
- stage: existing `stage delete`; a cited stage is protected and its dataset reference is released on delete/TTL.
- simulation: `checked` and `decided` are protected.
- dataset: erase requires `archived_at` and zero rows in `dataset_references`.

A protected operation returns `history.protected` with the reason. A record in
the wrong state returns `history.state`.

## 4. Tombstones, references, and shared bytes

Every service owns an append-only `retention_event` table:

| Field | Meaning |
|---|---|
| `profile_id` | organisational scope |
| `kind` | run, stage, research, simulation, dataset, artifact |
| `record_id` | stable record identity |
| `action` | archive or erase |
| `reason` | stable code |
| `bytes` | bytes removed or retained |
| `object_keys` | every object key an erase owns, including derived ladders |
| `created_at` | UTC timestamp |

The event commits with the state change or delete and survives the record. A
run erase defers aged blob deletion to the sweep; the receipt reports unreferenced bytes.

The data service owns `dataset_references`:

| Field | Meaning |
|---|---|
| `profile_id`, `data_version` | the referenced dataset |
| `reference_id` | stable consumer identity, such as `run:<id>` |
| `kind` | run, stage, research, simulation, baseline |
| `created_at` | UTC timestamp |

Registration is idempotent on `(profile_id, data_version, reference_id)`. The owner registers before the consumer row and releases before erasing it; reconciliation is idempotent.

A release is recorded in `runs.dataset_reference_releases` with the consumer delete; the sweep retries it, and a `404` confirms it. See [cross-database consistency](cross-database-consistency.md).

`artifact_references` is the parallel relation for signal artifacts, idempotent
on `(profile_id, artifact_kind, artifact_id, reference_id)` and blocking collection.

`stage.artifact_references` protects a diagnostic model stage: a signal registers
`signal:<id>`, a promoted run registers `run:<id>`, and delete/TTL skip a cited
artifact. Stage submit registers `stage:<id>` on its dataset; delete/TTL write
the release tombstone in the same transaction under one advisory lock.

Artifacts are content-addressed and may be shared by several runs. Evidence deletes
the run row and its `artifacts` rows in one transaction, then counts remaining rows
with the same `sha256`; the object is deleted only at zero. The dataset catalog
follows the same rule across profiles; a leaked object is safe, a missing one is not. A dataset erase also removes and tombstones its derived ladder cache, recomputed when its hash does not match.

## 5. API

The owning service exposes the operation; the gateway only proxies.

| Method | Path | Effect |
|---|---|---|
| `GET` | existing list endpoint + `include_archived` | list active, or all |
| `POST` | `/runs/{id}/archive` | archive a run |
| `DELETE` | `/runs/{id}` | erase an unprotected run |
| `POST` | `/research/runs/{id}/archive` | archive a research record |
| `DELETE` | `/research/runs/{id}` | erase an open record |
| `DELETE` | `/stages/runs/{id}` | existing stage erase |
| `POST` | `/simulation/runs/{id}/archive` | archive a simulation run |
| `DELETE` | `/simulation/runs/{id}` | erase a draft/marking run |
| `POST` | `/catalog/datasets/{version}/archive` | archive a dataset |
| `DELETE` | `/catalog/datasets/{version}?confirm=<id>` | erase an archived dataset |
| `POST` | `/internal/v1/datasets/{version}/references` | register a consumer reference |
| `POST` | `/internal/v1/datasets/{version}/references/release` | release a reference |
| `POST` | `/internal/v1/stage-artifacts/{id}/references` | cite a stage artifact |
| `POST` | `/internal/v1/stage-artifacts/{id}/references/release` | release a stage citation |
| `GET` | `/internal/v1/datasets/{version}/references` | list references |

The gateway already forwards `/runs/{id}` and the wildcard `/research`,
`/simulation`, `/catalog`, and `/stages` paths. `/runs/{id}/archive` is the one
new public route; internal reference routes are service-to-service only.

The clients map each published list summary to one presentation row. No client
aggregates across services; one command is one kind and one gateway call.

## 6. Clients

Shell:

```text
history list --kind <run|stage|research|simulation|dataset|config>
             [--include-archived] [--older-than <date>] [--limit <n>]
history archive --kind <run|research|simulation|dataset> --id <id>
history erase   --kind <run|research|simulation|stage|dataset> --id <id> --confirm <id>
```

`history list` is read-only; `--dry-run` for archive/erase prints the intended
operation without calling the mutating endpoint. Erase requires the exact id as
confirmation, and the server checks the same value.

Browser: a History screen with one tab per kind, the same filters, a preview, and
a typed confirmation. Protected rows show the reason and disable the action.

## 7. Safety

- Profile scope is the request header; no client path is accepted, and every
  operation names an id. Archive first, erase second; a tombstone is mandatory.
- No wildcard erase and no automatic agent deletion.
- A dataset with any registered reference refuses erase.
- Dataset insert, archive, erase, and object deletion share a service gate; across
  replicas the [object guard](data-active-active.md) keeps a row with its bytes.
- A successful erase is irreversible; the tombstone is the surviving evidence.

## 8. Migration

The data service adds `archived_at`, `dataset_references`, `retention_events`,
`packs`, and `artifacts`; evidence adds `archived_at`, the release tombstone, the
notification outbox, and run lineage; simulation adds `archived_at` and its event
table. A list sorts by creation time and id; the transaction locks the row,
checks state and references, writes the event, then commits.

## 9. Verification

- Store tests for state, protection, tombstone, and rollback.
- Shell tests for list, archive, erase, refusal, and dry-run.
- Browser parity and typed-confirmation tests.
- A succeeded run, a decided research record, a checked simulation run, and a
  referenced dataset refuse erase; a shared object survives one profile's erase.
- The full gate and composed tier pass.

## 10. Deferred

- Stage archive; stages keep their existing delete.
- Repository evidence in the GUI; it stays in the governance CLI.
- Bulk erase by date in v1; a selection file can follow after the single-id path
  is proven.
