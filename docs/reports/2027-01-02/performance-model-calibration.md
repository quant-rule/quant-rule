# Performance Model Calibration Report

- Date: 2027-01-02 (UTC)
- Plan: [`docs/execution-plans/2027-01-02/course-teachings-gap-closure.md`](../../execution-plans/2027-01-02/course-teachings-gap-closure.md)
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
| Determinism across workers | Same input + same configuration yields one canonical digest for `1` or more workers | `crates/quantrule-backtest-service/tests/worker/scale.rs::one_worker_and_two_workers_produce_the_same_digest` passes; fixture report records identical digest and one model call | No 4-worker end-to-end fixture in this slice; canonical digest order test in `performance_model.rs` covers merge order |
| Promoted model reuse | Reused model bytes equal the full-run model bundle, independent of worker count | `crates/quantrule-backtest-service/tests/worker/promotion.rs::a_promoted_run_reuses_the_model_stage_and_keeps_the_canonical_digest` and `::a_promoted_run_keeps_the_model_bytes_the_stage_published` pass | Promotion fixture is controlled; no multi-host concurrency timing |
| Queue balance and response | Finite birth–death `π` sums to one, measures balance, Little's Law holds; more workers reduce `L` | `crates/quantrule-evidence-service/tests/performance_model.rs` passes all balance, normalisation, Little, amplification, and scaled-worker checks | No production arrival/service distribution calibration; Poisson/exponential assumptions are not proven |
| Retry/dead-letter load | Expected attempts `V(p,R)` and dead-letter rate `λ p^(R+1)` are finite and bounded | `performance_model.rs::retry_amplification_and_dead_letter_rates_match_closed_forms` passes; stage model checks retry bound and DLQ terminal state | Real retries also include database/outbox latency not represented in the closed form |
| Queue depth / worker gauges | Use `quantrule_queue_depth`, `quantrule_workers` over a recorded window to calibrate `λ_eff` and `μ_1` | Metrics definitions exist in `crates/quantrule-runtime/src/metrics.rs`; fixture tests exercise the metric registry | No long-running host measurement window; operator must record window and deviation before capacity claims |
| Finalization bottleneck | Scaling workers raises execution capacity but finalization has its own server rate `μ_fin` | `performance_model.rs::scaling_workers_improves_throughput_and_response_until_finalization` passes and remains bounded by offered load | No composed-tier timing benchmark in this fast-gate report |

## Conclusion and owner

The model is a bounded sanity/capacity tool; observations confirm the
algebraic/equivalence claims on controlled fixtures and do not establish
production throughput or latency. The Release / Operations Verifier owns a
future measurement window before any operational capacity claim; no hosted
production claim is made. Any change to these formulas requires updating this
report and the plan verification record.
