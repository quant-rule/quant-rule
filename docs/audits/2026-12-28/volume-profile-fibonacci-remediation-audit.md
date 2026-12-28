# Volume Profile and Fibonacci — Remediation Audit

- Date: 2026-12-28 (UTC)
- Scope: verification findings against `main` at `3f26f96d` (merged overhaul PRs #1848, #1849, #1850)
- Audit type: read-only findings; no code modified by this record
- Workflow: Audit Workflow + Model Change

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| F-01 | Major | Validation | Independent Quant Validator reproduction is pending; validation record is a sequential same-agent pass. | `docs/reports/2026-12-29/volume-profile-fibonacci-model-change-validation.md:8`; original plan V-29/V-39. | No independent evidence for model behavior change. | (A) Separate Quant Validator reproduction; (B) human-recorded waiver. | A, with explicit limitation if unavailable. | New validation record with commands/results/limitations. | Planned | `docs/reports/2026-12-29/volume-profile-fibonacci-model-change-validation.md` |
| F-02 | Major | Registry | Revised indicators `volume_profile` and `fibonacci` have no appended typed validation claims; indicator claims still reference `model:price-core@2026-12-13`. | `docs/registry/validation.json` has only event claims `CLM-0451`..`CLM-0462` with source version `2026-12-29.2`; `CLM-0044`/`CLM-0189` reference `2026-12-13`. | Changed indicators lack current-edition typed claims. | (A) Append indicator claims; (B) record explicit reuse rationale. | A. | `check --checker validation`, `claims`, `model-contracts`. | Planned | `docs/registry/validation.json`, `docs/registry/contracts.json` |
| F-03 | Major | Model events | Fibonacci event detector detects leg change by `(low, high, direction)` values instead of `fib_leg_ids`; equal-value replacement leg inherits open episodes and stale band state; `previous_key` retained across gaps. | `crates/quantrule-model/src/events/extended/fibonacci.rs:86-103`. | Potential reaction/break attribution and re-arm error on equal-price replacement legs. | (A) key by leg ID and clear state; (B) leave and document edge as known limitation. | A. | New unit/integration tests and causality checks. | Planned | Plan R-07, R-13 |
| F-04 | Major | Model events | Session events use previous-bar state across session boundaries; `signal.profile_session_va_acceptance` adds an inside-close precondition absent from the approved event table. | `crates/quantrule-model/src/events/extended/profile.rs:326-397,510-551`. | Possible spurious/missing session event on session boundaries and deviation from spec. | (A) same-session reset + literal two-close rule; (B) keep mirror with inside close. | A. | New session-boundary and acceptance tests. | Planned | Plan R-08, R-12 |
| F-05 | Minor | Tests | Cover gaps: explicit ties, exact naked-POC boundary, gap-through, partial session, same-bar multi-touch, session reset, Fib supersession; evidence map maps causality/determinism/golden to existence-only row tests. | Test inventory and `docs/registry/verification.json`. | Claims overstate coverage; edge regressions can pass. | (A) add direct tests and remap evidence; (B) accept limited coverage. | A. | Targeted tests and `verification` / `verification-matrix` checks. | Planned | Plan R-11..R-16 |
| F-06 | Minor | Docs | Contract typo `fiber_confluence_atr`; `price-core.md` says existing families unchanged except balance_price and attributes volume-profile/Fibonacci change to closed balance-price programme; plan status prose stale. | `docs/model/2026-12-30/volume-profile-fibonacci.md:171`; `docs/model/2026-12-30/price-core.md:40,299`. | Misleading contract/history. | (A) new dated contracts and corrected living docs; (B) edit historical docs in place. | A (preserve history). | Doc link/length/living-docs checks + review. | Planned | Plan R-05, R-06, R-23, R-24 |

## Detail notes

- F-01: independence cannot be claimed from a sequential same-agent pass; the remediation records whichever evidence is actually obtained.
- F-02: claims are immutable once appended; existing `CLM-0000`..`CLM-0462` must stay byte-identical.
- F-03: behavior change requires a new model edition because event outputs change in an edge case.
- F-04: behavior change requires a new model edition because session event outputs change at boundaries.
- F-05: tests must exercise the claimed behavior, not only assert event existence in a fixture.
- F-06: create new dated `2026-12-31` contracts rather than rewriting historical `2026-12-30` contracts.
