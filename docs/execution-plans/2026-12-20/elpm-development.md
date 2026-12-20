# ELPM Development-Only Implementation — Execution Plan

- Date: 2026-12-20 (UTC)
- Status: In Progress
- Approved: Human, 2026-12-20 (UTC), instruction `aprove proceed`
- Claim type: Behaviour Claim
- Workflow: Requirements & Design + Execution Plan + Model Change
- Plan and AI log: `docs/execution-plans/2026-12-20/elpm-development.md`, `docs/ai-transparency-log/2026-12-20/elpm-development.md`
- Design inputs: approved ELPM architecture, `ELPM-RD-001` Record A, typed sparse
  indicator output contract, and the deterministic mass-conversion contract.

## 1. Intent

Implement enough of the Estimated Liquidation Pressure Model to generate
development-only research artifacts and derive the values required by
`ELPM-CPR-001` Record B. Production registration, model baseline acceptance,
strategy eligibility, and confirmatory access remain outside this plan.

## 2. Current state

- The model portfolio has 15 executable candidate lines and flat per-bar reading
  artifacts; no ELPM implementation or indicator exists.
- The indicator registry publishes per-bar scalar readings; it has no typed
  sparse distribution output.
- Canonical candle volume is `Option<f64>`; no integer mass conversion exists.
- The approved contract and research-design documents exist only in the design
  record; they are not yet repository records.
- Record B is incomplete.

## 3. Scope

### Included

- Record the approved ELPM contract, indicator output contract, mass-conversion
  contract, and Record A as repository documents.
- Add an additive typed sparse indicator output to the indicator/model boundary.
- Implement deterministic conversion from canonical `Option<f64>` volume to
  `u128` mass units with registered scale, round-to-nearest ties-to-even, checked
  arithmetic, and explicit failure codes.
- Implement the finite anchored multiplicative grid, signed indices, boundary
  lookup by comparison, and quantized bin representatives.
- Implement `anchored_price_activity` with typical-price allocation, registered
  lookback, full-window availability, sparse canonical output, and no change to
  `volume_profile`.
- Implement the ELPM diagnostic computation: five separate leverage scenarios,
  long and short transforms, 70 distance-band readings, 10 out-of-range
  accounting fields, exact integer conservation, and the separate typed
  pressure-distribution output.
- Add development-only outputs and tooling needed to derive Record B inputs:
  coverage and unavailable counts, mass-scale checks, grid-range evidence,
  per-unit pressure cutoffs, and deterministic bootstrap block-length inputs.
- Add tests, registry entries, provenance, and documentation needed to run the
  development path.

### Excluded

- Production model registration, accepted baseline, or strategy eligibility.
- Threshold-crossing events or any strategy integration.
- Confirmatory evaluation, bootstrap p-value evaluation, or access to the
  confirmatory partition.
- Heatmap browser/shell presentation; the development path exposes the typed
  distribution and readings for research.
- Changes to existing model lines, `volume_profile`, canonical OHLCV storage,
  or existing baselines.

## 4. Assumptions and decisions

- Option A is the selected indicator output mechanism: a registered typed sparse
  indicator output owned by the shared indicator system.
- Canonical volume is interpreted by its exact stored IEEE-754 binary64 value;
  integer mass width is `u128`.
- Grid range, lookback, forward horizon, mass scale, and all research cutoffs
  are parameters supplied by configuration or Record B evidence; no
  instrument-specific value is hardcoded.
- The development implementation is isolated so it cannot enter strategy
  selection or a production run.
- Record B and all research inference remain separate from this implementation.

## 5. Work breakdown

1. **Contract records.** Add the approved architecture, indicator, mass, and
   Record A documents under `docs/model/2026-12-20/`; link the Record A design
   identity and keep Record B incomplete.
2. **Shared types.** Add the typed sparse indicator output contract and registry
   schema; add the mass-unit conversion type, scale configuration, failure
   reasons, and canonical ordering. Affected paths: `crates/quantrule-api`,
   `crates/quantrule-model`, `docs/registry`.
3. **Grid and indicator.** Implement the signed finite grid table, lookup,
   representatives, and `anchored_price_activity` within the model engine's
   scoped computation. Register the indicator and its output. No existing
   indicator changes.
4. **ELPM computation and artifact.** Implement the model line's computation,
   provenance, 70 readings, 10 accounting fields, conservation checks, and the
   separate sparse distribution in the model bundle. No threshold events.
5. **Development evidence path.** Provide a deterministic development-run path
   that emits the artifact, distribution, coverage/availability evidence,
   per-unit cutoffs, and block-length inputs needed to complete Record B.
6. **Verification and records.** Add unit, causality, determinism, golden,
   property, edge-case, artifact, and isolation tests; update model/registry
   documentation, changelog, and AI transparency log.

## 6. Acceptance criteria

- The grid, indicator, mass conversion, and ELPM artifact conform to the
  approved contracts, including signed indices and exact `u128` conservation.
- `anchored_price_activity` is causal, deterministic, sparse, unique, and
  unavailable rather than partial when its registered window is incomplete.
- The model artifact has exactly 70 pressure readings and 10 accounting fields,
  plus the separately typed pressure distribution; availability and coverage
  are independent.
- Development runs can produce the evidence inputs required by Record B without
  granting confirmatory access or changing any existing model.
- Existing 15 model lines, `volume_profile`, and all accepted baselines are
  unchanged.
- The scoped gate for the changed paths and the full workspace gate pass.

## 7. Verification

Commands: the relevant model/API/app/model-service tests, governance checks,
`tools/gate.sh --changed main...HEAD`, and the full gate required for shared and
engine paths.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| EP-01 | Contract records | Approved architecture, indicator, mass, and Record A agree with the implementation contract | Document review | Match | Model, anchored activity/mass, and Record A documents added; Record B remains incomplete | Pass | Sequential self-check, not independent | 2026-12-20 | Three dated model contracts plus index entries |
| EP-02 | Mass conversion | Exact binary64 interpretation, ties-to-even, sub-quantum rejection, overflow/failure codes, deterministic u128 output | Unit/property tests | Pass | `mass::tests` 9 passed, including exact binary64, ties, sub-quantum, and overflow | Pass | Sequential self-check, not independent | 2026-12-20 | Library module; no production call path |
| EP-03 | Typed sparse indicator contract | Schema, ordering, uniqueness, scope, provenance, and availability are enforced; existing scalar outputs unchanged | Registry/model tests | Pass | Typed output exists in the development module; production registry schema/ownership is not wired | Pending | | | Requires a new production model taxonomy and registry/claim records |
| EP-04 | Grid | Signed indices and zero-based storage map correctly; lookup uses comparison; representatives validate | Unit and edge tests | Pass | `grid::tests` 8 passed; price quantizer 5 passed | Pass | Sequential self-check, not independent | 2026-12-20 | Includes negative indices and anchor outside range |
| EP-05 | Indicator | Full-window typical-price allocation; causal prefix; determinism; sparse output; no `volume_profile` change | Golden, causality, determinism, edge tests | Pass | Core activity tests 8 passed; no checked-in golden fixture or production registry binding | Pending | | | Core behavior exercised, registry/golden part absent |
| EP-06 | ELPM computation | Five separate scenarios, 70 readings, 10 accounting fields, exact distribution and reading conservation | Artifact and property tests | Pass | `elpm::tests` 10 passed; artifact serialization tests 6 passed | Pass | Sequential self-check, not independent | 2026-12-20 | Fixed 80-field output and sparse distribution verified |
| EP-07 | Availability and coverage | Null unavailable outputs; partial destination coverage with no mass loss or double count | Edge and artifact tests | Pass | Availability propagation, null CSV cells, and partial coverage tests passed | Pass | Sequential self-check, not independent | 2026-12-20 | No mass double count; out-of-range subset checked |
| EP-08 | Development evidence | Deterministic development output yields coverage, cutoffs, and Record B inputs without confirmatory access | Development-run test | Pass | Example writes CSV/NDJSON; Q75 cutoff test and rendered-series path pass | Pass | Sequential self-check, not independent | 2026-12-20 | Local CSV research example; most Record B values still need registered data |
| EP-09 | Isolation | ELPM cannot enter strategy v12 or production selection; existing 15 lines and baselines unchanged | Boundary tests and registry/governance checks | Pass | Not in production registry or strategy selection; full gate passed | Pass | Sequential self-check, not independent | 2026-12-20 | Isolation is by remaining outside production registration |
| EP-10 | Docs and records | Registry docs, model docs, changelog, and AI transparency log are current | Document review and checks | Pass | Model docs, index, changelog, plan, and AI log updated; governance check passed | Pass | Sequential self-check, not independent | 2026-12-20 | Registry docs intentionally not changed because no production registration |
| EP-11 | Full gate | Workspace gate passes | `tools/gate.sh` | Pass | Full gate passed; governance check passed | Pass | Sequential self-check, not independent | 2026-12-20 | First run caught formatting and missing Verification table heading; both fixed and rerun green |

## 8. Risks and recovery

- The typed sparse indicator output changes shared indicator contracts; keep it
  additive and versioned, with compatibility tests for all existing indicator
  outputs.
- Floating-point conversion and `u128` overflow are high-risk invariants; use
  checked integer arithmetic and fail closed.
- The development run may reveal that the chosen grid or scale is infeasible;
  that becomes a rejected development candidate, not a production change.
- The change is local to a task worktree; no existing model artifacts or
  baselines are rewritten.

## 9. Stop conditions

Stop and ask for human direction if implementation would change an existing
model or indicator contract, require a non-deterministic numeric operation,
require bypassing the typed indicator output contract, grant strategy or
confirmatory access, or require production registration or a baseline decision.
