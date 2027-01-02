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

| Failure | State consequence | Recovery / idempotency | Evidence / test (named) |
|---|---|---|---|
| Duplicate message delivery | same run/stage identity; recompute may repeat | stable run/stage identity, content-addressed artifacts, one terminal transition; duplicate email bounded by unique log | `stage/worker.rs::a_stage_succeeds_and_is_idempotent`; `stage_lifecycle_model.rs`; `email_claim.rs` |
| Worker crash mid-run | run remains running, no partial publish | lease expiration, term fence, redelivery; worker recomputes; finalization verifies manifest | `stage/worker.rs::a_killed_worker_leaves_no_visible_artifact_and_may_retry`; `formal_lifecycle_model.rs` |
| Evidence down after compute | run stays running; artifacts durable | finalization retries; no success without manifest verification | `stage/worker.rs::a_transient_stage_computed_failure_retries_and_keeps_the_manifest`; `formal_lifecycle_model.rs` |
| Response lost after submit | client may retry | same inputs/run identity deduplicate; read run state before resubmit | `runs.rs` submission/dedup tests; `worker/scale.rs` |
| Cancellation while queued/running | terminal cancelled or ignored under lease | first owner may cancel; lease/term stops stale worker publication | `runs.rs::a_non_owner_shared_run_detail_does_not_publish_cancel`; `stage/worker.rs` cancel cases |
| Dead-lettered message | run remains failed or queued with terminal record; DLQ holds header | inspect DLQ, never blindly replay; fix input/config or recovery path and resubmit | `stage_lifecycle_model.rs::attempts_are_bounded_exhaustion_is_terminal_and_no_queued_state_is_stuck`; `acknowledged_quorum_messages_survive_and_exhausted_deliveries_reach_the_dlq` (Postgres opt-in); runbook |
| Lost broker queue | acknowledged quorum messages survive one broker loss | rebuild from queued/stage rows; outbox re-arms pending work | `tools/queue-rebuild.sh` drill; outbox conformance; `stage_lifecycle_model.rs` |
| Partial restore | missing object makes runs unverifiable | restore obeys manifest/hash order; refuse corrupt/wrong target; operator records data-loss window | `tools/test_backup.sh`; restore drill; `RunManifest::from_bytes` |
| Destructive schema change | old image may not read new state | forward-only migration; roll back image without migration job; use PgBackRest/archive/PITR for loss | `migrations.md`; migration ledger tests; release rollback record |
| Duplicate result email | one extra message possible after accepted SMTP send | unique email log bounds retry; result remains in run record | `email_claim.rs`; `report_email.rs`; `document_email.rs` |
| Shard/order variation | output could differ if merge order-dependent | only shard order-independent stages; canonical digest sorts path/hash pairs; equivalence tests | `worker/scale.rs::one_worker_and_two_workers_produce_the_same_digest`; `performance_model.rs::canonical_digest_is_order_and_shard_invariant` |

## 3. Recovery sequence

For an operational incident: **observe** the user-visible run/result and `/ready`
state; **pause** wider exposure/expiry if needed; **assess** state compatibility,
contract/schema version and external side effects; **act** with the chosen
fallback (restore previous digest when compatible) or fall-forward (new
migration/correction when reversal is unsafe); **verify** the successful
fixture journey and canonical digest; record residual risk/owner. A green
service health check does not replace checking a completed run.
