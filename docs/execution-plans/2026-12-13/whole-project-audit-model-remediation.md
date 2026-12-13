# Whole-Project Audit Model Remediation — Model Plan

- Date: 2026-12-13 (UTC)
- Status: Verified
- Audit: [`docs/audits/2026-12-13/whole-project-audit.md`](../../audits/2026-12-13/whole-project-audit.md)
- Program plan: [`whole-project-audit-remediation.md`](whole-project-audit-remediation.md)
- Baseline: `75e7bfee` on `main`
- Claim type: Behaviour Claim
- Owner: Planner
- AI log: [`whole-project-audit.md`](../../ai-transparency-log/2026-12-13/whole-project-audit.md)
- Required roles: Quant Researcher, Quant Developer, Quant Validator; the Audit
  Workflow cannot close these findings alone.

## 1. Intent

Resolve the three model findings that the program plan excludes:

- `signal.momentum_slope_flip` publishes the previous slope as its reference
  value while the model contract says `0.0`;
- four extended-model edge cases (mixed zero-volume, zero-ATR, zero-gap, and the
  unavailable reason for a flat RSI/ADX/DI window) disagree with the registry or
  the measured-zero rule;
- a v2 model spec accepts empty or duplicate condition IDs.

These are model behavior and model-spec validation. They must not be mixed with
the program plan’s client, evidence, docs, or staging fixes. No strategy or edge
claim is made; the work is a contract-correctness change.

## 2. Current state

- The findings are `Triaged` in the audit and have no fix issue yet.
- The current model tests pass, but they lock some of the disputed behavior:
  `momentum_slope_flip` expects `0.1`, the zero-gap test expects no event, and
  the flat-RSI test checks the value but not the unavailable reason.
- The registry/contract is the authority for the published value; where the
  implementation is intentional, the contract must be corrected instead.
- No model, strategy, or portfolio result is being changed by the plan itself.

## 3. Scope

### Included

- AUD-2026-12-13-11: momentum slope-flip reference value.
- AUD-2026-12-13-12: mixed zero-volume, zero-ATR, zero-gap, and unavailable-reason
  edge cases.
- AUD-2026-12-13-13: v2 spec condition-ID validation.

### Excluded

- New indicators, events, families, or model parameters.
- Strategy, execution, portfolio, or analytics changes.
- A backtest, an edge claim, or a baseline acceptance.
- The program plan’s findings 01–10 and 14–19.

## 4. Assumptions and uncertainty

- The human must choose, for each contract disagreement, whether the code or the
  contract is authoritative. The plan does not pre-approve a model behavior
  change.
- The zero-volume and zero-ATR cases are legal candle inputs; the registry
  formulas do not require a positive denominator, so the expected reading must be
  stated before implementation.
- The v2 spec condition IDs are diagnostic labels; making them unique is a
  validation change, not a model value change.
- A change to a published event value or reading requires a regenerated golden
  fixture and a Quant Validator record; a test-only fix is not enough.

## 5. Decisions

| ID | Decision | Alternatives | Approval |
|---|---|---|---|
| M1 | The momentum slope-flip reference is `0.0`, matching the model contract; the code and fixture change. | Change the contract to the previous slope | Approved by Human 2026-12-13 |
| M2 | A measured zero volume against a positive slow/long baseline publishes `RV50=0` and `VO=-1`; a zero ATR remains a measured value for the extended level tests; `level.gap_test` excludes an exact zero gap and the registry formula is narrowed; a flat RSI/ADX/DI window reports `InvalidDenominator`. | Narrow the registry instead; keep the current guards | Approved by Human 2026-12-13 |
| M3 | A v2 condition ID is non-empty and unique within the spec, mirroring v1. | IDs are labels only | Approved by Human 2026-12-13 |
| M4 | No model value changes without a Quant Validator record and a golden fixture update. | Test-only fixes | Approved by AGENTS.md section 10 |

## 6. Acceptance criteria

- The momentum slope-flip reference is one value across the contract, code, unit
  test, and golden fixture.
- The four edge cases have one exact boundary test each:
  - mixed zero volume publishes the expected `RV50` and `VO`;
  - a flat series with zero ATR emits the extended level test;
  - an exact zero gap either emits `level.gap_test` or the registry says `>0`;
  - a flat RSI/ADX/DI window after sufficient history reports
    `InvalidDenominator`.
- A v2 spec with an empty or duplicate condition ID is refused with a stable
  error; v1 behavior is unchanged.
- Causality, determinism, golden, and edge tests pass for every changed reading
  or event.
- The Quant Validator reproduces the changed values and records the commands,
  observed results, and limitations.
- `cargo fmt`, `cargo clippy --all-targets`, `cargo test`, `cargo doc`,
  `qr-governance check --all`, and the full gate pass on the merged tree.
- `CHANGELOG.md` records the model-contract correction under Unreleased.
- The audit finding moves to `Fixed` after merge and to `Verified` only after the
  Improvement Verifier and Quant Validator records.

## 7. Work breakdown

### MWP1 — Momentum slope-flip reference (AUD-11)

- **Files:** `docs/model/2026-12-12/price-core.md`,
  `crates/quantrule-model/src/events/extended/families/momentum.rs`,
  `crates/quantrule-model/src/events/extended/families.rs`,
  `crates/quantrule-model/tests/event_validation.rs`,
  `crates/quantrule-model/tests/fixtures/family_events_golden.csv`,
  `crates/quantrule-model/tests/fixtures/extended_events_golden.csv`,
  `crates/quantrule-app/tests/fixtures/run-v5/golden-digest.txt`,
  `crates/quantrule-backtest-service/tests/worker/path.rs`, `CHANGELOG.md`.
- **Change:** after the human confirms M1, publish `0.0`; update the unit test
  and golden fixture; include the primary measurement in the occurrence key so
  two distinct events sharing a zero reference on one bar are not conflated;
  update the coupled golden digests deliberately; add the Quant Validator
  record.
- **Roles:** Quant Researcher (contract decision), Quant Developer, Quant
  Validator, Test, Code Reviewer.

### MWP2 — Extended-model edge cases (AUD-12)

- **Files:** `crates/quantrule-model/src/readings/extended/participation.rs`,
  `crates/quantrule-model/src/events/extended.rs`,
  `crates/quantrule-model/src/events/extended/levels.rs`,
  `crates/quantrule-model/src/timeframe.rs`,
  `crates/quantrule-model/src/readings/rsi.rs`,
  `crates/quantrule-model/src/readings/adx.rs`,
  `crates/quantrule-model/src/readings/extended/tests.rs`,
  `crates/quantrule-model/src/events/extended/tests_audit.rs`,
  `crates/quantrule-model/tests/model_config.rs`,
  `docs/registry/indicators.json`, `docs/model/2026-11-06/event-verification.md`,
  `CHANGELOG.md`.
- **Change:** fix each sub-item or narrow the registry where the guard is
  intentional; add one boundary test per sub-item; regenerate the affected
  golden fixtures; record the Quant Validator reproduction.
- **Roles:** Quant Researcher, Quant Developer, Quant Validator, Test, Code
  Reviewer.

### MWP3 — Spec v2 condition IDs (AUD-13)

- **Files:** `crates/quantrule-model/src/spec/v2.rs`,
  `crates/quantrule-model/src/spec/v2/tests.rs`, `CHANGELOG.md`.
- **Change:** validate non-empty and unique condition IDs in v2, mirroring v1;
  add two stable errors and one negative test per case.
- **Roles:** Quant Developer, Test, Code Reviewer; Quant Validator record for the
  validation change.

### Delivery order

1. MWP1 (one contract decision, one fixture).
2. MWP2 (four edge cases; split into separate commits if review size requires).
3. MWP3 (small validation fix).
4. Quant Validator reproduction, full gate, changelog, audit status update.

Each work package lands as its own branch/worktree and pull request. No branch
or worktree is created until this plan is approved.

## 8. Verification

- `cargo test -p quantrule-model`
- The exact new row/edge tests for each sub-item.
- Golden fixture comparison and regeneration.
- Causality and determinism tests for the changed event/reading.
- `qr-governance check --all`.
- `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `cargo doc`.
- `tools/gate.sh` full gate on the merged tree.
- Quant Validator reproduction record with commands and observed values.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| MV-01 | M1 Human decision | Reference value chosen | Read decision record | One value | Human approved `0.0` on 2026-12-13 | Pass | Agent | 2026-12-13 | M1 approved |
| MV-02 | MWP1-01 value | Contract, code, test, fixture agree | `cargo test -p quantrule-model` | Pass | Code, unit test, family fixture, and extended fixture all publish `0.0`; model tests pass | Pass | Agent | 2026-12-13 | MWP1 |
| MV-03 | MWP1-02 golden | Fixture regenerated and reviewed | Diff; golden test | Match | 54 extended rows and one family row changed; every changed row is code 153 | Pass | Agent | 2026-12-13 | MWP1 |
| MV-04 | MWP2-01 zero volume | Mixed zero-volume test publishes expected values | Exact test | Pass | `a_zero_fast_window_still_publishes_the_slow_reading_and_oscillator` publishes `RV50=0` and `VO=-1`; the test fails against the prior code | Pass | Agent | 2026-12-13 | MWP2 |
| MV-05 | MWP2-02 zero ATR | Flat series emits the extended level test | Exact test | Pass | `a_zero_atr_flat_series_emits_a_level_test` emits `LEVEL_VWAP_TEST` at zero ATR; the test fails against the prior code | Pass | Agent | 2026-12-13 | MWP2 |
| MV-06 | MWP2-03 zero gap | Code and registry agree | Exact test; registry | Match | Registry formula is `0 < abs(gap_atr) <= 0.2`; `a_flat_open_is_not_a_gap_test` still asserts no event for an exact zero gap | Pass | Agent | 2026-12-13 | MWP2 |
| MV-07 | MWP2-04 reason | Flat RSI/ADX/DI reason is `InvalidDenominator` | Exact test | Pass | `a_flat_family_reports_an_invalid_denominator` asserts all four reasons; the test fails against the prior code | Pass | Agent | 2026-12-13 | MWP2 |
| MV-08 | MWP3-01 IDs | Empty/duplicate v2 IDs refused | Exact test | Fail as expected | `a_v2_condition_with_an_empty_id_is_rejected` and `a_v2_condition_with_a_duplicate_id_is_rejected` pass; both fail when the ID check is removed | Pass | Agent | 2026-12-13 | MWP3 |
| MV-09 | MWP1-03 causality | Later bars do not change earlier values | Causality tests | Pass | Model prefix and event causality tests pass | Pass | Agent | 2026-12-13 | MWP1 |
| MV-10 | MWP1-04 determinism | Repeated runs are identical | Determinism tests | Pass | Repeated model, fixture, and digest runs are identical | Pass | Agent | 2026-12-13 | MWP1 |
| MV-11 | QV-01 Quant Validator | Reproduction recorded | Validator record | Recorded | [`aud-11-momentum-reference.md`](../../reports/2026-12-13/aud-11-momentum-reference.md), [`aud-12-extended-edge-cases.md`](../../reports/2026-12-13/aud-12-extended-edge-cases.md), and [`aud-13-v2-condition-ids.md`](../../reports/2026-12-13/aud-13-v2-condition-ids.md) record the sequential same-agent reproductions; they are not independent | Pass | Agent | 2026-12-13 | Sequential same-agent passes |
| MV-12 | CL-01 full gate | Format, lint, tests, docs, governance | `tools/gate.sh` | Pass | `tools/gate.sh` full pass: fmt, clippy, workspace tests, rustdoc, governance, Bun check/test/build | Pass | Agent | 2026-12-13 | MWP1 |
| MV-13 | CL-02 changelog | Unreleased entry records the model correction | Read `CHANGELOG.md` | Entry | Entry added under `Fixed`; the value, fixtures, and digest updates are named | Pass | Agent | 2026-12-13 | MWP1 |
| MV-14 | CL-03 audit closure | Finding moves to `Fixed` after merge | Audit table | Fixed | AUD-11, AUD-12, and AUD-13 are `Fixed` with issue and PR links | Pass | Agent | 2026-12-13 | Improvement Verifier moves to Verified |
| MV-15 | CL-04 cleanup | Worktrees and branches removed | `git worktree list`; `git branch -a` | Removed | MWP1, MWP2, and MWP3 worktrees and local/remote branches removed; `main` clean at `d1490e16` | Pass | Agent | 2026-12-13 | MWP worktrees; this closure worktree is removed after merge |

## 10. Traceability

| Finding | Work package | Issue | PR | Verification |
|---|---|---|---|---|
| AUD-2026-12-13-11 | MWP1 | #1676 | #1677 | MV-02, MV-03, MV-11 |
| AUD-2026-12-13-12 | MWP2 | #1678 | #1679 | MV-04–MV-07, MV-11 |
| AUD-2026-12-13-13 | MWP3 | #1680 | #1681 | MV-08, MV-11 |

## 11. Risks and recovery

- **Contract vs code choice:** a wrong choice changes a published model value.
  Recovery: the human decision record (M1/M2) is the authority; revert the code
  and fixture if the decision changes.
- **Edge-case behavior:** the fix could change a strategy input on flat or
  zero-volume data. Recovery: the Quant Validator compares the affected event
  sets and the full gate; a failing result is not a reason to weaken the test.
- **Spec validation:** a new error can reject a previously accepted v2 spec.
  Recovery: the error is scoped to empty/duplicate IDs; a valid spec test proves
  no other spec is rejected.
- **Golden fixtures:** a regenerated fixture can hide an unintended change.
  Recovery: review the diff and the Quant Validator record; never regenerate a
  fixture casually.

## 12. Stop conditions

Stop and request human direction when:

- M1 or any M2 sub-item has not been decided;
- a fix changes a model value without a Quant Validator record;
- the registry and the contract both need a human-owned definition change;
- a model change invalidates an accepted baseline or an improvement run;
- the full gate or a model test fails for a reason outside the plan.

## 13. Records

- Audit: [`docs/audits/2026-12-13/whole-project-audit.md`](../../audits/2026-12-13/whole-project-audit.md)
- Program plan: [`whole-project-audit-remediation.md`](whole-project-audit-remediation.md)
- AI transparency log: `docs/ai-transparency-log/2026-12-13/whole-project-audit.md`
- Changelog: `CHANGELOG.md` Unreleased section.
- Quant Validator record: to be attached to the merge and the audit finding.
