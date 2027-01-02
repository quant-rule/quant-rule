# Architecture Characteristics

- Status: Current; approved 2026-11-12; SMART targets and owners added 2027-01-02
- Companion: [`kata.md`](kata.md)
- Decision: [`ADR-2026-11-12-01`](../adr/2026-11-12/01-adopt-distributed-service-based-architecture.md)
- Normative rules: `AGENTS.md` sections 2, 3, 4, 12
- Decision contract: [`style-decisions.md`](style-decisions.md), [`../workflows/templates/adr.md`](../workflows/templates/adr.md)

## 1. Derivation and selected characteristics

| Demand from the kata | Characteristic | Priority |
|---|---|---|
| "the same evidence, every time" | Reproducibility (determinism) | Driving |
| "no look-ahead"; events appear only when knowable | Temporal integrity (causality) | Driving |
| "inspect, reproduce, and defend"; a reviewer must compare | Auditability (evidence traceability) | Driving |
| "walk away"; the run outlives the client | Detachability | Promoted |
| "work can exceed one machine" | Scalability | Promoted supporting |
| "pure filters"; one-way dependencies | Modularity | Supporting |
| "one command"; one port | Deployability | Supporting |
| "every reading and event has evidence" | Testability (enabling) | Enabling |
| Versioned contracts; additive evolution | Evolvability | Supporting |

## 2. SMART targets, evidence, limits, and owners

| Characteristic | SMART target (measure) | Observed evidence / test | Limit / concession | Owner |
|---|---|---|---|---|
| Reproducibility | 100% of paired fixture runs and one-vs-multi-worker scale fixtures produce the same canonical digest; repeated run output byte-identical | `worker/scale.rs::one_worker_and_two_workers_produce_the_same_digest` and `::four_workers_produce_the_same_digest_and_one_model_call`; `performance_model.rs::canonical_digest_is_order_and_shard_invariant`; golden fixtures; `tests` determinism suite | Cross-machine and second-machine confirmation is reviewer-executed, not claimed; no wall-clock/random output | Release / Operations Verifier |
| Temporal integrity | 0 causal/prefix violations at every bar; event available_bar >= occurred_bar | Model causality and availability tests; registry boundary tests; signal path rule check | Cannot prove a rule has edge; test covers supplied series | Quant Developer / Quant Validator |
| Auditability | Every succeeded run exposes data version, config hash, model identity, image digest, canonical digest within one run record; 100% manifest verification | `RunManifest::from_bytes` digest test; evidence run tests; provenance fixture; `make verify` | Does not prove the hypothesis; restore window is operator-recorded | Evidence service owner |
| Detachability | Submitted run completes after client disconnect; status readable on reconnect in the fixture journey (100% of fixture pairs) | Gateway/run tests; release fixture journey in `release-readiness.md` | No client-side offline queue; hosted production not claimed | Gateway / Worker owner |
| Scalability | One worker and N workers produce identical canonical digest; worker count scales without output change; queue/worker metrics observed | `worker/scale.rs`; `performance_model.rs`; metrics tests | Backtest per run stays sequential where merge order matters; no hosted traffic SLO | Backtest / Release owner |
| Modularity | 0 workspace dependency cycles and 0 forbidden gateway/runtime engine links; service schema boundary guard passes | `architecture` checker; `service_boundary.rs`; `architecture_fitness.rs` | Advisory coupling is reported, not a hard threshold | Software Architect |
| Deployability | 100% of supported releases build one image and pass `make up` plus `/health`/`/ready` fixture check | Release workflow contract; deployment/compose checks | Single-host operator model; no cloud runtime | Release owner |
| Testability | All registered indicators/events carry causality, determinism, golden, property, edge, availability, math evidence; full gate green | `verification` checker; full test inventory; `tools/gate.sh` | Opt-in composed/HA tiers not run on every docs change | Test Engineer |
| Evolvability | New capabilities arrive as additive contract versions; 100% compatibility fixtures pass and breaking changes require ADR/version | `contract check`; compatibility tests; client parity; ADR index/field checker | No in-place reinterpretation of stored records; no team/tenant scope | Software Architect |

## 3. Deliberately conceded and watch items

| Characteristic | Decision | Consequence |
|---|---|---|
| Availability / failover | A run is a job; failure is a state; no hosted uptime target | HA lab is `Simulated HA`; Real HA permanent non-goal |
| Multi-tenancy | User-owned profiles; no teams/tenants | User is security boundary |
| Low latency | Batch compute | Throughput/response are capacity guidance, not SLO |
| Security depth | Accounts+HTTPS or private network/token gate; no second factor yet | D6 residual tracked |
| Interoperability | File/JSON and gateway HTTP contracts only | No third-party embedding API |

Watch items: a service with more than one responsibility; a second source of truth
for provenance/run status; sharded stages with order-dependent merge; client
path/timestamp in an artifact; a service reading another schema; a new route
without an authorization class; a documented UID/limit drifting from the image.

## 4. Fitness functions and review evidence

- `crates/quantrule-governance/src/checks/architecture.rs` + `architecture_fitness.rs`:
  acyclic crate graph, forbidden links, and advisory coupling/instability report.
- `crates/quantrule-gateway/tests/service_boundary.rs`: gateway links no engine/app;
  no cross-schema reads; simulation isolation.
- `crates/quantrule-gateway/tests/authz_matrix.rs`: route classification fail-closed.
- `crates/quantrule-evidence-service/tests/{formal_lifecycle_model,performance_model}.rs`,
  `crates/quantrule-backtest-service/tests/stage_lifecycle_model.rs`: formal bounds.
- Every new characteristic or boundary needs a SMART target, observed measurement,
  limit and owner here and in its linked record; prefer the smallest set.
