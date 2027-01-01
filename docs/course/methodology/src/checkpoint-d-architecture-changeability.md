# Checkpoint D — Architecture and Changeability

## Spoken script

QuantRule is a service-based system for individual researchers. The browser and
the command shell are clients. They speak one HTTP contract through the gateway.
Inside the boundary are seven services: gateway, data, model, backtest,
strategy, evidence, and simulation. The supported server profile runs seven
services, seven binaries, one image, and ten long-running containers plus
one-shot setup and migration jobs, with PostgreSQL, an S3-compatible object
store, and RabbitMQ. The desktop distribution is retired; the browser and CLI
are the two supported clients.

A run flows like this. I upload candles to data, which assigns a data_version. I
submit a dataset and a config through the gateway. Evidence records the run and
its outbox intent in one transaction and returns 202. The worker consumes the
control-plane message, asks data for the config and dataset, asks model for the
model bundle, runs strategy, execution, and portfolio, and writes artifacts to
the content-addressed store. Evidence verifies the manifest, owns the canonical
digest, and marks the run succeeded. I can close the client; the run continues.

The authoritative data is the catalog dataset/config/pack record, the
evidence run record and provenance, the canonical digest, and the object-store
bytes. The external systems are PostgreSQL (four logical databases with
per-service roles), MinIO, and RabbitMQ, all on internal TLS. The contracts are
`quantrule.api/v1`, `quantrule.internal/v1`, `quantrule.queue/v1`,
`quantrule.run/v1`, and `quantrule.bundle/v1`. No service reads another
service's schema, and the gateway links no engine or app crate.

Three choices matter. First, service-based and domain-partitioned, not
microservices. Seven coarse services in one image; the trade-off is Docker and
more moving parts; the gain is that a run outlives the client and can move to
another host. Second, a synchronous data plane and an asynchronous control
plane. The run is deterministic; the queue is retryable. The trade-off is that
status is eventual; the gain is detachability and safe retries. Third,
content-addressed exchange, references instead of payloads. The trade-off is an
object-store dependency; the gain is idempotent retries and reproducible bytes.

The hard-to-reverse decisions are the canonical digest definition, the run
identity, and the service topology. Changing the digest invalidates every
recorded comparison. Changing the run identity invalidates deduplication and
every run id. Adding a service changes the deployment unit and needs a new ADR.
What this makes cheap: a rule change, a new reading, a client screen, an
endpoint behind a version, and a second worker. What it makes expensive: the
digest definition, the run identity, and the service count.

The main unknown is cross-machine determinism and throughput at scale. The next
architectural change is to replace the pinned legacy MinIO image with a
maintained object-store source; it touches object-store adapter selection,
deployment, and backup, not the engines.

## Architecture view

![QuantRule current system architecture](../../architecture/src/diagrams/system-architecture.png)

![QuantRule run flow](../../architecture/src/diagrams/run-flow.png)

| View | Content |
|---|---|
| Actors and boundary | multiple individual researchers, reviewer, operator; browser and shell; gateway is the only published port; host/container network is the internal trust zone |
| Components and flow | gateway, data, model, backtest, strategy, evidence, simulation; upload → data_version → submit → queue → backtest/model/strategy/execution/portfolio → artifacts → evidence → client |
| Authoritative data | catalog records and content-addressed bytes (data); run record, provenance, canonical digest (evidence); marks/windows (simulation); ownership (gateway) |
| External systems and contracts | PostgreSQL, MinIO, RabbitMQ on internal TLS; `quantrule.api/v1`, `quantrule.internal/v1`, `quantrule.queue/v1`, `quantrule.run/v1`, `quantrule.bundle/v1`; simulation has no queue/run id/strategy read |

### Answers to the five architecture questions

| Q | Answer |
|---|---|
| Q1 — What would break if we removed this component? | Removing `evidence` would remove the single authority for provenance, canonical digest, and run records; the worker could compute artifacts but no independent stage could verify manifest completeness or own the successful run record. The auditability driver and no-partial-publish boundary justify its cost. |
| Q2 — Which system decides the truth when copies disagree? | Evidence owns the run record and canonical digest; data owns the dataset/config/pack catalog and object bytes; gateway owns user/profile ownership; simulation owns marks. A browser/list copy is a read model and never authoritative. Evidence re-verifies the manifest before marking succeeded. |
| Q3 — After a timeout, what makes retrying safe? | A stable run identity and one transaction that stores the run row and outbox intent; the queue redelivers with a lease and retry limit; the worker recomputes idempotently and writes content-addressed outputs; evidence verifies the manifest. A duplicate submission resolves to the same run identity; a duplicate result email is bounded by the unique email log. |
| Q4 — Can this contract change without changing everyone? | Yes for additive/versioned changes: contracts are `quantrule.*/v1`; the next likely change is a model edition/registry revision consumed by model, backtest, evidence, and clients. Contract tests, golden fixtures, client parity, and release notes reveal breakage; the architect/human owns the contract and transition, with a new version for breaking changes. |
| Q5 — How would you discover that this design no longer fits? | Promises are deterministic digest, causal outputs, and isolated research. Tests that could falsify them include causality/prefix tests, scale invariance, no-partial-publish, service boundary, and client parity. Runtime observations (`/ready`, queue depth, worker count, failed stages, audit records) reveal missed conditions. The operator/human investigates; a miss triggers an audit or ADR. |

## Evidence appendix

### What we wanted and what we measured

| Characteristic and target | What we measured |
|---|---|
| Reproducibility: same inputs and image digest → same bytes | release v2.6.0 records the full gate, composed tier, staging digest, and release workflow; `make verify` is the two-run comparison; cross-machine remains reviewer-executed |
| Temporal integrity: no later bar changes an earlier value | causality and prefix tests pass; `crates/quantrule-model/tests/hardening.rs` and `progression_golden.rs` |
| Auditability: every result names its inputs and digests | provenance, bundle completeness, `make verify`, and evidence run records; release note records `/health` digest check |
| Scalability: one to four workers, same digest | scale-invariance log shows digest equality with one pass/four shards and reversed order; throughput is not measured |
| Deployability: healthy within one command, one port | `make up` starts seven services plus stores/setup jobs and one published port; no HA/failover claim |

### Changeability

- Adding a reading: one reading module, registry, config parser, writer, and one
  golden fixture; no service responsibility changes.
- Adding a rule/config field: one engine/app module and its tests; clients map
  codes through one generated table.
- Adding a service: needs a new ADR, service catalog entry, deployment unit, and
  boundary check row; the engines stay untouched.

Links: [architecture description](../../architecture/src/03-architecture-description.md),
[services](../../../architecture/services.md),
[module map](../../../architecture/module-map.md),
[security](../../../architecture/security.md),
[release note](../../../releases/2026-12-31/v2.6.0.md),
[test inventory](../test-inventory.md).
