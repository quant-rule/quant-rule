# QuantRule — Architecture Description

## 1. Style

**Service-Based Architecture** with seven coarse services, seven binaries, one
image, one PostgreSQL instance with four logical databases, one S3-compatible
object store, and one RabbitMQ broker. The **data plane** is synchronous and
deterministic; the **control plane** is asynchronous; the **research plane**
(`simulation`) is separate, synchronous, interactive, and hindsight by design.

Chosen over microservices (saga, mesh, and version-skew cost for one operator)
and over a modular monolith (cannot detach a run from the client or scale compute
on another machine). The decision and alternatives are recorded in
[`ADR-2026-11-12-01`](../../../adr/2026-11-12/01-adopt-distributed-service-based-architecture.md),
[`ADR-2026-11-12-02`](../../../adr/2026-11-12/02-two-plane-control-and-data.md),
and [`ADR-2026-11-12-09`](../../../adr/2026-11-12/09-add-simulation-service.md).

## 2. Partitioning

Domain-driven by capability, not by layer. The live catalog is
[`docs/architecture/services.md`](../../../architecture/services.md); the code
navigation map is [`docs/architecture/module-map.md`](../../../architecture/module-map.md).

| Service (binary) | Capability | Owns | Code |
|---|---|---|---|
| `gateway` (`qr-gateway`) | HTTP boundary, accounts/sessions, static client, upload streaming, health, profile ownership, proxy table, result email | `gateway` schema | [`crates/quantrule-gateway`](../../../../crates/quantrule-gateway) |
| `data` (`qr-data`) | Ingestion, `data_version`, timeframe ladder, dataset/config/pack/artifact catalog, inspection | `catalog` schema; datasets, ladder, packs, artifacts objects | [`crates/quantrule-data-service`](../../../../crates/quantrule-data-service) |
| `model` (`qr-model`) | Readings, states, events, levels, progression, context, report | Model objects | [`crates/quantrule-model-service`](../../../../crates/quantrule-model-service) |
| `backtest` (`qr-backtest`) | Run orchestration, strategy, execution, portfolio, diagnostic stage worker | Artifact objects; internal health/ready/metrics | [`crates/quantrule-backtest-service`](../../../../crates/quantrule-backtest-service) |
| `strategy` (`qr-strategy`) | Signal-mode pack validation, signal artifact computation, metadata-only registration | Signal objects; no database or queue | [`crates/quantrule-strategy-service`](../../../../crates/quantrule-strategy-service) |
| `evidence` (`qr-evidence`) | Provenance, canonical digest, run records, research memory, stage lifecycle, finalization | `runs`, `research`, `stage` schemas; bundle objects | [`crates/quantrule-evidence-service`](../../../../crates/quantrule-evidence-service) |
| `simulation` (`qr-simulation`) | Chart-first research: windows, marks, oracle, review, check, decision | `simulation` schema; research objects | [`crates/quantrule-simulation-service`](../../../../crates/quantrule-simulation-service) |

Engines and shared crates: [`crates/quantrule-data`](../../../../crates/quantrule-data),
[`quantrule-model`](../../../../crates/quantrule-model),
[`quantrule-backtest`](../../../../crates/quantrule-backtest),
[`quantrule-app`](../../../../crates/quantrule-app),
[`quantrule-research`](../../../../crates/quantrule-research),
[`quantrule-simulation`](../../../../crates/quantrule-simulation),
[`quantrule-api`](../../../../crates/quantrule-api),
[`quantrule-service-api`](../../../../crates/quantrule-service-api), and
[`quantrule-runtime`](../../../../crates/quantrule-runtime). Clients:
[`apps/web`](../../../../apps/web) (Svelte browser) and
[`crates/quantrule-shell`](../../../../crates/quantrule-shell) (HTTP CLI).

## 3. Components and boundaries

![QuantRule current system architecture](diagrams/system-architecture.png)

- **Clients** hold presentation only: browser screens/stores and shell command
  parsing/rendering. Both speak one HTTP contract; a parity test enforces the
  shared surface ([`docs/architecture/client-conformance.md`](../../../architecture/client-conformance.md)).
- **Gateway** is the only client surface and the only published port. It owns
  accounts, sessions, profile ownership, the static client, and the proxy table;
  it links no app, engine, or domain service crate.
- **Data plane** runs synchronously in a fixed order:
  `data → model → backtest (strategy, execution, portfolio) → evidence`.
  Stages exchange content references, never payload sets. The **run flow** is
  shown in [`diagrams/run-flow.png`](diagrams/run-flow.png).
- **Control plane** persists a submission and its outbox intent in one
  transaction, returns `202`, then uses RabbitMQ quorum queues with retry,
  lease expiry, cancellation, and dead-letter handling. A crashed worker's
  recomputation is idempotent; no partial artifact becomes visible.
- **Research plane** `simulation` reads a recorded bundle and owns hindsight
  windows, marks, oracle, review, check, and decision. It has no `run_id`, no
  output digest, no queue message, and cannot write a run artifact or be read
  by strategy/execution/portfolio.
- Database, object store, and queue sit behind traits; a service calls the
  trait, not a client library. Each database-owning service owns only its own
  schemas and never reads another service's schema. PostgreSQL, RabbitMQ, and
  MinIO use internal TLS; only the gateway port is published.
- The compile/source guard
  [`crates/quantrule-gateway/tests/service_boundary.rs`](../../../../crates/quantrule-gateway/tests/service_boundary.rs)
  enforces the gateway boundary, one binary per service, schema isolation, and
  the simulation restrictions.

## 4. Interfaces and contracts

| Interface | Shape | Version / reference |
|---|---|---|
| Client API | HTTP/JSON through gateway | `quantrule.api/v1`; [`docs/architecture/http-api.md`](../../../architecture/http-api.md) |
| Internal service API | HTTP/JSON between gateway and services | `quantrule.internal/v1`; [`docs/architecture/stage-surface.md`](../../../architecture/stage-surface.md) |
| Control-plane queue | Message envelope | `quantrule.queue/v1`; [`docs/architecture/control-plane.md`](../../../architecture/control-plane.md) |
| Run manifest | JSON | `quantrule.run/v1`; [`docs/architecture/data-plane.md`](../../../architecture/data-plane.md) |
| Evidence bundle | Files plus provenance | `quantrule.bundle/v1`; [`docs/architecture/control-plane.md`](../../../architecture/control-plane.md) |

No interface accepts a filesystem path; clients send identifiers. No interface
returns a label: the gateway forwards numeric codes and each client maps codes
to words from one generated table. A capability missing from either client is a
parity gap.

## 5. Constraints and invariants

- Rust for every computation; Svelte for the browser; the repository, gate, CI,
  release, and image contain no Python and no `.py` file. The client toolchain
  is Bun; the image carries static assets, not a Bun runtime.
- Candles only (OHLCV); multi-timeframe; rule-based deterministic signal path;
  statistics is evaluation only; no fitted or statistical field enters a model
  event or strategy decision; no wall-clock time, unseeded randomness, or
  unordered iteration in the signal path.
- Rule purity: addition, subtraction, multiplication, division, comparison,
  clamp, sign, and rounding, with the single authorised fixed `log10` helper in
  `choppiness_index` ([`ADR-2026-12-17`](../../../adr/2026-12-17/choppiness-log.md)).
- Availability, not occurrence: a pivot or divergence carries both occurrence
  and first-knowable bar and never reaches an earlier bar.
- One image, seven binaries, one digest; one supported single-host deployment;
  multi-user accounts over HTTPS for remote clients; profiles are user-owned
  organisational scopes, not tenants.
- Determinism is compared by the canonical digest over sorted data artifact
  hashes, excluding provenance; a claim to a digest says nothing about edge.

## 6. Key decisions

The full current index is [`docs/adr/README.md`](../../../adr/README.md).

| Decision | Record | Limit / revisit |
|---|---|---|
| Service-Based architecture with seven services | [ADR-2026-11-12-01](../../../adr/2026-11-12/01-adopt-distributed-service-based-architecture.md), [ADR-2026-11-22-1082](../../../adr/2026-11-22/1082-research-artifact-layer.md) | Revisit if a new service boundary or deployment unit is justified |
| Synchronous data plane, asynchronous control plane | [ADR-2026-11-12-02](../../../adr/2026-11-12/02-two-plane-control-and-data.md) | Status is eventual; queue retries must remain idempotent |
| Content-addressed exchange, one image digest | [ADR-2026-11-12-04](../../../adr/2026-11-12/04-content-addressed-exchange-and-single-image.md) | Object-store dependency; digest is evidence identity |
| Canonical digest definition and claim boundary | [ADR-2026-11-12-07](../../../adr/2026-11-12/07-canonical-digest-and-claim-boundary.md) | Changing it invalidates recorded comparisons |
| Simulation as a separate research plane | [ADR-2026-11-12-09](../../../adr/2026-11-12/09-add-simulation-service.md) | Hindsight must never enter a run or strategy |
| Email accounts and user-owned profiles | [ADR-2026-12-04-01](../../../adr/2026-12-04/01-email-accounts-user-owned-profiles.md) | A user is the security boundary; no teams or tenancy |
| Browser + shell clients; desktop retired | [ADR-2026-11-21-992](../../../adr/2026-11-21/992-retire-desktop-distribution.md), [ADR-2026-12-01-1358](../../../adr/2026-12-01/1358-one-contract-two-hosts.md) | Windows/Linux only; macOS unsupported |
| Five test tiers | [ADR-2026-12-03](../../../adr/2026-12-03/five-test-tiers.md) | Fast gate plus opt-in composed/multi-host/HA and port parity |

## 7. Changeability evidence

Two concrete changes carried through the architecture:

| Change | Touched | Cost | What was hard |
|---|---|---|---|
| Add the seventh service and research artifact layer | Two ADRs and one issue family; engines untouched | One documentation and contract pass | Keeping signal computation stateless and line-by-line with the pipeline boundary |
| Add email accounts and user-owned profiles | Gateway auth/session/mail modules, one ownership column across schemas, client sign-in/connection state, migration | Medium | Every query must be scoped to the owned profile; a missed scope is a silent cross-user leak |

A rule change touches the strategy vocabulary, config parser, and fixture in one
engine/app module; a new reading touches one reading module plus registry,
config parser, writer, and one golden fixture. That is the widest ripple and it
is bounded.

Expensive to change: the canonical digest definition (invalidates recorded
evidence), run identity inputs (invalidates deduplication), and the service
count/topology (a new ADR, deployment unit, and check row).

## 8. Consistency

Kata R1–R8 → the selected characteristics in
[`02-architecture-characteristics.md`](02-architecture-characteristics.md) →
seven services → the decisions above → verification in the gate and release
records. The data plane, control plane, and research plane are one coherent
story across the architecture, methodology checkpoints, and current
[`docs/architecture/README.md`](../../../architecture/README.md).
