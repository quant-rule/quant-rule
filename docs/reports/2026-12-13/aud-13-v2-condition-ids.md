# AUD-13 V2 Condition-ID Validation

- Date: 2026-12-13 (UTC)
- Scope: `quantrule.model-spec/v2` condition-ID validation
- Plan: [`whole-project-audit-model-remediation.md`](../../execution-plans/2026-12-13/whole-project-audit-model-remediation.md), MWP3
- Claim type: implementation validation; no edge claim

## 1. Boundary

This record covers one validation rule: a v2 model spec must refuse an empty
condition ID and a duplicate condition ID, with a stable error. The v1
validator already enforced the rule and is unchanged. No model value,
indicator, event, strategy, or portfolio result changes.

The Quant Researcher, Quant Developer, and Quant Validator passes were
performed sequentially by the same agent. They are not independent agents or
independent model judgments. The human approved M3 before the change.

## 2. Reproduced checks

| Check | Command | Observed |
|---|---|---|
| Model tests | `cargo test -p quantrule-model` | Pass |
| Empty ID | `cargo test -p quantrule-model --lib a_v2_condition_with_an_empty_id_is_rejected` | 1 passed |
| Duplicate ID | `cargo test -p quantrule-model --lib a_v2_condition_with_a_duplicate_id_is_rejected` | 1 passed |
| Fail-before | ID check temporarily removed, both tests rerun | Both failed with `left: Ok(())` |
| Formatting | `cargo fmt --all -- --check` | Clean |
| Lints | `cargo clippy -p quantrule-model --all-targets -- -D warnings` | Clean |
| Governance | `qr-governance check --all` | `governance check ok` |
| Full gate | `tools/gate.sh` | `gate passed: full` |

The fail-before probe removed only the two ID-check branches and kept the test
code unchanged; the branches were restored before the passing run. This avoids
the API problem that the regression tests name the new error variants and
therefore cannot compile against the pre-change source.

## 3. Value evidence

- `SpecV2Error` now carries `EmptyConditionId` and `DuplicateConditionId(String)`
  with the messages `a condition id is empty` and
  `the condition id {id} is duplicated`.
- `ModelSpecV2::validate` checks each condition ID before validating its
  expression, using a `BTreeSet` local to the condition list.
- `a_v2_condition_with_an_empty_id_is_rejected` asserts
  `Err(SpecV2Error::EmptyConditionId)`.
- `a_v2_condition_with_a_duplicate_id_is_rejected` asserts
  `Err(SpecV2Error::DuplicateConditionId("same"))`.
- The existing v2 zero-event-code test still returns `Conditions(...)`, so the
  expression error path is unchanged.

## 4. Causality and determinism

The change is validation only. It iterates the condition list in document
order and does not read a model run, a clock, randomness, or an unordered
collection. The v2 spec tests, including the prefix and prediction tests, pass
unchanged.

## 5. No look-ahead and no statistics

The change adds no computation over market data and no statistic. It only
rejects an ambiguous spec before evaluation.

## 6. Result

The AUD-13 implementation evidence passes: both invalid cases are refused with
stable errors, the valid condition path is unchanged, and the full gate passes.
No model baseline or edge claim is made.

## 7. Limitations

- No composed or multi-host stack was started; those are release gates.
- The validation is a sequential same-agent pass, not independent review.
- The fail-before probe is a temporary local removal of the new branches, not a
  run of a separately compiled old API.
- v1 was not modified; its enforcement is covered by the existing model suite.
