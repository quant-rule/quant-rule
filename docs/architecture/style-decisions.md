# Architecture Style and Decision Contract

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`characteristics.md`](characteristics.md), [`services.md`](services.md), [`../../adr/README.md`](../adr/README.md)
- Claim type: Behaviour Claim

## 1. QuantRule is a deliberate hybrid

| Style lens | Where it applies | Why it fits | Trade-off accepted |
|---|---|---|---|
| Service-based | Seven deployable services, one image, one gateway | Independent responsibilities, schema ownership, deployability, detachability from client | More moving parts and operational cost than a monolith |
| Pipes and filters | Deterministic `data -> model -> backtest -> evidence` data plane | Content-addressed immutable stages, one-way dependencies, deterministic bytes | No interactive stateful shortcut; freeze/stage contracts required |
| Event-driven / mediator | Async control plane: outbox → RabbitMQ quorum queues → worker/finalizer | Detachability, retries, lease/DLQ, finalization ordering | Eventual status, broker operations, duplicate-delivery handling |
| Microkernel-like registries | Model/indicator/event registry, strategy/portfolio packs, contract-generated clients | Plugin-like domain extensions without changing the pipeline host | Registry/claim/contract discipline; versioned release process |
| API gateway | Single published client surface; auth/profile ownership/proxy table | One contract, two clients, central complete mediation | Gateway is a boundary to secure and review |
| Research plane | Separate `simulation` service | Hindsight isolation without letting research leak into runs | Extra service and storage boundary |

## 2. Rejected alternatives (context-dependent)

| Alternative | Why not chosen now | Revisit trigger |
|---|---|---|
| Layered monolith | Cannot detach a run from the client or scale CPU-bound compute independently | Single-user local-only queue disappears and detachability is dropped |
| Modular monolith | Simpler, but would need a different deployment worker boundary | Compute no longer exceeds one process or detachability requirement is removed |
| Microservices | Sagas, network contracts, version skew and operational overhead exceed demonstrated need | Multiple operators/teams or independently deployed domains justify the cost |
| Orchestration SOA/ESB | Central hub becomes coupling and policy bottleneck | A real cross-system integration estate appears |
| Space-based / cloud-managed | No cloud runtime or elastic multi-region requirement | A future approved deployment changes the boundary via ADR |
| Serverless | Contradicts single-host/self-hosted operator model | An approved architecture decision changes deployment model |

## 3. Laws and decision record

- Everything in architecture is a trade-off; record both sides, not a binary
  winner.
- **Why** matters more than **how**; the out-of-context antipattern is copying
  a style without the context and characteristics that justified it.
- Decisions usually lie on a spectrum; record the chosen point and the revisit
  condition.
- ADR and plan records should carry: Context, Decision, Alternatives, Reason,
  Evidence, Limit, Revisit, Owner. QuantRule's existing ADR index is the
  authority; new ADRs use [`../workflows/templates/adr.md`](../workflows/templates/adr.md)
  and the `adr-index` checker enforces these headings for ADRs dated 2027-01-02
  or later (historical records are unchanged).
- Characteristics remain the source of style choice. Read
  [`characteristics.md`](characteristics.md) before adding a service, queue, or
  boundary; if the characteristics do not require it, prefer the simpler
  structure.

## 4. Technical breadth map

The module map in [`module-map.md`](module-map.md) is the code navigation
authority. The operator/architect view covers seven service boundaries, three
planes, the engine crates, the two contract crates, the shared runtime, the
browser/shell hosts, and the release/observability boundary. New code belongs
to the closest existing boundary; a new boundary requires an ADR and the
owner/revisit record.
