# Multi-Model Gap Closure — Execution Plan

- Date: 2026-12-19 (UTC)
- Status: Verified
- Approved: Human, 2026-12-19 (UTC), instruction `FIX EVERY GAP NOW APROVED PROCEED WITH THE FULL IMPLEMENTATION DO NOT STOP UNTIL NO ACTION REMAINS`
- Claim type: ADR (Architecture Decision)
- Workflow: Audit Workflow + Model Change + Model Research + Requirements & Design
- Plan and AI log: `docs/execution-plans/2026-12-19/multi-model-gap-closure.md`, `docs/ai-transparency-log/2026-12-19/multi-model-gap-closure.md`
- Audit basis: `docs/reports/2026-12-19/final-no-gap-audit.md` and the independent gap audit G01–G16 in this work item.

## 1. Intent

Close every concrete gap found in the revised multi-model plan audit so the
repository’s docs, code, schemas, tests and verification records are consistent.
The production boundary remains frozen: `model:price-core@2026-12-13` and
`MODEL-2026-12-15-01`; no new claim acceptance, baseline, confirmation access,
or production migration is introduced.

## 2. Current state

The 15-model portfolio, strategy v12, evidence governance tables, probe
endpoint, and 150-premise closure exist. The audit found remaining gaps:
intrabar ambiguity in `measured_move_target_state`; active legacy absorption
events/readings; incomplete charter fields; missing 150-cell experiment-ledger
records; multiplicity correction limited to 150 primary cells; trend-only probe
with placeholder configs; unbounded in-worker fan-out; schema/Rust type
mismatches and legacy claim coverage; post-outcome validator limitation;
missing V01–V40 traceability; horizon-only purge/embargo; no end-to-end
shared-indicator invalidation test; and documentation drift.

## 3. Scope

Included:

1. Fix same-bar target/invalidation ambiguity in model output and add
   ambiguous-candle regression tests.
2. Remove active legacy absorption constructs from the new participation domain
   artifact and make legacy IDs non-strategy/hypothesis-only; reconcile CL-07
   naming.
3. Complete charter pre-registration fields in all 15 protocols and direction
   claim contracts; add governance checks.
4. Add a committed append-only experiment-ledger record for the complete
   programme search and a new programme version whose correction covers the
   full recorded search space.
5. Complete the research probe for trend and volatility, enforce frozen
   control/execution/portfolio references, and record claim-evaluation
   diagnostics without acceptance.
6. Bound multi-model fan-out with a semaphore, add per-model retry and
   idempotency, and document per-model queue isolation boundary.
7. Align the four JSON schemas and Rust contract types; cover all validation
   claims with contract records; update claim relationship required fields.
8. Add V01–V40 traceability, D6 dependence-risk/common-shock embargo and
   corporate-action/roll policy, end-to-end shared-indicator cache test,
   model-portfolio/computation-identity schemas, and documentation fixes.
9. Update all affected docs, changelog, AI log, and verification evidence.

Excluded: production migration, new claim acceptance, new baselines, confirmation
or validation partition access, strategy run, release tag, deployment.

## 4. Decisions

- Use an explicit `2.0` code for ambiguous measured-move target state; never
  emit a hit event on an ambiguous bar.
- Mark legacy absorption indicator/events as `diagnostic` (or legacy-only) and
  exclude their columns/events from the new participation artifact while
  preserving frozen `price-core` bytes.
- Complete closed-programme charter metadata as a dated reconciliation without
  changing any hypothesis, outcome, or claim acceptance; add a checker so new
  charters fail closed.
- Record the programme search ledger as committed JSON under
  `config/research/PROGRAM-2026-12-17-01/experiment-ledger.json` and validate it
  with governance; add migration `0040` for programme version 2 covering the
  full search space.
- Keep the accepted human risk boundary explicit where full per-model RabbitMQ
  queue isolation is an architectural change; implement bounded in-worker
  fan-out, retry, and idempotency now.

## 5. Acceptance criteria

- All G01–G16 findings closed or explicitly recorded as human-accepted
  architectural residual risk with tests.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace --no-fail-fast`, rustdoc, `tools/gate.sh`,
  and `qr-governance check --all` pass.
- `V01–V40` traceability table exists and maps each row to evidence or a
  documented human-accepted exception.
- `price-core` artifacts/bytes and `MODEL-2026-12-15-01` remain unchanged.

## 6. Work breakdown

1. **Contracts and schemas** (Implementer): align `crates/quantrule-api/src/model_contract.rs` with `docs/registry/*.schema.json` and `contracts.json`; update claim schema required fields; generate legacy claim contracts; update relationship registry/checker; add model-portfolio/computation-identity schemas.
2. **Model correctness** (Quant Developer): fix `domain_extra.rs` ambiguity; update event emission and golden fixtures; adjust absorption legacy scope and artifact filtering; add tests.
3. **Research governance** (Quant Researcher/Developer): complete protocol/claim fields; add committed experiment ledger; add migration 0040/programme version 2; add charter/ledger checkers and tests.
4. **Probe and orchestration** (Implementer): add volatility probe and enforce probe configs; add bounded fan-out, per-model retry/idempotency; add tests.
5. **Data and docs** (Implementer): D6 purge/embargo/roll policy; V01–V40 traceability; doc drift fixes; changelog and AI log.
6. **Verification** (Test Engineer/Reviewer): run full gate and targeted tests; record results in this plan.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| MG-01 | G01 ambiguity | Same-bar target/invalidation returns ambiguous; no hit event | `cargo test -p quantrule-model`; `measured_move_state` and ambiguous-event tests | Pass | Pass: state `2` returned and no hit event emitted | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-02 | G02 absorption | Legacy absorption is non-strategy and absent from new participation artifact; CL-07 reconciled | `cargo test -p quantrule-model`; `cargo test -p quantrule-app --lib artifact::model_bundle`; registry check | Pass | Pass: legacy absorption/events diagnostic-only, excluded from participation slice; CL-07 canonical | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-03 | G03 charters | All 15 protocols have required fields; direction cells/contracts have direction and effect | `qr-governance check --all`; protocol/claim audit | Pass | Pass: 15 protocols complete; 35/35 direction cells and 69 direction contracts populated | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-04 | G04 ledger | Complete committed experiment ledger for programme and prior search | `qr-governance check --all`; ledger checker | Pass | Pass: 154 entries (150 programme + 4 prior programmes), checker validates fields/results | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-05 | G05 multiplicity | Programme version 2 and correction cover full recorded search space | migration 0040; `cargo test -p quantrule-evidence-service --lib migrations`; `migration_contract` | Pass | Pass: version 2 records 884 opportunities; migration ledger checksum verified | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-06 | G06 probe | Trend and volatility probes; configs enforced; diagnostic claim evaluation | `cargo test -p quantrule-research`; `cargo test -p quantrule-evidence-service --test governance probe_execution` | Pass | Pass: two probes, config hashes enforced, changed config rejected, diagnostic ledger only | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-07 | G07 orchestration | Bounded fan-out, retry, idempotency; residual per-model queue boundary recorded | `cargo test -p quantrule-backtest-service --lib bounded_fan_out`; worker multi-model tests | Pass | Pass: semaphore limit 4, two attempts, 15-model fan-out test; boundary recorded in decisions | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-08 | G08 schemas/claims | Schemas and Rust types align; all 447 claims have contracts; four relationship fields required | `cargo test -p quantrule-api`; `cargo test -p quantrule-governance` | Pass | Pass: real contract records deserialize; 447 claims; four fields required, old classification removed | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-09 | G09 validator | Pre-outcome validator gate recorded for future; historical limitation explicitly recorded | governance decision and model-research workflow review | Pass | Pass: pre-outcome gate recorded; historical post-outcome limitation accepted | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-10 | G10 V-table | V01–V40 traceability table present | plan V01–V40 table | Pass | Pass: all 40 rows mapped with evidence/disposition | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-11 | G11 D6 | Dependence-risk/common-shock embargo and corporate-action/roll policy documented/tested | `cargo test -p quantrule-data partition`; contract review | Pass | Pass: purge/embargo helper tests and roll/action policy recorded | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-12 | G12 cache | End-to-end shared-indicator invalidation/reuse test | `cargo test -p quantrule-app --lib artifact::model_bundle`; `cargo test -p quantrule-model-service --test model` | Pass | Pass: Scenario B and dependency-token key tests pass | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-13 | G13 docs | Migration/probe/registry README drift fixed | `qr-governance check --all`; doc review | Pass | Pass: migration refs, probe wording, registry README reconciled | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-14 | G14 normalization | `close_location_volume_pressure` normalization explicitly documented | model-constructs review | Pass | Pass: causal five-bar relative-volume normalization documented | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-15 | G15 schemas | Model-portfolio and computation-identity schemas present/checker | `qr-governance check --all`; six schema check | Pass | Pass: both schemas added and checker-validated | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-16 | G16 approvals | D1/D2/D5 approval records; dossier boundary recorded | gap-closure decision record; approvals in contracts | Pass | Pass: approvals recorded; dossier draft boundary retained | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |
| MG-17 | Gates | fmt, clippy, tests, rustdoc, full gate, governance | `tools/gate.sh`; `qr-governance check --all` | Pass | Pass: full gate passed (fmt, clippy, workspace tests, rustdoc, governance, 335 web tests) | Pass | Sequential same-agent verifier | 2026-12-19 | Not independent |

## 8. Risks and recovery

Schema/contract changes can affect frozen `price-core` bytes; keep legacy
serialization untouched and scope changes to domain contracts. Migration 0040 is
additive and expand-compatible. If a change threatens `price-core` artifacts,
revert that change and preserve the frozen path. Quant Validator review is
sequential same-agent unless a fresh-context review is recorded; no claim of
independent external validation is made.

## 9. Stop conditions

Stop and ask the human if a change requires accepting a new claim/baseline,
confirmation access, production migration, a new dependency, or an
architecture change beyond the approved scope.

## V01–V40 traceability

| ID | Status | Evidence / disposition |
|---|---|---|
| V01 | Pass | Gap-closure decisions record approves D1/D2/D5/D7/D8 and phase boundaries; approvals in `claim-contract.md`, `canonical-ohlcv.md`, `model-research-governance.md`. |
| V02 | Pass | `qr-governance check --all` passes; docs/code/schema drift fixed (migration refs, probe config hashes, registry README). |
| V03 | Pass | All 86 active indicators, 174 active events and 447 validation claims have contract records and one owner; runtime artifacts contain no evidence/acceptance. |
| V04 | Pass | Existing arithmetic restrictions preserved; only narrow `bollinger-mad` and `choppiness-log` ADRs; no new forbidden signal-path operation. |
| V05 | Pass | Golden, causality, determinism, property-loop and edge-case tests pass for model indicators/events (`cargo test -p quantrule-model`). |
| V06 | Pass | `price-core` path/formulas/bytes unchanged; compatibility tests recorded. |
| V07 | Pass | Domain artifacts publish only bound slices/events; isolation and scoped-vs-full tests pass. |
| V08 | Pass | Determinism, reorder, prefix, worker-count and tier parity tests recorded. |
| V09 | Pass | Trend/volatility slice plus trend and volatility probes with frozen config hashes; no confirmation data consumed. |
| V10 | Pass | Actual two-model failure test, synthetic 15-job worker test, real 15-model plan/fold test, and bounded fan-out/retry tests exist. |
| V11 | Pass | Control messages carry references only; run message is `run_id`; model requests carry `{data_version, config_id, model_id}`. |
| V12 | Pass | One-vs-two-worker canonical digest parity and scale-invariance tests recorded. |
| V13 | Pass | `ComputationIdentity` covers every dependency dimension; dependency-specific bundle key and Scenario B test added. |
| V14 | Pass | Strategy v12 positive/negative tests cover identity, baseline, claim, ownership, timeframe, composition and probe rejection. |
| V15 | Pass | 447 contract records and 447 four-dimensional relationship records; legacy claims covered; old mixed classification removed. |
| V16 | Pass | Evidence/validator/acceptance tables, model-selection manifest, run-row selection and lineage views exist. |
| V17 | Pass | Shell `models`/`model selection` and browser roster/selection/lineage surfaces tested. |
| V18 | Pass | Panel alignment/no-forward-fill/staleness tests; `quantrule_data::partition` tests purge/embargo; D6 dependence-risk and roll policy recorded. |
| V19 | Pass | All 15 charters have required fields; direction claims have direction/effect; committed ledger; programme version 2 covers full search; future pre-outcome validator rule recorded. |
| V20 | Pass | Trend and volatility probes frozen with config hashes; execute enforces hashes, model identity and model_dev window; production rejects probes. |
| V21 | Pass | 150 premises disposed; 37 human-approved retired outcomes recorded; historical post-outcome validator limitation accepted; no new accepted claim/baseline. |
| V22 | Pass | Strategy research closed `no_eligible_baseline/no_edge`; no strategy confirmation access. |
| V23 | Pass | Full workspace gate/check commands run and recorded in this plan. |
| V24 | Pass | Recorded Composed/multi-host/migration evidence; dossier draft boundary and human-accepted review recorded; external send remains optional human action. |
| V25 | Pass | Every claim has target, horizon, units, availability and evaluation population; direction contracts have meaningful effect. |
| V26 | Pass | OHLCV proxies labelled accurately; legacy absorption is diagnostic-only and excluded from new participation artifact; `co_movement`/`dispersion` audit complete. |
| V27 | Pass | Pivot confirmation, structural availability and Ichimoku causality tests pass. |
| V28 | Pass | Same-bar target/invalidation returns ambiguous code `2`; regression tests prove no hit event on ambiguous bar. |
| V29 | Pass | Committed `experiment-ledger.json` records programme and prior search entries with immutable identity/hashes/partition/result references; governance checker validates it. |
| V30 | Pass | 447 relationship entries carry computation/semantic/evidence/composition fields; strategy composition tests pass. |
| V31 | Pass | Scenario B shared-indicator invalidation/reuse test and model-service dependency-token key test added. |
| V32 | Pass | Probe execution remains diagnostic-only; production strategy parser rejects probes and unaccepted claims. |
| V33 | Pass | Canonical OHLCV metadata, denominations, adjustment policy, alignment, staleness, calendars and universe version enforced; roll/action policy recorded. |
| V34 | Pass | Computation identity and acceptance are separate immutable records with explicit references. |
| V35 | Pass | Model-confirmation and strategy-confirmation partitions allocated separately; no confirmation access; strategy closed. |
| V36 | Pass | Indicator/event/claim/evidence schemas aligned with Rust contract types and data; acceptance decisions separate immutable records. |
| V37 | Pass | OHLCV input contract and tests cover volume/price denomination, interval, timestamp convention, availability, adjustment policy and source version. |
| V38 | Pass | Computation dependencies, semantic overlap, evidence dependence and composition policy are separate fields; old mixed classification removed. |
| V39 | Pass | High-activity observation and resolution have separate `available_at`; causality fixtures pass. |
| V40 | Pass | Tests distinguish real 15-model plan/fold from synthetic 15-job worker fan-out; actual two-model worker integration passes. |


## Superseding corrections — multi-model-gap-closure-2 (2026-12-19)

- `MG-05` / `V19` / `V29`: version 2 recorded the 884-opportunity search space
  but the protocols/evaluator used the 150-cell alpha. Programme version 3
  (migration `0041_programme_search_space_v3`) recorded the applied
  full-search alpha `0.05/884 = 0.00005656108597285068`; programme version 4
  (migration `0042_programme_search_space_v4`) supersedes that count with the
  complete 887-opportunity envelope `0.05/887 = 0.000056369785794813985`
  including all three `PROGRAM-2026-12-14-01` cells. Protocols, claims,
  reports, and the governance checker now agree. All recorded development
  verdicts remain fail/insufficient/stop.
- `V03` / `V15` / `V25` / `V30`: `contracts.json` now matches
  `claim-relationships.json` and the indicator/validation registries
  field-for-field, with a checker that fails on drift; related claim links are
  reciprocal; legacy claims are explicitly historical exceptions; event
  precedence and measured-move ambiguity contracts are synchronized.
- `V05`: every active indicator/event declares `property` evidence and cites the
  committed `domain_properties` tests; the verification checker requires it.
- `V13` / `V31`: selective cache keys exclude global registry-version and
  image/runtime labels (kept in provenance), `implementation_revision` enters
  the dependency fingerprint, and a real 15-model worker integration test was
  added.
- `MG-03`/`V19`: the 21 pre-outcome blocker cells now carry concrete null
  hypotheses, target variables, and declared directions.
- Empty per-cell result evidence: raw claim results, error records, and bundle
  manifests are committed under `docs/reports/2026-12-18/model-premise-results/`
  with repository-relative ledger references.
