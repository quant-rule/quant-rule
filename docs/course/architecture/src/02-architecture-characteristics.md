# QuantRule — Architecture Characteristics

Rating: 1 = very low requirement, 5 = very high requirement. The selected set is
deliberately small: eight course-listed characteristics in §1 plus five
domain-specific qualities required by the kata in §2. The four remaining
course-listed characteristics are recorded under "Deliberately not optimized"
in §3 with the consequence of conceding each one; the domain extras are
justified by kata requirements R2–R6, not a quota.

## 1. Selected course-listed characteristics

| Characteristic | Level | Why it matters (Kata) | Target (SMART) | Measurement | Observed evidence and limit |
|---|---|---|---|---|---|
| Overall cost | 2/5 | R1–R8; one operator and an internal host must keep the platform cheap to run | At submission, one host, at most ten long-running containers, zero managed services, and no cloud provider; owner: operator; when: each release | Deployment inventory | `docs/architecture/deployment.md` lists seven services plus Postgres, MinIO, RabbitMQ; one host, no managed service |
| Partitioning type | 4/5 | R2–R5; data, model, backtest, strategy, evidence, and research change independently | Domain-driven partition with seven services, one responsibility each, and each database-owning service limited to its own schemas; owner: architect; when: every architecture change | Service catalog and compile/source boundary guard | `docs/architecture/services.md`; `crates/quantrule-gateway/tests/service_boundary.rs`; no service reads another schema |
| Modularity | 4/5 | R1, R2, R4; one correction must not touch unrelated parts | Zero cyclic dependencies and zero engine dependencies in the gateway or runtime; owner: maintainers; when: every pull request | Dependency direction and boundary guard | `docs/architecture/module-map.md`; boundary tests in `quantrule-gateway`; one-way engine graph |
| Maintainability | 4/5 | R1–R4; a rule or reading correction must stay local | A rule change touches at most one engine crate and its fixture; a new reading touches one reading module, registry, parser, writer, and one fixture; owner: maintainers; when: every change | Change size and boundary review | Changeability evidence in `03-architecture-description.md` §7; living module map |
| Testability | 5/5 | R5, R6; results must be checked against known answers | Full gate passes on every pull request; five test tiers exist; owner: CI/maintainer; when: every pull request and release | Fast, composed, multi-host, HA-lab, port-parity evidence | `docs/releases/2026-12-31/v2.6.0.md` records the full gate and release workflow; tier contract in `docs/adr/2026-12-03/five-test-tiers.md` |
| Deployability | 2/5 | R6, R7; a result must reproduce elsewhere | One command starts the stack, one published port, health in one command; owner: operator; when: each release | `make up`, `/health`, `/ready` | `docs/architecture/deployment.md`; course `05-deployment-and-operations.md`; no HA/failover claim |
| Evolvability | 4/5 | R1, R2, R3; hypotheses and readings arrive continuously | A capability arrives through a versioned contract or new command; contracts are `quantrule.*/v1`; owner: architect; when: every change | Version constants, client parity tests, ADR list | `docs/architecture/http-api.md`, `docs/architecture/command-surface.md`, `docs/adr/README.md`; 111 commands on the shared gateway surface |
| Scalability | 2/5 | R2, R4; one user with growing experiment batch and CPU-bound work | One model/backtest worker and four workers produce the same canonical digest; owner: maintainer; when: scale test before release | Scale invariance and shard digest equality | `docs/ai-transparency-log/2026-11-14/664-scale-invariance.md`; no throughput claim is made |

## 2. Domain-specific characteristics required by the kata

| Characteristic | Level | Why it matters | Target (SMART) | Measurement | Observed evidence and limit |
|---|---|---|---|---|---|
| Reproducibility (determinism) | 5/5 | R5, R6; a reviewer must compare one digest | On the release host, two equivalent runs over the same inputs and image digest produce identical canonical digest before each release; owner: release verifier; when: each release | Canonical digest equality; golden fixtures; determinism tests | `make verify` two-run comparison; release `2026-12-31/v2.6.0.md` records the composed tier and staging digest; cross-machine confirmation is reviewer-executed |
| Temporal integrity (causality) | 5/5 | R2, R5; an event or level must never reach an earlier bar | Appending, changing, or removing later bars leaves every earlier published value unchanged; owner: maintainers; when: every pull request | Causality and prefix tests per reading/event; availability bars | `crates/quantrule-model/tests/hardening.rs` and `progression_golden.rs`; model contract in `docs/model/` |
| Auditability (evidence traceability) | 5/5 | R5, R6; every result must be defensible months later | Every succeeded run records data version, config hash, model identity, image digest, and canonical digest; owner: maintainer; when: every run | Provenance fields, bundle completeness, run record | `docs/architecture/control-plane.md`, `docs/architecture/data-plane.md`, `tools/verify.sh`; bundle refused when incomplete |
| Detachability | 4/5 | R4, R6; a run outlives the client that submitted it | Submission returns `202` and a run completes after the client closes; owner: maintainer; when: every release | Submit–close–reopen journey; queue/worker tests | `docs/architecture/user-journey.md`; `docs/architecture/control-plane.md`; composed tier |
| Research isolation | 4/5 | R2; hindsight marks must never influence a signal | Simulation cannot write a run artifact, publish to the queue, or be read by strategy/execution/portfolio; owner: architect; when: every pull request | Boundary guard and source/compile tests | `crates/quantrule-gateway/tests/service_boundary.rs`; `docs/architecture/services.md` §6 |

## 3. Deliberately not optimized

| Course characteristic | Decision | Consequence |
|---|---|---|
| Simplicity | Conceded to distribution | Docker is required for the local stack; one image and one command limit the cost |
| Responsiveness | Batch; a run takes as long as it takes | No low-latency target; progress is observed through run state |
| Elasticity | No burst-driven autoscaling | Scale is explicit (`make scale`); one operator, batch workload |
| Fault tolerance | Run failure is a state, not a lost result | No failover or uptime target; recompute is idempotent and no partial bundle becomes visible |

## 4. Priority if a characteristic must be shed

Shed Evolvability first. Never shed Reproducibility, Temporal integrity,
Auditability, or Detachability. This ranking is [ADR-2026-11-12-07](../../../adr/2026-11-12/07-canonical-digest-and-claim-boundary.md).

## 5. Sources

- Live derivation and fitness functions: [`docs/architecture/characteristics.md`](../../../architecture/characteristics.md)
- Kata: [`01-kata.md`](01-kata.md), [`docs/architecture/kata.md`](../../../architecture/kata.md)
- Release evidence: [`docs/releases/2026-12-31/v2.6.0.md`](../../../releases/2026-12-31/v2.6.0.md)
