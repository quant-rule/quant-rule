# Performance Model Calibration Report

- Date: 2027-01-02 (UTC)
- Plan: [`docs/execution-plans/2027-01-02/course-teachings-verification-closure.md`](../../execution-plans/2027-01-02/course-teachings-verification-closure.md)
- Prior record: [`docs/execution-plans/2027-01-02/course-teachings-gap-closure.md`](../../execution-plans/2027-01-02/course-teachings-gap-closure.md)
- Claim type: Behaviour Claim
- Scope: assessment evidence only; no model reading, strategy decision, or run artifact depends on this report.

## Observed evidence and limits

This report compares the documented control-plane performance abstraction in
[`performance-model.md`](../../architecture/performance-model.md) with evidence
available on the controlled fixture tree. QuantRule has no hosted production
traffic, so the observation is a deterministic fixture and test-harness row,
not a production SLO.

| Quantity | Modeled expectation | Observed evidence | Gap / limitation |
|---|---|---|---|
| Determinism across workers | Same input + same configuration yields one canonical digest for `1`, `2`, and `4` workers | `crates/quantrule-backtest-service/tests/worker/scale.rs::one_worker_and_two_workers_produce_the_same_digest` and `::four_workers_produce_the_same_digest_and_one_model_call` pass; the fixtures record one computed outcome, identical digest, one model call, and one `run.computed` notification for one run | Controlled fixture only; no multi-host concurrency timing or hosted traffic claim |
| Promoted model reuse | Reused model bytes equal the full-run model bundle, independent of worker count | `crates/quantrule-backtest-service/tests/worker/promotion.rs::a_promoted_run_reuses_the_model_stage_and_keeps_the_canonical_digest` and `::a_promoted_run_keeps_the_model_bytes_the_stage_published` pass | Promotion fixture is controlled; no multi-host concurrency timing |
| Queue balance and response | Finite birth–death `π` sums to one, measures balance, Little's Law holds; more workers reduce `L` | `crates/quantrule-evidence-service/tests/performance_model.rs` passes all balance, normalisation, Little, amplification, and scaled-worker checks | No production arrival/service distribution calibration; Poisson/exponential assumptions are not proven |
| Retry/dead-letter load | Expected attempts `V(p,R)` and dead-letter rate `λ p^(R+1)` are finite and bounded | `performance_model.rs::retry_amplification_and_dead_letter_rates_match_closed_forms` passes; stage model checks retry bound and DLQ terminal state | Real retries also include database/outbox latency not represented in the closed form |
| Queue depth / worker gauges | Use `quantrule_queue_depth`, `quantrule_workers` over a recorded window to calibrate `λ_eff` and `μ_1` | Controlled fixture observation: one submitted run under 1, 2, and 4 concurrent workers yields one computed outcome, one model call, one `run.computed` payload, and the same digest; metrics definitions exist in `crates/quantrule-runtime/src/metrics.rs` and worker count is published on startup (`main.rs`) | No long-running host measurement window or production rate sample; operator must record a window and deviation before any capacity claim. The controlled fixture measures correctness/counts, not latency, so the analytical queue model remains capacity guidance only |
| Finalization bottleneck | Scaling workers raises execution capacity but finalization has its own server rate `μ_fin` | `performance_model.rs::scaling_workers_improves_throughput_and_response_until_finalization` passes and remains bounded by offered load | No composed-tier timing benchmark in this fast-gate report |

## Conclusion and owner

The model is a bounded sanity/capacity tool; observations confirm the
algebraic/equivalence claims on controlled fixtures and do not establish
production throughput or latency. The Release / Operations Verifier owns a
future measurement window before any operational capacity claim; no hosted
production claim is made. Any change to these formulas requires updating this
report and the plan verification record.
