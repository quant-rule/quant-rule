# Service Catalog

- Status: Current; released as v0.9.0 on 2026-11-15 (prepared as v1.0.0); current in v2.5.2; approved 2026-11-12
- Part of: [`README.md`](README.md)
- Decision: [`ADR-2026-11-12-01`](../adr/2026-11-12/01-adopt-distributed-service-based-architecture.md)
- Claim type: Behaviour Claim

Seven services, seven binaries, one image. Each owns one responsibility and one
set of data; the catalog is the single authority for "who does what".

Every record is scoped by `profile_id`. In accounts mode the gateway proves the
profile belongs to the signed-in user; a profile is organisational within a
user, never a tenant ([`ADR-2026-12-04-01`](../adr/2026-12-04/01-email-accounts-user-owned-profiles.md)).
## 1. Boundaries

| Service | Binary | Responsibility | Owns | Must never |
|---|---|---|---|---|
| `gateway` | `qr-gateway` | HTTP boundary, email accounts and sessions, static client, upload streaming, health aggregation, profile ownership, proxy table, result-email consumer | `gateway` schema in `qr_gateway` | compute a model value, read a candle, render a label |
| `data` | `qr-data` | Ingestion, `data_version`, timeframe ladder, dataset/config/pack/artifact catalog (repository `config/` mount in Compose/v2; read-only config bundle in v3), read-only inspection | `catalog` schema in `qr_catalog`, `datasets/`, `ladder/`, `packs/` and `data/artifacts/` objects; legacy `artifacts/` is read-only history | run a model, decide a signal |
| `model` | `qr-model` | Readings, states, events, levels, progression, context, report | model objects | read strategy, execution, or portfolio |
| `backtest` | `qr-backtest` | Run orchestration, strategy, execution, portfolio, diagnostic stage execution | artifact objects, stage worker, internal `/metrics`, `/health` and `/ready` | own the final provenance, canonical digest, or run record |
| `evidence` | `qr-evidence` | Provenance, canonical digest, run records, research memory, stage lifecycle, finalization | `runs`, `research`, and `stage` schemas in `qr_evidence`, bundle objects | compute a reading or decide a trade |
| `simulation` | `qr-simulation` | Chart-first research: window selection, marks, oracle, review, check, decision | `simulation` schema in `qr_simulation`, research objects | compute a model, write a run artifact, publish to the queue |
| `strategy` | `qr-strategy` | Signal-mode pack validation, signal computation, object-store write and metadata-only catalog registration | signal objects under `data/artifacts/` | own a database or queue, run a fold, read a run or research schema |

Each database-owning service has a `<database>_owner` role used only by its
one-shot migration job and a `<database>_app` role that serves requests with DML
only. The long-running process never receives the owner URL. No role is granted
connect on another service's database. Model, strategy and backtest have no
database. The contract is
[`docs/config/2026-11-22/four-databases.md`](../config/2026-11-22/four-databases.md).

The worker builds the run manifest and proposes its canonical digest; evidence
re-verifies the manifest, owns the recorded digest, and writes the run record.
The two implementations must agree, and the evidence check is the authority.

## 2. Dependency direction

```text
gateway ──────────────┐
                      ├──> quantrule-api
                      ├──> quantrule-service-api
                      └──> quantrule-runtime

data, model, backtest, strategy ──> quantrule-app ──> quantrule-backtest
                                                       └──> quantrule-model ──> quantrule-data
evidence ───────────────> quantrule-research
simulation ─────────────> quantrule-simulation
```

Every service binary is an adapter over its domain crate; data, model, and
backtest share `quantrule-app`, and evidence and simulation use their own.

- `quantrule-api` holds contract types and must not depend on an engine.
- `quantrule-runtime` holds configuration, health, adapters, migrations and the
  internal client; it must not depend on an engine or `quantrule-app`.
- `/inspect/candles` and `/inspect/timeframes` stay with `data`;
  `/inspect/events` computes a model, so the gateway forwards it to `model`'s
  internal event-batch route.
- The gateway links no app, engine, or domain service crate. The compile/source
  guard `crates/quantrule-gateway/tests/service_boundary.rs` fails when that
  edge, a second service binary, or a cross-schema read appears.
- Workers may call `quantrule-app`; evidence and simulation must not, and no
  service crate depends on another service crate.

## 2.1 Public boundary and supported topologies

Only the gateway publishes a host port. The other services are reachable on the
container network, or on the private overlay in the multi-host profile, and
never from the client side. Publishing `data`, `model`, `evidence`,
`simulation`, or `backtest` would expose an internal contract, bypass the
gateway token, and let a client depend on another service's schema.

| Topology | Status | Shape |
|---|---|---|
| Single host, Compose | Supported; default | Seven services and three infrastructure containers on one host |
| v3 Swarm, three-VM lab | Lab/reference only | Seven services for `Simulated HA` evidence; not a production deployment |
| Remote accounts over HTTPS | Supported in accounts mode | Multi-user; the gateway is the only public surface; a public CA and public deployment are not claimed ([ADR-2026-12-07-01](../adr/2026-12-07/remote-accounts-client-boundary.md)) |
| Split host or second-machine client in open/token mode | Not supported | The client stays on the gateway host or lab/reference; remote accounts use the operator's certificate |
| Multi-host production, Real HA, Kubernetes, HTTP mTLS | Not supported; permanent non-goals | No production claim; see [ADR-PC-001](../adr/2026-11-29/1230-programme-boundary.md) |

Distribution is about separate processes, failure units and scaling units, not one port per service. The one-port rule is a deployability and security characteristic;
the multi-host profile keeps it with overlay-only binds.
## 3. Scaling profile

| Service | Scale | Reason |
|---|---|---|
| `gateway` | by connection count | stateless HTTP |
| `data` | one in Compose and v2; 2 in HA | [idempotent upload and object guard](data-active-active.md) (HA-007) |
| `model` | **N** | shards by timeframe; CPU-bound |
| `backtest` | **N** | one run per worker; CPU-bound and sequential within a run |
| `evidence` | 2 in HA; 1 in Compose and v2 | both serve reads; one leader finalises |
| `simulation` | 2 in HA; 1 in Compose and v2 | interactive; per-run row locks coordinate marks and the terminal decision |
| `strategy` | **N** | stateless and idempotent by model hash + pack hash |

`backtest` is never sharded inside a run: strategy, fills, position, and cash are
a fold over time. Claiming otherwise would be false.

## 4. Deliberate non-splits

| Kept together | Reason |
|---|---|
| strategy + execution + portfolio | Per-bar synchronous connascence: fill → position → cash. Splitting creates a distributed transaction per bar. |
| dataset + config catalog | Both are immutable inputs to a run; one owner avoids a two-phase submit. |
| provenance + canonical digest + run record | One authority for "what is true about this run". |

## 5. Failure behaviour

| Failure | Result |
|---|---|
| `gateway` down | Client shows disconnected; queued and running work is unaffected |
| `data` down | HA's other replica serves idempotent uploads; a single-instance profile fails a new run fast; existing runs continue |
| `model` down | The run fails at the model stage; no artifact is finalized |
| `backtest` down mid-run | SIGTERM drains up to 25 s; an aborted run or stage keeps its lease and is redelivered after expiry; recomputation is idempotent |
| `evidence` down after compute | Artifacts exist but the run stays `running`; finalization retries |
| `strategy` down | New signals fail fast; existing signals and runs are unaffected |
| object store down | The run fails; no partial bundle becomes visible |
| queue down or absent | The run or stage row and its outbox intent commit; a run returns 202, a queue-less stage returns 503, and the publisher retries |

## 6. What no service may do

- Read or write another service's schema.
- Accept a client-supplied filesystem path.
- Place a wall-clock value inside an artifact.
- Render a human-readable label for a numeric code.
- Publish a model reading on the control plane.
- Serve `/metrics` on the public API port, proxy it through the gateway, or label it with a raw path, run id, profile id, token or object hash.
- Log a header map, body, artifact byte, token or DSN.
- Read a secret from an environment value or the AWS default credential chain;
  every application secret is a file under `/run/secrets`.

## 7. Backend adapters

Database, object store, and queue sit behind traits. The server ships one
implementation of each: Postgres, S3, and RabbitMQ; a service calls the trait. Each adapter takes an explicit CA path
and fails closed: PostgreSQL `verify-full`, RabbitMQ `amqps`, MinIO `https`
([TLS contract](../config/2026-11-23/internal-tls.md)). Only audited idempotent
GETs and the two dataset-reference writes retry; a consumer error reconnects
in-process.

## 8. Stage diagnostics

`evidence` owns the `stage` schema. A stage submission is validated and
content-addressed by `evidence`; the `backtest` worker claims it under a lease,
renews while it executes, dispatches to the model, strategy, or portfolio
executor, publishes the content-addressed artifact under the current term, and
records `stage.computed`. The gateway proxies `/stages/*`; the
model service serves model-stage event reads. A stage artifact is diagnostic:
`evidence: false`, no canonical run digest, no baseline, TTL expiry; coupled `run submit` remains the only evidence path.

## 9. The research plane

`simulation` is not a pipeline stage and not a run. It is a third plane:
synchronous, interactive, and isolated.

| Rule | Enforced by |
|---|---|
| It never writes into a run's artifact set | schema ownership + guard test |
| No strategy, execution, or portfolio code reads it | import guard |
| It may read a model bundle; it may never compute a model | symbol allowlist |
| It has no `run_id`, no canonical digest, no queue message | contract + test |
| Human marks are judgment: no output digest | contract |

A simulation run records an **inputs digest** over the model bundle, window
selection, seed, mark criterion, and check thresholds. That is what makes the
selection reproducible without claiming the human marks are.

Two replicas are supported only through the
[row-lock concurrency contract](simulation-concurrency.md); before HA-008 the
service is single-instance.
