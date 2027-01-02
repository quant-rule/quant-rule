# Architecture Characteristics

- Status: Current; approved 2026-11-12
- Companion: [`kata.md`](kata.md)
- Decision: [`ADR-2026-11-12-01`](../adr/2026-11-12/01-adopt-distributed-service-based-architecture.md)
- Normative rules: `AGENTS.md` sections 2, 3, 4, 12

## 1. Derivation

| Demand from the kata                                      | Characteristic                       |
| --------------------------------------------------------- | ------------------------------------ |
| "the same evidence, every time"                           | Reproducibility (determinism)        |
| "no look-ahead"; events appear only when knowable         | Temporal integrity (causality)       |
| "inspect, reproduce, and defend"; a reviewer must compare | Auditability (evidence traceability) |
| "walk away"; the run outlives the client                  | **Detachability** (new)              |
| "work can exceed one machine"                             | **Scalability** (promoted)           |
| "pure filters"; one-way dependencies                      | Modularity                           |
| "one command"; one port                                   | Deployability (supporting)           |
| "every reading and event has evidence"                    | Testability (enabling)               |

The drivers changed because the delivery target changed. Detachability is new:
the previous architecture could not express "the run continues without me".

## 2. Driving characteristics

| Characteristic | Good means | Fitness function | Current evidence |
|---|---|---|---|
| **Reproducibility** | Same inputs plus the same image digest produce byte-identical data artifacts | Determinism tests; canonical digest equality; golden fixtures | Strong for the engines; server-profile determinism; cross-machine confirmation is reviewer-executed |
| **Temporal integrity** | No value at bar *t* depends on a later bar; events appear only at or after their availability bar | Causality and prefix tests; availability tests | Strong for the engines |
| **Auditability** | Every result names data version, config hash, model version, image digest, and canonical digest | Provenance fields; bundle-completeness test; `make verify`; run records | Implemented in v1.0.0 |

## 3. Promoted: detachability and scalability

| Characteristic | Good means | Fitness function |
|---|---|---|
| **Detachability** | A submitted run completes after the client disconnects, and its status is readable on return | Submit, close the client, reopen, observe `succeeded` |
| **Research isolation** | A separate service owns hindsight research and cannot reach the signal path | Boundary guard: no run artifact write, no strategy read |
| **Scalability** | Model and backtest workers scale horizontally with no change in output | Scale invariance: one worker and four workers produce the same canonical digest |

Scalability is a supporting driver, not a third driver. It exists because the
work is CPU-bound and batch, not because there are many users.

## 4. Enabling characteristic: testability

Testability is the instrument that makes the other claims credible. Five tiers,
recorded in the [five-tier ADR](../adr/2026-12-03/five-test-tiers.md):

- **Fast — unit and integration** — in-process transport fake; never opens a
  socket; runs in the gate on every change.
- **Composed** — opt-in, runs under Compose, required before a release.
- **Multi-host** — opt-in, services on separate container addresses.
- **HA** — opt-in, the v3 Swarm lab; the maximum is `Simulated HA`.
- **Port parity** — golden fixtures from the retired implementation, matched to
  `1e-9`; `qr-governance check --checker port-parity` runs in the gate.

A passing test that does not exercise the behavior proves nothing.

## 5. Supporting characteristics

| Characteristic | Good means | Fitness function |
|---|---|---|
| **Modularity** | Seven services, one responsibility each; engines untouched by distribution | Service catalog; boundary guard tests |
| **Deployability** | One command starts the stack; one port is exposed | `make up`; health check |
| **Evolvability** | Contracts are versioned; a capability arrives as a new endpoint or command | `quantrule.*/v1` constants; compatibility tests |

## 6. Deliberately not optimized

| Characteristic | Decision | Consequence |
|---|---|---|
| **Availability** | A run is a job; a failure is a state, not an outage | No failover, no uptime target |
| **Multi-tenancy** | User-owned profiles; no teams or tenancy | A user is the boundary; a profile is not a tenant |
| **Low latency** | Batch; a run takes as long as it takes | Simplicity wins over speed |
| **Security depth** | Host/network plus email accounts; profiles owned | Remote exposure uses accounts or a network gate |
| **Interoperability** | File and JSON contracts only | No third-party API |

## 7. Style and quantum

**Style.** Service-Based Architecture, with pipes-and-filters inside each service
and an event-driven control plane. Each service is coarse-grained and owns its
data. The data plane is synchronous and deterministic; the control plane is
asynchronous.

**Quantum.** Seven services, one PostgreSQL instance holding four logical
databases with per-service owner/app roles, one object store. The set is one
quantum for the operator because it deploys together and shares one image; each
service is a separate failure and scaling unit.

```text
browser ── HTTP ── gateway ── postgres
                     │            ▲
                     │            └── evidence ── minio
                     ▼
                  rabbitmq ── backtest ── minio
                                │   └── model
                                └────── data
```

**Why this is the least worst.** A monolith cannot detach a run from the client
or scale compute independently. Microservices add sagas, a mesh, and version skew for
no additional driver. Event-driven everywhere makes byte-identical output depend
on delivery order. Space-based and SOA/ESB have no load profile or integration
estate to serve. Service-Based plus a narrow event seam is the only option that
delivers detachability and scalability while keeping the determinism argument
finite.

## 8. Trade-offs

| Trade-off | Decision | Consequence |
|---|---|---|
| Reproducibility vs distribution | Distribution accepted; determinism defended by content addressing and invariants | The claim must be stated precisely |
| Simplicity vs distribution | Simplicity conceded | Docker becomes mandatory for local use |
| Scalability vs determinism | Shard only where the merge is order-independent | Backtest stays sequential per run |
| Auditability vs storage | Duplicate copies retained and hashed | Storage is cheap; provenance keeps copies traceable |
| Deployability vs native UX | Browser replaces the desktop | No native file dialogs |

**Priority if forced to shed one:** shed Evolvability first. Never shed
Reproducibility, Temporal integrity, Auditability, or Detachability.

## 9. Watch items

- A service with more than one responsibility.
- A second source of truth for provenance or run status.
- A stage that is sharded where the merge is order-dependent.
- A client path or timestamp entering an artifact.
- A service that reads another service's schema.

## 10. Fitness functions and review evidence

- `crates/quantrule-governance/tests/architecture_fitness.rs` checks workspace
  crate dependency acyclicity and the one-way service/engine boundary.
- `crates/quantrule-gateway/tests/service_boundary.rs` checks no gateway
  engine/app link, no cross-schema reads and simulation isolation.
- Determinism/causality/scale-equivalence tests are named in the tables above;
  `crates/quantrule-evidence-service/tests/performance_model.rs` checks the
  canonical-digest order/shard invariance and formal queue balance.
- Every new characteristic or boundary requires a SMART target, an observed
  measurement, a limit and an owner in this document and its linked record.
  Prefer the smallest set; deliberately conceded characteristics stay listed.
