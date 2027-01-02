# Control-Plane Performance Model

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`control-plane.md`](control-plane.md), [`operations.md`](operations.md), [`formal-models.md`](formal-models.md)
- Claim type: Behaviour Claim

This document is a small, explicit performance abstraction of the asynchronous
control plane. It is assessment and capacity guidance only. No value computed
here enters a model reading, event, strategy decision, or canonical digest.

## 1. Model and assumptions

Submissions arrive at rate `λ` (jobs per second); one worker pool has aggregate
service rate `μ`; the queue has finite capacity `K` in the bounded abstraction.
For the infinite-buffer approximation use the M/M/1/B birth–death form with
states `0..=K`, birth rate `λ_n = λ` for `n < K`, death rate `μ_n = μ` for
`n > 0`, and absorption/blocking at `K`. This assumes Poisson arrivals,
exponential service, a work-conserving pool, and no retry amplification. The
real system adds retries, dead letters, evidence finalization and lease
expiry; those are modelled in the qualitative failure matrix in
[`control-plane.md`](control-plane.md), not in this closed-form slice.

The PEPA-style view is a component `Worker` offering `claim`/`finish` at rate
`μ` in cooperation with a queue/dispatcher, and an `Evidence` finalization
stage. The closed-form reduction lets the team check the steady-state
occupancy and wait-time intuition without pretending to replace queue metrics.
The executable arithmetic checks are in
[`crates/quantrule-evidence-service/tests/performance_model.rs`](../../crates/quantrule-evidence-service/tests/performance_model.rs).

## 2. Balance equations and measures

For the finite birth–death abstraction with traffic `ρ = λ/μ`, the stationary
weights are `π_n ∝ ρ^n` for `n = 0..K`, normalised so `Σπ_n = 1`. The global
balance equations are `π_n λ_n = π_{n+1} μ_{n+1}` for neighbouring states;
`πQ = 0` is the same system for the generator `Q`.

| Measure | Formula |
|---|---|
| Utilisation | `1 - π_0` for a work-conserving server |
| Throughput | `λ (1 - π_K)` (accepted work; blocked submissions excluded) |
| Mean jobs in system | `L = Σ n π_n` |
| Mean response time | `W = L / throughput` (Little's Law) |
| Utilisation/throughput point | `π_n` is state probability, not a signal probability |

For the infinite-buffer M/M/1 case (`ρ < 1`): `L = ρ/(1-ρ)`, `W = 1/(μ-λ)`,
and `X = λ`. When `λ ≥ μ` the queue grows without bound; in the finite model
the blocking probability `π_K` absorbs the excess. In practice use queue-depth
and worker gauges (`quantrule_queue_depth`, `quantrule_workers`) to calibrate
the effective rates, record the observation window, and state the deviation
from the assumptions.

## 3. Scaling and equivalence

Scaling model/backtest workers raises effective `μ`; it cannot lower the
deterministic stage cost or fix an object/database bottleneck. Evidence
finalization is a separate stage: if it is slower than compute, worker scaling
only grows the outbox/queue and must be assessed with the same balance method.

Equivalence and aggregation (PEPA lumpability / strong equivalence) are the
formal justification for reusing work without changing output:

- observational equivalence for shards: partition boundaries and merge order
  must not change the canonical digest (`Digest::canonical` sorts entries);
- promoted-model reuse: a reused model artifact must be byte-identical to the
  full-run model bundle;
- cache equivalence: states that a cache merges must have identical observable
  values after invalidation/miss; a cache is not a second source of truth.

The test file checks finite balance, Little's Law, a two-class lumpable chain,
and canonical digest order invariance. The refinement ladder from minimal
queue model to multi-stage queue/finalization model must be recorded before
adding parameters; no production code should depend on the model formulas.

## 4. Limits

No hosted production traffic exists; fixture and lab rates are small and
controlled. Arrival/service distributions are not proven Poisson/exponential;
the model is a sanity bound and capacity conversation, not an SLO on customer
traffic. Cross-machine performance variation remains reviewer-executed.
