# ADR — Artifact Key Ownership

- Date: 2026-12-05 (UTC)
- Status: Accepted
- Owner: Human
- Claim type: ADR (Architecture Decision)
- Related: [AUDIT-2026-12-05-full-application](../../audits/2026-12-05/full-application-audit.md);
  [`data-plane.md`](../../architecture/data-plane.md);
  [`history-retention.md`](../../architecture/history-retention.md)

## Context

One object-store bucket serves every service. Before this decision, a run
artifact and a computed signal artifact were both written under
`artifacts/{sha256}`. The bytes are content-addressed, so identical files
collide even when the two services have no relationship.

Each service counts only its own references before deleting an object:

- evidence checks `runs.artifacts` and `stage.artifacts`;
- data checks `catalog.artifacts` and `catalog.artifact_references`.

Neither can read the other service's database. Erasing a run or collecting a
signal could therefore delete bytes the other service still served. The
2026-12-03 audit fixed this class within evidence; this decision closes the
cross-service boundary.

## Decision

Artifact object keys are owner-scoped:

| Owner | New key | Legacy key |
|---|---|---|
| Evidence run artifact | `evidence/artifacts/{sha256}` | `artifacts/{sha256}` |
| Data signal artifact | `data/artifacts/{sha256}` | `artifacts/{sha256}` |
| Stage blob | `stages/blobs/{sha256}` | unchanged |

New writes use the owner-scoped key. A reader of an older run tries the current
key and then the legacy key. A data artifact row stores its object key, so an
older signal reads its legacy key directly.

The legacy `artifacts/{sha256}` namespace is never deleted by either service.
A leak is safe; a deletion can remove live bytes. The namespace ages out as a
read-only history; a later data migration may re-key it.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Shared reference registry | Keeps global dedupe, but adds a cross-service read and a new failure mode on every delete; a later option if dedupe matters. |
| One artifact owner service | Correct long-term refcounting, but a larger migration and a new service boundary. |
| Never delete any artifact | Safe, but unbounded storage with no owner-scoped cleanup. |
| Per-run subdirectories | Duplicates bytes across runs and loses content addressing within evidence. |

## Consequences

- Identical bytes in data and evidence use different keys; duplicate storage is
  accepted.
- New run artifacts and signal artifacts are deletable under their own service's
  local reference count.
- Legacy keys remain readable and are never deleted. They are a bounded
  historical leak, not a live deletion boundary.
- A mixed-version deployment is not supported: an old strategy service writes
  the legacy key, while the new data service expects the data key. The image
  ships one version of both services.
- The evidence sweep classifies `artifacts/{sha256}` as legacy and skips it; the
  data retention marks a legacy object shared and skips its deletion.
- An ADR is not required for a future re-key migration; it is a data change with
  its own record.

## Verification

- Unit: `RunManifest::blob_keys` is current-then-legacy; `data_artifact_key`
  differs from `legacy_artifact_key`.
- Unit: the evidence sweep skips a legacy key and completes the event; the data
  memory catalog marks a legacy object shared.
- Integration: a run artifact and a signal artifact with identical bytes; erase
  or collect one; the other still reads. This is the plan's composed tier.
- The full gate and the governance checks pass.
