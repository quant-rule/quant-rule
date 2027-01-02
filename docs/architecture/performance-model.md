# Control-Plane Performance Model

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`control-plane.md`](control-plane.md), [`operations.md`](operations.md), [`formal-models.md`](formal-models.md), [`data-authority.md`](data-authority.md)
- Claim type: Behaviour Claim

This document is a small, explicit performance abstraction of the asynchronous
control plane. It is assessment and capacity guidance only. No value computed
here enters a model reading, event, strategy decision, or canonical digest.

## 1. Model and assumptions

The control plane has five stages: gateway authentication/admission (rate `λ`
accepted submissions), the evidence outbox and bounded queue (capacity `K`),
worker claim/execution (`W` workers, aggregate execution rate
`μ_exec = W · μ_1`), retry/dead-letter handling (retry probability `p`, at most
`R` retries), and evidence finalization (`μ_fin`). Arrivals are Poisson, service
times exponential, the pool is work-conserving, and finalization is a separate
server. These assumptions are an assessment bound: the real system adds
scheduling, leases, database/object-store latency, and bursty operator traffic.

The PEPA-style components are `Submit` (rate `λ`), `OutboxQueue` (capacity `K`),
`WorkerPool` (claim/finish at `W μ_1`), and `EvidenceFinalize` (finish at
`μ_fin`). A retry returns a job from worker to queue; exhaustion routes it to a
terminal dead-letter state. The closed-form queue slice below is the baseline
used for checks; the executable tests cover cycles, retries, and equivalence.

## 2. Balance equations and measures

For independent execution attempts, the expected number of attempts per
accepted job is

`V(p, R) = Σ_{k=0..R} p^k = (1 − p^{R+1}) / (1 − p)` for `p < 1`, and `R + 1`
for `p = 1`.

The effective execution-queue load is `λ_eff = λ · a · V(p, R)`, where `a` is
the authentication/admission acceptance rate. With aggregate capacity
`μ_exec = W μ_1`, the finite birth–death approximation has traffic
`ρ = λ_eff / μ_exec`, stationary weights `π_n ∝ ρ^n` for `n = 0..K`, and:

| Measure | Formula |
|---|---|
| Normalisation | `Σ_{n=0..K} π_n = 1` |
| Neighbour balance | `π_n λ_eff = π_{n+1} μ_exec` |
| Blocking | `π_K` (finite capacity loss) |
| Throughput | `X = λ_eff (1 − π_K)` |
| Mean jobs in system | `L = Σ n π_n` |
| Little's Law | `W_response = L / X` |
| Utilisation | `1 − π_0` |
| Dead-letter rate | `λ · a · p^{R+1}` |
| Finalization load | `λ · a · Σ_{k=0..R} p^k (1−p) = λ · a · (1 − p^{R+1})` |

For the explicit four-state phased-cycle CTMC with states `Q`
(queued/retrying), `W` (working), `F` (finalizing), and `D` (completed/ready
for the next arrival), the test reference uses rates `Q→W = λ`,
`W→F = (1−p) μ_exec`, `W→Q = p μ_exec`, `F→D = μ_fin`, `D→Q = λ`. The
stationary probabilities `π = (π_Q, π_W, π_F, π_D)` satisfy

- `λ π_Q = μ_exec π_W` (W balance),
- `(1−p) μ_exec π_W = μ_fin π_F` (F balance),
- `λ π_Q = p μ_exec π_W + λ π_D` (Q balance),
- `π_Q + π_W + π_F + π_D = 1` (normalisation; the D balance follows),

so throughput is `X = π_F μ_fin = π_D λ` (equivalently `X = λ π_Q` under the W
balance). Little's Law gives the mean in-flight work `L = π_W + π_F` and
`W_response = L / X`. Scaling workers changes `μ_exec`; it cannot lower
deterministic stage cost or remove the finalization bottleneck.

For the infinite-buffer M/M/1 case (`ρ < 1`), `L = ρ/(1−ρ)`,
`W = 1/(μ−λ)`, and `X = λ`; when `λ ≥ μ` the queue grows without bound and the
finite model blocks excess work at `π_K`. Queue depth/worker gauges
(`quantrule_queue_depth`, `quantrule_workers`) calibrate `λ_eff` and `μ_1`
over a recorded window; record the deviation from the Poisson/exponential
assumptions and never feed these diagnostics into a run artifact.

## 3. Baseline and scaled-worker scenarios

| Scenario | Workers | Effective service | Expected effect |
|---|---|---|---|
| Baseline | `W = 1` | `μ_exec = μ_1` | lowest capacity, highest `L` and `W_response` |
| Scaled | `W = 2, 4` | `μ_exec = W μ_1` | throughput approaches offered load until finalization/queue bounds dominate |
| Retry-heavy | `p = 0.25, R = 3` | `V = 1.328125` | queue load rises by `V`; dead-letter rate `λ · p^4` |
| Saturated | `λ_eff ≥ μ_exec` | finite `K` | blocking `π_K` rises; queue grows until bound |

## 4. Equivalence, lumpability, and refinement ladder

Strong lumpability/observational equivalence justify reusing work without
changing output: shards may merge only when their order is sorted by path/hash
(canonical digest), promoted model artifacts must be byte-identical to the
full-run model bundle, and cache states that merge must have identical
observable values after invalidation/miss. These are checked in
[`performance_model.rs`](../../crates/quantrule-evidence-service/tests/performance_model.rs),
the worker `scale.rs`/`promotion.rs` tests, and the ladder-cache tests.

Refinement ladder (each step adds state and names the property checked):

1. **Minimal queue** — `0..K` jobs, `λ_eff/μ_exec`; balance, normalisation, blocking.
2. **Phased job** — add `Q/W/F/D`; Little's Law and finalization bottleneck.
3. **Retry/DLQ** — add `p`, `R`, dead-letter rate; expected-visit amplification and bounded termination.
4. **Scaled workers** — set `μ_exec = W μ_1`; monotonic throughput/response comparison.
5. **Observed control plane** — calibrate from queue/worker metrics and a recorded calculation; the report at [`docs/reports/2027-01-02/performance-model-calibration.md`](../reports/2027-01-02/performance-model-calibration.md) records observed vs modeled gaps.

## 5. Limits

No hosted production traffic exists; fixture and lab rates are small and
controlled. Arrival/service distributions are not proven Poisson/exponential;
the model is a sanity bound and capacity conversation, not a customer SLO.
Cross-machine performance variation remains reviewer-executed. The model is
test-only and documented; no production code may depend on these formulas.
