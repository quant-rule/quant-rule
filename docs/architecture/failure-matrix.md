# Control-Plane Failure and Recovery Matrix

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`control-plane.md`](control-plane.md), [`operations.md`](operations.md), [`performance-model.md`](performance-model.md)
- Claim type: Behaviour Claim

## 1. Broker and workflow trade-offs

QuantRule uses a broker-style quorum queue with a durable outbox and a
finalization owner (mediator-like evidence step). Producers do not need to know
which worker consumes a run; evidence owns terminal truth. Broker decoupling
gives retries/detachability; the evidence record and lease/term fence supply
ordering and recovery. Error handling never silently drops work: exhausted
delivery goes to the dead-letter queue and is inspected, not replayed.

## 2. Failure matrix

| Failure | State consequence | Recovery / idempotency | Evidence / test |
|---|---|---|---|
| Duplicate message delivery | same run/stage identity; recompute may repeat | stable run/stage identity, content-addressed artifacts, one terminal transition; duplicate email bounded by unique log | outbox/lease tests, `run`/`stage` conformance, email tests |
| Worker crash mid-run | run remains running, no partial publish | lease expiration, term fence, redelivery; worker recomputes; finalization verifies manifest | queue/lease/partial-publish tests |
| Evidence down after compute | run stays running; artifacts durable | finalization retries; no success without manifest verification | evidence outbox/finalization tests |
| Response lost after submit | client may retry | same inputs/run identity deduplicate; read run state before resubmit | submission/dedup tests |
| Cancellation while queued/running | terminal cancelled or ignored under lease | first owner may cancel; lease/term stops stale worker publication | cancel/ownership tests |
| Dead-lettered message | run remains failed or queued with terminal record; DLQ holds header | inspect DLQ, never blindly replay; fix input/config or recovery path and resubmit | queue/DLQ tests and runbook |
| Lost broker queue | acknowledged quorum messages survive one broker loss | rebuild from queued/stage rows; outbox re-arms pending work | queue-rebuild tests/drill |
| Partial restore | missing object makes runs unverifiable | restore obeys manifest/hash order; refuse corrupt/wrong target; operator records data-loss window | backup/restore/DR tests |
| Destructive schema change | old image may not read new state | forward-only migration; roll back image without migration job; use PgBackRest/archive/PITR for loss | migration/rollback docs and tests |
| Duplicate result email | one extra message possible after accepted SMTP send | unique email log bounds retry; result remains in run record | email tests |
| Shard/order variation | output could differ if merge order-dependent | only shard order-independent stages; canonical digest sorts path/hash pairs; equivalence tests | scale/digest tests |

## 3. Recovery sequence

For an operational incident: **observe** the user-visible run/result and `/ready`
state; **pause** wider exposure/expiry if needed; **assess** state compatibility,
contract/schema version and external side effects; **act** with the chosen
fallback (restore previous digest when compatible) or fall-forward (new
migration/correction when reversal is unsafe); **verify** the successful
fixture journey and canonical digest; record residual risk/owner. A green
service health check does not replace checking a completed run.
