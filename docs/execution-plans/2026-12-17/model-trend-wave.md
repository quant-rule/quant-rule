# Trend Claim Wave — Execution Plan

- Date: 2026-12-17 (UTC)
- Status: Verified
- Merged: PR #1711 at `e62c6c8d` (2026-12-17)
- Approved: Human, 2026-12-17 (UTC), instruction `aprove proceed`
- Verified: Sequential same-agent verifier pass, 2026-12-17 (UTC); not independent external review
- Claim type: Behaviour Claim
- Workflow: Model Change + Model Research
- Records: `PROGRAM-2026-12-17-01` (`trend` TR-01..TR-10)
- Contracts: [`multi-model-contracts.md`](../../model/2026-12-17/multi-model-contracts.md), [`typed-claims.md`](../../model/2026-12-14/typed-claims.md)
- Plan and AI log: `docs/execution-plans/2026-12-17/model-trend-wave.md`, `docs/ai-transparency-log/2026-12-17/model-trend-wave.md`

## 1. Intent

Remove the implementation blockers that stop the ten approved `trend`
premises (`TR-01`..`TR-10`) from being pre-registered and evaluable. This is a
research-readiness wave: no outcome is read, no claim is accepted, and
`model:price-core@2026-12-13` remains frozen.

## 2. Current state

- `docs/governance/2026-12-17/model-premise-campaign.md` approves the
  150-premise inventory but records execution as blocked.
- `docs/reports/2026-12-17/model-premise-screening.md` records the missing
  indicator-state directional predictor, `state_all` conditioning gaps, and
  missing claim/config files.
- `docs/registry/validation.json` has [at that date] only seven pending claims for the
  programme; `config/research/PROGRAM-2026-12-17-01/` is absent even though
  those claims reference it. (Historical 2026-12-17 current-state note; later
  waves and final closure are recorded under `docs/reports/2026-12-18/`.)
- The claim evaluator requires `prediction.csv` for direction/context claims
  and has no event-derived or indicator-state prediction path.
- `docs/registry/indicators.json` lists `ema_stack_state` while the published
  artifact column is `ema_stack`.

## 3. Scope

Included:

1. Correct the `ema` output registry name to the published `ema_stack` and
   regenerate `docs/registry/indicators.md`.
2. Extend the typed-claim contract with optional composite state clauses
   (`state_all`, with exclusive value/bound conditions and `match_prediction`)
   and optional `expected_direction` (`increase` default, `decrease`).
3. Allow a direction claim on an indicator-state reading when it names a
   registered `source_column` and records a rationale in `notes`; allow a
   context claim to condition on a `signal` or `context` subject (never a
   diagnostic).
4. Extend `qr-governance improvement model-prediction` to derive predictions
   from an event's `direction_code` at `available_bar_index`, or from the sign
   of a registered reading column, and to honour `match_prediction` state
   clauses against prediction direction.
5. Extend `improvement model-claim` to resolve context `target_claim`
   definitions to their event/indicator source, emit composite state gates,
   and apply `expected_direction` in magnitude verdicts.
6. Register the trend claim set: `TR-01`..`TR-08` premise claims, the four
   target direction claims required by context premises (`TR-04`, `TR-05`,
   `TR-06`, `TR-08`), and keep `TR-09`/`TR-10` (`CLM-0237`/`CLM-0238`).
7. Create `config/research/PROGRAM-2026-12-17-01/claims.json` and
   `trend-protocol.json` freezing the trend wave claim IDs, targets, minimum
   effects, partition, horizon, cohort, and campaign correction before any
   outcome.
8. Update contracts, registry documentation, governance status, changelog,
   verification evidence, and AI transparency log.

Excluded:

- No outcome evaluation or data read; no claim acceptance or model baseline.
- No `price-core` formula or artifact change; no new indicator or event.
- Volatility and later model waves remain gated on their own evaluator
  prerequisites (`interaction_delta`, group contrasts, and remaining premises).
  (Historical 2026-12-17 plan boundary; later waves were implemented,
  evaluated, and closed on 2026-12-18 with no accepted claim.)

## 4. Decisions and assumptions

- Direction claims use 20-bar barrier `barrier_net` with 1 ATR target and
  1 ATR stop; magnitude claims use pre-registered minimum effects inherited
  from the prior campaign (`abs_return_atr` 0.05, `range_atr` 0.1); context
  claims use `lift_delta` with minimum effect 0.01.
- `state_all` clauses are conjunctive. A `match_prediction` clause requires
  the reading's sign to equal the prediction direction; zero and null fail
  the condition. This expresses "aligned" and "agreement" premises without
  inventing a fitted score.
- Event-derived predictions use one prediction per bar: matching event rows
  at `available_bar_index` are summed; positive sum is `+1`, negative `-1`,
  zero or conflict is `0` (no prediction). The derivation reads only the
  published event file and never reads a future bar.
- Context claims target a registered direction claim; the evaluator resolves
  the target claim's subject to the event/indicator prediction source.

## 5. Work breakdown

| Step | Work | Roles | Paths |
|---|---|---|---|
| 1 | Registry output-name correction and regenerated table | Quant Developer | `docs/registry/indicators.json`, `docs/registry/indicators.md` |
| 2 | Claim schema keys, validation rules, and claim-loader subject | Quant Developer, Test Engineer | `crates/quantrule-governance/src/checks/validation_v3.rs`, `checks/validation.rs`, `claims.rs`, `improvement/model_claim/claim_loader.rs` |
| 3 | Derived predictions and composite/alignment state gates | Quant Developer, Test Engineer | `crates/quantrule-governance/src/improvement/model_prediction.rs`, `model_prediction/eval_body.inc` |
| 4 | Claim direction module, target resolution, `expected_direction` verdict | Quant Developer, Test Engineer | `crates/quantrule-governance/src/improvement/model_claim.rs`, `model_claim/direction.rs`, `model_claim/outcome*.rs`, `model_claim/tests.rs` |
| 5 | Trend claim registration and preregistration files | Quant Researcher, Quant Developer | `docs/registry/validation.json`, `config/research/PROGRAM-2026-12-17-01/` |
| 6 | Tests, docs, governance update, changelog, AI log | Test Engineer, Orchestrator | docs and verification records |

## 6. Verification

Commands after implementation:

- `cargo test -p quantrule-governance`
- `cargo test -p quantrule-model`
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- `cargo run -q -p quantrule-governance -- check --all`
- `tools/gate.sh`

## 7. Risks and recovery

- The claim schema extension is additive; existing v3 records retain their
  hashes. Reverting the branch restores the previous contract.
- Derived prediction streams must not read future data: event bars use
  `available_bar_index`; reading signs use the prediction bar only.
- A wrong evaluation convention could make a claim look better; the evaluator
  never accepts a claim and no outcome is run in this wave.
- If governance checks reject a field or test reference, correct the contract
  or test; never weaken the checker.

## 8. Stop conditions

Stop and request human direction if implementation requires a new indicator,
changes the model signal path, alters `price-core`, accepts a claim or
baseline, or requires confirmation-data access.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V-01 | Plan | Approved scope and gate recorded before implementation | This plan and AI log | Present | Present | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | Scope recorded before code edits |
| V-02 | Registry | `ema_stack` is the published output and `indicators.md` is current | `qr-governance registry --write`; `check --checker registry` | Pass | `wrote docs/registry/indicators.md`; governance check ok | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V-03 | Claim schema | `state_all` and `expected_direction` validate and unknown keys still fail | `cargo test -p quantrule-governance validation` | Pass | 372 lib tests pass, including positive/negative schema fixtures | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V-04 | Evaluator | Event-derived and indicator-state direction predictions are causal and deterministic | `cargo test -p quantrule-governance model_claim` | Pass | Governance tests pass; event, reading-sign, and registered `CLM-0289` paths covered | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V-05 | Context | Composite state and `match_prediction` gates evaluate against prediction direction | `cargo test -p quantrule-governance model_prediction` | Pass | Governance tests pass; alignment and exclusive-bound fixtures covered | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V-06 | Claims | Trend premises and target claims registered pending with valid hashes | `qr-governance check --all`; validation audit | Pass | `governance check ok`; 300 claims, 12 trend claims `CLM-0289`..`CLM-0300` pending | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | Historical 2026-12-17 preregistration state; later closed with no accepted claim |
| V-07 | Preregistration | Claims/protocol files exist and match registered claim IDs | File review; `jq empty` | Present | `trend-protocol.json` (10 cells, target IDs) and main `claims.json` inventory valid JSON | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
| V-08 | Gate | Format, clippy, docs, tests, governance, full gate pass | Commands in §6 | Pass | `cargo test --workspace --no-fail-fast` passed; clippy `-D warnings` passed; rustdoc passed; `tools/gate.sh` passed full; web 335 passed | Pass | Sequential same-agent verifier (not independent) | 2026-12-17 | |
