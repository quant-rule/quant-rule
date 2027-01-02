# Course Teachings to System Contracts

- Status: Current; refreshed 2027-01-02
- Part of: [`README.md`](README.md)
- Related: [`formal-models.md`](formal-models.md), [`performance-model.md`](performance-model.md), [`evaluation-methods.md`](evaluation-methods.md), [`security.md`](security.md), [`development-method.md`](development-method.md), [`evidence-spine.md`](evidence-spine.md)
- Claim type: Behaviour Claim

This is the course-to-system mapping and guardrail record for CM0474, CM0546,
CM0631, CM0639-1, CM0639-2, and the CM0639 bridge. It names where each teaching
lives and what is deliberately excluded; it is not a new workflow and does not
override the living contract.

## 1. Course-to-contract map

| Course | Teaching / topic | Living contract and executable evidence | Limit / boundary |
|---|---|---|---|
| CM0474 | Formal lifecycle, safety invariants, liveness, bounded retries | [`formal-models.md`](formal-models.md); `crates/quantrule-evidence-service/tests/formal_lifecycle_model.rs`; `crates/quantrule-backtest-service/tests/stage_lifecycle_model.rs` | Finite abstraction; excludes timing, DB rows, transport; no production heap/SQL proof |
| CM0474 | Security protocol specification and optional symbolic proof | [`tamarin-auth-model.md`](tamarin-auth-model.md), [`auth-protocol.spthy`](auth-protocol.spthy); `crates/quantrule-gateway/tests/auth_protocol_model.rs` | Manual optional Tamarin artifact; no proof result claimed; Rust exhaustive model is the gate evidence |
| CM0474 | Performance/CTMC, Little's Law, lumpability and equivalence | [`performance-model.md`](performance-model.md); `crates/quantrule-evidence-service/tests/performance_model.rs`; worker scale/promotion tests; browser report-cache tests | Assessment/capacity guidance only; no hosted-traffic or production-latency claim |
| CM0546 | Distributions, quantiles, heavy tails, uncertainty intervals | [`evaluation-methods.md`](evaluation-methods.md); `crates/quantrule-research/src/evaluation/` and golden fixtures | Evaluation-only; never a model reading, event value, or strategy input |
| CM0546 | Multiple testing, pre-registration, stopping rules | `evaluation-methods.md`; `crates/quantrule-governance/src/checks/research_protocol.rs`; future programmes require `statistical_protocol` | Historical records untouched; provenance/seed lives in the record; no post-hoc metric addition |
| CM0546 | Stochastic processes, Markov/CTMC, Poisson/dispersion | `evaluation-methods.md`; empirical transition/holding/jump/stationary and dispersion diagnostics | Descriptive diagnostics, not signal generation |
| CM0631 | Threat modelling, complete mediation, authentication, key management | [`threat-model.md`](threat-model.md), [`security.md`](security.md), [`key-management.md`](key-management.md), [`security-audit-events.md`](security-audit-events.md); route/method matrix and auth tests | D5 hash-chain migration and D6 second factor remain approved residual decisions |
| CM0631 | DoS/defensive inputs, supply chain, hardening, trusted boundary | [`security-hardening.md`](security-hardening.md); gateway admission, partial-header, upload, allowlist, secret-scan checks | Hyper header-read timeout is an upstream documented limit; TPM/TEE is optional future hardening |
| CM0639-1 | Characteristics, SMART, styles, trade-offs, architecture fitness | [`characteristics.md`](characteristics.md), [`style-decisions.md`](style-decisions.md); `crates/quantrule-governance/src/checks/architecture.rs` and `architecture_fitness.rs` | Advisory coupling report; no speculative style or cloud runtime |
| CM0639-1 | Data authority, freshness, cache, failure/offline operation | [`data-authority.md`](data-authority.md), [`failure-matrix.md`](failure-matrix.md), [`offline-operations.md`](offline-operations.md) | Single-host operator model; no hosted cloud/Argo/Kubernetes control plane |
| CM0639-2 | Lifecycle choice, flow, claims, quality, review, docs, essential complexity | [`development-method.md`](development-method.md), [`methodology-decision.md`](../workflows/templates/methodology-decision.md), [`testable-claim.md`](../workflows/templates/testable-claim.md), [`ai-assisted-development.md`](ai-assisted-development.md) | Methodology is a context choice; no universal method claim |
| CM0639-2 | Data models, schema evolution, governance, PII/retention | [`schema-evolution.md`](schema-evolution.md), [`data-governance.md`](data-governance.md); compatibility fixtures and retention tests | No self-service account deletion/email change; accepted residual owner is human |
| CM0639 bridge | Claim → evidence → limit → decision; release readiness and recovery | [`evidence-spine.md`](evidence-spine.md), [`release-readiness.md`](release-readiness.md), [`operations.md`](operations.md) | No hosted production, public CA, Real HA, or unsigned-image claim; D5/D6 residual |

## 2. Guardrails and non-goals

- **No probabilistic or fitted field in the signal path.** Every statistical,
  probabilistic, or fitted value is evaluation/validation only; the boundary
  test `crates/quantrule-governance/tests/evaluation_boundary.rs` enforces the
  Rust/client path, and no evaluation module enters a model or strategy crate.
- **Deterministic, causal, candles-only rules.** Course formalisms improve
  verification, security, and operations; they do not add a model feature,
  strategy rule, or execution/portfolio decision.
- **No new runtime.** R/R Markdown remain course-only; the repository, gate,
  and product contain no Python/R runtime and no cloud/Kubernetes dependency.
- **No unapproved surface or schema.** New commands, API contracts, migrations,
  or dependencies require explicit human approval; D5/D6 remain recorded
  open residual risks, not silent claims.
- **Evidence is earned.** A course artifact is either a living contract, a
  test/checker, or an explicit limit/residual owner; the plan, AI log, and
  release record carry the observed evidence. The test-only formal models are
  abstractions and never execute production code.
